use std::collections::BTreeMap;
use std::path::Path;

use blindgate::analysis::{analyse_judged, SOURCE_OWN_TRACE, SOURCE_SHARED_TRACE};
use blindgate::errors::BlindgateError;
use blindgate::model::{CheckResult, TraceRead, TraceSource, VERDICT_PROVEN};
use blindgate::report::{
    dump_json, render_evidence, render_json, render_text, report_to_dict, Json,
};
use blindgate::{
    parse_config_str, parse_json, parse_trace_with_fs, parse_workflow_jobs_str, unknown_jobs,
    Judgement, Value, VirtualFs,
};
use wasm_bindgen::prelude::*;

fn json_str(text: &str) -> String {
    dump_json(&Json::Text(text.to_string()))
}

fn error_response(message: &str) -> String {
    format!(
        "{{\n  \"ok\": false,\n  \"error\": {}\n}}",
        json_str(message)
    )
}

fn expect_text<'a>(map: &'a [(Value, Value)], key: &str) -> Option<&'a str> {
    for (k, v) in map {
        if let (Value::Text(ks), Value::Text(vs)) = (k, v) {
            if ks == key {
                return Some(vs.as_str());
            }
        }
    }
    None
}

fn expect_bool(map: &[(Value, Value)], key: &str) -> Option<bool> {
    for (k, v) in map {
        if let (Value::Text(ks), Value::Bool(b)) = (k, v) {
            if ks == key {
                return Some(*b);
            }
        }
    }
    None
}

fn expect_list<'a>(map: &'a [(Value, Value)], key: &str) -> Option<&'a [Value]> {
    for (k, v) in map {
        if let (Value::Text(ks), Value::List(items)) = (k, v) {
            if ks == key {
                return Some(items.as_slice());
            }
        }
    }
    None
}

fn expect_map<'a>(map: &'a [(Value, Value)], key: &str) -> Option<&'a [(Value, Value)]> {
    for (k, v) in map {
        if let (Value::Text(ks), Value::Map(entries)) = (k, v) {
            if ks == key {
                return Some(entries.as_slice());
            }
        }
    }
    None
}

