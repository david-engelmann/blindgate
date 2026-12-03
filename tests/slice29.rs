//! The slice 29 pins the contract names: the completions
//! door and its scripts under S29-1 through S29-3, the
//! standings that move under S29-4, and the door's scan
//! discipline on the version door's standing.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

const WORKFLOW: &str = "name: synthetic gate runs\n\non:\n  push:\n  pull_request:\n\njobs:\n  unit-tests:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: python -m pytest\n";

const CONFIG: &str =
    "checks:\n  - name: unit tests\n    job: unit-tests\n    surface:\n      - \"src/**\"\n";

const CONFIG_UNKNOWN_JOB: &str =
    "checks:\n  - name: unit tests\n    job: nope\n    surface:\n      - \"src/**\"\n";

const TRACE_PROVEN: &str = "101 openat(AT_FDCWD, \"src/app.py\", O_RDONLY) = 3\n";

// Mechanical consequence of Slice 33 S33-1 and S33-5 adding --evidence to LONGS.
const FLAG_NAMES: [&str; 12] = [
    "help",
    "workflow",
    "config",
    "trace",
    "trace-for",
    "run",
    "json",
    "evidence",
    "root",
    "version",
    "check",
    "completions",
];

/// Stand one fixture tree in a fresh directory and return it.
fn stand(files: &[(&str, &str)]) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!("blindgate-slice29-{}-{n}", std::process::id()));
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

/// Whether the script names the flag as its own token, the
/// spelling followed by a character no flag name continues
/// with, so a longer flag sharing the prefix never answers
/// for the shorter one.
fn names_flag(script: &str, flag: &str) -> bool {
    let spelled = format!("--{flag}");
    script.match_indices(&spelled).any(|(at, _)| {
        script[at + spelled.len()..]
            .chars()
            .next()
            .is_some_and(|next| {
                matches!(
                    next,
                    ' ' | '\n' | '[' | ':' | '=' | '"' | '\'' | ')' | ';' | ','
                )
            })
    })
}

/// Ask the door for one shell's script on an empty tree.
fn script_for(shell: &str) -> String {
    let dir = stand(&[]);
    let (code, stdout, stderr) = run(&dir, &["--completions", shell]);
    assert_eq!(code, 0, "the door answers for {shell}, stderr {stderr}");
    let _ = fs::remove_dir_all(&dir);
    stdout
}

#[test]
fn test_the_bash_completions_name_every_flag() {
    let script = script_for("bash");
    for flag in FLAG_NAMES {
        assert!(
            names_flag(&script, flag),
            "the bash script names --{flag}, script {script}"
        );
    }
    assert!(
        script.contains("complete -F"),
        "the bash script registers its function, script {script}"
    );
    assert!(
        script.contains("blindgate"),
        "the bash script names the command, script {script}"
    );
}

#[test]
fn test_the_zsh_completions_name_every_flag() {
    let script = script_for("zsh");
    for flag in FLAG_NAMES {
        assert!(
            names_flag(&script, flag),
            "the zsh script names --{flag}, script {script}"
        );
    }
    assert!(
        script.contains("#compdef blindgate"),
        "the zsh script stands as a compdef function, script {script}"
    );
}

#[test]
fn test_the_fish_completions_name_every_flag() {
    let script = script_for("fish");
    for flag in FLAG_NAMES {
        let spaced = format!("-l {flag} ");
        let lined = format!("-l {flag}\n");
        assert!(
            script.contains(&spaced) || script.contains(&lined),
            "the fish script names {flag}, script {script}"
        );
    }
    assert!(
        script.contains("complete -c blindgate"),
        "the fish script stands as complete lines for the command, script {script}"
    );
}

#[test]
fn test_the_powershell_completions_name_every_flag() {
    let script = script_for("powershell");
    for flag in FLAG_NAMES {
        assert!(
            names_flag(&script, flag),
            "the powershell script names --{flag}, script {script}"
        );
    }
    assert!(
        script.contains("Register-ArgumentCompleter"),
        "the powershell script registers a completer, script {script}"
    );
}

