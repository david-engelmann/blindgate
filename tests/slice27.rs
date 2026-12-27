//! The slice 27 pins the contract names: the version
//! answer and its scan discipline under S27-4, the check
//! switch and the one spelling collision under S27-5,
//! and the log file reading standing whole on any
//! platform under S27-2.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use blindgate::entries::read_trace_from_log_file;

static COUNTER: AtomicU32 = AtomicU32::new(0);

// Mechanical consequence of Slice 33 S33-5 adding [--evidence] and &Path slice helper, plus Slice 34 version 0.23.0, plus the slice 35 closure version 0.24.0, plus the slice 36 closure version 0.25.0, plus the slice 37 closure version 0.26.0, plus the slice 38 closure version 0.27.0, plus the slice 39 closure version 0.28.0, plus the slice 40 closure version 0.29.0, plus the slice 41 closure version 0.30.0, plus the slice 42 closure version 0.31.0, plus the slice 43 closure version 0.32.0, plus the slice 44 closure version 0.33.0, plus the slice 45 closure version 0.34.0.
const USAGE: &str = "usage: blindgate [-h] [-V] --workflow WORKFLOW --config CONFIG [--trace TRACE]\n                 [--trace-for JOB=PATH] [--run ...] [--json] [--evidence] [--check] [--root ROOT] [--completions SHELL]\n";

const VERSION_TEXT: &str = "blindgate 0.34.0\n";

const WORKFLOW: &str = "name: synthetic gate runs\n\non:\n  push:\n  pull_request:\n\njobs:\n  unit-tests:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: python -m pytest\n";

const CONFIG: &str =
    "checks:\n  - name: unit tests\n    job: unit-tests\n    surface:\n      - \"src/**\"\n";

const CONFIG_UNKNOWN_JOB: &str =
    "checks:\n  - name: unit tests\n    job: nope\n    surface:\n      - \"src/**\"\n";

const TRACE_PROVEN: &str = "101 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = 3\n";

const TRACE_UNPROVEN: &str = "101 openat(AT_FDCWD, \"docs/readme.md\", O_RDONLY) = 3\n";

const TRACE_EMPTY: &str =
    "101 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = -1 ENOENT (No such file or directory)\n";

/// Stand one fixture tree in a fresh directory and return it.
fn stand(files: &[(&str, &str)]) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!("blindgate-slice27-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("the fixture directory stands");
    for (rel, text) in files {
        fs::write(base.join(rel), text).expect("the fixture file writes");
    }
    base
}

/// Run the binary with the given words and capture its answer.
fn run(dir: &PathBuf, args: &[String]) -> (i32, String, String) {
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

/// The words of a full analysis run over the fixture tree.
fn analysis_args(dir: &Path, extra: &[&str]) -> Vec<String> {
    let mut args = vec![
        "--workflow".to_string(),
        dir.join("workflow.yml").display().to_string(),
        "--config".to_string(),
        dir.join("blindgate.yml").display().to_string(),
        "--trace".to_string(),
        dir.join("trace.log").display().to_string(),
        "--root".to_string(),
        dir.display().to_string(),
    ];
    for word in extra {
        args.push(word.to_string());
    }
    args
}

/// Stand a full analysis fixture with the given config and trace.
fn stand_analysis(config: &str, trace: &str) -> PathBuf {
    stand(&[
        ("workflow.yml", WORKFLOW),
        ("blindgate.yml", config),
        ("trace.log", trace),
    ])
}

#[test]
fn test_the_version_long_flag_answers() {
    let dir = stand(&[]);
    let (code, stdout, _) = run(&dir, &["--version".to_string()]);
    assert_eq!(code, 0);
    assert_eq!(stdout, VERSION_TEXT);
}

#[test]
fn test_the_version_short_flag_answers() {
    let dir = stand(&[]);
    let (code, stdout, _) = run(&dir, &["-V".to_string()]);
    assert_eq!(code, 0);
    assert_eq!(stdout, VERSION_TEXT);
}

#[test]
fn test_the_version_prefix_answers() {
    let dir = stand(&[]);
    let (code, stdout, _) = run(&dir, &["--v".to_string()]);
    assert_eq!(code, 0);
    assert_eq!(stdout, VERSION_TEXT);
}

#[test]
fn test_the_version_with_a_value_refuses() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--version=x".to_string()]);
    assert_eq!(code, 2);
    assert!(
        stderr.starts_with(USAGE),
        "the refusal opens with the usage, got {stderr}"
    );
    assert!(
        stderr.contains("argument --version: ignored explicit argument 'x'"),
        "the refusal names the ignored value, got {stderr}"
    );
}

