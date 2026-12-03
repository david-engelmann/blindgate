//! Slice 33 pins: the --evidence CLI flag emitting
//! blindgate-evidence/1, mutual exclusion with --json,
//! interaction with --check, trace source detail and stray
//! byte preservation across surface entries, completion and
//! help coverage, and byte-identical example reports.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use blindgate::{parse_json, Value};

static COUNTER: AtomicU32 = AtomicU32::new(0);

const WORKFLOW: &str = "name: synthetic gate runs\n\non:\n  push:\n  pull_request:\n\njobs:\n  unit-tests:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: python -m pytest\n  docs-check:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: true\n";

const CONFIG_THREE_SURFACES: &str = "checks:\n  - name: unit tests\n    job: unit-tests\n    surface:\n      - \"src/**\"\n      - \"tests/**\"\n      - \"lib/**\"\n  - name: docs check\n    job: docs-check\n    trace: docs.trace\n    surface:\n      - \"docs/*.md\"\n";

const CONFIG_UNKNOWN_JOB: &str =
    "checks:\n  - name: unit tests\n    job: nope\n    surface:\n      - \"src/**\"\n";

const TRACE_PROVEN: &str =
    "101 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = 3\n101 openat(AT_FDCWD, \"tests/test_app.py\", O_RDONLY) = 4\n";

const TRACE_DOCS: &str = "202 openat(AT_FDCWD, \"docs/guide.md\", O_RDONLY) = 3\n";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn stand(files: &[(&str, &str)]) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!("blindgate-slice33-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("the fixture directory stands");
    for (rel, text) in files {
        if let Some(parent) = Path::new(rel).parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(base.join(parent)).expect("parent stands");
            }
        }
        fs::write(base.join(rel), text).expect("the fixture file writes");
    }
    base
}

fn run(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_blindgate"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("the binary runs");
    (
        output.status.code().expect("the binary exits with a code"),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn test_the_evidence_flag_prints_the_pinned_document() {
    let root = repo_root();
    let (code, stdout, stderr) = run(
        &root,
        &[
            "--evidence",
            "--workflow",
            "examples/workflow.yml",
            "--config",
            "examples/blindgate.yml",
            "--trace",
            "examples/trace.log",
            "--root",
            "examples",
        ],
    );
    assert_eq!(code, 0, "evidence run succeeds, stderr {stderr}");
    assert!(stdout.ends_with('\n'), "stdout ends with one newline");
    let expected = "{\n  \"format\": \"blindgate-evidence/1\",\n  \"traces\": [\n    {\n      \"check\": \"unit tests\",\n      \"detail\": \"shared trace examples/trace.log\",\n      \"observation\": \"read\",\n      \"surface\": \"src/**\"\n    },\n    {\n      \"check\": \"unit tests\",\n      \"detail\": \"shared trace examples/trace.log\",\n      \"observation\": \"read\",\n      \"surface\": \"tests/**\"\n    },\n    {\n      \"check\": \"docs check\",\n      \"detail\": \"shared trace examples/trace.log\",\n      \"observation\": \"not read\",\n      \"surface\": \"docs/*.md\"\n    }\n  ]\n}\n";
    assert_eq!(stdout, expected);
}

#[test]
fn test_the_evidence_and_check_flags_exit_one_when_unproven() {
    let root = repo_root();
    let (code, stdout, stderr) = run(
        &root,
        &[
            "--evidence",
            "--check",
            "--workflow",
            "examples/workflow.yml",
            "--config",
            "examples/blindgate.yml",
            "--trace",
            "examples/trace.log",
            "--root",
            "examples",
        ],
    );
    assert_eq!(
        code, 1,
        "unproven check fails under --check, stderr {stderr}"
    );
    let doc = parse_json(&stdout).expect("stdout is valid JSON");
    assert_eq!(
        doc.get("format"),
        Some(&Value::Text("blindgate-evidence/1".to_string()))
    );
}

#[test]
fn test_the_evidence_and_check_flags_exit_zero_when_all_proven() {
    let dir = stand(&[
        ("workflow.yml", WORKFLOW),
        ("blindgate.yml", CONFIG_THREE_SURFACES),
        ("shared.trace", TRACE_PROVEN),
        ("docs.trace", TRACE_DOCS),
        ("src/app.py", "x = 1\n"),
        ("tests/test_app.py", "def test_x(): pass\n"),
        ("docs/guide.md", "# Guide\n"),
    ]);
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--evidence",
            "--check",
            "--workflow",
            "workflow.yml",
            "--config",
            "blindgate.yml",
            "--trace",
            "shared.trace",
            "--root",
            ".",
        ],
    );
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(code, 0, "all checks proven exits 0, stderr {stderr}");
    let doc = parse_json(&stdout).expect("valid evidence JSON");
    assert_eq!(
        doc.get("format"),
        Some(&Value::Text("blindgate-evidence/1".to_string()))
    );
}

