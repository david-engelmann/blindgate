//! The slice 40 pins the contract names: a block
//! scalar header standing alone on a line of its
//! own is judged against the indentation of the
//! structure the scalar stands in and not against
//! the header line's own indentation, so the bare
//! header family reads as the arbiter reads it,
//! and a block scalar carrying no content line
//! under keep chomping keeps one break for each
//! blank line standing after its header, the
//! rider standing on the same function's assembly
//! and on the same exit.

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

const DEEPER: &str = "a line stands deeper than the structure around it";

const DOCUMENT_END: &str = "content stands after the document ends";

const TAB: &str = "the document is indented with a tab";

const NO_COLON: &str = "a mapping entry carries no colon";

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
fn test_a_bare_header_under_a_key_reads() {
    // The literal, folded, strip, and keep forms of
    // a header standing alone on the line after its
    // key line, its content aligned with the header.
    // Each refuses in the deeper line words on the
    // contract head and reads with the arbiter's
    // value after, under S40-2.
    let doc = parse_yaml("k:\n  |\n  x\n").expect("the literal form reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the literal form");
    let doc = parse_yaml("k:\n  >\n  x\n  y\n").expect("the folded form reads");
    assert_eq!(doc.get("k"), Some(&text("x y\n")), "the folded form");
    let doc = parse_yaml("k:\n  |-\n  x\n").expect("the strip form reads");
    assert_eq!(doc.get("k"), Some(&text("x")), "the strip form");
    let doc = parse_yaml("k:\n  |+\n  x\n").expect("the keep form reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the keep form");
}

#[test]
fn test_a_bare_header_nested_and_in_a_sequence_reads() {
    // The bare header inside a nested mapping,
    // after a dash standing alone on its line, in a
    // sequence entry's mapping, and in a mapping
    // standing on the line after a dash, under
    // S40-2.
    let doc = parse_yaml("a:\n  b:\n    |\n    x\n").expect("the nested mapping reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::Map(vec![(text("b"), text("x\n"))])),
        "the nested mapping"
    );
    let doc = parse_yaml("-\n  |\n  x\n").expect("the dash alone form reads");
    assert_eq!(doc, Value::List(vec![text("x\n")]), "the dash alone form");
    let doc = parse_yaml("- k:\n    |\n    x\n").expect("the sequence entry's mapping reads");
    assert_eq!(
        doc,
        Value::List(vec![Value::Map(vec![(text("k"), text("x\n"))])]),
        "the sequence entry's mapping"
    );
    let doc =
        parse_yaml("-\n  k:\n    |\n    x\n").expect("the mapping on the following line reads");
    assert_eq!(
        doc,
        Value::List(vec![Value::Map(vec![(text("k"), text("x\n"))])]),
        "the mapping on the following line"
    );
}

#[test]
fn test_a_header_deeper_than_its_content_and_content_between_read() {
    // A header standing deeper than its content,
    // and content standing between the enclosing
    // structure's indentation and the header's,
    // under a key and in a sequence, under S40-2.
    // The basis is the structure's indentation, so
    // both standings are the scalar's content.
    let doc = parse_yaml("k:\n    |\n  x\n").expect("the deeper header reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the deeper header");
    let doc = parse_yaml("k:\n  |\n x\n").expect("the content between reads under a key");
    assert_eq!(
        doc.get("k"),
        Some(&text("x\n")),
        "the content between under a key"
    );
    let doc = parse_yaml("-\n  |\n x\n").expect("the content between reads in a sequence");
    assert_eq!(
        doc,
        Value::List(vec![text("x\n")]),
        "the content between in a sequence"
    );
}

#[test]
fn test_blank_and_comment_lines_around_a_bare_header_read() {
    // A blank line and a comment line standing
    // between the key and the header, and a header
    // carrying a comment of its own, under S40-2.
    let doc = parse_yaml("k:\n\n  |\n  x\n").expect("the blank between reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the blank between");
    let doc = parse_yaml("k:\n  # note\n  |\n  x\n").expect("the comment between reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the comment between");
    let doc = parse_yaml("k:\n  | # note\n  x\n").expect("the header's comment reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the header's comment");
}

