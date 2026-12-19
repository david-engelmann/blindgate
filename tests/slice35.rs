//! The slice 35 pins the contract names: a tabbed
//! continuation line of a quoted scalar is taken into
//! the scalar and folds under S35-2, inside a flow
//! collection under the dividing line S35-3 states, and
//! the refusals S35-4 keeps stand in the standing words.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use blindgate::{load_config, load_workflow_jobs, parse_yaml, Value};

fn text(value: &str) -> Value {
    Value::Text(value.to_string())
}

const TABBED: &str = "the document is indented with a tab";

const MULTILINE_KEY: &str =
    "a quoted key runs over more than one line, which the subset does not carry";

fn stand_file(name: &str, text: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("blindgate-slice35-{}-{name}", std::process::id()));
    fs::write(&path, text).expect("the pin file stands");
    path
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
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
fn test_a_workflow_with_a_tabbed_quoted_continuation_reads_and_its_jobs_enumerate() {
    let doc = "name: gate\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - name: 'run the\n\tgate checks'\n        run: make thing\n";
    let value = parse_yaml(doc).expect("the document reads");
    let name = value
        .get("jobs")
        .and_then(|jobs| jobs.get("build"))
        .and_then(|build| build.get("steps"))
        .and_then(|steps| match steps {
            Value::List(items) => items.first().and_then(|step| step.get("name")),
            _ => None,
        });
    assert_eq!(
        name,
        Some(&text("run the gate checks")),
        "the step name composes with its tabbed continuation folded"
    );
    let path = stand_file("workflow.yml", doc);
    let jobs = load_workflow_jobs(&path).expect("the workflow door reads the document");
    let _ = fs::remove_file(&path);
    assert_eq!(jobs, BTreeSet::from(["build".to_string()]));
}

#[test]
fn test_a_config_with_a_tabbed_quoted_continuation_reads_and_its_checks_stand() {
    let doc =
        "checks:\n  - name: 'gate\n\tcheck'\n    job: build\n    surface:\n      - \"src/**\"\n";
    let value = parse_yaml(doc).expect("the document reads");
    let name = value.get("checks").and_then(|checks| match checks {
        Value::List(items) => items.first().and_then(|check| check.get("name")),
        _ => None,
    });
    assert_eq!(name, Some(&text("gate check")));
    let path = stand_file("config.yml", doc);
    let checks = load_config(&path).expect("the config door reads the document");
    let _ = fs::remove_file(&path);
    assert_eq!(checks.len(), 1, "the one check stands");
    assert_eq!(checks[0].name, "gate check");
    assert_eq!(checks[0].job, "build");
    assert_eq!(checks[0].surface, vec!["src/**".to_string()]);
}

#[test]
fn test_a_double_quoted_tabbed_continuation_folds_with_an_escape_composing() {
    let doc = parse_yaml("key: \"abc\n\tdef\n\tghi\\n\"\n").expect("the document reads");
    assert_eq!(
        doc.get("key"),
        Some(&text("abc def ghi\n")),
        "the escape standing on a later line composes as a newline in the folded value"
    );
    let doc = parse_yaml("key: \"abc\n\tdef\\n ghi\"\n").expect("the document reads");
    assert_eq!(doc.get("key"), Some(&text("abc def\n ghi")));
}

#[test]
fn test_a_tabbed_quoted_continuation_reads_as_a_sequence_entry_and_a_nested_value() {
    let doc = parse_yaml("- 'abc\n\tdef'\n").expect("the document reads");
    assert_eq!(doc, Value::List(vec![text("abc def")]));
    let doc = parse_yaml("outer:\n  key: 'abc\n\tdef'\n").expect("the document reads");
    assert_eq!(
        doc.get("outer").and_then(|outer| outer.get("key")),
        Some(&text("abc def"))
    );
}

#[test]
fn test_a_tabbed_second_continuation_line_and_a_blank_tabbed_line_fold() {
    let doc = parse_yaml("key: 'abc\n  def\n\tghi'\n").expect("the document reads");
    assert_eq!(
        doc.get("key"),
        Some(&text("abc def ghi")),
        "the tab standing on the second continuation line folds as the first would"
    );
    // The blank line half of this pin is a control. A
    // blank line carrying a tab is never judged tabbed,
    // so a blank tabbed line inside a quoted scalar
    // already folded at the base head as it folds here,
    // and the pin discriminates on its tabbed second
    // continuation line alone.
    let doc = parse_yaml("key: 'abc\n\t\n  def'\n").expect("the document reads");
    assert_eq!(
        doc.get("key"),
        Some(&text("abc\ndef")),
        "a blank line carrying a tab inside the scalar folds to its break"
    );
}

#[test]
fn test_a_tabbed_quoted_continuation_reads_at_the_root_and_in_a_flow_collection() {
    let doc = parse_yaml("'abc\n\tdef'\n").expect("the document reads");
    assert_eq!(doc, text("abc def"));
    let doc = parse_yaml("{k: 'abc\n\tdef'}\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("abc def")));
    let doc = parse_yaml("a: {k: ['abc\n\tdef']}\n").expect("the document reads");
    assert_eq!(
        doc.get("a").and_then(|a| a.get("k")),
        Some(&Value::List(vec![text("abc def")]))
    );
    // The wide standing of S35-3: a piece of the scalar's
    // own line standing after a wide break in a block
    // reading stands as the line's own text, so its tab
    // stands as its spaces stand.
    let doc = parse_yaml("key: 'abc\u{2028}\tdef'\n").expect("the document reads");
    assert_eq!(doc.get("key"), Some(&text("abc\u{2028}\tdef")));
}

#[test]
fn test_a_tabbed_continuation_line_of_a_plain_scalar_still_refuses() {
    let err = parse_yaml("key: abc\n\tdef\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
}

#[test]
fn test_a_tabbed_line_in_a_flow_span_outside_a_quoted_scalar_still_refuses() {
    let err = parse_yaml("a: [1,\n\t2]\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let err = parse_yaml("a: ['abc\n\tdef',\n\t'ghi']\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
}

#[test]
fn test_a_flow_key_split_by_a_wide_break_with_a_tabbed_piece_still_refuses() {
    for doc in [
        "{'abc\u{2028}\tdef': 1}\n",
        "{'abc\u{2029}\tdef': 1}\n",
        "{'abc\u{2028}def': 1}\n",
    ] {
        let err = parse_yaml(doc).expect_err("the document refuses");
        assert_eq!(err, MULTILINE_KEY, "document {doc:?}");
    }
}

#[test]
fn test_a_flow_sequence_pair_key_split_by_a_wide_break_still_refuses() {
    for doc in ["['abc\u{2028}\tdef': 1]\n", "['abc\u{2028}def': 1]\n"] {
        let err = parse_yaml(doc).expect_err("the document refuses");
        assert_eq!(err, MULTILINE_KEY, "document {doc:?}");
    }
}

#[test]
fn test_an_untabbed_quoted_continuation_reads_as_it_reads_today() {
    let doc = parse_yaml("key: 'abc\n  def'\n").expect("the document reads");
    assert_eq!(doc.get("key"), Some(&text("abc def")));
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
