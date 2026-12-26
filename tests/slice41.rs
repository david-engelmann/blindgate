//! The slice 41 pins the contract names: an element
//! of a judged sequence arriving by alias is refused
//! where its anchor's mapping carries a merge key and
//! stands nested deeper than the judged sequence, the
//! anchor table carrying the arbiter's schedule in the
//! small beside the written standing, and a tag standing
//! on a merge value is consumed as the untagged value
//! composes, the frontier of the merge reading holding
//! the tag unapplied, an anchor the frontier consumes
//! carrying the tag as a deferred record to its first
//! reading outside the frontier, and a tag standing on
//! a merge key's spelling making the key an ordinary key.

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

fn map(entries: Vec<(Value, Value)>) -> Value {
    Value::Map(entries)
}

fn at<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Map(entries) => entries
            .iter()
            .find(|(held, _)| *held == text(key))
            .map(|(_, held)| held),
        _ => None,
    }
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

fn refuses_another_kind(doc: &str) {
    let err = parse_yaml(doc).unwrap_err();
    assert!(
        err.contains(ANOTHER_KIND),
        "document {doc:?} refuses in the another kind wording, got {err}"
    );
}

#[test]
fn test_a_nested_anchor_carrying_a_merge_refuses_as_a_judged_element() {
    // The anchor stands as a block mapping's value, one
    // collection deeper than the judged sequence, its
    // mapping carrying a merge the arbiter has not
    // flattened when the judged filling reads its pair
    // list, under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: {x: 1}}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_carrying_a_merge_refuses_under_the_pairs_tag() {
    // The same standing under the pairs tag, the two
    // judged constructors reading the pair list as it
    // stands alike, under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: {x: 1}}\nb: !!pairs [*m]\n");
}