#[test]
fn test_the_evidence_and_json_flags_refuse_together() {
    let dir = stand(&[]);
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--json",
            "--evidence",
            "--workflow",
            "missing.yml",
            "--config",
            "missing-cfg.yml",
        ],
    );
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(code, 2, "giving both --json and --evidence refuses");
    assert!(stdout.is_empty(), "nothing prints to stdout");
    assert_eq!(stderr, "error, give at most one of --json or --evidence\n");
}

#[test]
fn test_the_evidence_equals_value_refuses_as_ignored_explicit_argument() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--evidence=1"]);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(code, 2);
    assert!(
        stderr.contains("argument --evidence: ignored explicit argument '1'"),
        "got {stderr}"
    );
}

#[test]
fn test_the_ev_prefix_resolves_to_evidence() {
    let root = repo_root();
    let (code, stdout, stderr) = run(
        &root,
        &[
            "--ev",
            "--workflow",
            "examples/workflow.yml",
            "--config",
            "examples/blindgate.yml",
            "--trace",
            "examples/trace.log",
            "--root",
            "examples",
        ],
    );
    assert_eq!(
        code, 0,
        "prefix --ev resolves to --evidence, stderr {stderr}"
    );
    assert!(stdout.contains("\"blindgate-evidence/1\""));
}

#[test]
fn test_the_evidence_carries_per_job_and_config_trace_details() {
    let dir = stand(&[
        ("workflow.yml", WORKFLOW),
        ("blindgate.yml", CONFIG_THREE_SURFACES),
        ("override.trace", TRACE_PROVEN),
        ("docs.trace", TRACE_DOCS),
        ("src/app.py", "x = 1\n"),
        ("tests/test_app.py", "def test_x(): pass\n"),
        ("docs/guide.md", "# Guide\n"),
    ]);
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--evidence",
            "--workflow",
            "workflow.yml",
            "--config",
            "blindgate.yml",
            "--trace-for",
            "unit-tests=override.trace",
            "--root",
            ".",
        ],
    );
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(code, 0, "per-job evidence succeeds, stderr {stderr}");
    assert!(
        !stdout.contains("blindgate-shell-detail"),
        "no sentinel leaks: {stdout}"
    );
    let doc = parse_json(&stdout).expect("valid JSON");
    let Some(Value::List(traces)) = doc.get("traces") else {
        panic!("traces list stands");
    };
    assert_eq!(
        traces.len(),
        4,
        "three surfaces on unit tests plus one on docs check"
    );
    assert_eq!(
        traces[0].get("detail"),
        Some(&Value::Text("own trace file override.trace".to_string()))
    );
    assert_eq!(
        traces[2].get("observation"),
        Some(&Value::Text("not read".to_string()))
    );
    assert_eq!(
        traces[3].get("detail"),
        Some(&Value::Text("own trace file docs.trace".to_string()))
    );
}

