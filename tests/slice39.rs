//! The slice 39 pins the contract names: an element
//! of a judged sequence arriving by alias is judged
//! on the written standing recorded against its
//! anchor at composition, the flattened written
//! count of the anchor's mapping, so the family
//! slice 37 left as a stated limit refuses in the
//! another kind wording wherever the anchor's
//! flattened count stands at any number other than
//! one while its composed mapping carries one entry,
//! and reads where the standing stands at one.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use blindgate::{parse_yaml, IntVal, Value};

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
fn test_an_aliased_pair_with_a_repeated_key_in_the_anchor_refuses() {
    // The anchor's mapping composes to one entry, but
    // its flattened written count stands at two, and
    // the element arriving by alias is judged on that
    // standing, under S39-3. The flow spellings under
    // both tags refuse, and the key written three
    // times refuses on its count of three.
    for doc in [
        "m: &m {x: 1, x: 2}\nb: !!omap [*m]\n",
        "m: &m {x: 1, x: 2}\nb: !!pairs [*m]\n",
        "m: &m {x: 1, x: 2, x: 3}\nb: !!omap [*m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_an_aliased_pair_with_a_block_anchor_refuses() {
    // The block spelling of the same anchor carries
    // the same standing, recorded where the block
    // mapping composed, under S39-3.
    for doc in [
        "m: &m\n  x: 1\n  x: 2\nb: !!omap\n  - *m\n",
        "m: &m\n  x: 1\n  x: 2\nb: !!pairs\n  - *m\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_an_aliased_pair_standing_after_other_elements_refuses() {
    // The consultation stands wherever the alias
    // stands in the judged sequence, after a spelled
    // element, after itself, and after an alias to a
    // good anchor, under S39-3. The first alias to
    // the bad anchor refuses, at its own position.
    for doc in [
        "m: &m {x: 1, x: 2}\nb: !!omap [{a: 1}, *m]\n",
        "m: &m {x: 1, x: 2}\nb: !!omap [*m, *m]\n",
        "g: &g {p: 1}\nm: &m {x: 1, x: 2}\nb: !!omap [*g, *m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_an_anchor_whose_merge_value_writes_a_key_twice_refuses() {
    // A merge key contributes its value's flattened
    // count, so an anchor whose only entry is a merge
    // onto a twice written mapping stands at two,
    // whether the merge value is spelled in place or
    // arrives by alias, under S39-4.
    for doc in [
        "m: &m {<<: {p: 1, p: 2}}\nb: !!omap [*m]\n",
        "a1: &a1 {p: 1, p: 2}\nm: &m {<<: *a1}\nb: !!omap [*m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_an_anchor_gathering_one_key_from_two_merge_sources_refuses() {
    // The contributions of a merge sequence add, so
    // one key gathered from two sources stands at
    // two, the sources aliased or spelled, under
    // S39-4.
    for doc in [
        "a1: &a1 {p: 1}\na2: &a2 {p: 2}\nm: &m {<<: [*a1, *a2]}\nb: !!omap [*m]\n",
        "m: &m {<<: [{p: 1}, {p: 2}]}\nb: !!omap [*m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_an_anchor_in_the_numeric_key_family_refuses() {
    // A true key and a one key are two written
    // entries collapsing to one composed entry, and
    // the aliased element is judged on the written
    // count, under S39-4. The spelled pair of the
    // same entries refuses beside it, as it refuses
    // today at its own composition.
    let err = parse_yaml("m: &m {true: 1, 1: 2}\nb: !!omap [*m]\n").unwrap_err();
    assert!(
        err.contains(ANOTHER_KIND),
        "the aliased numeric family refuses in the another kind wording, got {err}"
    );
    let err = parse_yaml("b: !!omap [{true: 1, 1: 2}]\n").unwrap_err();
    assert!(
        err.contains(ANOTHER_KIND),
        "the spelled numeric family refuses in the another kind wording, got {err}"
    );
}

#[test]
fn test_an_anchor_written_in_explicit_key_spelling_refuses() {
    // The explicit key spelling writes the same two
    // entries, and the block mapping's count stands
    // at two however its entries are spelled, under
    // S39-4.
    let err = parse_yaml("m: &m\n  ? x\n  : 1\n  ? x\n  : 2\nb: !!omap [*m]\n").unwrap_err();
    assert!(
        err.contains(ANOTHER_KIND),
        "the explicit key anchor refuses in the another kind wording, got {err}"
    );
}

#[test]
fn test_an_aliased_pair_nested_in_a_pairs_value_refuses() {
    // The consultation stands at every depth of
    // nesting, the inner judged sequence's element
    // judgement reaching the alias where it resolves,
    // one level down and two, under S39-3.
    for doc in [
        "m: &m {x: 1, x: 2}\nb: !!omap [{a: !!omap [*m]}]\n",
        "m: &m {x: 1, x: 2}\nb: !!omap [{a: !!omap [{c: !!omap [*m]}]}]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_a_merge_reached_through_a_sequence_of_aliases_refuses() {
    // A merge value arriving by alias contributes
    // the recorded standing of its anchor, through a
    // chain of two aliases, through a merge sequence
    // mixing an aliased source with a spelled one,
    // and through an alias to an anchored sequence
    // whose elements' counts sum past one, under
    // S39-4.
    for doc in [
        "a1: &a1 {p: 1, p: 2}\na2: &a2 {<<: *a1}\nm: &m {<<: *a2}\nb: !!omap [*m]\n",
        "a1: &a1 {p: 1, p: 2}\nm: &m {<<: [*a1, {q: 1}]}\nb: !!omap [*m]\n",
        "s: &s [{p: 1}, {p: 2}]\nm: &m {<<: *s}\nb: !!omap [*m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_a_merge_sequence_whose_element_carries_a_merge_refuses() {
    // The count recurses through a merge sequence
    // whose element carries its own merge, and
    // through three levels of spelled merge values,
    // under S39-4.
    for doc in [
        "m: &m {<<: [{<<: {p: 1, p: 2}}]}\nb: !!omap [*m]\n",
        "m: &m {<<: [{<<: [{<<: {p: 1, p: 2}}]}]}\nb: !!omap [*m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_the_standing_stands_recorded_on_the_block_routes() {
    // The standing is recorded where the anchor's
    // collection completes on the block routes, an
    // anchor completed standing alone on a plain
    // sequence's dash line, and an anchor whose
    // block mapping carries a flow merge value, the
    // contribution read back across the flow state
    // hand off, under S39-2.
    for doc in [
        "list:\n  - &m\n    x: 1\n    x: 2\nb: !!omap [*m]\n",
        "m: &m\n  <<: {p: 1, p: 2}\nb: !!omap [*m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_the_standing_stands_recorded_on_the_flow_routes() {
    // The standing is recorded where the anchor's
    // collection completes on the flow routes, an
    // anchor completed inside a flow mapping standing
    // as a block sequence's element, and a flow
    // anchor whose merge value is spelled in flow,
    // under S39-2.
    for doc in [
        "list:\n  - &m {x: 1, x: 2}\nb: !!omap [*m]\n",
        "m: &m {<<: {p: 1, p: 2}}\nb: !!omap [*m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_an_aliased_pair_whose_anchor_carries_one_entry_reads() {
    // A standing of exactly one reads, in the flow
    // spelling and the block spelling, and an
    // anchored good pair aliased later in its own
    // sequence reads with both pairs standing, under
    // S39-3.
    let doc = parse_yaml("m: &m {x: 1}\nb: !!omap [*m]\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the flow spelling composes the one pair the anchor carries"
    );
    let doc =
        parse_yaml("m: &m\n  x: 1\nb: !!omap\n  - *m\n  - a: 2\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("a"), int("2")),
        ])),
        "the block spelling composes the aliased pair beside a spelled pair"
    );
    let doc = parse_yaml("b: !!omap [&m {x: 1}, *m]\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![
            pair(text("x"), int("1")),
            pair(text("x"), int("1")),
        ])),
        "the anchored pair aliased inside its own sequence stands twice"
    );
}

#[test]
fn test_a_lone_merge_in_the_anchor_reads_as_an_aliased_pair() {
    // A lone merge contributes one, so the anchor
    // stands at one and the aliased element reads
    // with the merged pair standing, the merge
    // spelled directly and through a merge sequence
    // of one aliased source, under S39-3.
    for doc in [
        "a1: &a1 {p: 1}\nm: &m {<<: *a1}\nb: !!omap [*m]\n",
        "a1: &a1 {p: 1}\nm: &m {<<: [*a1]}\nb: !!omap [*m]\n",
    ] {
        let doc = parse_yaml(doc).expect("the document reads");
        assert_eq!(
            doc.get("b"),
            Some(&Value::List(vec![pair(text("p"), int("1"))])),
            "the lone merge anchor composes the one merged pair"
        );
    }
}

#[test]
fn test_a_collapse_inside_an_aliased_pairs_value_does_not_enter_its_count() {
    // The count is the element mapping's own
    // flattened entries and nothing beneath them, so
    // a collapse inside the pair's value, whose own
    // anchor carries two written entries, does not
    // enter the pair's count, and the pair reads with
    // the collapsed inner value standing, under
    // S39-4.
    let doc = parse_yaml("inner: &i {p: 1, p: 2}\nm: &m {a: *i}\nb: !!omap [*m]\n")
        .expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![pair(
            text("a"),
            Value::Map(vec![(text("p"), int("2"))]),
        )])),
        "the pair reads with the collapsed inner mapping standing as its value"
    );
}

#[test]
fn test_the_anchored_judged_sequence_and_its_alias_read_as_they_read() {
    // A judged sequence carrying an anchor of its own
    // composes whole, and an alias to it resolves to
    // the composed list whole, the standing of a
    // sequence standing consulted nowhere but at a
    // merge, under S39-7.
    let doc = parse_yaml("s: &s !!omap [{a: 1}]\nc: *s\n").expect("the document reads");
    assert_eq!(
        doc.get("s"),
        Some(&Value::List(vec![pair(text("a"), int("1"))])),
        "the anchored judged sequence composes its one pair"
    );
    assert_eq!(
        doc.get("c"),
        Some(&Value::List(vec![pair(text("a"), int("1"))])),
        "the alias resolves to the composed list whole"
    );
    let doc = parse_yaml("m: &m {x: 1}\nb: &b !!omap [*m]\nc: *b\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the judged sequence of one aliased pair composes whole under its own anchor"
    );
    assert_eq!(
        doc.get("c"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "its alias resolves to the composed list whole"
    );
}

#[test]
fn test_the_composed_check_standings_do_not_move() {
    // The shapes the composed check already refuses
    // refuse in the same wording, the empty anchor,
    // two distinct entries, a repeated key beside a
    // distinct key, a merge beside an entry, an alias
    // to a sequence standing as an element, and an
    // alias to a scalar standing as an element, under
    // S39-5.
    for doc in [
        "m: &m {}\nb: !!omap [*m]\n",
        "m: &m {x: 1, y: 2}\nb: !!omap [*m]\n",
        "m: &m {x: 1, x: 2, y: 3}\nb: !!omap [*m]\n",
        "a1: &a1 {p: 1}\nm: &m {<<: *a1, q: 2}\nb: !!omap [*m]\n",
        "s: &s [1, 2]\nb: !!omap [*s]\n",
        "v: &v hello\nb: !!omap [*v]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "document {doc:?} refuses in the another kind wording, got {err}"
        );
    }
}

#[test]
fn test_a_document_carrying_no_aliased_pair_reads_as_it_read() {
    // A document carrying no aliased element into a
    // judged sequence reads exactly as it reads at
    // the base head, under S39-7. A duplicate anchor
    // refuses inside it in its standing words, an
    // untagged document with anchors and merges in
    // block and flow forms reads with its values
    // standing as they stood, and the committed
    // example reports regenerate byte identical.
    let err = parse_yaml("a: &x 1\nb: &x 2\n").unwrap_err();
    assert!(
        err.contains("the same anchor stands twice in the document"),
        "the duplicate anchor refuses in its standing words, got {err}"
    );
    let doc = parse_yaml("base: &b {x: 1, y: 2}\nchild:\n  <<: *b\n  z: 3\nlist: [*b]\n")
        .expect("the document reads");
    assert_eq!(
        doc.get("child"),
        Some(&Value::Map(vec![
            (text("x"), int("1")),
            (text("y"), int("2")),
            (text("z"), int("3")),
        ])),
        "the untagged merge reads with the merged entries standing before its own"
    );
    assert_eq!(
        doc.get("list"),
        Some(&Value::List(vec![Value::Map(vec![
            (text("x"), int("1")),
            (text("y"), int("2")),
        ])])),
        "the untagged alias in flow reads with the anchored mapping standing whole"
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

#[test]
fn test_an_overflowing_count_stands_unknown_and_refuses_under_judgement() {
    // The doubling chain of amendment the first to slice
    // 39. Each anchor merges the one before it twice, so
    // its flattened written count doubles at every step,
    // and the count stands past the machine's number
    // before the chain ends. A count that cannot be
    // counted stands unknown under S39-2, and a judged
    // alias standing on an anchor whose count ran through
    // the overflow refuses in the another kind wording on
    // both judged routes, the mapping merge route and
    // the sequence accumulation route.
    let mut chain = String::from("a0: &a0 {x: 0}\n");
    for step in 1..=64 {
        chain.push_str(&format!(
            "a{step}: &a{step} {{<<: [*a{}, *a{}]}}\n",
            step - 1,
            step - 1
        ));
    }
    let through_a_mapping = format!("{chain}af: &af {{<<: *a64, x: 1}}\nb: !!omap [*af]\n");
    let err = parse_yaml(&through_a_mapping).unwrap_err();
    assert!(
        err.contains(ANOTHER_KIND),
        "the mapping route refuses in the another kind wording: {err}"
    );
    let through_a_sequence =
        format!("{chain}s: &s [*a63, *a63]\nm: &m {{<<: *s, x: 1}}\nb: !!omap [*m]\n");
    let err = parse_yaml(&through_a_sequence).unwrap_err();
    assert!(
        err.contains(ANOTHER_KIND),
        "the sequence route refuses in the another kind wording: {err}"
    );
}

#[test]
fn test_a_document_whose_counts_overflow_reads_untagged_as_it_read() {
    // The same chain standing untagged. No standing is
    // consulted on an untagged reading, so the document
    // reads on its composed values exactly as the base
    // head reads it, every anchor composing to the one
    // entry mapping however far its count ran.
    let mut chain = String::from("a0: &a0 {x: 0}\n");
    for step in 1..=64 {
        chain.push_str(&format!(
            "a{step}: &a{step} {{<<: [*a{}, *a{}]}}\n",
            step - 1,
            step - 1
        ));
    }
    let doc = parse_yaml(&chain).expect("the untagged chain reads");
    assert_eq!(
        doc.get("a0"),
        Some(&pair(text("x"), int("0"))),
        "the first anchor composes to the one entry mapping"
    );
    assert_eq!(
        doc.get("a64"),
        Some(&pair(text("x"), int("0"))),
        "the last anchor composes to the one entry mapping"
    );
}

#[test]
fn test_an_alias_standing_as_a_pair_key_in_a_flow_sequence_is_not_consulted() {
    // The key spellings of amendment the first to slice
    // 39. The anchor carries two written entries and one
    // composed entry, so a consultation on the key
    // spellings would refuse in the another kind
    // wording, and no standing is consulted for an alias
    // standing as a pair's key under S39-6. The explicit
    // spellings refuse in the collection key wording and
    // the implicit spellings in the flow entry wording,
    // as the base head refuses them, and the element
    // spelling standing beside them refuses in the
    // another kind wording, which proves the judgement
    // itself stands where the alias stands as an
    // element.
    const COLLECTION_KEY: &str =
        "a collection stands as an explicit key, which the subset does not carry";
    const FLOW_ENTRY: &str = "a flow entry is not followed by a comma";
    for doc in [
        "m: &m {x: 1, x: 2}\nb: !!omap [? *m: v]\n",
        "m: &m {x: 1, x: 2}\nb: !!omap [? *m : v]\n",
        "m: &m {x: 1, x: 2}\nb: !!pairs [? *m: v]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(COLLECTION_KEY),
            "the explicit key spelling refuses in the collection key wording: {err}"
        );
    }
    for doc in [
        "m: &m {x: 1, x: 2}\nb: !!omap [*m: v]\n",
        "m: &m {x: 1, x: 2}\nb: !!omap [*m : v]\n",
        "m: &m {x: 1, x: 2}\nb: !!pairs [*m: v]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(FLOW_ENTRY),
            "the implicit key spelling refuses in the flow entry wording: {err}"
        );
    }
    let err = parse_yaml("m: &m {x: 1, x: 2}\nb: !!omap [*m]\n").unwrap_err();
    assert!(
        err.contains(ANOTHER_KIND),
        "the element spelling refuses in the another kind wording: {err}"
    );
}

#[test]
fn test_an_anchored_block_sequence_standing_as_a_merge_value_contributes_its_sum() {
    // The block sequence merge sum of amendment the
    // first to slice 39. The anchored block sequence
    // carries one element, and the element carries two
    // written entries, so the sum the merge consumes
    // stands at two where the element count and the
    // composed length both stand at one. The judged
    // alias refuses in the another kind wording, in the
    // flow spelled element form, in the block spelled
    // element form, and where the sequence stands
    // spelled in place as the merge value with an
    // aliased element, and the one entry control reads
    // with its pair standing.
    for doc in [
        "s: &s\n  - {x: 1, x: 2}\nm: &m {<<: *s}\nb: !!omap [*m]\n",
        "s: &s\n  -\n    x: 1\n    x: 2\nm: &m {<<: *s}\nb: !!omap [*m]\n",
        "a: &a {x: 1, x: 2}\nm: &m\n  <<:\n    - *a\nb: !!omap [*m]\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert!(
            err.contains(ANOTHER_KIND),
            "the block sequence merge sum refuses in the another kind wording: {err}"
        );
    }
    let doc = parse_yaml("s: &s\n  - {x: 1}\nm: &m {<<: *s}\nb: !!omap [*m]\n")
        .expect("the one entry control reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the control composes the one pair the merge carries"
    );
}
