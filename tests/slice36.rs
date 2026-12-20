//! The slice 36 pins the contract names: a tabbed
//! line carrying no content refuses wherever no
//! scalar reading consumes it as its own, at the
//! structural level, in a flow span, and in a plain
//! scalar's blank run, in the standing words, and it
//! still reads where a block scalar's geometry or a
//! quoted scalar's reading consumes it as its own.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use blindgate::{load_config, load_workflow_jobs, parse_yaml, IntVal, Value};

fn text(value: &str) -> Value {
    Value::Text(value.to_string())
}

const TABBED: &str = "the document is indented with a tab";

fn stand_file(name: &str, text: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("blindgate-slice36-{}-{name}", std::process::id()));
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
fn test_a_workflow_with_a_contentless_tabbed_line_between_entries_refuses_and_its_jobs_do_not_enumerate(
) {
    let doc = "name: gate\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n\t\n  check:\n    runs-on: ubuntu-latest\n";
    let err = parse_yaml(doc).expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let path = stand_file("workflow.yml", doc);
    assert!(
        load_workflow_jobs(&path).is_err(),
        "the workflow door refuses the document"
    );
    let _ = fs::remove_file(&path);
    let twin = "name: gate\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n\n  check:\n    runs-on: ubuntu-latest\n";
    let path = stand_file("workflow-twin.yml", twin);
    let jobs = load_workflow_jobs(&path).expect("the untabbed twin reads");
    let _ = fs::remove_file(&path);
    assert_eq!(
        jobs,
        BTreeSet::from(["build".to_string(), "check".to_string()]),
        "the twin enumerates both jobs, so the pin fails on the tabbed line alone"
    );
}

#[test]
fn test_a_config_with_a_tabbed_comment_line_between_entries_refuses_and_its_checks_do_not_stand() {
    let doc = "checks:\n  - name: one\n    job: build\n    surface:\n      - \"src/**\"\n\t# a note standing between the entries\n  - name: two\n    job: check\n    surface:\n      - \"tests/**\"\n";
    let err = parse_yaml(doc).expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let path = stand_file("config.yml", doc);
    assert!(
        load_config(&path).is_err(),
        "the config door refuses the document"
    );
    let _ = fs::remove_file(&path);
    let twin = "checks:\n  - name: one\n    job: build\n    surface:\n      - \"src/**\"\n# a note standing between the entries\n  - name: two\n    job: check\n    surface:\n      - \"tests/**\"\n";
    let path = stand_file("config-twin.yml", twin);
    let checks = load_config(&path).expect("the untabbed twin reads");
    let _ = fs::remove_file(&path);
    assert_eq!(checks.len(), 2, "both checks stand in the twin");
    assert_eq!(checks[0].name, "one");
    assert_eq!(checks[1].name, "two");
}

#[test]
fn test_a_block_scalar_with_tabbed_content_reads_and_the_contentless_tabbed_line_after_it_refuses()
{
    let doc = "key: |\n  one\n  \ttwo\n\t\nafter: 1\n";
    let err = parse_yaml(doc).expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let twin = parse_yaml("key: |\n  one\n  \ttwo\nafter: 1\n").expect("the block alone reads");
    assert_eq!(
        twin.get("key"),
        Some(&text("one\n\ttwo\n")),
        "the block's tabbed content composes under slice 31"
    );
    assert_eq!(
        twin.get("after"),
        Some(&Value::Int(IntVal::from_decimal("1")))
    );
}

