//! The slice 42 pins the contract names: a tag standing
//! on an element mapping of an anchored sequence a merge
//! reading consumed stands recorded in a descendant tag
//! record on the anchor beside the deferred tag record,
//! accrued at the sequence's own element positions as
//! the sequence composes, and the record stands judged
//! at the first reading of the anchor by alias outside
//! the frontier through the kind check against a map,
//! except where the anchor's own deferred tag taken at
//! that reading is an omap or pairs tag, in which case
//! the recorded tags stand taken and unjudged entire.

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

fn list(entries: Vec<Value>) -> Value {
    Value::List(entries)
}

const ANOTHER_KIND: &str =
    "a tag stands on a value of another kind, which the subset does not carry";

const UNREAD_TAG: &str = "a tag the subset does not read stands in the document";

const NOT_A_MAPPING: &str = "a merge key's value is not a mapping, which the subset does not carry";

fn refuses_another_kind(doc: &str) {
    let err = parse_yaml(doc).unwrap_err();
    assert!(
        err.contains(ANOTHER_KIND),
        "document {doc:?} refuses in the another kind wording, got {err}"
    );
}

fn refuses(doc: &str, wording: &str) {
    let err = parse_yaml(doc).unwrap_err();
    assert!(
        err.contains(wording),
        "document {doc:?} refuses in the wording {wording:?}, got {err}"
    );
}

fn reads(doc: &str) -> Value {
    parse_yaml(doc).expect("the document reads")
}

#[test]
fn test_a_str_tag_on_an_element_refuses_at_the_later_reading() {
    // The core shape. A str tag stands on the one element
    // mapping of an anchored flow sequence a merge reading
    // consumed, and the plain reading of the anchor after
    // the merge refuses, under S42-2 and S42-3.
    refuses_another_kind("b: {<<: &s [!!str {x: 1}]}\nc: *s\n");
}

