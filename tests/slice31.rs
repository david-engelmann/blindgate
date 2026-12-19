//! The slice 31 pins the contract names: a tab standing
//! in the leading whitespace of a block scalar's content
//! line reads as content under S31-2 and S31-3, stands as
//! a deeper line to the folded reading under S31-4, and
//! every standing refusal outside a block scalar's
//! content holds under S31-5 and S31-6.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use blindgate::{load_config, load_workflow_jobs, parse_yaml, Value};

fn text(value: &str) -> Value {
    Value::Text(value.to_string())
}

const TABBED: &str = "the document is indented with a tab";

fn stand_file(name: &str, text: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("blindgate-slice31-{}-{name}", std::process::id()));
    fs::write(&path, text).expect("the pin file stands");
    path
}

#[test]
fn test_a_workflow_run_step_with_a_tabbed_content_line_reads_and_its_jobs_enumerate() {
    let doc = "name: gate\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: |\n          echo start\n          \tmake thing\n          echo done\n";
    let value = parse_yaml(doc).expect("the document reads");
    let run = value
        .get("jobs")
        .and_then(|jobs| jobs.get("build"))
        .and_then(|build| build.get("steps"))
        .and_then(|steps| match steps {
            Value::List(items) => items.first().and_then(|step| step.get("run")),
            _ => None,
        });
    assert_eq!(
        run,
        Some(&text("echo start\n\tmake thing\necho done\n")),
        "the run step composes with its tabbed line standing as content"
    );
    let path = stand_file("workflow.yml", doc);
    let jobs = load_workflow_jobs(&path).expect("the workflow door reads the document");
    let _ = fs::remove_file(&path);
    assert_eq!(jobs, BTreeSet::from(["build".to_string()]));
}

#[test]
fn test_a_config_carrying_a_tabbed_block_value_reads_and_its_checks_stand() {
    let doc = "checks:\n  - name: |\n      gate\n      \tgate\n    job: build\n    surface:\n      - \"src/**\"\n";
    let path = stand_file("config.yml", doc);
    let checks = load_config(&path).expect("the config door reads the document");
    let _ = fs::remove_file(&path);
    assert_eq!(checks.len(), 1, "the one check stands");
    assert_eq!(checks[0].name, "gate\n\tgate\n");
    assert_eq!(checks[0].job, "build");
    assert_eq!(checks[0].surface, vec!["src/**".to_string()]);
}

#[test]
fn test_a_folded_block_with_a_tabbed_content_line_composes_as_the_arbiter_composes() {
    let doc = parse_yaml("note: >\n  alpha beta\n  \tgamma delta\n  epsilon zeta\n")
        .expect("the document reads");
    assert_eq!(
        doc.get("note"),
        Some(&text("alpha beta\n\tgamma delta\nepsilon zeta\n")),
        "the breaks beside the tabbed line stand and the others fold"
    );
}

#[test]
fn test_a_tabbed_block_scalar_reads_as_a_sequence_entry_and_a_nested_mapping_value() {
    let doc = parse_yaml("- |\n  first\n  \tsecond\n").expect("the document reads");
    assert_eq!(doc, Value::List(vec![text("first\n\tsecond\n")]));
    let doc =
        parse_yaml("outer:\n  inner: |\n    first\n    \tsecond\n").expect("the document reads");
    assert_eq!(
        doc.get("outer").and_then(|outer| outer.get("inner")),
        Some(&text("first\n\tsecond\n"))
    );
}

#[test]
fn test_a_tabbed_first_content_line_and_a_tabbed_line_after_blank_lines_read() {
    let doc = parse_yaml("run: |\n  \tfirst line\n    second line\n").expect("the document reads");
    assert_eq!(
        doc.get("run"),
        Some(&text("\tfirst line\n  second line\n")),
        "the first content line sets the block indentation by its spaces"
    );
    let doc = parse_yaml("run: |\n  first\n\n  \tafter blank\n").expect("the document reads");
    assert_eq!(doc.get("run"), Some(&text("first\n\n\tafter blank\n")));
}

#[test]
fn test_a_block_scalar_under_an_explicit_indentation_indicator_reads_tabbed_content() {
    let doc = parse_yaml("run: |2\n   first\n   \tsecond\n").expect("the document reads");
    assert_eq!(doc.get("run"), Some(&text(" first\n \tsecond\n")));
}

#[test]
fn test_a_tab_in_a_structural_lines_leading_whitespace_still_refuses() {
    let err = parse_yaml("a: 1\n\tb: 2\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
}

#[test]
fn test_a_tab_in_a_block_scalar_header_lines_leading_whitespace_still_refuses() {
    let err = parse_yaml("a:\n  \trun: |\n    x\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
}

#[test]
fn test_a_tab_past_a_content_lines_first_non_space_character_still_reads() {
    let doc = parse_yaml("run: |\n  echo a\tb\n").expect("the document reads");
    assert_eq!(doc.get("run"), Some(&text("echo a\tb\n")));
}

#[test]
fn test_a_tabbed_continuation_line_outside_a_block_scalar_still_refuses() {
    // The quoted document this pin first carried leaves
    // it under slice 35, which retires the quoted half
    // of S31-6 and reads that document under S35-2. The
    // plain and flow documents stand, and both refuse
    // as they refused.
    for doc in ["a: one\n  \ttwo\n", "a: [1,\n  \t2]\n"] {
        let err = parse_yaml(doc).expect_err("the document refuses");
        assert_eq!(err, TABBED, "document {doc:?}");
    }
}