fn eval_inner(request_json: &str) -> Result<String, BlindgateError> {
    let parsed = parse_json(request_json)
        .map_err(|err| BlindgateError::new(format!("invalid playground request JSON ({err})")))?;
    let req = parsed
        .as_map()
        .ok_or_else(|| BlindgateError::new("playground request must be a JSON object"))?;

    let root = expect_text(req, "root").unwrap_or("/workspace");
    let root_path = Path::new(root);
    let workflow_text = expect_text(req, "workflow")
        .ok_or_else(|| BlindgateError::new("workflow field is required"))?;
    let config_text = expect_text(req, "config")
        .ok_or_else(|| BlindgateError::new("config field is required"))?;
    let config_is_json = expect_bool(req, "config_is_json")
        .unwrap_or_else(|| config_text.trim_start().starts_with('{'));

    let jobs = parse_workflow_jobs_str(workflow_text, "workflow.yml")?;
    let config_label = if config_is_json {
        "blindgate.json"
    } else {
        "blindgate.yml"
    };
    let checks = parse_config_str(config_text, config_label, config_is_json)?;
    let missing = unknown_jobs(&checks, &jobs);
    if !missing.is_empty() {
        let names: Vec<String> = missing.iter().map(|c| c.job.clone()).collect();
        return Err(BlindgateError::new(format!(
            "config names jobs not declared in workflow ({})",
            names.join(", ")
        )));
    }

    let mut vfs = VirtualFs::new();
    if !root.is_empty() {
        vfs.add_dir(root);
    }
    if let Some(dirs) = expect_list(req, "virtual_dirs") {
        for item in dirs {
            if let Value::Text(dir) = item {
                if !dir.trim().is_empty() {
                    vfs.add_dir(dir.trim());
                }
            }
        }
    }
    if let Some(links) = expect_map(req, "virtual_symlinks") {
        for (k, v) in links {
            if let (Value::Text(link_path), Value::Text(target)) = (k, v) {
                if !link_path.trim().is_empty() && !target.trim().is_empty() {
                    vfs.add_symlink(link_path.trim(), target.trim());
                }
            }
        }
    }

    let shared_trace = expect_text(req, "shared_trace");
    let mut per_job_traces: BTreeMap<String, String> = BTreeMap::new();
    if let Some(entries) = expect_map(req, "per_job_traces") {
        for (k, v) in entries {
            if let (Value::Text(name), Value::Text(body)) = (k, v) {
                per_job_traces.insert(name.clone(), body.clone());
            }
        }
    }

    let mut shared_parsed: Option<TraceRead> = None;
    let mut shared_lines: usize = 0;
    let mut own_line_counts: BTreeMap<String, usize> = BTreeMap::new();
    let any_own_trace = checks.iter().any(|c| c.trace.is_some());

    let mut text_judgements = Vec::with_capacity(checks.len());
    let mut evidence_judgements = Vec::with_capacity(checks.len());

    for check in &checks {
        if let Some(trace_name) = &check.trace {
            let trace_body = per_job_traces.get(trace_name).ok_or_else(|| {
                BlindgateError::new(format!(
                    "cannot read trace file {trace_name} for check {}",
                    check.name
                ))
            })?;
            let read = parse_trace_with_fs(trace_body, root_path, true, &vfs)?;
            if !own_line_counts.contains_key(trace_name) {
                let count = trace_body
                    .lines()
                    .filter(|line| !line.trim().is_empty())
                    .count();
                own_line_counts.insert(trace_name.clone(), count);
            }
            let src = Some(TraceSource {
                kind: SOURCE_OWN_TRACE.to_string(),
                detail: trace_name.clone(),
            });
            text_judgements.push(Judgement::new(
                read.reads.clone(),
                src.clone(),
                read.outside_reads.clone(),
            ));
            evidence_judgements.push(Judgement::new(read.reads, src, read.outside_reads));
        } else {
            let shared_text = shared_trace.ok_or_else(|| {
                BlindgateError::new(format!(
                    "check {} has no trace and no --trace was given",
                    check.name
                ))
            })?;
            if shared_parsed.is_none() {
                shared_lines = shared_text
                    .lines()
                    .filter(|line| !line.trim().is_empty())
                    .count();
                shared_parsed = Some(parse_trace_with_fs(shared_text, root_path, true, &vfs)?);
            }
            let read = shared_parsed.as_ref().expect("shared trace parsed");
            let ev_src = Some(TraceSource {
                kind: SOURCE_SHARED_TRACE.to_string(),
                detail: "trace.log".to_string(),
            });
            let text_src = if any_own_trace { ev_src.clone() } else { None };
            text_judgements.push(Judgement::new(
                read.reads.clone(),
                text_src,
                read.outside_reads.clone(),
            ));
            evidence_judgements.push(Judgement::new(
                read.reads.clone(),
                ev_src,
                read.outside_reads.clone(),
            ));
        }
    }

    let total_lines: usize = shared_lines + own_line_counts.values().sum::<usize>();
    let text_results: Vec<CheckResult> = analyse_judged(&checks, &text_judgements)?;
    let evidence_results: Vec<CheckResult> = analyse_judged(&checks, &evidence_judgements)?;

    let check_exit_code = if text_results.iter().all(|r| r.verdict == VERDICT_PROVEN) {
        0
    } else {
        1
    };

    let report_json_val = report_to_dict(&text_results);
    let report_rendered = render_json(&text_results);
    let text_rendered = render_text(&text_results);
    let evidence_rendered = render_evidence(&evidence_results);

    Ok(format!(
        "{{\n  \"ok\": true,\n  \"version\": {},\n  \"check_exit_code\": {check_exit_code},\n  \"syscall_line_count\": {total_lines},\n  \"report\": {},\n  \"text_report\": {},\n  \"json_report\": {},\n  \"evidence_report\": {}\n}}",
        json_str(env!("CARGO_PKG_VERSION")),
        dump_json(&report_json_val),
        json_str(&text_rendered),
        json_str(&report_rendered),
        json_str(&evidence_rendered),
    ))
}

/// Evaluate a blindgate workflow, config, trace, and virtual FS inside WASM/browser memory.
#[wasm_bindgen]
pub fn evaluate_playground(request_json: &str) -> String {
    match eval_inner(request_json) {
        Ok(ok_json) => ok_json,
        Err(err) => error_response(&err.to_string()),
    }
}