#[test]
fn test_an_int_tag_on_an_element_refuses_at_the_later_reading() {
    // The int tag on the same standing, the record holding
    // the tag the element's own standing consumed, under
    // S42-2.
    refuses_another_kind("b: {<<: &s [!!int {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_bool_tag_on_an_element_refuses_at_the_later_reading() {
    // The bool tag on the same standing, under S42-3.
    refuses_another_kind("b: {<<: &s [!!bool {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_null_tag_on_an_element_refuses_at_the_later_reading() {
    // The null tag on the same standing, under S42-3.
    refuses_another_kind("b: {<<: &s [!!null {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_float_tag_on_an_element_refuses_at_the_later_reading() {
    // The float tag on the same standing, under S42-3.
    refuses_another_kind("b: {<<: &s [!!float {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_timestamp_tag_on_an_element_refuses_at_the_later_reading() {
    // The timestamp tag on the same standing, under S42-3.
    refuses_another_kind("b: {<<: &s [!!timestamp {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_seq_tag_on_an_element_refuses_at_the_later_reading() {
    // The seq tag on a mapping element, the kind check
    // judging the tag against the mapping it stood on,
    // under S42-2.
    refuses_another_kind("b: {<<: &s [!!seq {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_map_tag_on_an_element_reads_as_it_read() {
    // The map tag is the one carried tag whose kind agrees
    // with a mapping element, and the reading stands as it
    // stood, under S42-3.
    assert_eq!(
        reads("b: {<<: &s [!!map {x: 1}]}\nc: *s\n"),
        map(vec![
            (text("b"), pair(text("x"), int("1"))),
            (text("c"), list(vec![pair(text("x"), int("1"))])),
        ]),
        "the map tag on an element reads as it read"
    );
}

#[test]
fn test_an_omap_tag_on_an_element_refuses_at_the_later_reading() {
    // The omap tag standing on an element mapping is no
    // judged sequence, and the kind check refuses it
    // against the mapping, under S42-3.
    refuses_another_kind("b: {<<: &s [!!omap {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_pairs_tag_on_an_element_refuses_at_the_later_reading() {
    // The pairs tag on the same standing, under S42-3.
    refuses_another_kind("b: {<<: &s [!!pairs {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_str_tag_on_an_element_refuses_on_the_block_merge_route() {
    // The merge spelled in block and the later use standing
    // as a block sequence element, the record standing the
    // same on the block route, under S42-3.
    refuses_another_kind("b:\n  <<: &s [!!str {x: 1}]\nc:\n  - *s\n");
}

#[test]
fn test_a_tag_on_the_second_element_refuses_at_the_later_reading() {
    // The tag stands on the second element of the anchored
    // sequence, the accrual standing at every element
    // position of the sequence, under S42-2.
    refuses_another_kind("b: {<<: &s [{a: 1}, !!str {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_str_tag_on_an_element_refuses_at_a_flow_mapping_value_use() {
    // The later reading stands as a flow mapping's value,
    // an ordinary position the consultation stands on,
    // under S42-3.
    refuses_another_kind("b: {<<: &s [!!str {x: 1}]}\nc: {d: *s}\n");
}

#[test]
fn test_a_later_use_standing_as_an_explicit_key_refuses_as_it_refused() {
    // The alias standing as an explicit key refuses as it
    // refused, the collection key standing deciding the
    // reading before any record is consulted, under S42-5.
    refuses(
        "b: {<<: &s [!!str {x: 1}]}\n? *s\n: v\n",
        "a collection stands as an explicit key, which the subset does not carry",
    );
}

#[test]
fn test_a_str_tag_on_an_element_refuses_at_the_plain_use_after_a_merge_use() {
    // A second merge use of the anchor stands between the
    // composition and the plain use, taking neither record,
    // and the plain use refuses, under S42-3.
    refuses_another_kind("b: {<<: &s [!!str {x: 1}]}\nc: {<<: *s}\nd: *s\n");
}

#[test]
fn test_an_element_tag_with_no_later_use_reads_as_it_read() {
    // No later reading stands, the record stands unjudged
    // to the document's close, and the document reads as
    // it read, under S42-6.
    assert_eq!(
        reads("b: {<<: &s [!!str {x: 1}]}\n"),
        map(vec![(text("b"), pair(text("x"), int("1")))]),
        "an element tag with no later use reads as it read"
    );
}

#[test]
fn test_an_element_tag_with_a_merge_only_later_use_reads_as_it_read() {
    // The only later reading is a merge reading, which
    // takes neither record, and the document reads as it
    // read, under S42-3.
    assert_eq!(
        reads("b: {<<: &s [!!str {x: 1}]}\nc: {<<: *s}\n"),
        map(vec![
            (text("b"), pair(text("x"), int("1"))),
            (text("c"), pair(text("x"), int("1"))),
        ]),
        "an element tag with a merge only later use reads as it read"
    );
}

#[test]
fn test_a_str_tag_on_an_element_refuses_behind_a_deeper_frontier() {
    // The anchored sequence stands as a merge value inside
    // a merge value mapping, the frontier standing deeper,
    // and the record accrues the same, under S42-2.
    refuses_another_kind("b: {<<: {<<: &s [!!str {x: 1}]}}\nc: *s\n");
}

#[test]
fn test_an_element_tag_under_the_sequences_own_omap_tag_reads_as_it_read() {
    // The anchored sequence carries its own omap tag, and
    // at the later reading the recorded tags stand taken
    // and unjudged entire under it, under S42-3.
    assert_eq!(
        reads("b: {<<: &s !!omap [!!str {x: 1}]}\nc: *s\n"),
        map(vec![
            (text("b"), pair(text("x"), int("1"))),
            (text("c"), list(vec![pair(text("x"), int("1"))])),
        ]),
        "an element tag under the sequence's own omap tag reads as it read"
    );
}

#[test]
fn test_an_element_str_tag_refuses_under_the_sequences_own_seq_tag() {
    // The anchored sequence carries its own seq tag, which
    // is no pair tag, and the descendant checks apply at
    // the later reading, under S42-3.
    refuses_another_kind("b: {<<: &s !!seq [!!str {x: 1}]}\nc: *s\n");
}

#[test]
fn test_the_sequences_own_str_tag_refuses_on_its_own_record_as_it_refused() {
    // The anchored sequence carries its own str tag with an
    // int tag on its element, and the refusal stands on the
    // own deferred record as it stood, under S42-4.
    refuses_another_kind("b: {<<: &s !!str [!!int {x: 1}]}\nc: *s\n");
}

#[test]
fn test_the_sequences_own_omap_tag_refuses_a_two_pair_element_as_it_refused() {
    // The anchored sequence carries its own omap tag and
    // its element carries two pairs, and the refusal stands
    // on the own tag's deferred judgement as it stood,
    // under S42-4.
    refuses_another_kind("b: {<<: &s !!omap [!!str {x: 1, y: 2}]}\nc: *s\n");
}

#[test]
fn test_an_element_arriving_by_alias_carries_its_anchors_deferred_tag() {
    // The sequence's one element arrives by alias to an
    // anchored mapping carrying a str tag the frontier
    // consumed, and the tag accrues from that anchor's
    // deferred record as a copy, under S42-2.
    refuses_another_kind("a: {<<: &t !!str {x: 1}}\nb: {<<: &s [*t]}\nc: *s\n");
}

#[test]
fn test_an_unknown_tag_on_an_element_refuses_in_the_port_under_its_limit() {
    // An unknown tag on an element never enters the record,
    // refusing at the composition under S21-5 as it stands,
    // under S42-4.
    refuses("b: {<<: &s [!foo {x: 1}]}\nc: *s\n", UNREAD_TAG);
}

#[test]
fn test_a_set_tag_on_an_element_refuses_in_the_port_under_its_limit() {
    // The set tag on an element stands as a refusal of the
    // port alone under S21-4, the arbiter reading a set the
    // value model does not carry, under S42-4.
    refuses("b: {<<: &s [!!set {x: 1}]}\nc: *s\n", UNREAD_TAG);
}

#[test]
fn test_a_tag_inside_an_elements_own_merge_value_reads_as_it_read() {
    // The fence. A tag on an element of a merge sequence
    // nested inside an element's own merge value stands
    // detached by the recursive flattening, and no record
    // captures it, under S42-2.
    assert_eq!(
        reads("b: {<<: &s [{<<: [!!str {y: 2}], x: 1}]}\nc: *s\n"),
        map(vec![
            (
                text("b"),
                map(vec![(text("y"), int("2")), (text("x"), int("1"))]),
            ),
            (
                text("c"),
                list(vec![map(vec![
                    (text("y"), int("2")),
                    (text("x"), int("1")),
                ])]),
            ),
        ]),
        "a tag inside an element's own merge value reads as it read"
    );
}

#[test]
fn test_a_tag_inside_an_anchored_mappings_merge_graph_reads_as_it_read() {
    // The fence. A tag standing inside an anchored
    // mapping's own merge graph stands detached the same
    // way, and no record captures it, under S42-2.
    assert_eq!(
        reads("b: {<<: &m {<<: [!!str {x: 1}]}}\nc: *m\n"),
        map(vec![
            (text("b"), pair(text("x"), int("1"))),
            (text("c"), pair(text("x"), int("1"))),
        ]),
        "a tag inside an anchored mapping's merge graph reads as it read"
    );
}

#[test]
fn test_a_tag_on_an_elements_key_reads_as_it_read() {
    // A tag on an element's scalar key is applied as the
    // carrying mapping composes and never stands
    // discarded, under S42-4.
    assert_eq!(
        reads("b: {<<: &s [{!!str 1: v}]}\nc: *s\n"),
        map(vec![
            (text("b"), pair(text("1"), text("v"))),
            (text("c"), list(vec![pair(text("1"), text("v"))])),
        ]),
        "a tag on an element's key reads as it read"
    );
}

#[test]
fn test_a_tag_on_an_elements_pair_value_reads_as_it_read() {
    // A tag on an element's scalar pair value stands the
    // same, applied inside the element as it composes,
    // under S42-4.
    assert_eq!(
        reads("b: {<<: &s [{x: !!str 5}]}\nc: *s\n"),
        map(vec![
            (text("b"), pair(text("x"), text("5"))),
            (text("c"), list(vec![pair(text("x"), text("5"))])),
        ]),
        "a tag on an element's pair value reads as it read"
    );
}

#[test]
fn test_a_non_mapping_element_refuses_at_the_merge_as_it_refused() {
    // A scalar element carrying a str tag, and a sequence
    // standing as an element's value under an omap tag,
    // each refuse at the merge itself as they refused, no
    // scalar constituent's tag ever standing discarded,
    // under S42-4.
    refuses("b: {<<: &s [!!str 5]}\nc: *s\n", NOT_A_MAPPING);
    refuses("b: {<<: &s [!!omap [{x: 1}]]}\nc: *s\n", NOT_A_MAPPING);
}

#[test]
fn test_the_str_tag_among_two_elements_refuses_at_the_later_reading() {
    // Two tagged elements stand together, the map tag
    // agreeing and the str tag refusing, the refusal
    // falling on the str tag, under S42-3.
    refuses_another_kind("b: {<<: &s [!!map {a: 1}, !!str {x: 1}]}\nc: *s\n");
}

#[test]
fn test_a_later_use_standing_as_a_judged_element_refuses_as_it_refused() {
    // The alias standing as an element of a judged
    // sequence refuses as it refused on the own deferred
    // standing, the judged constructor never constructing
    // the element nodes, under S42-5.
    refuses_another_kind("b: {<<: &s [!!str {x: 1}]}\nc: !!omap [*s]\n");
}

#[test]
fn test_a_verbatim_str_tag_on_an_element_refuses_at_the_later_reading() {
    // The str tag in its verbatim spelling stands in the
    // record as the same tag, under S42-3.
    refuses_another_kind("b: {<<: &s [!<tag:yaml.org,2002:str> {x: 1}]}\nc: *s\n");
}

#[test]
fn test_an_anchored_elements_tag_refuses_at_the_outer_reading() {
    // The sequence's only element carries its own anchor
    // and a str tag, and only the outer anchor is read
    // plainly, the tag accruing from the element anchor's
    // deferred record, under S42-2.
    refuses_another_kind("b: {<<: &s [&e !!str {x: 1}]}\nc: *s\n");
}

#[test]
fn test_an_anchored_element_refuses_at_its_own_anchor_as_it_refused() {
    // The element anchor is read first at its own name,
    // and the refusal stands on that anchor's own deferred
    // record as it stood, under S42-4.
    refuses_another_kind("b: {<<: &s [&e !!str {x: 1}]}\nd: *e\nc: *s\n");
}

#[test]
fn test_a_tag_two_levels_down_refuses_at_composition_as_it_refused() {
    // A tag standing two levels down through an ordinary
    // pair value of an element is judged where it stands
    // at the composition, as it was, under S42-4.
    refuses_another_kind("b: {<<: &s [{k: [!!str {x: 1}]}]}\nc: *s\n");
}

#[test]
fn test_a_tag_inside_an_anchored_mappings_ordinary_value_refuses_at_composition_as_it_refused() {
    // A tag inside an anchored frontier mapping's ordinary
    // value refuses at the composition as it refused,
    // under S42-4.
    refuses_another_kind("b: {<<: &m {k: [!!str {x: 1}]}}\nc: *m\n");
}

#[test]
fn test_a_str_tag_on_an_element_refuses_in_a_block_spelled_sequence() {
    // The anchored sequence spelled in block, its element
    // carrying the tag in block form, the record standing
    // the same, under S42-3.
    refuses_another_kind("b:\n  <<: &s\n    - !!str {x: 1}\nc: *s\n");
}

#[test]
fn test_an_anchored_element_refuses_at_its_own_use_after_a_merge_use_as_it_refused() {
    // A merge use of the outer anchor stands first, taking
    // neither record, and the element anchor's own use
    // refuses on its own deferred record as it stood,
    // under S42-4.
    refuses_another_kind("b: {<<: &s [&e !!str {x: 1}]}\nc: {<<: *s}\nd: *e\n");
}

#[test]
fn test_a_str_tag_on_an_element_refuses_at_a_flow_pair_value_use() {
    // The later reading stands as a flow pair's value
    // inside a flow sequence element, the pair spelled
    // braced as a flow mapping standing as the sequence's
    // element, an ordinary position the consultation
    // stands on, under S42-3. The bare route, where the
    // sequence reading builds the single pair itself,
    // stands in the pin for the bare flow pair value use
    // among the amendment pins below.
    refuses_another_kind("b: {<<: &s [!!str {x: 1}]}\nc: [{k: *s}]\n");
}

#[test]
fn test_a_str_tag_on_an_element_refuses_in_a_root_sequence() {
    // The document itself is a sequence carrying the merge
    // and the later reading as its elements, under S42-3.
    refuses_another_kind("- {<<: &s [!!str {x: 1}]}\n- *s\n");
}

#[test]
fn test_the_sequences_own_map_tag_refuses_on_its_own_record_as_it_refused() {
    // The anchored sequence carries its own map tag, and
    // the refusal stands on the own deferred record as it
    // stood, under S42-4.
    refuses_another_kind("b: {<<: &s !!map [!!str {x: 1}]}\nc: *s\n");
}

#[test]
fn test_an_element_tag_under_the_sequences_own_pairs_tag_reads_as_it_read() {
    // The pairs form of the skip, the recorded tags
    // standing taken and unjudged entire under the
    // sequence's own pairs tag, under S42-3.
    assert_eq!(
        reads("b: {<<: &s !!pairs [!!str {x: 1}]}\nc: *s\n"),
        map(vec![
            (text("b"), pair(text("x"), int("1"))),
            (text("c"), list(vec![pair(text("x"), int("1"))])),
        ]),
        "an element tag under the sequence's own pairs tag reads as it read"
    );
}

#[test]
fn test_a_str_tag_on_an_element_refuses_on_the_explicit_entry_route() {
    // The merge spelled through an explicit entry, the
    // anchored sequence standing as the entry's value, the
    // record standing the same on that route, under S42-2.
    refuses_another_kind("b:\n  ? <<\n  : &s [!!str {x: 1}]\nc: *s\n");
}

#[test]
fn test_a_contained_anchor_detached_by_an_elements_merge_reads_as_it_read() {
    // The fence. An anchor standing on a merge value
    // mapping inside an element is detached by the
    // element's own merge, and no record captures its
    // tag, under S42-2.
    assert_eq!(
        reads("b: {<<: &s [{<<: &n !!str {y: 2}, x: 1}]}\nc: *s\n"),
        map(vec![
            (
                text("b"),
                map(vec![(text("y"), int("2")), (text("x"), int("1"))]),
            ),
            (
                text("c"),
                list(vec![map(vec![
                    (text("y"), int("2")),
                    (text("x"), int("1")),
                ])]),
            ),
        ]),
        "a contained anchor detached by an element's merge reads as it read"
    );
}

#[test]
fn test_two_plain_uses_under_the_sequences_own_omap_tag_read_as_they_read() {
    // Two plain uses stand under the sequence's own omap
    // tag, the record taken unjudged at the first and
    // standing gone at the second, under S42-3.
    assert_eq!(
        reads("b: {<<: &s !!omap [!!str {x: 1}]}\nc: *s\nd: *s\n"),
        map(vec![
            (text("b"), pair(text("x"), int("1"))),
            (text("c"), list(vec![pair(text("x"), int("1"))])),
            (text("d"), list(vec![pair(text("x"), int("1"))])),
        ]),
        "two plain uses under the sequence's own omap tag read as they read"
    );
}

#[test]
fn test_a_merge_use_then_a_plain_use_under_the_sequences_own_omap_tag_reads_as_it_read() {
    // A merge use stands first, taking neither record, and
    // the plain use after it takes the record unjudged
    // under the own omap tag, under S42-3.
    assert_eq!(
        reads("b: {<<: &s !!omap [!!str {x: 1}]}\nc: {<<: *s}\nd: *s\n"),
        map(vec![
            (text("b"), pair(text("x"), int("1"))),
            (text("c"), pair(text("x"), int("1"))),
            (text("d"), list(vec![pair(text("x"), int("1"))])),
        ]),
        "a merge use then a plain use under the sequence's own omap tag reads as it read"
    );
}

#[test]
fn test_an_unconsumed_anchored_sequence_refuses_at_composition_as_it_refused() {
    // The anchor stands unconsumed, no frontier standing
    // over it, and the element tag refuses at the
    // composition in the ordinary course as it refused,
    // under S42-4.
    refuses_another_kind("b: &s [!!str {x: 1}]\nc: *s\n");
}

#[test]
fn test_a_str_tag_on_a_two_pair_element_refuses_at_the_later_reading() {
    // The element mapping carries two pairs under its str
    // tag, the kind check judging the tag alone against
    // the mapping, under S42-3.
    refuses_another_kind("b: {<<: &s [!!str {x: 1, y: 2}]}\nc: *s\n");
}

#[test]
fn test_a_second_elements_tag_under_the_sequences_own_omap_tag_reads_as_it_read() {
    // The str tag stands on the second element under the
    // sequence's own omap tag, and the skip covers every
    // accrued tag entire, under S42-3.
    assert_eq!(
        reads("b: {<<: &s !!omap [{a: 1}, !!str {x: 1}]}\nc: *s\n"),
        map(vec![
            (
                text("b"),
                map(vec![(text("x"), int("1")), (text("a"), int("1"))]),
            ),
            (
                text("c"),
                list(vec![pair(text("a"), int("1")), pair(text("x"), int("1")),]),
            ),
        ]),
        "a second element's tag under the sequence's own omap tag reads as it read"
    );
}

// The amendment pins. Amendment the first to slice 42
// carries three repairs the reviews of this slice
// charged, and the pins below stand for them, each
// proven failing on the head the reviews read where
// the repair moves a reading.

#[test]
fn test_a_str_tag_standing_on_the_line_behind_an_anchor_only_line_refuses_at_the_later_reading() {
    // The element's properties stand split across lines,
    // an anchor only line standing before the tag's own
    // line, and the tag stands recorded all the same, the
    // head standing preserved across the anchor only line
    // until the tag stands, under S42-2 as amendment the
    // first to slice 42 carries it.
    refuses_another_kind("b:\n  <<: &s\n    -\n      &e\n      !!str\n      x: 1\nc: *s\n");
}

#[test]
fn test_a_str_tag_standing_with_its_mapping_behind_an_anchor_only_line_refuses_at_the_later_reading(
) {
    // The same split with the element mapping standing on
    // the tag's own line, the record standing the same,
    // under S42-2 as amendment the first to slice 42
    // carries it.
    refuses_another_kind("b:\n  <<: &s\n    -\n      &e\n      !!str {x: 1}\nc: *s\n");
}

#[test]
fn test_a_str_tag_standing_before_an_anchor_only_line_refuses_at_the_later_reading() {
    // The control. The tag's line stands before the anchor
    // only line, the record standing as it stood before
    // the repair, under S42-2.
    refuses_another_kind("b:\n  <<: &s\n    -\n      !!str\n      &e\n      x: 1\nc: *s\n");
}

#[test]
fn test_a_str_tag_with_its_anchor_on_one_line_refuses_at_the_later_reading_in_a_block_sequence() {
    // The control. The anchor and the tag stand on one
    // line in a block spelled sequence, the record
    // standing as it stood before the repair, under S42-2
    // and S42-3.
    refuses_another_kind("b:\n  <<: &s\n    - &e !!str {x: 1}\nc: *s\n");
}

#[test]
fn test_a_later_use_standing_as_an_explicit_flow_pair_key_refuses_as_it_refused() {
    // The alias stands as an explicit flow pair's key,
    // and the pair decision stands before any record is
    // consulted on the flow route as on the block route,
    // the reading refusing in the collection key wording,
    // under S42-5 as amendment the first to slice 42
    // carries it.
    refuses(
        "b: {<<: &s [!!str {x: 1}]}\nc: [? *s : v]\n",
        "a collection stands as an explicit key, which the subset does not carry",
    );
}

#[test]
fn test_an_alias_to_a_plain_mapping_standing_as_an_explicit_flow_pair_key_refuses_as_it_refused() {
    // The control. The anchor carries no descendant
    // record, and the explicit flow pair key refuses in
    // the collection key wording as it refused before the
    // repair, under S42-5.
    refuses(
        "b: &s {x: 1}\nc: [? *s : v]\n",
        "a collection stands as an explicit key, which the subset does not carry",
    );
}

#[test]
fn test_a_str_tag_on_an_element_refuses_at_a_bare_flow_pair_value_use() {
    // The bare route. The later reading stands as the
    // value of the single pair the flow sequence reading
    // builds itself from a bare key, no braced mapping
    // standing as the element, under S42-3 as amendment
    // the first to slice 42 carries it.
    refuses_another_kind("b: {<<: &s [!!str {x: 1}]}\nc: [k: *s]\n");
}