#[test]
fn test_two_bare_headers_in_one_structure_read() {
    // The family twice in one mapping and twice in
    // one sequence, under S40-2.
    let doc = parse_yaml("a:\n  |\n  x\nb:\n  |\n  y\n").expect("twice in one mapping reads");
    assert_eq!(doc.get("a"), Some(&text("x\n")), "the first of the mapping");
    assert_eq!(
        doc.get("b"),
        Some(&text("y\n")),
        "the second of the mapping"
    );
    let doc = parse_yaml("-\n  |\n  a\n-\n  |\n  b\n").expect("twice in one sequence reads");
    assert_eq!(
        doc,
        Value::List(vec![text("a\n"), text("b\n")]),
        "twice in one sequence"
    );
}

#[test]
fn test_a_bare_header_behind_properties_reads() {
    // An anchor on the key line, a tag on the key
    // line, an anchor standing alone on its own
    // line before the header, and properties
    // standing on the header line itself, the
    // header inheriting the basis of the entrance
    // the properties arrived by, under S40-2.
    let doc = parse_yaml("k: &a\n  |\n  x\n").expect("the anchor on the key line reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("x\n")),
        "the anchor on the key line"
    );
    let doc = parse_yaml("k: !!str\n  |\n  x\n").expect("the tag on the key line reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the tag on the key line");
    let doc = parse_yaml("k:\n  &a\n  |\n  x\n").expect("the anchor alone reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("x\n")),
        "the anchor standing alone"
    );
    let doc = parse_yaml("k:\n  &a |\n  x\n").expect("the properties on the header line read");
    assert_eq!(
        doc.get("k"),
        Some(&text("x\n")),
        "the properties on the header line"
    );
}

#[test]
fn test_a_bare_header_after_an_explicit_key_and_at_the_root_reads() {
    // The explicit key form, and the root forms,
    // the header standing alone after a document
    // marker and after a directive, the root forms
    // refusing in the document end words on the
    // contract head, under S40-2.
    let doc = parse_yaml("? k\n:\n  |\n  x\n").expect("the explicit key form reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the explicit key form");
    let doc = parse_yaml("---\n  |\n  x\n").expect("the header after a marker reads");
    assert_eq!(doc, text("x\n"), "the header after a document marker");
    let doc = parse_yaml("%YAML 1.2\n---\n  |\n  x\n").expect("the header after a directive reads");
    assert_eq!(doc, text("x\n"), "the header after a directive");
}

#[test]
fn test_a_comment_shaped_content_line_under_a_bare_header_reads_as_content() {
    // A comment shaped line standing as a bare
    // header's first content line is content to
    // the determination in both readers. On the
    // contract head the port reads the scalar empty
    // in silence and the line falls to the
    // structural skip, where after the repair the
    // line reads as content with its value
    // standing, alone and with a sibling after it,
    // under S40-2.
    let doc = parse_yaml("k:\n  |\n  # c\n").expect("the comment shaped content reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("# c\n")),
        "the comment shaped content"
    );
    let doc =
        parse_yaml("k:\n  |\n  # c\nj: 1\n").expect("the comment shaped content with a sibling");
    assert_eq!(
        doc.get("k"),
        Some(&text("# c\n")),
        "the comment shaped content with a sibling"
    );
    assert_eq!(
        doc.get("j"),
        Some(&int("1")),
        "the sibling after the comment shaped content"
    );
}

#[test]
fn test_a_tabbed_content_line_under_a_bare_header_reads() {
    // A tabbed content line standing under a bare
    // header refuses in the standing tab words on
    // the contract head, the line falling at the
    // determination's exit before the tabbed check
    // of S31-3 can take it up. Under the repair the
    // bare header form reaches the same check its
    // key line control reaches and reads, under
    // S40-2, the control standing in the same pin
    // as the form that already reads.
    let doc = parse_yaml("k:\n  |\n  \tx\n").expect("the tabbed content reads");
    assert_eq!(doc.get("k"), Some(&text("\tx\n")), "the tabbed content");
    let doc = parse_yaml("k: |\n  \tx\n").expect("the key line control reads");
    assert_eq!(doc.get("k"), Some(&text("\tx\n")), "the key line control");
}

#[test]
fn test_a_bare_header_reads_in_crlf_form() {
    // The bare header in CRLF form, its value
    // standing in the normalized form, under
    // S40-2.
    let doc = parse_yaml("k:\r\n  |\r\n  x\r\n").expect("the CRLF form reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the CRLF form");
}