#[test]
fn test_the_version_answers_behind_an_unknown() {
    let dir = stand(&[]);
    let (code, stdout, _) = run(&dir, &["--bogus".to_string(), "--version".to_string()]);
    assert_eq!(code, 0);
    assert_eq!(stdout, VERSION_TEXT);
}

#[test]
fn test_an_ambiguity_ahead_of_the_version_refuses() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--version".to_string(), "--tr".to_string()]);
    assert_eq!(code, 2);
    assert!(
        stderr.contains("ambiguous option: --tr could match --trace, --trace-for"),
        "the refusal names the ambiguity, got {stderr}"
    );
}

#[test]
fn test_the_c_spelling_is_ambiguous() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--c".to_string()]);
    assert_eq!(code, 2);
    assert!(
        stderr.contains("ambiguous option: --c could match --config, --check, --completions"),
        "the refusal names both matches, got {stderr}"
    );
}

#[test]
fn test_the_check_and_config_prefixes_resolve() {
    let dir = stand_analysis(CONFIG, TRACE_PROVEN);
    let (code, stdout, _) = run(&dir, &analysis_args(&dir, &["--ch"]));
    assert_eq!(code, 0);
    assert!(
        stdout.contains("proven"),
        "the check prefix run prints its report, got {stdout}"
    );
    let mut co_args = analysis_args(&dir, &[]);
    co_args[3] = dir.join("blindgate.yml").display().to_string();
    co_args[2] = "--con".to_string();
    let (code, stdout, _) = run(&dir, &co_args);
    assert_eq!(code, 0);
    assert!(
        stdout.contains("proven"),
        "the config prefix run prints its report, got {stdout}"
    );
}

#[test]
fn test_check_exits_zero_on_a_proven_run() {
    let dir = stand_analysis(CONFIG, TRACE_PROVEN);
    let (code, stdout, _) = run(&dir, &analysis_args(&dir, &["--check"]));
    assert_eq!(code, 0);
    assert!(
        stdout.contains("proven"),
        "the report prints as it stands, got {stdout}"
    );
}

#[test]
fn test_check_exits_one_on_an_unproven_run() {
    let dir = stand_analysis(CONFIG, TRACE_UNPROVEN);
    let (code, stdout, _) = run(&dir, &analysis_args(&dir, &["--check"]));
    assert_eq!(code, 1);
    assert!(
        stdout.contains("unproven"),
        "the report prints as it stands, got {stdout}"
    );
}

#[test]
fn test_check_exits_one_on_an_empty_read_set() {
    let dir = stand_analysis(CONFIG, TRACE_EMPTY);
    let (code, stdout, _) = run(&dir, &analysis_args(&dir, &["--check"]));
    assert_eq!(code, 1);
    assert!(
        stdout.contains("empty read set"),
        "the report names the empty verdict, got {stdout}"
    );
}

#[test]
fn test_without_check_an_unproven_run_exits_zero() {
    let dir = stand_analysis(CONFIG, TRACE_UNPROVEN);
    let (code, stdout, _) = run(&dir, &analysis_args(&dir, &[]));
    assert_eq!(code, 0);
    assert!(
        stdout.contains("unproven"),
        "the report prints as it stands, got {stdout}"
    );
}

#[test]
fn test_check_keeps_a_refusal_at_two() {
    let dir = stand_analysis(CONFIG_UNKNOWN_JOB, TRACE_PROVEN);
    let (code, _, stderr) = run(&dir, &analysis_args(&dir, &["--check"]));
    assert_eq!(code, 2);
    assert!(
        stderr.contains("config names jobs"),
        "the refusal is the standing one, got {stderr}"
    );
}

#[test]
fn test_the_log_file_reading_stands_whole() {
    let dir = stand(&[("trace.log", TRACE_PROVEN)]);
    let read = read_trace_from_log_file(&dir.join("trace.log"), &dir)
        .expect("the log file reading stands");
    assert!(
        read.reads.iter().any(|path| path == "src/app.py"),
        "the read set carries the opened path, got {:?}",
        read.reads
    );
}
