//! Slice 34 discriminating pins for VirtualFs, in-memory parsers,
//! wasm32 playground, Action, installers, skill/plugin manifests, and typography.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use blindgate::{
    load_config, load_workflow_jobs, parse_config_str, parse_json, parse_strace_log_with_fs,
    parse_trace, parse_trace_with_fs, parse_workflow_jobs_str, realpath_with_fs, OsFs, TraceFs,
    Value, VirtualFs,
};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_repo_file(rel: &str) -> String {
    fs::read_to_string(repo_root().join(rel))
        .unwrap_or_else(|_| panic!("expected repo file {rel} to exist"))
}

fn fresh_dir() -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("blindgate-slice34-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create fresh test dir");
    dir
}

#[test]
fn test_virtual_fs_resolves_symlink_escape_into_outside_reads() {
    let mut vfs = VirtualFs::new();
    vfs.add_dir("/workspace/docs");
    vfs.add_symlink("/workspace/docs/guide.md", "/etc/passwd");

    let trace = "101 openat(AT_FDCWD, \"docs/guide.md\", O_RDONLY) = 3\n\
                 101 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = 4\n";
    let parsed = parse_trace_with_fs(trace, Path::new("/workspace"), true, &vfs)
        .expect("virtual trace parses");
    assert_eq!(parsed.reads, vec!["src/app.py".to_string()]);
    assert_eq!(parsed.outside_reads, vec!["/etc/passwd".to_string()]);
}

#[test]
fn test_virtual_fs_resolves_inside_symlink_and_loops() {
    let mut vfs = VirtualFs::new();
    vfs.add_dir("/workspace/real/sub");
    vfs.add_symlink("/workspace/alias", "real/sub");
    vfs.add_dir("/workspace/alias/nested/deep");
    vfs.add_symlink("/workspace/loop_a", "loop_b");
    vfs.add_symlink("/workspace/loop_b", "loop_a");

    assert_eq!(
        realpath_with_fs("/workspace/alias/target.txt", &vfs),
        "/workspace/real/sub/target.txt"
    );
    assert_eq!(
        realpath_with_fs("/workspace/loop_a/tail.txt", &vfs),
        "/workspace/loop_a/tail.txt"
    );

    let trace = "101 openat(AT_FDCWD, \"alias/target.txt\", O_RDONLY) = 3\n";
    let reads = parse_strace_log_with_fs(trace, Path::new("/workspace"), &vfs)
        .expect("virtual symlink read parses");
    assert_eq!(reads, vec!["real/sub/target.txt".to_string()]);
    assert!(vfs.is_dir("/workspace/alias"));
    assert!(vfs.is_dir("/workspace/alias/nested"));
    assert!(vfs.is_dir("/workspace/real/sub/nested/deep"));

    let mut win_vfs = VirtualFs::new();
    win_vfs.add_dir("C:/workspace/src");
    assert!(win_vfs.is_dir("C:/"));
    assert!(win_vfs.is_dir("C:/workspace"));
}