#[test]
fn test_a_bare_headers_sequence_shaped_content_and_internal_blank_read() {
    // A sequence shaped content line standing as
    // content, and an internal blank standing
    // among the content, under S40-2.
    let doc = parse_yaml("k:\n  |\n  - a\n").expect("the sequence shaped content reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("- a\n")),
        "the sequence shaped content"
    );
    let doc = parse_yaml("k:\n  |\n  x\n\n  y\n").expect("the internal blank reads");
    assert_eq!(doc.get("k"), Some(&text("x\n\ny\n")), "the internal blank");
}

#[test]
fn test_a_narrow_blank_before_a_bare_headers_content_reads_with_its_break() {
    // A narrow blank standing before a bare
    // header's first content line, narrower than
    // the content and so no exclusion under S38-2,
    // reads with its leading break standing in the
    // value, under S40-3. The pin stands among the
    // standings of S40-3 and counts discriminating
    // on its probe, the port refusing the document
    // on the contract head in the deeper line
    // words.
    let doc = parse_yaml("k:\n  |\n \n  x\n").expect("the narrow blank form reads");
    assert_eq!(doc.get("k"), Some(&text("\nx\n")), "the narrow blank form");
}

#[test]
fn test_a_contentless_keep_before_a_sibling_keeps_its_breaks() {
    // The rider before a following entry. One
    // blank and two blanks, the folded spelling, a
    // wide blank, and the sibling standing without
    // a trailing break to the document, each blank
    // keeping one break in the scalar's value,
    // under S40-4.
    let doc = parse_yaml("k: |+\n\nj: 1\n").expect("one blank before a sibling reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("\n")),
        "one blank before a sibling"
    );
    assert_eq!(doc.get("j"), Some(&int("1")), "the sibling stands");
    let doc = parse_yaml("k: |+\n\n\nj: 1\n").expect("two blanks before a sibling read");
    assert_eq!(
        doc.get("k"),
        Some(&text("\n\n")),
        "two blanks before a sibling"
    );
    let doc = parse_yaml("k: >+\n\nj: 1\n").expect("the folded spelling reads");
    assert_eq!(doc.get("k"), Some(&text("\n")), "the folded spelling");
    let doc = parse_yaml("k: |+\n    \nj: 1\n").expect("the wide blank form reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("\n")),
        "the wide blank before a sibling"
    );
    let doc = parse_yaml("k: |+\n\nj: 1").expect("the sibling without a trailing break reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("\n")),
        "the sibling without a trailing break"
    );
}

#[test]
fn test_a_contentless_keep_at_the_end_and_at_the_root_and_in_a_sequence_keeps_its_breaks() {
    // The rider at the document's end, at the
    // document root, and in a sequence, under
    // S40-4.
    let doc = parse_yaml("k: |+\n\n").expect("one blank before the end reads");
    assert_eq!(doc.get("k"), Some(&text("\n")), "one blank before the end");
    let doc = parse_yaml("k: |+\n\n\n").expect("two blanks before the end read");
    assert_eq!(
        doc.get("k"),
        Some(&text("\n\n")),
        "two blanks before the end"
    );
    let doc = parse_yaml("|+\n\n").expect("the root form with one blank reads");
    assert_eq!(doc, text("\n"), "the root form with one blank");
    let doc = parse_yaml("|+\n\n\n").expect("the root form with two blanks reads");
    assert_eq!(doc, text("\n\n"), "the root form with two blanks");
    let doc = parse_yaml("- |+\n\n- 1\n").expect("the sequence form reads");
    assert_eq!(
        doc,
        Value::List(vec![text("\n"), int("1")]),
        "the sequence form"
    );
    let doc = parse_yaml("- |+\n\n\n- 2\n").expect("the sequence form with two blanks reads");
    assert_eq!(
        doc,
        Value::List(vec![text("\n\n"), int("2")]),
        "the sequence form with two blanks"
    );
}

#[test]
fn test_a_contentless_keep_on_the_digit_route_and_the_bare_header_route_keeps_its_breaks() {
    // The rider on the digit route, whose gathered
    // blanks meet the assembly's return by the path
    // they already take, on the bare header route,
    // whose blanks stand discarded at the
    // determination's exit as well as at the
    // assembly, and in CRLF form, under S40-4.
    let doc = parse_yaml("k: |2+\n\n\nj: 1\n").expect("the digit route reads");
    assert_eq!(doc.get("k"), Some(&text("\n\n")), "the digit route");
    let doc = parse_yaml("k:\n  |+\n\n\nj: 1\n").expect("the bare header route reads");
    assert_eq!(doc.get("k"), Some(&text("\n\n")), "the bare header route");
    let doc = parse_yaml("k: |+\r\n\r\nj: 1\r\n").expect("the CRLF form reads");
    assert_eq!(doc.get("k"), Some(&text("\n")), "the CRLF form");
}