#[test]
fn test_a_plain_scalar_with_a_tabbed_blank_line_in_its_blank_run_refuses() {
    let err = parse_yaml("key: abc\n\t\n  def\nother: 1\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let twin = parse_yaml("key: abc\n\n  def\nother: 1\n").expect("the untabbed twin reads");
    assert_eq!(
        twin.get("key"),
        Some(&text("abc\ndef")),
        "an untabbed blank line in the run folds to its break"
    );
    assert_eq!(
        twin.get("other"),
        Some(&Value::Int(IntVal::from_decimal("1")))
    );
}

#[test]
fn test_a_contentless_tabbed_line_in_a_flow_mappings_span_refuses() {
    let err = parse_yaml("a: {x: 1,\n\t\ny: 2}\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let twin = parse_yaml("a: {x: 1,\n\ny: 2}\n").expect("the untabbed twin reads");
    assert_eq!(
        twin.get("a").and_then(|a| a.get("x")),
        Some(&Value::Int(IntVal::from_decimal("1")))
    );
    assert_eq!(
        twin.get("a").and_then(|a| a.get("y")),
        Some(&Value::Int(IntVal::from_decimal("2")))
    );
}

#[test]
fn test_a_tabbed_blank_line_at_the_document_head_and_after_the_end_marker_refuses() {
    let err = parse_yaml("\t\na: 1\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let err = parse_yaml("a: 1\n...\n\t\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
}

#[test]
fn test_a_tabbed_blank_line_after_a_block_scalar_whose_content_carries_no_tab_refuses() {
    let err =
        parse_yaml("key: |\n  plain content\n\t\nother: 1\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let twin = parse_yaml("key: |\n  plain content\nother: 1\n").expect("the twin reads");
    assert_eq!(twin.get("key"), Some(&text("plain content\n")));
    assert_eq!(
        twin.get("other"),
        Some(&Value::Int(IntVal::from_decimal("1")))
    );
}

#[test]
fn test_a_tab_only_line_ending_a_block_scalars_extent_refuses_in_the_tab_words() {
    // A words only discrimination. At the base head this
    // shape refuses as a line standing deeper than the
    // structure around it, and from this slice it
    // refuses in the standing tab words, its ground
    // standing as the tab itself.
    let err = parse_yaml("key: |\n  one\n\t\n  two\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
}

#[test]
fn test_a_line_of_spaces_and_a_tab_still_composes_as_block_scalar_content() {
    let doc = parse_yaml("key: |\n  echo hi\n  \techo bye\n").expect("the document reads");
    assert_eq!(
        doc.get("key"),
        Some(&text("echo hi\n\techo bye\n")),
        "a spaces and tab line among the content lines composes holding the tab"
    );
    let doc = parse_yaml("key: |\n  \t\n  x\n").expect("the document reads");
    assert_eq!(
        doc.get("key"),
        Some(&text("\t\nx\n")),
        "a spaces and tab line before the first content line composes holding the tab"
    );
    let doc = parse_yaml("key: |\n  x\n  \t\n").expect("the document reads");
    assert_eq!(
        doc.get("key"),
        Some(&text("x\n\t\n")),
        "a spaces and tab line after the content within the extent composes holding the tab"
    );
}

#[test]
fn test_a_blank_tabbed_line_inside_a_quoted_scalar_still_folds_to_its_break() {
    let doc = parse_yaml("key: 'abc\n\t\n  def'\n").expect("the document reads");
    assert_eq!(
        doc.get("key"),
        Some(&text("abc\ndef")),
        "a blank tabbed line inside a quoted scalar folds to its break"
    );
    let doc = parse_yaml("{k: 'abc\n\t\n  def'}\n").expect("the document reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("abc\ndef")),
        "the same standing holds inside a quoted scalar standing open in a flow collection"
    );
    let doc = parse_yaml("key: 'abc\n\t# x\n  def'\n").expect("the document reads");
    assert_eq!(
        doc.get("key"),
        Some(&text("abc # x def")),
        "a tabbed comment shaped line inside a quoted scalar stands as its content"
    );
}

#[test]
fn test_a_document_whose_blank_and_comment_lines_carry_no_tab_reads_as_it_reads_today() {
    let doc = parse_yaml("a: 1\n\n# a note standing between the entries\nb: 'x\n  y'\nc: 2\n")
        .expect("the document reads");
    assert_eq!(doc.get("a"), Some(&Value::Int(IntVal::from_decimal("1"))));
    assert_eq!(doc.get("b"), Some(&text("x y")));
    assert_eq!(doc.get("c"), Some(&Value::Int(IntVal::from_decimal("2"))));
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

#[test]
fn test_a_tabbed_piece_standing_after_a_quoted_scalars_closing_quote_refuses_in_the_tab_words() {
    // The piece stands past the closing quote on the
    // scalar's own physical line, split from it by a
    // wide break, so no scalar reading consumes it as
    // its own and S36-2 refuses it in the standing
    // words. At the head before the repair the quoted
    // reading's rejoin consumed the piece inside the
    // scalar's line and the port read every block
    // spelling whole.
    let docs = [
        "a: 'abc'\u{2028}\t\nb: 2\n",
        "a: \"abc\"\u{2028}\t\nb: 2\n",
        "a: 'abc'\u{2029}\t\nb: 2\n",
        "a: 'abc'\u{2028}\t  \nb: 2\n",
        "a: 'abc'\u{2028}\t# x\nb: 2\n",
        "'abc'\u{2028}\t\n",
        "- 'abc'\u{2028}\t\n- 2\n",
    ];
    for doc in docs {
        let err = parse_yaml(doc).expect_err("the document refuses");
        assert_eq!(
            err, TABBED,
            "the piece after the closing quote refuses in the standing words in {doc:?}"
        );
    }
    // The piece standing inside the scalar reads as
    // S35-3 states it, the repair reaching no further
    // than the pieces past the close.
    let doc = parse_yaml("a: 'abc\u{2028}\t\n  def'\n").expect("the piece inside reads");
    assert_eq!(
        doc.get("a"),
        Some(&text("abc\u{2028}\ndef")),
        "a tabbed piece standing inside a quoted scalar stands as the scalar's own"
    );
    // The flow spellings of the family already refuse
    // in the standing words through the flow span
    // check, and the repair does not move them.
    let err = parse_yaml("a: ['abc'\u{2028}\t\n, 2]\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
}

#[test]
fn test_a_tabbed_piece_standing_after_a_quoted_key_refuses_in_the_tab_words() {
    // A words only discrimination. At the head before
    // the repair this shape refuses as content
    // standing after the document ends, the piece
    // consumed inside the quoted reading before any
    // judgement site could see it, and from the repair
    // it refuses in the standing tab words, its ground
    // standing as the tab itself.
    let err = parse_yaml("'abc'\u{2028}\t\n: 1\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
    let err = parse_yaml("\"abc\"\u{2028}\t\n: 1\n").expect_err("the document refuses");
    assert_eq!(err, TABBED);
}

#[test]
fn test_a_contentless_tabbed_line_continuing_a_plain_scalar_in_a_flow_collection_refuses_in_the_tab_words(
) {
    // The line stands in the flow collection's span
    // outside any quoted scalar, so S36-2 refuses it
    // in the standing words. At the head before the
    // repair the flow plain reading met the line's tab
    // inside its token scan and refused in the flow
    // token words instead.
    let docs = [
        "a: [abc\n\t\n  def]\n",
        "a: {k: abc\n\t\n  def}\n",
        "a: [abc\n  \t\n  def]\n",
        "a: [abc\n\t# note\n  def]\n",
        "a: [[abc\n\t\n  def]]\n",
        "a: [abc\n\t\n]\n",
        "[abc\n\t\ndef]\n",
        "a: [abc\u{2028}\t\n, 2]\n",
    ];
    for doc in docs {
        let err = parse_yaml(doc).expect_err("the document refuses");
        assert_eq!(
            err, TABBED,
            "the continuation line refuses in the standing words in {doc:?}"
        );
    }
    // A tab standing inside a plain scalar's own text,
    // or after content on its line, keeps the flow
    // token words exactly, the repair reaching no
    // further than the contentless line.
    let err = parse_yaml("a: [x\ty]\n").expect_err("the document refuses");
    assert_eq!(
        err, "a tab stands inside a plain scalar, which the subset does not carry",
        "the flow token words stand on a content carrying line"
    );
    let err = parse_yaml("a: [abc\tdef]\n").expect_err("the document refuses");
    assert_eq!(
        err, "a tab stands inside a plain scalar, which the subset does not carry",
        "the flow token words stand where the tab follows the scalar's own text"
    );
    // A line carrying a no break space carries
    // content, the subset's whitespace standing as
    // space and tab alone, and the tab standing after
    // it keeps the flow token words.
    let err = parse_yaml("a: [abc\n\u{00A0}\t\n  def]\n").expect_err("the document refuses");
    assert_eq!(
        err, "a tab stands inside a plain scalar, which the subset does not carry",
        "the flow token words stand where the line carries a no break space"
    );
}
