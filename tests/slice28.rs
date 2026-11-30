//! The slice 28 pins the contract names: the prescan's
//! stop at the run and the remainder's separators under
//! S28-1 and S28-2, the trace temp standing outside the
//! root under S28-3, and the Windows scope domain under
//! S28-4.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use blindgate::parse_trace;

static COUNTER: AtomicU32 = AtomicU32::new(0);

const WORKFLOW: &str = "name: synthetic gate runs\n\non:\n  push:\n  pull_request:\n\njobs:\n  unit-tests:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: python -m pytest\n";

const CONFIG: &str =
    "checks:\n  - name: unit tests\n    job: unit-tests\n    surface:\n      - \"src/**\"\n";

const CONFIG_UNKNOWN_JOB: &str =
    "checks:\n  - name: unit tests\n    job: nope\n    surface:\n      - \"src/**\"\n";

/// Stand one fixture tree in a fresh directory and return it.
fn stand(files: &[(&str, &str)]) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!("blindgate-slice28-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("the fixture directory stands");
    for (rel, text) in files {
        fs::write(base.join(rel), text).expect("the fixture file writes");
    }
    base
}

/// Run the binary with the given words and capture its answer.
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

/// Stand the workflow and the two configs and return the base.
fn stand_gate() -> PathBuf {
    stand(&[
        ("workflow.yml", WORKFLOW),
        ("config.yml", CONFIG),
        ("bad.yml", CONFIG_UNKNOWN_JOB),
    ])
}

