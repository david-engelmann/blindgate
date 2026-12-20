//! The slice 37 pins the contract names: the omap
//! and pairs tags read as the list of one pair
//! mappings the standing model carries, the pair
//! judgement standing at composition on the pair's
//! entries as written, the malformed family refusing
//! in the another kind wording, binary and set
//! standing unread, and the one collection keyed pair
//! refusing as collection keys refuse everywhere.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use blindgate::{load_workflow_jobs, parse_yaml, IntVal, Value};

fn text(value: &str) -> Value {
    Value::Text(value.to_string())
}

fn int(value: &str) -> Value {
    Value::Int(IntVal::from_decimal(value))
}

fn pair(key: Value, value: Value) -> Value {
    Value::Map(vec![(key, value)])
}

const ANOTHER_KIND: &str =
    "a tag stands on a value of another kind, which the subset does not carry";

const UNREAD: &str = "a tag the subset does not read stands in the document";

const EXPLICIT_KEY: &str = "a collection stands as an explicit key";

fn stand_file(name: &str, text: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("blindgate-slice37-{}-{name}", std::process::id()));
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
fn test_an_omap_tag_reads_a_block_sequence_of_pairs() {
    let doc = parse_yaml("a: !!omap\n  - x: 1\n  - y: 2\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("y"), int("2")),
        ])),
        "the block form composes as the list of one pair mappings in document order"
    );
    let doc = parse_yaml("a: !!pairs\n  - x: 1\n  - y: 2\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("y"), int("2")),
        ])),
        "the pairs block form composes the same way"
    );
}

#[test]
fn test_a_pairs_tag_reads_a_repeated_key_across_pairs() {
    let doc = parse_yaml("a: !!pairs [{x: 1}, {x: 2}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("x"), int("2")),
        ])),
        "both entries of the repeated key stand in the list, in order"
    );
    let doc = parse_yaml("a: !!pairs\n  - x: 1\n  - x: 2\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("x"), int("2")),
        ])),
        "the block form keeps both entries standing too"
    );
}

#[test]
fn test_an_omap_tag_reads_a_repeated_key_across_pairs() {
    let doc = parse_yaml("a: !!omap [{x: 1}, {x: 2}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("x"), int("2")),
        ])),
        "omap enforces no uniqueness in the recorded arbiter, and both entries stand"
    );
    let doc = parse_yaml("a: !!omap [{true: 1}, {1: 2}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(Value::Bool(true), int("1")),
            pair(int("1"), int("2")),
        ])),
        "a true key and a one key stand apart because each pair is its own mapping"
    );
}

#[test]
fn test_the_omap_and_pairs_tags_read_in_flow_at_the_root_and_verbatim() {
    let doc = parse_yaml("a: !!omap [{x: 1}, {y: 2}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("y"), int("2")),
        ])),
        "the flow form reads"
    );
    let doc = parse_yaml("!!omap [{x: 1}, {y: 2}]\n").expect("the document reads");
    assert_eq!(
        doc,
        Value::List(vec![pair(text("x"), int("1")), pair(text("y"), int("2"))]),
        "the root position reads"
    );
    let doc = parse_yaml("a: !<tag:yaml.org,2002:omap> [{x: 1}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the verbatim spelling of omap reads as the shorthand reads"
    );
    let doc = parse_yaml("a: !<tag:yaml.org,2002:pairs> [{x: 1}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the verbatim spelling of pairs reads as the shorthand reads"
    );
    let doc = parse_yaml("- !!omap [{x: 1}]\n- 2\n").expect("the document reads");
    assert_eq!(
        doc,
        Value::List(vec![Value::List(vec![pair(text("x"), int("1"))]), int("2"),]),
        "the tag standing as a sequence entry's value reads"
    );
    let doc = parse_yaml("{k: !!omap [{x: 1}]}\n").expect("the document reads");
    assert_eq!(
        doc.get("k"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the tag standing as a flow mapping's value reads"
    );
}

#[test]
fn test_an_omap_tag_reads_an_empty_sequence_and_a_nested_pairs() {
    let doc = parse_yaml("a: !!omap []\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![])),
        "an empty sequence under omap composes as the empty list"
    );
    let doc = parse_yaml("a: !!pairs []\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![])),
        "an empty sequence under pairs composes as the empty list"
    );
    let doc = parse_yaml("a: !!omap [{x: !!pairs [{y: 2}]}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![pair(
            text("x"),
            Value::List(vec![pair(text("y"), int("2"))]),
        )])),
        "a pairs value nested inside an omap pair composes whole"
    );
    let doc = parse_yaml("a: !!pairs [{x: !!omap [{y: 2}]}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![pair(
            text("x"),
            Value::List(vec![pair(text("y"), int("2"))]),
        )])),
        "an omap value nested inside a pairs pair composes whole"
    );
}

#[test]
fn test_the_malformed_pair_shapes_refuse() {
    for doc in [
        "a: !!omap [{x: 1, y: 2}]\n",
        "a: !!omap\n  - x: 1\n    y: 2\n",
        "a: !!omap [{}]\n",
        "a: !!omap [x]\n",
        "a: !!omap [[x]]\n",
        "a: !!omap x\n",
        "a: !!omap {x: 1}\n",
        "a: !!omap\n",
        "a: !!omap |\n  x\n",
        "a: !!pairs [{x: 1, y: 2}]\n",
        "a: !!pairs [x]\n",
    ] {
        assert_eq!(
            parse_yaml(doc).unwrap_err(),
            ANOTHER_KIND,
            "document {doc:?}"
        );
    }
}