#[test]
fn test_the_digit_route_and_the_deeper_content_route_read_as_they_read() {
    // Guard. The digit determination stands
    // anchored on the enclosing structure on this
    // route as on every route, and a content line
    // standing deeper than the header line reads,
    // and the headers standing on carrying lines
    // read, each standing at the head before this
    // slice, under S40-3.
    let doc = parse_yaml("k:\n  |2\n  x\n").expect("the digit at two reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the digit at two");
    let doc = parse_yaml("k:\n  |1\n x\n").expect("the digit at one reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the digit at one");
    let doc = parse_yaml("k:\n  |\n    x\n").expect("the deeper content reads under a key");
    assert_eq!(
        doc.get("k"),
        Some(&text("x\n")),
        "the deeper content under a key"
    );
    let doc = parse_yaml("- k:\n    |\n      x\n")
        .expect("the deeper content reads in a sequence entry's mapping");
    assert_eq!(
        doc,
        Value::List(vec![Value::Map(vec![(text("k"), text("x\n"))])]),
        "the deeper content in a sequence entry's mapping"
    );
    let doc = parse_yaml("a:\n  - |\n    x\n").expect("the header on a dash line reads");
    assert_eq!(
        doc.get("a"),
        Some(&Value::List(vec![text("x\n")])),
        "the header on a dash line at a deeper indentation"
    );
    let doc = parse_yaml("k: |\n  x\n").expect("the header on the key line reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("x\n")),
        "the header on the key line"
    );
    let doc = parse_yaml("? k\n: |\n  x\n").expect("the header on the value line reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("x\n")),
        "the header on an explicit entry's value line"
    );
    let doc = parse_yaml("--- |\n  x\n").expect("the header on the marker line reads");
    assert_eq!(doc, text("x\n"), "the header on the document marker line");
    let doc = parse_yaml("|\n  x\n").expect("the root header with deeper content reads");
    assert_eq!(doc, text("x\n"), "the root header with deeper content");
}

#[test]
fn test_an_empty_bare_header_and_content_at_the_structures_indentation_stand() {
    // Guard. A bare header holding no content at
    // all reads empty, and a first content line
    // standing at the enclosing structure's own
    // indentation falls as it falls today, the
    // repair's basis being that indentation itself,
    // each wording asserted exactly, under S40-3.
    let doc = parse_yaml("k:\n  |\nj: 1\n").expect("the empty bare header reads");
    assert_eq!(doc.get("k"), Some(&text("")), "the empty bare header");
    assert_eq!(
        doc.get("j"),
        Some(&int("1")),
        "the sibling after the empty header"
    );
    let doc = parse_yaml("k:\n  |\n").expect("the bare header at the end reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("")),
        "the bare header at the document's end"
    );
    let err = parse_yaml("k:\n  |\nx\n").unwrap_err();
    assert_eq!(
        err, NO_COLON,
        "the content at the structure's indentation refuses in the colon words"
    );
    let err = parse_yaml("|\nx\n").unwrap_err();
    assert_eq!(
        err, DOCUMENT_END,
        "the root header whose content stands at column zero refuses in the document end words"
    );
}

#[test]
fn test_the_wide_blank_and_tabbed_compositions_stand_on_the_bare_header_route() {
    // Guard. The measures of S38-2 and S31-3 stand
    // in their order behind the basis. A bare
    // header with a wide blank standing before its
    // content refuses in the deeper line words, as
    // its key line control refuses today, and a
    // tabbed line standing behind a wide blank
    // refuses in the standing tab words, each
    // wording asserted exactly and each standing at
    // the head before this slice, under S40-3.
    let err = parse_yaml("k:\n  |\n      \n  x\n").unwrap_err();
    assert_eq!(err, DEEPER, "the wide blank on the bare header route");
    let err = parse_yaml("k: |\n      \n  x\n").unwrap_err();
    assert_eq!(err, DEEPER, "the wide blank on the key line route");
    let err = parse_yaml("k:\n  |\n      \n  \tx\n").unwrap_err();
    assert_eq!(err, TAB, "the tabbed line behind a wide blank");
}