#[test]
fn test_the_evidence_preserves_stray_bytes_in_trace_detail() {
    let colliding_config = "checks:\n  - name: blindgate-shell-detail-0\n    job: unit-tests\n    surface:\n      - \"src/**\"\n      - \"tests/**\"\n      - \"lib/**\"\n  - name: docs check\n    job: docs-check\n    trace: docs.trace\n    surface:\n      - \"docs/*.md\"\n";
    let dir = stand(&[
        ("workflow.yml", WORKFLOW),
        ("blindgate.yml", colliding_config),
        ("docs.trace", TRACE_DOCS),
        ("src/app.py", "x = 1\n"),
        ("tests/test_app.py", "def test_x(): pass\n"),
        ("docs/guide.md", "# Guide\n"),
    ]);
    let pua_name = "pua\u{E000}.trace";
    fs::write(dir.join(pua_name), TRACE_PROVEN).expect("pua trace writes");
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--evidence",
            "--workflow",
            "workflow.yml",
            "--config",
            "blindgate.yml",
            "--trace",
            pua_name,
            "--root",
            ".",
        ],
    );
    assert_eq!(code, 0, "pua evidence succeeds, stderr {stderr}");
    assert_eq!(
        stdout.matches("blindgate-shell-detail-0").count(),
        3,
        "only the colliding check name stands in the output: {stdout}"
    );
    assert!(
        !stdout.contains("blindgate-shell-detail-0x"),
        "lengthened sentinel restored"
    );
    assert_eq!(
        stdout.matches("shared trace pua\\ue000.trace").count(),
        3,
        "all three surface entries carry the escaped private-use detail: {stdout}"
    );

    #[cfg(target_os = "linux")]
    {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let raw_name = OsString::from_vec(b"bad\xff.trace".to_vec());
        fs::write(dir.join(&raw_name), TRACE_PROVEN).expect("raw trace writes");
        let output = Command::new(env!("CARGO_BIN_EXE_blindgate"))
            .arg("--evidence")
            .arg("--workflow")
            .arg("workflow.yml")
            .arg("--config")
            .arg("blindgate.yml")
            .arg("--trace")
            .arg(&raw_name)
            .arg("--root")
            .arg(".")
            .current_dir(&dir)
            .output()
            .expect("binary runs");
        assert_eq!(output.status.code(), Some(0));
        let raw_stdout = String::from_utf8(output.stdout).expect("JSON output is valid UTF-8");
        assert_eq!(
            raw_stdout.matches("shared trace bad\\udcff.trace").count(),
            3,
            "all three surface entries carry the escaped stray-byte detail: {raw_stdout}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_an_evidence_token_inside_the_run_remainder_is_a_command_word() {
    let dir = stand(&[("workflow.yml", WORKFLOW), ("bad.yml", CONFIG_UNKNOWN_JOB)]);
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--workflow",
            "workflow.yml",
            "--config",
            "bad.yml",
            "--json",
            "--run",
            "echo",
            "--evidence",
        ],
    );
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(code, 2);
    assert!(
        stderr.contains("config names jobs that the workflow does not declare"),
        "got {stderr}"
    );
    assert!(stdout.is_empty());
}

#[test]
fn test_the_completions_scripts_include_the_evidence_flag() {
    let dir = stand(&[]);
    for (shell, needle) in [
        ("bash", "--evidence"),
        ("zsh", "--evidence["),
        ("fish", "-l evidence "),
        ("powershell", "'--evidence'"),
    ] {
        let (code, stdout, stderr) = run(&dir, &["--completions", shell]);
        assert_eq!(code, 0, "{shell} completions failed: {stderr}");
        assert!(
            stdout.contains(needle),
            "{shell} completions missing {needle}: {stdout}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_the_help_names_the_evidence_flag() {
    let dir = stand(&[]);
    let (code, stdout, _) = run(&dir, &["--help"]);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(code, 0);
    assert!(
        stdout.contains("[--json] [--evidence] [--check]"),
        "got {stdout}"
    );
    assert!(
        stdout.contains("--evidence            render the blindgate-evidence/1 JSON document"),
        "got {stdout}"
    );
}

#[test]
fn test_the_example_reports_stand_byte_identical() {
    let root = repo_root();
    let expected_txt = fs::read_to_string(root.join("examples/report.txt")).expect("report.txt");
    let expected_json = fs::read_to_string(root.join("examples/report.json")).expect("report.json");
    let (code_t, out_t, _) = run(
        &root,
        &[
            "--workflow",
            "examples/workflow.yml",
            "--config",
            "examples/blindgate.yml",
            "--trace",
            "examples/trace.log",
            "--root",
            "examples",
        ],
    );
    assert_eq!(code_t, 0);
    assert_eq!(out_t, expected_txt);

    let (code_j, out_j, _) = run(
        &root,
        &[
            "--json",
            "--workflow",
            "examples/workflow.yml",
            "--config",
            "examples/blindgate.yml",
            "--trace",
            "examples/trace.log",
            "--root",
            "examples",
        ],
    );
    assert_eq!(code_j, 0);
    assert_eq!(out_j, expected_json);
}
