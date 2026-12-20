//! The slice 38 pins the contract names: the block
//! scalar determination raised to the greater of the
//! first content line's indentation and the widest
//! blank line standing before it, the excluded line
//! falling to the enclosing structure's own refusal,
//! the tabbed standings of slices 31 and 36 unmoved,
//! and the first line falls short family stated as
//! ground with its geometry words pinned as a guard.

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
fn test_a_blank_line_wider_than_the_first_content_line_refuses() {
    // A blank line of six standing before a first
    // content line at two, under a key. The arbiter
    // refuses the document, and the port reads the
    // scalar at the first content line's own
    // indentation before this slice, under S38-2.
    let err = parse_yaml("k: |\n      \n  x\n").unwrap_err();
    assert_eq!(err, DEEPER, "the excluded line falls to the mapping");
    // Two content lines standing after the blank
    // part the same way, the first of them excluded.
    assert!(parse_yaml("k: |\n      \n  x\n  y\n").is_err());
    // A first content line at one stands excluded
    // against the same blank.
    assert!(parse_yaml("k: |\n      \n x\n").is_err());
}

#[test]
fn test_the_excluded_line_refuses_in_the_enclosing_structures_own_words() {
    // The excluded line refuses as the structure
    // around the header refuses a line standing
    // deeper than itself, in that structure's own
    // standing words and no new wording, under
    // S38-2.
    let err = parse_yaml("- |\n      \n  x\n").unwrap_err();
    assert_eq!(err, DEEPER, "the sequence form refuses in the deeper words");
    let err = parse_yaml("a:\n  k: |\n        \n    x\n").unwrap_err();
    assert_eq!(err, DEEPER, "the nested form refuses in the deeper words");
    let err = parse_yaml("- |\n      \n  - x\n").unwrap_err();
    assert_eq!(
        err, DEEPER,
        "the excluded line spelled as a sequence entry refuses the same way"
    );
    let err = parse_yaml("- |\n      \n  x: 1\n").unwrap_err();
    assert_eq!(
        err, DEEPER,
        "the excluded line spelled as a mapping entry in a sequence refuses the same way"
    );
    let err = parse_yaml("|\n      \n  x\n").unwrap_err();
    assert_eq!(
        err, DOCUMENT_END,
        "the root form refuses in the document end words"
    );
    let err = parse_yaml("|\n      \n  x: 1\n").unwrap_err();
    assert_eq!(
        err, DOCUMENT_END,
        "the excluded line spelled as a mapping at the root refuses the same way"
    );
}

#[test]
fn test_a_blank_line_wider_than_the_first_content_line_of_a_folded_block_refuses() {
    // The raised determination holds in a folded
    // block as in a literal one, under S38-2.
    let err = parse_yaml("k: >\n      \n  x\n").unwrap_err();
    assert_eq!(err, DEEPER, "the folded form refuses in the deeper words");
}

#[test]
fn test_the_widest_of_several_blank_lines_governs() {
    // The measure is a maximum over the blank lines
    // standing before the first content line, not
    // the nearest blank, under S38-2. A blank of six
    // excludes a first content line at two whichever
    // side of a blank of one it stands.
    assert!(parse_yaml("k: |\n \n      \n  x\n").is_err());
    assert!(parse_yaml("k: |\n      \n \n  x\n").is_err());
}

#[test]
fn test_chomping_marks_do_not_save_an_excluded_line() {
    // The exclusion stands under every chomping
    // S19-3 states and at the document's end without
    // a trailing break, under S38-2.
    assert!(parse_yaml("k: |-\n      \n  x\n").is_err());
    assert!(parse_yaml("k: |+\n      \n  x\n").is_err());
    assert!(parse_yaml("k: |\n      \n  x").is_err());
}

#[test]
fn test_a_wide_blank_before_the_second_of_two_block_scalars_refuses_there() {
    // The determination stands per scalar, line by
    // line, under S38-2. A wide blank before the
    // second of two block scalars excludes its first
    // content line, and a wide blank before the
    // first excludes there in its turn.
    assert!(parse_yaml("a: |\n  x\nb: |\n      \n  y\n").is_err());
    assert!(parse_yaml("a: |\n      \n  x\nb: 2\n").is_err());
}