#[test]
fn test_a_line_the_skip_would_pass_over_in_silence_refuses_under_a_keep_header() {
    // Guard. A line of the silenced class standing
    // behind a blank under a keep header refuses
    // in the deeper line words under slice 38's
    // amendments, the determination's standing
    // refusal standing ahead of the rider's
    // carrying at the exit the repair touches, the
    // wording asserted exactly, under S40-3.
    let err = parse_yaml("k: |+\n \n\u{a0}\nj: 1\n").unwrap_err();
    assert_eq!(err, DEEPER, "the silenced line under a keep header");
}

#[test]
fn test_the_riders_bounds_read_as_they_read() {
    // Guard. The rider's bounds, each standing at
    // the head before this slice, under S40-5.
    // Clip chomping and strip chomping over the
    // same blanks read empty, keep chomping with
    // no blank line reads empty, a content bearing
    // scalar under keep chomping reads with its
    // trailing breaks kept, a comment shaped line
    // after a header stands as content, and a wide
    // blank under a digit header composes as
    // content with its excess standing in the
    // value, that shape never reaching the
    // assembly's empty return.
    let doc = parse_yaml("k: |\n\n\nj: 1\n").expect("the clip form reads");
    assert_eq!(doc.get("k"), Some(&text("")), "clip over the same blanks");
    let doc = parse_yaml("k: |-\n\n\nj: 1\n").expect("the strip form reads");
    assert_eq!(doc.get("k"), Some(&text("")), "strip over the same blanks");
    let doc = parse_yaml("k: |+\nj: 1\n").expect("the keep form with no blank reads");
    assert_eq!(doc.get("k"), Some(&text("")), "keep with no blank line");
    let doc = parse_yaml("k: |+\n  x\n\n\nj: 1\n").expect("the content bearing keep reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("x\n\n\n")),
        "the content bearing keep with its trailing breaks"
    );
    let doc = parse_yaml("k: |+\n  # c\nj: 1\n").expect("the comment line as content reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("# c\n")),
        "the comment shaped line standing as content"
    );
    let doc = parse_yaml("k: |1+\n    \nj: 1\n").expect("the wide blank under a digit reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("   \n")),
        "the wide blank under a digit composing as content"
    );
}

#[test]
fn test_a_header_at_the_structures_own_indentation_is_not_taken_as_a_value() {
    // Guard. A header standing at the indentation
    // of the structure it would stand in is not
    // taken as a value by the value routes and
    // falls to be judged as structure, under a key
    // in the colon words and after a dash standing
    // alone in the document end words, each wording
    // asserted exactly and each standing at the
    // head before this slice, under S40-6.
    let err = parse_yaml("k:\n|\n x\n").unwrap_err();
    assert_eq!(err, NO_COLON, "the header at the key's own indentation");
    let err = parse_yaml("-\n|\n x\n").unwrap_err();
    assert_eq!(
        err, DOCUMENT_END,
        "the header at the sequence's own indentation"
    );
}

#[test]
fn test_the_unchanged_past_reads_as_it_read() {
    // Guard. An ordinary corpus of documents
    // carrying no shape of this slice reads as it
    // reads, and the committed example reports
    // regenerate byte identical, under S40-7. Each
    // standing stands at the head before this
    // slice.
    let doc = parse_yaml("a: 1\nb: two\n").expect("the plain mapping reads");
    assert_eq!(
        doc.get("a"),
        Some(&int("1")),
        "the plain mapping's first entry"
    );
    assert_eq!(
        doc.get("b"),
        Some(&text("two")),
        "the plain mapping's second entry"
    );
    let doc = parse_yaml("k: |\n  x\n").expect("the key line header reads");
    assert_eq!(doc.get("k"), Some(&text("x\n")), "the key line header");
    let doc = parse_yaml("- 1\n- 2\n").expect("the plain sequence reads");
    assert_eq!(
        doc,
        Value::List(vec![int("1"), int("2")]),
        "the plain sequence"
    );
    let doc = parse_yaml("{a: 1, b: [x, y]}\n").expect("the flow document reads");
    assert_eq!(
        doc.get("a"),
        Some(&int("1")),
        "the flow document's first entry"
    );
    assert_eq!(
        doc.get("b"),
        Some(&Value::List(vec![text("x"), text("y")])),
        "the flow document's second entry"
    );
    let doc = parse_yaml("k: |\n\nj: 1\n").expect("the contentless clip reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("")),
        "the contentless scalar under clip chomping"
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