#[test]
fn test_a_repeated_key_inside_a_pair_refuses() {
    // The refinement of the grounding on its face. The
    // arbiter counts a pair's entries as written,
    // before duplicate collapse, so a build that
    // judges the composed list alone reads both of
    // these documents, the composed mapping standing
    // as one entry with the last value. This pin is
    // the one that build fails.
    for doc in [
        "a: !!omap [{x: 1, x: 2}]\n",
        "a: !!omap\n  - x: 1\n    x: 2\n",
        "a: !!pairs [{x: 1, x: 2}]\n",
    ] {
        assert_eq!(
            parse_yaml(doc).unwrap_err(),
            ANOTHER_KIND,
            "document {doc:?}"
        );
    }
}

#[test]
fn test_a_merge_key_inside_a_pair_refuses() {
    // The second refinement pin, on the same ground.
    // A merge only mapping composes untagged to the
    // merged mapping itself, one entry where the
    // source mapping's own entries were the merge's,
    // so a post composition count reads what the
    // arbiter refuses. The judgement stands at
    // composition, where the merge key still stands
    // as a merge key.
    for doc in [
        "x: !!omap [{<<: {p: 1}}]\n",
        "x: !!omap [{<<: {p: 1}, b: 2}]\n",
        "x: !!pairs [{<<: {p: 1}}]\n",
        "b: &b {p: 1}\nx: !!omap [{<<: *b}]\n",
        "b: &b {p: 1}\nx: !!omap\n  - <<: *b\n",
    ] {
        assert_eq!(
            parse_yaml(doc).unwrap_err(),
            ANOTHER_KIND,
            "document {doc:?}"
        );
    }
}

#[test]
fn test_an_omap_tag_standing_on_a_key_refuses_as_a_collection_key() {
    // The one boundary of the slice, stated in S37-4.
    // The arbiter reads the pair with the list
    // standing as its key, and the port refuses it as
    // a collection standing as a key refuses
    // everywhere in the subset, before any tag
    // judgement runs.
    assert_eq!(
        parse_yaml("a: !!omap [{[1]: 2}]\n").unwrap_err(),
        "a flow collection stands as a key, which the subset does not carry"
    );
    assert_eq!(
        parse_yaml("a: !!omap\n  - ? [1]\n    : 2\n").unwrap_err(),
        "a collection stands as an explicit key, which the subset does not carry"
    );
}

#[test]
fn test_an_omap_value_reads_through_the_workflow_door() {
    let doc = "name: gate\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    with: !!omap\n      - fetch-depth: 0\n  check:\n    runs-on: ubuntu-latest\n";
    let path = stand_file("workflow.yml", doc);
    let jobs = load_workflow_jobs(&path).expect("the workflow door reads the document whole");
    let _ = fs::remove_file(&path);
    assert_eq!(
        jobs,
        BTreeSet::from(["build".to_string(), "check".to_string()]),
        "the door enumerates both jobs with the omap value standing in a place it passes over"
    );
}

#[test]
fn test_a_merge_key_in_an_unbraced_flow_pair_refuses() {
    // A pair spelled without braces in flow is built
    // inside the sequence reading itself, and the
    // merge key it can carry is judged there, under
    // S37-4. The implicit spelling and the explicit
    // spelling both refuse in the another kind
    // wording. A quoted merge spelling stands as an
    // ordinary key and reads, as the arbiter reads it.
    for doc in [
        "a: !!omap [<<: {p: 1}]\n",
        "a: !!pairs [<<: {p: 1}]\n",
        "a: !!omap [? <<: {p: 1}]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
    let doc = parse_yaml("a: !!omap [\"<<\": {p: 1}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![pair(
            text("<<"),
            pair(text("p"), int("1"))
        )])),
        "the quoted spelling reads as the pair carrying the merge spelling as its key"
    );
}

#[test]
fn test_a_merge_key_with_a_scalar_merge_value_refuses_in_the_tag_words() {
    // A judged pair carrying a merge key refuses in
    // the another kind wording whatever the merge
    // key's value stands as, under S37-4. The merge
    // machinery's own wording for a value that does
    // not stand as a mapping is not the pair's
    // refusal, and the judgement reaches the key
    // before that machinery reads the value.
    for doc in [
        "a: !!omap [{<<: 1}]\n",
        "a: !!pairs [{<<: 1}]\n",
        "a: !!omap\n  - <<: 1\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_a_collection_key_on_an_explicit_flow_pair_refuses() {
    // The one pair mapping an explicit flow pair
    // builds is built inside the sequence reading,
    // and a collection standing as its key refuses in
    // the explicit key wording, under S37-4 and the
    // model's scalar keys. The braced spelling of the
    // same pair refuses in the flow words at the flow
    // mapping reading, and the two spellings of one
    // pair do not part.
    for doc in ["a: !!omap [? [1]: 2]\n", "a: !!omap [? {x: 1}: 2]\n"] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(EXPLICIT_KEY),
            "document {doc:?} refuses in the explicit key wording, got {err}"
        );
    }
}

#[test]
fn test_the_binary_and_set_tags_still_refuse_as_unread() {
    for doc in ["a: !!binary aGk=\n", "a: !!set {x: null}\n"] {
        assert_eq!(parse_yaml(doc).unwrap_err(), UNREAD, "document {doc:?}");
    }
}

#[test]
fn test_a_document_carrying_no_new_tag_reads_as_it_read() {
    let doc = parse_yaml("a:\n  - x: 1\n  - y: 2\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("y"), int("2")),
        ])),
        "an untagged sequence of one pair mappings reads as it reads at the base head"
    );
    let doc = parse_yaml("a: !!seq [{x: 1}, {y: 2}]\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("y"), int("2")),
        ])),
        "a carried tag over one pair mappings reads as it reads at the base head"
    );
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