#[test]
fn test_an_ambiguous_word_inside_the_run_remainder_is_the_childs_own() {
    let base = stand_gate();
    let (code, _out, err) = run(
        &base,
        &[
            "--workflow",
            "workflow.yml",
            "--config",
            "bad.yml",
            "--run",
            "echo",
            "--tr",
        ],
    );
    assert_eq!(code, 2, "the line refuses at the config, stderr {err}");
    assert!(
        err.contains("config names jobs that the workflow does not declare"),
        "the refusal is the config's own, stderr {err}"
    );
    assert!(
        !err.contains("ambiguous option"),
        "no ambiguity refusal stands against a remainder word, stderr {err}"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_an_ambiguous_word_behind_an_abbreviated_run_is_the_childs_own() {
    let base = stand_gate();
    let (code, _out, err) = run(
        &base,
        &[
            "--workflow",
            "workflow.yml",
            "--config",
            "bad.yml",
            "--ru",
            "echo",
            "--tr",
        ],
    );
    assert_eq!(code, 2, "the line refuses at the config, stderr {err}");
    assert!(
        err.contains("config names jobs that the workflow does not declare"),
        "the refusal is the config's own, stderr {err}"
    );
    assert!(
        !err.contains("ambiguous option"),
        "no ambiguity refusal stands against a remainder word, stderr {err}"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_an_ambiguous_word_behind_an_equals_run_still_refuses() {
    let base = stand_gate();
    let (code, _out, err) = run(
        &base,
        &[
            "--workflow",
            "workflow.yml",
            "--config",
            "config.yml",
            "--run=echo",
            "--tr",
        ],
    );
    assert_eq!(code, 2, "the line refuses, stderr {err}");
    assert!(
        err.contains("ambiguous option: --tr could match --trace, --trace-for"),
        "the scan still classifies the words behind an equals run, stderr {err}"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_an_ambiguous_spelling_ahead_of_the_run_still_refuses() {
    let base = stand_gate();
    let (code, _out, err) = run(
        &base,
        &[
            "--tr",
            "--workflow",
            "workflow.yml",
            "--config",
            "config.yml",
            "--run",
            "echo",
        ],
    );
    assert_eq!(code, 2, "the line refuses, stderr {err}");
    assert!(
        err.contains("ambiguous option: --tr could match --trace, --trace-for"),
        "an ambiguous spelling ahead of the run refuses as it does today, stderr {err}"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_a_separator_inside_the_run_remainder_is_a_command_word() {
    let base = stand_gate();
    let (code, _out, err) = run(
        &base,
        &[
            "--workflow",
            "workflow.yml",
            "--config",
            "bad.yml",
            "--run",
            "cargo",
            "test",
            "--",
            "--nocapture",
        ],
    );
    assert_eq!(code, 2, "the line refuses at the config, stderr {err}");
    assert!(
        err.contains("config names jobs that the workflow does not declare"),
        "the refusal is the config's own, stderr {err}"
    );
    assert!(
        !err.contains("unrecognized arguments"),
        "the child's own separator is no unknown, stderr {err}"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_a_separator_at_the_head_of_the_run_remainder_opens_the_command() {
    let base = stand_gate();
    let (code, _out, err) = run(
        &base,
        &[
            "--workflow",
            "workflow.yml",
            "--config",
            "bad.yml",
            "--run",
            "--",
            "cargo",
            "test",
        ],
    );
    assert_eq!(code, 2, "the line refuses at the config, stderr {err}");
    assert!(
        err.contains("config names jobs that the workflow does not declare"),
        "the refusal is the config's own, stderr {err}"
    );
    assert!(
        !err.contains("unrecognized arguments"),
        "the head separator is dropped, not refused, stderr {err}"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_the_separator_alone_behind_the_run_leaves_the_empty_command() {
    let base = stand_gate();
    let (code, _out, err) = run(
        &base,
        &[
            "--workflow",
            "workflow.yml",
            "--config",
            "config.yml",
            "--run",
            "--",
        ],
    );
    assert_eq!(code, 2, "the line refuses, stderr {err}");
    assert!(
        err.contains("error, give exactly one of --trace or --run"),
        "the empty command the drop leaves answers with the exactly one refusal, stderr {err}"
    );
    assert!(
        !err.contains("unrecognized arguments"),
        "the dropped separator is named as no unknown, stderr {err}"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
#[cfg(unix)]
fn test_a_run_against_a_read_only_root_completes() {
    use std::os::unix::fs::PermissionsExt;
    let strace_stands = Command::new("strace")
        .arg("-V")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);
    if !strace_stands {
        eprintln!("the read only root run pin stands skipped, strace does not stand");
        return;
    }
    let base = stand_gate();
    let root = base.join("root");
    fs::create_dir_all(&root).expect("the root stands");
    fs::set_permissions(&root, fs::Permissions::from_mode(0o555)).expect("the root reads only");
    let (code, out, err) = run(
        &base,
        &[
            "--root",
            "root",
            "--workflow",
            "workflow.yml",
            "--config",
            "config.yml",
            "--run",
            "/bin/true",
        ],
    );
    fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).expect("the root opens again");
    assert_eq!(
        code, 0,
        "the run completes against a read only root, stderr {err}"
    );
    assert!(
        out.contains("unit tests"),
        "the report names the check, stdout {out}"
    );
    let leftovers: Vec<String> = fs::read_dir(&root)
        .expect("the root reads")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(".blindgate-trace-"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "no trace temp stands in the root after the run, found {leftovers:?}"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_a_backslash_spelled_absolute_trace_path_scopes_against_its_root() {
    let trace = "101 openat(AT_FDCWD, \"C:\\\\case\\\\root\\\\src\\\\app.py\", O_RDONLY) = 3\n";
    let read = parse_trace(trace, Path::new("C:\\case\\root")).expect("the trace reads");
    assert_eq!(
        read.reads,
        vec!["src/app.py".to_string()],
        "the backslash spelled path inside the root reads as its slash spelling does"
    );
    assert!(
        read.outside_reads.is_empty(),
        "nothing reads outside, found {:?}",
        read.outside_reads
    );
}

#[test]
fn test_a_drive_letter_root_in_slash_spelling_scopes_its_trace() {
    let trace = "101 openat(AT_FDCWD, \"C:/case/root/src/app.py\", O_RDONLY) = 3\n";
    let read = parse_trace(trace, Path::new("C:/case/root")).expect("the trace reads");
    assert_eq!(
        read.reads,
        vec!["src/app.py".to_string()],
        "the drive letter root stands absolute in the slash domain"
    );
    assert!(
        read.outside_reads.is_empty(),
        "nothing reads outside, found {:?}",
        read.outside_reads
    );
}

#[test]
fn test_a_backslash_spelled_path_outside_the_root_is_dropped_unnamed() {
    let trace = "101 openat(AT_FDCWD, \"C:\\\\other\\\\place\\\\secret.txt\", O_RDONLY) = 3\n";
    let read = parse_trace(trace, Path::new("C:\\case\\root")).expect("the trace reads");
    assert!(
        read.reads.is_empty(),
        "nothing reads inside, found {:?}",
        read.reads
    );
    assert!(
        read.outside_reads.is_empty(),
        "a path already outside in its written form and hanging from a directory outside the root is dropped unnamed, found {:?}",
        read.outside_reads
    );
}