/// Extract unique per-check `trace` paths declared in YAML or JSON config text.
#[wasm_bindgen]
pub fn list_config_traces(config_text: &str) -> String {
    let is_json = config_text.trim_start().starts_with('{');
    let label = if is_json {
        "blindgate.json"
    } else {
        "blindgate.yml"
    };
    let Ok(checks) = parse_config_str(config_text, label, is_json) else {
        return "[]".to_string();
    };
    let mut seen: Vec<String> = Vec::new();
    for chk in checks {
        if let Some(trace) = chk.trace {
            if !seen.contains(&trace) {
                seen.push(trace);
            }
        }
    }
    let list = Json::List(seen.into_iter().map(Json::Text).collect());
    dump_json(&list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_shared_trace_preset_with_virtual_symlink_escape() {
        let req = r#"{
            "root": "/workspace",
            "workflow": "name: ci\non: [pull_request]\njobs:\n  unit-tests:\n    runs-on: ubuntu-latest\n  docs-check:\n    runs-on: ubuntu-latest\n",
            "config": "checks:\n  - name: unit tests\n    job: unit-tests\n    surface:\n      - \"src/**\"\n  - name: docs check\n    job: docs-check\n    surface:\n      - \"docs/*.md\"\n",
            "shared_trace": "101 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = 3\n101 openat(AT_FDCWD, \"docs/guide.md\", O_RDONLY) = 4\n",
            "virtual_dirs": ["/workspace/src", "/workspace/docs"],
            "virtual_symlinks": {"/workspace/docs/guide.md": "/etc/passwd"}
        }"#;
        let resp = evaluate_playground(req);
        let parsed = parse_json(&resp).expect("response is valid JSON");
        let map = parsed.as_map().expect("response is object");
        assert_eq!(expect_bool(map, "ok"), Some(true));
        let json_report = expect_text(map, "json_report").expect("json_report exists");
        assert!(json_report.contains("\"verdict\": \"proven\""));
        assert!(json_report.contains("\"verdict\": \"unproven\""));
        assert!(json_report.contains("\"/etc/passwd\""));
        let evidence = expect_text(map, "evidence_report").expect("evidence exists");
        assert!(evidence.contains("\"format\": \"blindgate-evidence/1\""));
    }

    #[test]
    fn evaluates_per_job_traces_and_reports_empty_read_set() {
        let req = r#"{
            "root": "/workspace",
            "workflow": "name: ci\non: [push]\njobs:\n  unit-tests:\n    runs-on: ubuntu-latest\n  docs-check:\n    runs-on: ubuntu-latest\n",
            "config": "checks:\n  - name: unit tests\n    job: unit-tests\n    trace: trace-unit.log\n    surface:\n      - \"src/**\"\n  - name: docs check\n    job: docs-check\n    trace: trace-docs.log\n    surface:\n      - \"docs/*.md\"\n",
            "per_job_traces": {
                "trace-unit.log": "101 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = 3\n",
                "trace-docs.log": "201 openat(AT_FDCWD, \"docs/missing.md\", O_RDONLY) = -1 ENOENT (No such file or directory)\n"
            },
            "virtual_dirs": ["/workspace/src", "/workspace/docs"]
        }"#;
        let resp = evaluate_playground(req);
        let parsed = parse_json(&resp).expect("response is valid JSON");
        let map = parsed.as_map().expect("response is object");
        assert_eq!(expect_bool(map, "ok"), Some(true));
        let text_report = expect_text(map, "text_report").expect("text_report exists");
        assert!(text_report.contains("own trace file trace-unit.log"));
        assert!(text_report.contains("empty read set"));
    }

    #[test]
    fn refuses_unknown_job_cleanly() {
        let req = r#"{
            "root": "/workspace",
            "workflow": "name: ci\non: [push]\njobs:\n  unit-tests:\n    runs-on: ubuntu-latest\n",
            "config": "checks:\n  - name: docs check\n    job: ghost-job\n    surface:\n      - \"docs/*.md\"\n",
            "shared_trace": "101 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = 3\n"
        }"#;
        let resp = evaluate_playground(req);
        let parsed = parse_json(&resp).expect("response is valid JSON");
        let map = parsed.as_map().expect("response is object");
        assert_eq!(expect_bool(map, "ok"), Some(false));
        let err = expect_text(map, "error").expect("error string present");
        assert!(err.contains("ghost-job"));
    }
}