#[test]
fn test_virtual_fs_tracks_openat_fchdir_and_dup2_descriptors() {
    let mut vfs = VirtualFs::new();
    vfs.add_dir("/workspace/services/auth");
    vfs.add_dir("/workspace/services/billing");

    let trace = "\
100 openat(AT_FDCWD, \"services/auth\", O_RDONLY|O_DIRECTORY) = 3
100 dup2(3, 10) = 10
100 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 101
101 fchdir(10) = 0
101 openat(AT_FDCWD, \"token.rs\", O_RDONLY) = 4
100 openat(AT_FDCWD, \"services/billing\", O_RDONLY|O_DIRECTORY|O_CLOEXEC) = 11
100 execve(\"/usr/bin/env\", [\"env\"], 0x7fff) = 0
100 openat(11, \"invoice.rs\", O_RDONLY) = 5
";
    let parsed = parse_trace_with_fs(trace, Path::new("/workspace"), true, &vfs)
        .expect("descriptor trace parses");
    assert_eq!(
        parsed.reads,
        vec![
            "invoice.rs".to_string(),
            "services/auth/token.rs".to_string(),
        ]
    );
}

#[test]
fn test_virtual_fs_models_openat2_resolve_rules() {
    let mut vfs = VirtualFs::new();
    vfs.add_dir("/workspace/jail");
    vfs.add_symlink("/workspace/jail/abs_link", "/inside_link.toml");

    let trace = "\
200 openat(AT_FDCWD, \"jail\", O_RDONLY|O_DIRECTORY) = 4
200 openat2(4, \"/policy.toml\", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 5
200 openat2(4, \"abs_link\", {flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 6
200 openat2(4, \"abs_link\", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 7
";
    let parsed = parse_trace_with_fs(trace, Path::new("/workspace"), true, &vfs)
        .expect("openat2 virtual trace parses");
    assert_eq!(
        parsed.reads,
        vec![
            "jail/abs_link".to_string(),
            "jail/inside_link.toml".to_string(),
            "jail/policy.toml".to_string(),
        ]
    );
}

#[test]
fn test_parse_trace_with_fs_matches_os_fs_parity() {
    let dir = fresh_dir();
    fs::create_dir_all(dir.join("src")).expect("create src");
    fs::write(dir.join("src/app.py"), "print('hi')\n").expect("write app");

    let trace = "\
101 openat(AT_FDCWD, \"src\", O_RDONLY|O_DIRECTORY) = 3
101 openat(3, \"app.py\", O_RDONLY) = 4
";
    let os_parsed = parse_trace(trace, &dir).expect("os trace parses");
    let os_explicit = parse_trace_with_fs(trace, &dir, true, &OsFs).expect("os_fs trace parses");
    assert_eq!(os_parsed, os_explicit);

    let mut vfs = VirtualFs::new();
    let dir_str = dir.to_string_lossy().replace('\\', "/");
    vfs.add_dir(&format!("{dir_str}/src"));
    let virtual_parsed = parse_trace_with_fs(trace, &dir, true, &vfs).expect("vfs trace parses");
    assert_eq!(os_parsed, virtual_parsed);
}

#[test]
fn test_parse_workflow_jobs_str_matches_file_loader() {
    let wf_path = repo_root().join("examples/workflow.yml");
    let expected = load_workflow_jobs(&wf_path).expect("load example workflow");
    let raw = fs::read_to_string(&wf_path).expect("read example workflow");
    let actual =
        parse_workflow_jobs_str(&raw, "examples/workflow.yml").expect("parse workflow str");
    assert_eq!(actual, expected);

    let err = parse_workflow_jobs_str("name: empty\non: push\n", "empty.yml")
        .expect_err("workflow with no jobs must fail");
    assert!(err.to_string().contains("declares no jobs"));
}

#[test]
fn test_parse_config_str_parses_yaml_and_json_and_refuses_bad_shapes() {
    let cfg_path = repo_root().join("examples/per-job/blindgate.yml");
    let expected = load_config(&cfg_path).expect("load per-job config");
    let raw = fs::read_to_string(&cfg_path).expect("read per-job config");
    let actual = parse_config_str(&raw, "examples/per-job/blindgate.yml", false)
        .expect("parse YAML config str");
    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual[0].name, expected[0].name);
    assert_eq!(actual[0].job, expected[0].job);
    assert_eq!(actual[0].surface, expected[0].surface);
    assert_eq!(actual[0].trace, expected[0].trace);

    let json_cfg = r#"{"checks":[{"name":"lint","job":"lint-job","trace":"../trace.log","surface":["src/**"]}]}"#;
    let parsed_json = parse_config_str(json_cfg, "examples/per-job/blindgate.json", true)
        .expect("parse JSON str");
    assert_eq!(parsed_json.len(), 1);
    assert_eq!(parsed_json[0].job, "lint-job");
    assert_eq!(
        parsed_json[0].trace_path.as_deref(),
        Some(Path::new("examples/trace.log"))
    );

    let err = parse_config_str("checks: []\n", "bad.yml", false)
        .expect_err("empty checks list must refuse");
    assert!(err.to_string().contains("declares no checks"));
}

#[test]
fn test_absolute_root_handles_domain_paths_without_cwd() {
    let vfs = VirtualFs::new();
    let trace = "101 openat(AT_FDCWD, \"/virtual/root/src/lib.rs\", O_RDONLY) = 3\n";
    let parsed = parse_trace_with_fs(trace, Path::new("/virtual/root"), true, &vfs)
        .expect("domain-absolute root resolves without touching cwd");
    assert_eq!(parsed.reads, vec!["src/lib.rs".to_string()]);
}

// The crate version moved to 0.34.0 at the slice 45 closure, after moving
// to 0.33.0 at the slice 44 closure, after moving to 0.32.0 at the slice 43
// closure, after moving to 0.31.0 at the slice 42 closure, after moving to
// 0.30.0 at the slice 41 closure, after moving to 0.29.0 at the slice 40
// closure, after moving to
// 0.28.0 at the slice 39 closure, after moving to 0.27.0 at the slice 38
// closure, after moving to 0.26.0 at the slice 37 closure, after moving to
// 0.25.0 at the slice 36 closure, after moving to 0.24.0 at the slice 35
// closure, after this pin aligned it to 0.23.0 in this slice, and the two
// cargo assertions below move with those moves as their named mechanical
// consequence. The launch surfaces the sibling pins read stand at the
// 0.23.0 alignment until a later slice moves them, and this pin's name
// keeps the version it first aligned.
#[test]
fn test_crate_version_aligns_to_0_23_0_with_clean_excludes() {
    let manifest = read_repo_file("Cargo.toml");
    assert!(
        manifest.contains("version = \"0.34.0\""),
        "Cargo.toml version must stand at 0.34.0"
    );
    for excluded in ["playground/**", "packaging/**", "scripts/**", "skills/**"] {
        assert!(
            manifest.contains(excluded),
            "Cargo.toml exclude must carry {excluded}"
        );
    }
    let lock = read_repo_file("Cargo.lock");
    assert!(
        lock.contains("name = \"blindgate\"\nversion = \"0.34.0\""),
        "Cargo.lock version must match 0.34.0"
    );
}

#[test]
fn test_action_yml_and_install_ps1_and_homebrew_stand_valid() {
    let action = read_repo_file("action.yml");
    assert!(action.contains("using: composite"));
    assert!(action.contains("GITHUB_STEP_SUMMARY"));
    assert!(action.contains("--evidence"));
    assert!(action.contains("v0.23.0"));

    let ps1 = read_repo_file("install.ps1");
    assert!(ps1.contains("x86_64-pc-windows-msvc"));
    assert!(ps1.contains("Get-FileHash"));
    assert!(ps1.contains("SHA256"));

    let formula = read_repo_file("packaging/homebrew/blindgate.rb");
    assert!(formula.contains("class Blindgate < Formula"));
    assert!(formula.contains("version \"0.23.0\""));
    assert!(!formula.contains("0000000000000000"));
    assert!(formula.contains("blindgate --version"));
}

#[test]
fn test_agent_skill_and_plugin_manifests_stand_valid() {
    let skill = read_repo_file("skills/blindgate/SKILL.md");
    assert!(skill.contains("name: blindgate"));
    assert!(skill.contains("blindgate-evidence/1"));
    assert!(skill.contains("outside_reads"));

    for rel in [
        ".claude-plugin/plugin.json",
        ".claude-plugin/marketplace.json",
        ".codex-plugin/plugin.json",
        ".cursor-plugin/plugin.json",
        ".cursor-plugin/marketplace.json",
    ] {
        let raw = read_repo_file(rel);
        let val = parse_json(&raw).unwrap_or_else(|e| panic!("{rel} invalid JSON: {e}"));
        let map = val
            .as_map()
            .unwrap_or_else(|| panic!("{rel} must be a JSON object"));
        assert!(
            map.iter()
                .any(|(k, v)| matches!((k, v), (Value::Text(ks), Value::Text(vs)) if ks == "name" && vs == "blindgate")),
            "{rel} must name blindgate"
        );
        assert!(
            !raw.contains("mcpServers"),
            "{rel} must not advertise a non-existent mcpServers binary"
        );
    }
}

#[test]
fn test_playground_crate_and_web_app_stand_valid() {
    let pg_cargo = read_repo_file("playground/Cargo.toml");
    assert!(pg_cargo.contains("name = \"blindgate-playground\""));
    assert!(pg_cargo.contains("publish = false"));
    assert!(pg_cargo.contains("wasm-bindgen"));
    assert!(pg_cargo.contains("[workspace]"));

    let html = read_repo_file("playground/web/index.html");
    assert!(html.contains("evaluate_playground"));
    assert!(html.contains("./blindgate_playground.js"));
    assert!(html.contains("RESOLVE_BENEATH"));
    assert!(html.contains("blindgate-evidence/1"));
}

fn strip_inline_code_and_urls(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_tick = false;
    let mut in_tag = false;
    for ch in line.chars() {
        if ch == '`' {
            in_tick = !in_tick;
            continue;
        }
        if !in_tick {
            if ch == '<' {
                in_tag = true;
                continue;
            }
            if ch == '>' && in_tag {
                in_tag = false;
                continue;
            }
            if !in_tag {
                out.push(ch);
            }
        }
    }
    let mut filtered = Vec::new();
    for word in out.split_whitespace() {
        if word.starts_with("http://")
            || word.starts_with("https://")
            || word.contains("(http://")
            || word.contains("(https://")
        {
            continue;
        }
        filtered.push(word);
    }
    filtered.join(" ")
}

#[test]
fn test_public_markdown_carries_no_forbidden_punctuation() {
    let mut paths = vec![
        "README.md".to_string(),
        "CHANGELOG.md".to_string(),
        "SECURITY.md".to_string(),
        "CONTRIBUTING.md".to_string(),
        "CODE_OF_CONDUCT.md".to_string(),
        "ROADMAP.md".to_string(),
        "examples/README.md".to_string(),
        "skills/blindgate/SKILL.md".to_string(),
    ];
    for entry in fs::read_dir(repo_root().join("docs")).expect("read docs dir") {
        let entry = entry.expect("docs entry");
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("md") {
            let name = path.file_name().unwrap().to_string_lossy();
            paths.push(format!("docs/{name}"));
        }
    }

    for rel in paths {
        let text = read_repo_file(&rel);
        assert!(!text.contains('\u{2014}'), "{rel} must contain no em dash");
        assert!(!text.contains('\u{2013}'), "{rel} must contain no en dash");

        let mut in_fence = false;
        let mut lines = text.lines().enumerate().peekable();
        if matches!(lines.peek(), Some((_, first)) if first.trim() == "---") {
            lines.next();
            for (_, ln) in lines.by_ref() {
                if ln.trim() == "---" {
                    break;
                }
            }
        }
        for (idx, line) in lines {
            let trimmed = line.trim();
            if trimmed.starts_with("```") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
            let clean = strip_inline_code_and_urls(line);
            assert!(
                !clean.contains(':'),
                "{rel}:{} has prose colon in: {clean}",
                idx + 1
            );
            assert!(
                !clean.contains(';'),
                "{rel}:{} has prose semicolon in: {clean}",
                idx + 1
            );
        }
    }
}

#[test]
fn test_slice34_preserves_byte_identical_example_reports() {
    let root = repo_root();
    let out = Command::new(env!("CARGO_BIN_EXE_blindgate"))
        .args([
            "--workflow",
            "examples/workflow.yml",
            "--config",
            "examples/blindgate.yml",
            "--trace",
            "examples/trace.log",
            "--root",
            "examples",
        ])
        .current_dir(&root)
        .output()
        .expect("run blindgate on examples");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        read_repo_file("examples/report.txt")
    );

    let out_json = Command::new(env!("CARGO_BIN_EXE_blindgate"))
        .args([
            "--workflow",
            "examples/workflow.yml",
            "--config",
            "examples/blindgate.yml",
            "--trace",
            "examples/trace.log",
            "--root",
            "examples",
            "--json",
        ])
        .current_dir(&root)
        .output()
        .expect("run blindgate --json on examples");
    assert_eq!(out_json.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(out_json.stdout).unwrap(),
        read_repo_file("examples/report.json")
    );

    let per_job = Command::new(env!("CARGO_BIN_EXE_blindgate"))
        .args([
            "--workflow",
            "examples/per-job/workflow.yml",
            "--config",
            "examples/per-job/blindgate.yml",
            "--root",
            "examples",
        ])
        .current_dir(&root)
        .output()
        .expect("run blindgate on examples/per-job");
    assert_eq!(per_job.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(per_job.stdout).unwrap(),
        read_repo_file("examples/per-job/report.txt")
    );
}