#[test]
fn test_the_raised_determination_holds_in_crlf_form() {
    // The determination reads the lines the scan
    // cuts, and the CRLF form of the shape refuses
    // as the plain form does, under S38-2.
    assert!(parse_yaml("k: |\r\n      \r\n  x\r\n").is_err());
}

#[test]
fn test_a_blank_line_no_wider_than_the_first_content_line_reads() {
    // Guard. A blank line narrower than the first
    // content line reads, and one at equal width
    // reads, and a first content line deeper than
    // the blank governs, the line's own run standing
    // in the measure, under S38-3. Each document
    // reads at the head before this slice.
    for doc in [
        "k: |\n \n  x\n",
        "k: |\n  \n  x\n",
        "k: |\n\n  x\n",
        "k: |\n      \n        x\n",
        "k: |\n      \n      x\n",
        "k: |\n \n      x\n",
    ] {
        let doc = parse_yaml(doc).expect("the document reads");
        assert_eq!(
            doc.get("k"),
            Some(&text("\nx\n")),
            "the scalar reads with its leading break standing"
        );
    }
}

#[test]
fn test_a_digit_fixes_the_determination_against_any_blank_line() {
    // Guard. A digit in the header fixes the block
    // indentation against any blank width, and the
    // blank's excess composes as content under it,
    // under S38-6. Each document reads at the head
    // before this slice.
    let doc = parse_yaml("k: |2\n      \n  x\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("    \nx\n")));
    let doc = parse_yaml("k: |2\n \n  x\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("\nx\n")));
    let doc = parse_yaml("k: |4\n      \n    x\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("  \nx\n")));
}

#[test]
fn test_a_wide_blank_before_a_block_with_no_content_line_reads() {
    // Guard. A block holding no content line at all
    // reads as it reads today at every blank width,
    // the wide blank before it raising nothing,
    // under S38-3. Each document reads at the head
    // before this slice.
    for doc in [
        "k: |\n      \nj: 1\n",
        "k: |-\n      \nj: 1\n",
        "k: >\n      \nj: 1\n",
    ] {
        let doc = parse_yaml(doc).expect("the document reads");
        assert_eq!(doc.get("k"), Some(&text("")), "the scalar stands empty");
        assert_eq!(doc.get("j"), Some(&int("1")), "the next entry stands");
    }
    let doc = parse_yaml("- |\n      \n- x\n").expect("the document reads");
    assert_eq!(
        doc,
        Value::List(vec![text(""), text("x")]),
        "a scalar left empty before a sequence's next entry reads the same way"
    );
}

#[test]
fn test_the_tabbed_first_content_line_still_judges_against_the_blank_lines() {
    // Guard. The judgement of S31-3 stands ahead of
    // the raised determination and keeps its words
    // and its order, under S38-4. A tabbed first
    // content line falling short of the widest blank
    // refuses in the tab words, and one matching the
    // blank count reads. Each standing stands at the
    // head before this slice.
    let err = parse_yaml("k: |\n      \n  \tx\n").unwrap_err();
    assert_eq!(err, TAB, "the S31-3 form refuses in the tab words");
    let err = parse_yaml("k: |\n      \n   \t\n  x\n").unwrap_err();
    assert_eq!(
        err, TAB,
        "a wide blank before a tabbed contentless line refuses the same way"
    );
    let doc = parse_yaml("k: |\n      \n      \tx\n").expect("the document reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("\n\tx\n")),
        "a tabbed content line whose spaces equal the widest blank reads"
    );
}

#[test]
fn test_a_tabbed_line_taken_up_as_the_first_content_line_stands() {
    // Guard. A tabbed line the determination takes
    // up as the first content line stands as the
    // first content line stands, composing with the
    // tab in its value, in the plain form and the
    // comment shaped form, under S38-4. Each
    // document reads at the head before this slice.
    let doc = parse_yaml("k: |\n \t\n  x\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("\t\n x\n")));
    let doc = parse_yaml("k: |\n  \t\n  x\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("\t\nx\n")));
    let doc = parse_yaml("k: |\n \t# c\n  x\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("\t# c\n x\n")));
}

#[test]
fn test_the_first_line_falls_short_family_refuses_in_the_geometry_words() {
    // Guard, standing as one. The first line falls
    // short family of S38-5 refuses in the geometry
    // words at the head before this slice and after
    // it, on no outcome and no wording does this pin
    // discriminate, and its worth is that the
    // family's words stand pinned against a later
    // repair moving them by accident. The slice 36
    // red team's shape stands in the family, a
    // spaces and tab line taken up by the
    // determination and never skipped, so the words
    // move of S36-3 never reaches it.
    let err = parse_yaml("k: |\n   \t\n  x\n").unwrap_err();
    assert_eq!(
        err, DEEPER,
        "the recorded shape refuses in the deeper words"
    );
    let err = parse_yaml("k: >\n   \t\n  x\n").unwrap_err();
    assert_eq!(err, DEEPER, "the folded form refuses the same way");
    let err = parse_yaml("- |\n   \t\n  x\n").unwrap_err();
    assert_eq!(err, DEEPER, "the sequence entry form refuses the same way");
    let err = parse_yaml("k: |\n   \t# c\n  x\n").unwrap_err();
    assert_eq!(
        err, DEEPER,
        "the tabbed comment shaped form refuses the same way"
    );
    let err = parse_yaml("|\n   \t\n  x\n").unwrap_err();
    assert_eq!(
        err, DOCUMENT_END,
        "the root form refuses in the document end words"
    );
    let err = parse_yaml("k: |\n    x\n  y\n").unwrap_err();
    assert_eq!(
        err, DEEPER,
        "the untabbed later line form refuses the same way"
    );
}

#[test]
fn test_an_excluded_line_of_whitespace_beyond_the_space_refuses_in_the_deeper_words() {
    // Amendment the first. A first content line
    // whose whole text is a no break space falls
    // short of a wider blank line before it, and
    // the structural skip would pass over it in
    // silence where the arbiter refuses the
    // document, so it refuses at the determination
    // in the deeper line words, in a mapping and
    // in a sequence and at the root alike. On the
    // head before the amendment each excluded form
    // reads with the scalar empty.
    for doc in [
        "k: |\n      \n  \u{a0}\nj: 1\n",
        "k: |\n      \n  \u{a0}\n",
        "|\n      \n  \u{a0}\n",
        "a:\n  k: |\n        \n   \u{a0}\n",
        "- |\n      \n  \u{a0}\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert_eq!(err, DEEPER, "the class refuses in the deeper words");
    }
    // Standing where no blank line exceeds it the
    // line is not excluded and composes as content,
    // as it composed before this slice.
    let doc = parse_yaml("k: |\n  \u{a0}\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("\u{a0}\n")));
    let doc = parse_yaml("k: |\n \n  \u{a0}\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("\n\u{a0}\n")));
}

#[test]
fn test_blank_lines_standing_before_structure_read_as_they_read() {
    // Guard. The structural skip stands width blind
    // in both readers, and blank lines standing
    // before structure read as they read, under
    // S38-6, and the committed example reports
    // regenerate byte identical, under S38-7. Each
    // standing stands at the head before this slice.
    let doc = parse_yaml("k:\n      \n  x: 1\n").expect("the document reads");
    assert_eq!(
        doc.get("k"),
        Some(&Value::Map(vec![(text("x"), int("1"))])),
        "a wide blank before a nested mapping's first entry reads"
    );
    let doc = parse_yaml("k:\n      \n  - 1\n").expect("the document reads");
    assert_eq!(
        doc.get("k"),
        Some(&Value::List(vec![int("1")])),
        "a wide blank before a sequence's first entry reads"
    );
    let doc = parse_yaml("k:\n      \n  plain\n").expect("the document reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("plain")),
        "a wide blank before a plain scalar value reads"
    );
    let doc = parse_yaml("      \n  a: 1\n").expect("the document reads");
    assert_eq!(
        doc.get("a"),
        Some(&int("1")),
        "a wide blank before a root block's first line reads"
    );
    let doc = parse_yaml("k:\n      # c\n  x: 1\n").expect("the document reads");
    assert_eq!(
        doc.get("k"),
        Some(&Value::Map(vec![(text("x"), int("1"))])),
        "a comment line wider than what follows reads the same way"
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
fn test_a_line_the_skip_would_pass_over_in_silence_refuses_at_or_behind_the_header() {
    // Amendment the second. A first content line
    // of the silence class standing at or behind
    // the header line's indentation ends the
    // scalar before the exclusion arm is reached,
    // and where it falls short of the widest blank
    // line standing before it the structural skip
    // would cross it in silence, so it refuses at
    // the determination in the deeper line words.
    // On the head before this amendment each form
    // reads with the scalar empty and the line
    // vanished entire.
    for doc in [
        "k: |\n      \n\u{a0}\nj: 1\n",
        "|\n      \n\u{a0}\n",
        "- |\n      \n\u{a0}\n- b\n",
        "a:\n  k: |\n        \n  \u{a0}\nj: 1\n",
        "a:\n  k: |\n        \n  \u{a0}\n  j: 1\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert_eq!(err, DEEPER, "the class refuses in the deeper words");
    }
}

#[test]
fn test_a_line_the_skip_would_pass_over_in_silence_refuses_behind_a_hash() {
    // Amendment the second. The skip sets a line
    // aside not only where its text trims to
    // nothing but also where its trimmed text
    // opens with a hash, and a first content line
    // whose hash stands behind whitespace beyond
    // the space is content in the arbiter's
    // reading, the hash opening no comment there,
    // so where the determination leaves such a
    // line within the shape of S38-2 it refuses at
    // the determination in the deeper line words,
    // in the exclusion interval and at column zero
    // alike. On the head before this amendment
    // each form reads with the scalar empty.
    for doc in [
        "k: |\n      \n  \u{a0}# c\nj: 1\n",
        "- |\n      \n  \u{a0}# c\n- b\n",
        "k: |\n      \n  \u{a0} # c\nj: 1\n",
        "k: |\n      \n  \u{2003}# c\nj: 1\n",
        "k: |\n      \n\u{a0}# c\nj: 1\n",
    ] {
        let err = parse_yaml(doc).unwrap_err();
        assert_eq!(err, DEEPER, "the class refuses in the deeper words");
    }
}

#[test]
fn test_a_plain_comment_line_reads_and_a_line_of_the_class_standing_as_content_reads() {
    // Guard. A comment line spelled in plain
    // characters is the skip's own ground in both
    // readers, and one the determination excludes
    // reads with the scalar empty and the next
    // entry standing, in the exclusion interval
    // and at column zero alike, and one carrying
    // the class's character after its hash reads
    // the same way, the character standing inside
    // the comment's own text. A line of the class
    // standing where no blank line exceeds it is
    // not excluded and composes as content, its
    // hash standing in the value. Each document
    // reads at the head before this amendment.
    let doc = parse_yaml("k: |\n      \n  # c\nj: 1\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("")), "the scalar stands empty");
    assert_eq!(doc.get("j"), Some(&int("1")), "the next entry stands");
    let doc = parse_yaml("k: |\n      \n# c\nj: 1\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("")), "the scalar stands empty");
    assert_eq!(doc.get("j"), Some(&int("1")), "the next entry stands");
    let doc = parse_yaml("k: |\n      \n  # c\u{a0}\nj: 1\n").expect("the document reads");
    assert_eq!(doc.get("k"), Some(&text("")), "the scalar stands empty");
    assert_eq!(doc.get("j"), Some(&int("1")), "the next entry stands");
    let doc = parse_yaml("k: |\n  \u{a0}# c\n").expect("the document reads");
    assert_eq!(
        doc.get("k"),
        Some(&text("\u{a0}# c\n")),
        "the class line composes as content where nothing falls short"
    );
}