#[test]
fn test_the_completions_door_answers_without_the_required_flags() {
    let dir = stand(&[]);
    let (code, stdout, stderr) = run(&dir, &["--completions", "bash"]);
    assert_eq!(code, 0, "the door answers alone, stderr {stderr}");
    assert!(
        stdout.contains("complete -F"),
        "the bash script prints, stdout {stdout}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_the_completions_equals_form_answers() {
    let dir = stand(&[]);
    let (code, stdout, stderr) = run(&dir, &["--completions=fish"]);
    assert_eq!(code, 0, "the equals form answers, stderr {stderr}");
    assert!(
        stdout.contains("complete -c blindgate"),
        "the fish script prints, stdout {stdout}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_an_unknown_shell_refuses_in_the_choice_wording() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--completions", "tcsh"]);
    assert_eq!(code, 2, "an unknown shell refuses");
    assert!(
        stderr.contains(
            "argument --completions: invalid choice: 'tcsh' (choose from 'bash', 'zsh', 'fish', 'powershell')"
        ),
        "the refusal names the choice and the shells, got {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_missing_shell_value_refuses_for_its_value() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--completions"]);
    assert_eq!(code, 2, "a missing value refuses");
    assert!(
        stderr.contains("argument --completions: expected one argument"),
        "the refusal names the missing value, got {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_the_completions_answers_behind_an_unknown() {
    let dir = stand(&[]);
    let (code, stdout, _) = run(&dir, &["--bogus", "--completions", "zsh"]);
    assert_eq!(code, 0, "the door answers behind an unknown");
    assert!(
        stdout.contains("#compdef blindgate"),
        "the zsh script prints, stdout {stdout}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_an_ambiguity_ahead_of_the_completions_refuses() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--tr", "--completions", "bash"]);
    assert_eq!(code, 2, "the ambiguity ahead refuses");
    assert!(
        stderr.contains("ambiguous option: --tr could match --trace, --trace-for"),
        "the refusal names the ambiguity, got {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_the_c_spelling_names_three_flags() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--c"]);
    assert_eq!(code, 2, "the c spelling refuses");
    assert!(
        stderr.contains("ambiguous option: --c could match --config, --check, --completions"),
        "the refusal names all three matches, got {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_the_co_spelling_names_config_and_completions() {
    let dir = stand(&[]);
    let (code, _, stderr) = run(&dir, &["--co"]);
    assert_eq!(code, 2, "the co spelling refuses");
    assert!(
        stderr.contains("ambiguous option: --co could match --config, --completions"),
        "the refusal names both matches, got {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_the_con_and_comp_prefixes_resolve() {
    let dir = stand(&[
        ("workflow.yml", WORKFLOW),
        ("blindgate.yml", CONFIG),
        ("trace.log", TRACE_PROVEN),
    ]);
    let workflow = dir.join("workflow.yml").display().to_string();
    let config = dir.join("blindgate.yml").display().to_string();
    let trace = dir.join("trace.log").display().to_string();
    let root = dir.display().to_string();
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--workflow",
            &workflow,
            "--con",
            &config,
            "--trace",
            &trace,
            "--root",
            &root,
        ],
    );
    assert_eq!(
        code, 0,
        "the con prefix resolves to config, stderr {stderr}"
    );
    assert!(
        stdout.contains("proven"),
        "the report prints, stdout {stdout}"
    );
    let (code, stdout, stderr) = run(&dir, &["--comp", "bash"]);
    assert_eq!(
        code, 0,
        "the comp prefix resolves to completions, stderr {stderr}"
    );
    assert!(
        stdout.contains("complete -F"),
        "the bash script prints, stdout {stdout}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_the_help_names_the_completions_flag() {
    let dir = stand(&[]);
    let (code, stdout, _) = run(&dir, &["--help"]);
    assert_eq!(code, 0, "the help prints");
    assert!(
        stdout.contains("--completions SHELL"),
        "the help names the flag, stdout {stdout}"
    );
    assert!(
        stdout.contains("print a shell completion script and exit"),
        "the help states the door, stdout {stdout}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_completions_token_inside_the_run_remainder_is_a_command_word() {
    let dir = stand(&[("workflow.yml", WORKFLOW), ("bad.yml", CONFIG_UNKNOWN_JOB)]);
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--workflow",
            "workflow.yml",
            "--config",
            "bad.yml",
            "--run",
            "echo",
            "--completions",
        ],
    );
    assert_eq!(code, 2, "the line refuses at the config, stderr {stderr}");
    assert!(
        stderr.contains("config names jobs that the workflow does not declare"),
        "the refusal is the config's own, stderr {stderr}"
    );
    assert!(
        !stdout.contains("complete -F"),
        "no script prints for a remainder word, stdout {stdout}"
    );
    let _ = fs::remove_dir_all(&dir);
}