#[test]
fn test_a_nested_anchor_under_a_flow_outer_mapping_refuses() {
    // The outer mapping spelled in flow, the anchor's
    // depth standing counted the same way, under S41-2.
    refuses_another_kind("outer: {m: &m {<<: {x: 1}}}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_inside_a_sequence_elements_mapping_refuses() {
    // The anchor stands as a sequence element inside a
    // mapping's value, at depth three against the
    // judged sequence's one, under S41-2.
    refuses_another_kind("outer:\n  - &m {<<: {x: 1}}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_nested_twice_refuses() {
    // The anchor nested twice inside block mappings,
    // its depth standing at three, under S41-2.
    refuses_another_kind("a:\n  b:\n    m: &m {<<: {x: 1}}\nc: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_whose_merge_arrives_by_alias_refuses() {
    // The merge inside the anchor spelled by alias to a
    // shallower anchor, the carrying standing standing
    // on the anchor's own written entries, under S41-2.
    refuses_another_kind("t: &t {x: 1}\nouter:\n  m: &m {<<: *t}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_whose_merge_is_spelled_as_a_sequence_refuses() {
    // The merge inside the anchor spelled as a merge
    // sequence of one spelled source, under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: [{x: 1}]}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_whose_merge_value_carries_its_own_merge_refuses() {
    // The merge value carrying a further merge, the
    // carrying standing standing on the outer anchor's
    // written entries whatever its value carries,
    // under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: {<<: {x: 1}}}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_whose_merge_value_is_an_anchored_mapping_refuses() {
    // The merge value itself an anchored mapping
    // standing nested, the anchor's own merge standing
    // unflattened at the consultation, under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: &n {x: 1}}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_whose_merge_contributes_nothing_beside_one_pair_refuses() {
    // The raw length family. The merge contributes
    // nothing beside one pair of the anchor's own, so
    // the flattened standing stands at one and the
    // composed mapping carries one entry, but the pair
    // list as written stands at two with the merge key
    // standing in it, under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: {}, x: 1}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_with_two_merges_standing_at_a_raw_two_refuses() {
    // Two merges contributing one and nothing, the raw
    // list standing at two where the flattened standing
    // stands at one, under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: {x: 1}, <<: {}}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_in_block_spelling_refuses() {
    // The anchor's mapping in block spelling, its merge
    // entry standing on its own line, under S41-2.
    refuses_another_kind("outer:\n  m: &m\n    <<: {x: 1}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_whose_merge_value_is_an_anchored_sequence_refuses() {
    // The merge value an anchored sequence standing
    // nested, the anchor carrying its merge as written
    // whatever the value's shape, under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: &n [{x: 1}]}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_refuses_before_a_block_spelled_judged_sequence() {
    // The judged sequence in block spelling, the
    // element judgement standing on the block route,
    // under S41-2.
    refuses_another_kind("outer:\n  m: &m {<<: {x: 1}}\nb: !!omap\n  - *m\n");
}

#[test]
fn test_a_nested_anchor_in_a_wholly_flow_document_refuses() {
    // The whole document in flow, the consultation
    // standing on the flow route's deferred record,
    // under S41-2.
    refuses_another_kind("{outer: {m: &m {<<: {x: 1}}}, b: !!omap [*m]}\n");
}

#[test]
fn test_a_nested_anchor_refuses_under_pairs_with_a_flow_outer_mapping() {
    // The pairs tag with the outer mapping in flow
    // spelling, under S41-2.
    refuses_another_kind("outer: {m: &m {<<: {x: 1}}}\nb: !!pairs [*m]\n");
}

#[test]
fn test_a_nested_anchor_inside_a_block_sequence_elements_mapping_refuses() {
    // The anchor inside a block sequence element's
    // mapping, at depth three against the judged
    // sequence standing as a root element at one,
    // under S41-2.
    refuses_another_kind("- k:\n    m: &m {<<: {x: 1}}\n- !!omap [*m]\n");
}

#[test]
fn test_a_nested_anchor_across_two_subtrees_refuses() {
    // Depths three and two across two subtrees, the
    // anchor's filling standing two rounds behind the
    // root's and one behind the judged filling,
    // under S41-2.
    refuses_another_kind("a:\n  b:\n    m: &m {<<: {x: 1}}\nc:\n  d: !!omap [*m]\n");
}

#[test]
fn test_a_top_level_anchor_carrying_a_merge_reads_as_a_judged_element() {
    // The anchor standing at the top level, at the
    // judged sequence's own depth, its filling running
    // first in creation order, under S41-2.
    let doc = parse_yaml("m: &m {<<: {x: 1}}\nb: !!omap [*m]\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the top level anchor composes the one merged pair"
    );
}

#[test]
fn test_an_anchor_at_the_judged_sequences_depth_in_one_mapping_reads() {
    // Equal depth in one mapping, the anchor's node
    // created before the judged sequence's, under
    // S41-2.
    let doc =
        parse_yaml("outer:\n  m: &m {<<: {x: 1}}\n  b: !!omap [*m]\n").expect("the document reads");
    let outer = at(&doc, "outer").expect("the outer mapping stands");
    assert_eq!(
        at(outer, "b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the equal depth anchor composes the one merged pair"
    );
}

#[test]
fn test_an_anchor_at_the_judged_sequences_depth_across_siblings_reads() {
    // Equal depth across sibling mappings, under
    // S41-2.
    let doc =
        parse_yaml("a:\n  m: &m {<<: {x: 1}}\nb:\n  c: !!omap [*m]\n").expect("the document reads");
    let b = at(&doc, "b").expect("the sibling mapping stands");
    assert_eq!(
        at(b, "c"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the sibling anchor composes the one merged pair"
    );
}

#[test]
fn test_an_anchor_shallower_than_the_judged_sequence_reads() {
    // The anchor at depth one, the judged sequence at
    // depth two, its filling running a round earlier,
    // under S41-2.
    let doc = parse_yaml("m: &m {<<: {x: 1}}\na:\n  b: !!omap [*m]\n").expect("the document reads");
    let a = at(&doc, "a").expect("the carrying mapping stands");
    assert_eq!(
        at(a, "b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the shallower anchor composes the one merged pair"
    );
}

#[test]
fn test_a_nested_anchor_consumed_as_a_merge_source_reads_unjudged() {
    // The nested anchor consumed as a merge source in
    // an unjudged reading, no judged sequence standing
    // over the alias, under S41-2.
    let doc =
        parse_yaml("outer:\n  m: &m {<<: {x: 1}}\nb: {<<: *m}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&pair(text("x"), int("1"))),
        "the merge source composes the merged mapping whole"
    );
}

#[test]
fn test_an_anchor_at_the_judged_sequences_depth_in_one_flow_mapping_reads() {
    // Equal depth in one flow mapping, the consultation
    // standing on the flow route, under S41-2.
    let doc =
        parse_yaml("outer: {m: &m {<<: {x: 1}}, b: !!omap [*m]}\n").expect("the document reads");
    let outer = at(&doc, "outer").expect("the outer mapping stands");
    assert_eq!(
        at(outer, "b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the flow equal depth anchor composes the one merged pair"
    );
}

#[test]
fn test_an_anchor_shallower_than_its_judged_sequence_reads_with_no_later_use() {
    // Depths two and three with no merge use standing
    // anywhere after, the anchor's own filling standing
    // ahead of the judged filling on depth alone, under
    // S41-2. The shape stands beside the limit family
    // of S41-7 and reads, the later use that family
    // turns on standing absent here.
    let doc = parse_yaml("a:\n  m: &m {<<: {x: 1}}\nb:\n  c:\n    d: !!omap [*m]\n")
        .expect("the document reads");
    let c = at(at(&doc, "b").expect("the carrying mapping stands"), "c")
        .expect("the inner mapping stands");
    assert_eq!(
        at(c, "d"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the shallower anchor composes the one merged pair"
    );
}

#[test]
fn test_a_merge_use_deeper_than_the_judged_sequence_does_not_cure() {
    // A merge use standing before the judged sequence
    // but deeper than it banks its cure at the deeper
    // depth, and the judged filling runs before the
    // use's filling in the arbiter, so no cure stands,
    // under S41-3.
    refuses_another_kind("top:\n  m: &m {<<: {x: 1}}\n  use: {<<: *m}\nb: !!omap [*m]\n");
}

#[test]
fn test_an_anchor_standing_as_a_flow_pairs_value_refuses_at_the_pairs_depth() {
    // A pair a flow sequence builds counts as a
    // collection standing above the value it wraps, so
    // the anchor completed inside the pair's value
    // stands at depth three against the judged
    // sequence's two, under S41-3.
    refuses_another_kind("s: [k: &m {<<: {x: 1}}]\na:\n  b: !!omap [*m]\n");
}

#[test]
fn test_a_merge_use_standing_after_the_judged_sequence_does_not_cure() {
    // A merge use standing after the judged sequence
    // in the document at the judged sequence's own
    // depth banks nothing the consultation can hold,
    // the bank standing built in document order, under
    // S41-3.
    refuses_another_kind("top:\n  m: &m {<<: {x: 1}}\nb: !!omap [*m]\nuse: {<<: *m}\n");
}

#[test]
fn test_a_shallower_merge_use_standing_before_cures_the_anchor() {
    // A merge use at the judged sequence's own depth
    // standing before it in the document flattens the
    // anchor during its own filling, which runs ahead
    // of the judged filling in creation order, and the
    // bank holds the cure at that depth, under S41-3.
    let doc = parse_yaml("top:\n  m: &m {<<: {x: 1}}\nuse: {<<: *m}\nb: !!omap [*m]\n")
        .expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the cured anchor composes the one merged pair"
    );
    assert_eq!(
        doc.get("use"),
        Some(&pair(text("x"), int("1"))),
        "the merge use composes the merged mapping whole"
    );
}

#[test]
fn test_a_merge_use_cures_through_an_anchored_sequence_merge_value() {
    // The cure reaching the anchor through an anchored
    // sequence standing as the merge value, the
    // anchor's name standing in the sequence's
    // containment record, under S41-3.
    let doc = parse_yaml("top:\n  seq: &s [&m {<<: {x: 1}}]\nuse: {<<: *s}\nb: !!omap [*m]\n")
        .expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the anchor cured through the sequence composes the one merged pair"
    );
}

#[test]
fn test_a_quoted_merge_spelling_inside_a_nested_anchor_reads_as_an_ordinary_key() {
    // A quoted merge spelling inside the nested anchor
    // is an ordinary key and no merge stands among the
    // anchor's written entries, so no carrying standing
    // stands recorded and the element reads, under
    // S41-3.
    let doc =
        parse_yaml("outer:\n  m: &m {'<<': {x: 1}}\nb: !!omap [*m]\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![pair(
            text("<<"),
            pair(text("x"), int("1")),
        )])),
        "the quoted spelling composes the pair it carries as an ordinary entry"
    );
}

#[test]
fn test_a_tagged_merge_sequence_whose_element_arrives_by_alias_reads() {
    // The red team's shape. The omap tag stands on the
    // merge value and is never consulted in the
    // arbiter, the merge consuming the sequence by its
    // node kind alone, under S41-4.
    let doc = parse_yaml("t: &t {x: 1, y: 2}\nb: {<<: !!omap [*t]}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged merge value composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_merge_sequence_under_the_pairs_tag_reads() {
    // The pairs tag on the merge value, consumed the
    // same way, under S41-4.
    let doc =
        parse_yaml("t: &t {x: 1, y: 2}\nb: {<<: !!pairs [*t]}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged merge value composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_merge_value_in_block_spelling_reads() {
    // The block spelling, the tag on the key's line and
    // the sequence standing on following lines, the
    // suppression standing at the arm where no value
    // stands after the properties, under S41-4.
    let doc =
        parse_yaml("t: &t {x: 1, y: 2}\nb:\n  <<: !!omap\n    - *t\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged merge value composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_merge_sequence_with_a_spelled_element_reads() {
    // The element spelled as a two entry flow mapping
    // inside the tagged sequence, under S41-4.
    let doc = parse_yaml("b: {<<: !!omap [{x: 1, y: 2}]}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged merge value composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_mapping_standing_as_the_merge_value_reads() {
    // A tagged mapping standing as the merge value
    // itself, flattened and merged without the tag
    // ever being met, under S41-4.
    let doc = parse_yaml("b: {<<: !!omap {x: 1, y: 2}}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged mapping composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_mapping_standing_as_the_merge_value_under_pairs_reads() {
    // The pairs tag on a mapping merge value, under
    // S41-4.
    let doc = parse_yaml("b: {<<: !!pairs {x: 1, y: 2}}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged mapping composes the merged mapping whole"
    );
}

#[test]
fn test_a_str_tag_on_a_mapping_merge_value_reads() {
    // A str tag on a mapping merge value, proving the
    // class is any carried tag standing on a frontier
    // collection and not the pair tags alone, under
    // S41-4.
    let doc = parse_yaml("b: {<<: !!str {x: 1, y: 2}}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the str tagged mapping composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_merge_value_on_an_explicit_entry_reads() {
    // The explicit entry route, the merge key spelled
    // with the question mark and the tagged value
    // standing on the colon line, the frontier flag set
    // ahead of the value reading inside the entry,
    // under S41-4.
    let doc = parse_yaml("t: &t {x: 1, y: 2}\n? <<\n: !!omap [*t]\n").expect("the document reads");
    assert_eq!(
        at(&doc, "x"),
        Some(&int("1")),
        "the merged pair stands in the root mapping"
    );
    assert_eq!(
        at(&doc, "y"),
        Some(&int("2")),
        "the merged pair stands in the root mapping"
    );
    assert_eq!(
        at(&doc, "t"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the merge source stands whole beside the merged pairs"
    );
}

#[test]
fn test_a_tagged_merge_value_behind_a_frontier_merge_reads() {
    // The frontier recursing, a merge value whose
    // carrying mapping's own merge value is the tagged
    // sequence, the flag held through the nested merge
    // branch, under S41-4. The carrying mapping's own
    // entry stands over the merged entry it names the
    // same.
    let doc = parse_yaml("t: &t {x: 1, y: 2}\nb: {<<: {<<: !!omap [*t], y: 9}}\n")
        .expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("9")),])),
        "the recursed frontier composes the merged mapping with its own entry standing"
    );
}

#[test]
fn test_a_tagged_merge_value_with_spelled_elements_in_block_spelling_reads() {
    // The block spelling with spelled elements, the
    // tag on the key's line and the elements standing
    // as block sequence entries, under S41-4.
    let doc = parse_yaml("b:\n  <<: !!omap\n    - {x: 1, y: 2}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged merge value composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_mapping_inside_a_merge_sequence_reads() {
    // A tagged mapping standing as an element of a
    // merge sequence, inside the frontier the same
    // way, the flag held through the frontier
    // sequence's elements, under S41-4.
    let doc = parse_yaml("b: {<<: [!!omap {x: 1, y: 2}]}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged element composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_merge_sequence_on_the_key_line_in_block_spelling_reads() {
    // The block spelling with the sequence standing on
    // the key's line, under S41-4.
    let doc =
        parse_yaml("t: &t {x: 1, y: 2}\nb:\n  <<: !!omap [*t]\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the tagged merge value composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_merge_value_beside_an_ordinary_entry_reads() {
    // The tagged value standing in a block form flow
    // mapping beside an ordinary entry, the ordinary
    // entry standing after the merged pairs in the
    // composed mapping as merges lay, under S41-4.
    let doc =
        parse_yaml("t: &t {x: 1, y: 2}\nb: {<<: !!omap [*t], z: 3}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![
            (text("x"), int("1")),
            (text("y"), int("2")),
            (text("z"), int("3")),
        ])),
        "the tagged merge value composes beside the ordinary entry"
    );
}

#[test]
fn test_an_anchored_tagged_merge_value_with_no_later_use_reads() {
    // An anchor standing beside the tag on the merge
    // value, with no later use of the anchor, the
    // anchor never constructed anywhere in the arbiter
    // and the deferred record standing unapplied in
    // the port, under S41-5.
    let doc =
        parse_yaml("t: &t {x: 1, y: 2}\nb: {<<: &a !!omap [*t]}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the anchored tagged merge value composes the merged mapping whole"
    );
}

#[test]
fn test_an_anchored_tagged_merge_value_refuses_at_its_later_use() {
    // The anchor of the shape above read by alias after
    // the merge. Both readers refuse, the port at the
    // later use where the deferred record applies the
    // tag's kind check to the value the anchor holds,
    // and the pin's discrimination stands on the
    // refusal's site alone, its outcome standing on
    // both heads, under S41-5.
    refuses_another_kind("t: &t {x: 1, y: 2}\nb: {<<: &a !!omap [*t]}\nc: *a\n");
}

#[test]
fn test_an_untagged_anchored_merge_sequence_read_by_alias_afterwards_reads_as_it_read() {
    // An untagged anchored merge sequence read by alias
    // afterwards, no tag standing for the frontier to
    // leave unapplied and no record standing against
    // the anchor, under S41-5.
    let doc =
        parse_yaml("t: &t {x: 1, y: 2}\nb: {<<: &a [*t]}\nc: *a\n").expect("the document reads");
    assert_eq!(
        doc.get("c"),
        Some(&Value::List(vec![map(vec![
            (text("x"), int("1")),
            (text("y"), int("2")),
        ])])),
        "the alias resolves to the composed sequence whole"
    );
}

#[test]
fn test_a_tagged_merge_spelling_in_flow_stands_as_an_ordinary_key() {
    // A str tag on the merge key's spelling in flow.
    // The key's properties arm returns the spelling's
    // plain flag false where a tag stood, so no merge
    // stands on it and the key stands ordinary, its
    // value the merge source whole, under S41-6.
    let doc = parse_yaml("t: &t {x: 1}\nb: {!!str <<: *t}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("<<"), pair(text("x"), int("1")))])),
        "the tagged spelling composes as an ordinary entry"
    );
}

#[test]
fn test_a_tagged_merge_spelling_on_an_explicit_entry_stands_as_an_ordinary_key() {
    // The same tag on an explicit entry's key, the
    // entry learning whether a tag stood on the key it
    // composed and treating the tagged spelling as an
    // ordinary key, under S41-6.
    let doc = parse_yaml("t: &t {x: 1}\n? !!str <<\n: *t\n").expect("the document reads");
    assert_eq!(
        at(&doc, "<<"),
        Some(&pair(text("x"), int("1"))),
        "the tagged spelling composes as an ordinary entry"
    );
    assert_eq!(
        at(&doc, "x"),
        None,
        "no merge stands on the tagged spelling, so no merged pair stands at the root"
    );
}

#[test]
fn test_a_later_shallower_merge_use_leaves_a_deeper_anchor_refused() {
    // The stated limit of S41-7. The anchor stands
    // deeper than the judged sequence, and the only
    // flattening standing ahead of the judged filling
    // is a merge reading composed after the judged
    // sequence in the document and shallower than it,
    // which the arbiter's schedule runs first and the
    // port's document order cannot hold a bank from.
    // The arbiter reads the shape and the port refuses
    // it, stated in the open as the slice's limit.
    refuses_another_kind("a:\n  b:\n    m: &m {<<: {x: 1}}\nc:\n  d: !!omap [*m]\nuse: {<<: *m}\n");
}

#[test]
fn test_a_later_merge_use_standing_after_a_shallower_anchor_leaves_it_reading() {
    // The limit family's boundary. The anchor stands
    // shallower than the judged sequence, so its own
    // filling stands ahead of the judged filling on
    // depth alone and no cure is needed, and the later
    // merge use standing after the judged sequence
    // changes nothing, under S41-7.
    let doc =
        parse_yaml("top:\n  m: &m {<<: {x: 1}}\n  deep:\n    b: !!omap [*m]\nuse: {<<: *m}\n")
            .expect("the document reads");
    let deep = at(
        at(&doc, "top").expect("the carrying mapping stands"),
        "deep",
    )
    .expect("the inner mapping stands");
    assert_eq!(
        at(deep, "b"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the shallower anchor composes the one merged pair"
    );
}

#[test]
fn test_a_map_tag_on_a_mapping_merge_value_reads_as_it_read() {
    // A map tag on a mapping merge value, the kind
    // check passing on the base head and the
    // suppression composing the same value on this
    // head, under S41-8.
    let doc = parse_yaml("b: {<<: !!map {x: 1, y: 2}}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("x"), int("1")), (text("y"), int("2")),])),
        "the map tagged mapping composes the merged mapping whole"
    );
}

#[test]
fn test_a_tagged_merge_sequence_whose_element_stands_at_one_reads_as_it_read() {
    // A tagged merge sequence whose aliased element
    // stands at one, the judgement passing on the base
    // head where it does not bite and the suppression
    // composing the same value here, under S41-8.
    let doc = parse_yaml("t: &t {x: 1}\nb: {<<: !!omap [*t]}\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&pair(text("x"), int("1"))),
        "the tagged merge value composes the one merged pair"
    );
}

#[test]
fn test_a_nested_anchor_whose_count_stands_at_two_refuses_as_it_refused() {
    // The anchor's flattened written count standing at
    // two, a merge contributing one beside one entry of
    // its own, refusing under the slice 39 judgement
    // on both heads in the another kind wording,
    // under S41-8.
    refuses_another_kind("outer:\n  m: &m {<<: {x: 1}, x: 2}\nb: !!omap [*m]\n");
}

#[test]
fn test_a_completed_inner_merge_branch_banks_its_cure_before_a_later_judgement() {
    // A merge branch nested inside an outer merge
    // window completes before a judged entry of the
    // same carrying mapping, and its accrued names
    // stand banked at its own carrying depth from its
    // completion, the carrying mapping's filling
    // flattening its merge sources before the judged
    // filling runs in the arbiter, under S41-3.
    let doc = parse_yaml("b: {<<: {deep: {m: &m {<<: {x: 1}}}, <<: *m, judged: !!omap [*m]}}\n")
        .expect("the document reads");
    let b = doc.get("b").expect("the merge value stands composed");
    assert_eq!(
        at(b, "judged"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the anchor cured by the completed inner branch composes the one merged pair"
    );
}

#[test]
fn test_an_explicit_key_inside_a_frontier_mapping_keeps_its_tag() {
    // An explicit key standing inside a merge value's
    // mapping stands below the frontier, an ordinary
    // entry's key composing as an ordinary value
    // composes, so its tag applies as it applies
    // outside a merge reading, under S41-4.
    let doc = parse_yaml("b:\n  <<:\n    ? !!str 1\n    : v\n").expect("the document reads");
    assert_eq!(
        doc.get("b"),
        Some(&map(vec![(text("1"), text("v"))])),
        "the tagged key composes under its tag as the text it spells"
    );
    assert!(
        parse_yaml("b:\n  <<:\n    ? !!int nope\n    : v\n").is_err(),
        "a tag the key's spelling cannot carry refuses inside a frontier mapping as it refuses outside one"
    );
}

#[test]
fn test_a_deferred_tag_applies_at_an_ordinary_flow_alias_reading() {
    // The deferred record applies at the first alias
    // reading outside the frontier, whatever route the
    // reading stands on, an ordinary flow sequence
    // element and an ordinary flow mapping value
    // standing as first readings as a block alias
    // does, under S41-5.
    refuses_another_kind("t: &t {x: 1, y: 2}\nb: {<<: &a !!omap [*t]}\nc: [*a]\n");
    refuses_another_kind("t: &t {x: 1, y: 2}\nb: {<<: &a !!omap [*t]}\nc: {k: *a}\n");
}

#[test]
fn test_a_deferred_pair_tag_refuses_a_written_duplicate_the_composition_collapses() {
    // The deferred kind check is the written kind
    // check. An element whose two written entries the
    // insert rule collapses to one composed entry
    // stood as two entries as written, and the pair
    // tag the frontier deferred refuses it at the
    // later use as the composition time judgement
    // refused it before this slice, under S41-5. The
    // one entry control reads.
    refuses_another_kind("b: {<<: &a !!omap [{x: 1, x: 2}]}\nc: *a\n");
    let doc = parse_yaml("b: {<<: &a !!omap [{x: 1}]}\nc: *a\n").expect("the document reads");
    assert_eq!(
        doc.get("c"),
        Some(&Value::List(vec![pair(text("x"), int("1"))])),
        "the one written entry control composes the one pair"
    );
}

#[test]
fn test_a_document_carrying_no_shape_of_this_slice_reads_as_it_read() {
    // A document carrying no shape of this slice reads
    // exactly as the earlier slices read it, under
    // S41-8. A duplicate anchor refuses inside it in
    // its standing words, an untagged document with
    // anchors and merges in block and flow forms reads
    // with its values standing as they stood, and the
    // committed example reports regenerate byte
    // identical.
    let err = parse_yaml("a: &x 1\nb: &x 2\n").unwrap_err();
    assert!(
        err.contains("the same anchor stands twice in the document"),
        "the duplicate anchor refuses in its standing words, got {err}"
    );
    let doc = parse_yaml("base: &b {x: 1, y: 2}\nchild:\n  <<: *b\n  z: 3\nlist: [*b]\n")
        .expect("the document reads");
    assert_eq!(
        doc.get("child"),
        Some(&map(vec![
            (text("x"), int("1")),
            (text("y"), int("2")),
            (text("z"), int("3")),
        ])),
        "the untagged merge reads with the merged entries standing before its own"
    );
    assert_eq!(
        doc.get("list"),
        Some(&Value::List(vec![map(vec![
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
