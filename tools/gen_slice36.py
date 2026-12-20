#!/usr/bin/env python3
"""Generate tests/conformance/slice36_cases.json.

Run from the repository root: python3 tools/gen_slice36.py

The slice 36 battery is recorded against PyYAML 6.0.1. Every case is a
shared standing, and that provenance stands stated here once rather
than case by case. A tabbed line carrying no content, a comment line
or a line of whitespace alone, reads exactly where a scalar reading
consumes it as its own, a block scalar's geometry taking it as a
content line or a quoted scalar's reading taking it as its own blank
line, and refuses everywhere else, in the standing words on the port's
side and as a scanner error on the arbiter's side. The battery carries
no reading the port holds alone and no refusal of the port alone. A
refusal case records python_error where PyYAML refuses the document,
and a reading case records the value PyYAML reads, in the port's
recorded encoding. The generator refuses to write the battery when a
case parts from the standing its name states.
"""

import json
import sys

import yaml

# (name, source obligation, document, refused by PyYAML)
CASES = [
    ("a_tabbed_blank_line_between_two_mapping_entries", "S36-2", "a: 1\n\t\nb: 2\n", True),
    ("a_tabbed_blank_line_behind_spaces_between_two_mapping_entries", "S36-2", "a: 1\n  \t\nb: 2\n", True),
    ("a_tabbed_blank_line_with_spaces_after_the_tab_between_two_mapping_entries", "S36-2", "a: 1\n\t  \nb: 2\n", True),
    ("a_tabbed_comment_line_between_two_mapping_entries", "S36-2", "a: 1\n\t# note\nb: 2\n", True),
    ("a_tabbed_blank_line_at_the_document_head", "S36-2", "\t\na: 1\n", True),
    ("a_tabbed_comment_line_at_the_document_head", "S36-2", "\t# note\na: 1\n", True),
    ("a_tabbed_blank_line_at_the_document_tail", "S36-2", "a: 1\n\t\n", True),
    ("a_tabbed_blank_line_between_a_key_and_its_nested_block", "S36-2", "a:\n\t\n  b: 1\n", True),
    ("a_tabbed_blank_line_inside_a_block_sequence", "S36-2", "- 1\n\t\n- 2\n", True),
    ("a_tabbed_blank_line_standing_deeper_than_the_entries_around_it", "S36-2", "a: 1\n    \t\nb: 2\n", True),
    ("a_document_carrying_only_a_tabbed_blank_line", "S36-2", "\t\n", True),
    ("a_tabbed_blank_line_inside_a_nested_mapping_under_a_sequence_entry", "S36-2", "- key:\n    a: 1\n\t\n    b: 2\n", True),
    ("a_tabbed_blank_line_after_a_literal_block", "S36-2", "a: |\n  x\n\t\nb: 2\n", True),
    ("a_tabbed_comment_line_after_a_literal_block", "S36-2", "a: |\n  x\n\t# note\nb: 2\n", True),
    ("a_tabbed_blank_line_after_a_folded_block", "S36-2", "a: >\n  x\n\t\nb: 2\n", True),
    ("a_tabbed_blank_line_after_a_block_standing_as_a_sequence_entry", "S36-2", "- |\n  x\n\t\n- 2\n", True),
    ("a_tabbed_blank_line_at_the_document_tail_after_a_block", "S36-2", "a: |\n  x\n\t\n", True),
    ("a_contentless_tabbed_line_after_a_block_whose_content_carries_a_tab", "S36-3", "a: |\n  one\n  \ttwo\n\t\nb: 2\n", True),
    ("a_tabbed_blank_line_in_a_plain_scalars_blank_run", "S36-3", "a: abc\n\t\n  def\n", True),
    ("a_tabbed_blank_line_behind_spaces_in_a_plain_scalars_blank_run", "S36-3", "a: abc\n  \t\n  def\n", True),
    ("a_tabbed_blank_line_after_a_plain_scalars_last_continuation_line", "S36-2", "a: abc\n  def\n\t\nb: 2\n", True),
    ("a_tabbed_comment_line_after_a_plain_scalar", "S36-2", "a: abc\n\t# note\nb: 2\n", True),
    ("a_blank_tabbed_line_in_a_flow_mapping", "S36-2", "a: {x: 1,\n\t\ny: 2}\n", True),
    ("a_tabbed_comment_line_in_a_flow_mapping", "S36-2", "a: {x: 1,\n\t# note\ny: 2}\n", True),
    ("a_blank_tabbed_line_in_a_flow_sequence", "S36-2", "a: [1,\n\t\n2]\n", True),
    ("a_tabbed_blank_line_on_the_line_after_a_flow_collection_closes", "S36-2", "a: [1, 2]\n\t\nb: 2\n", True),
    ("a_tabbed_blank_line_before_the_start_marker", "S36-2", "\t\n---\na: 1\n", True),
    ("a_tabbed_comment_line_before_the_start_marker", "S36-2", "\t# note\n---\na: 1\n", True),
    ("a_tabbed_blank_line_between_the_start_marker_and_the_content", "S36-2", "---\n\t\na: 1\n", True),
    ("a_tabbed_blank_line_after_the_end_marker", "S36-2", "a: 1\n...\n\t\n", True),
    ("a_tabbed_comment_line_after_the_end_marker", "S36-2", "a: 1\n...\n\t# note\n", True),
    ("a_tabbed_blank_line_between_a_directive_and_its_start_marker", "S36-2", "%YAML 1.2\n\t\n---\na: 1\n", True),
    ("a_tabbed_blank_line_after_a_root_quoted_scalar", "S36-2", "'abc'\n\t\n", True),
    ("a_tabbed_blank_line_in_a_crlf_document", "S36-2", "a: 1\r\n\t\r\nb: 2\r\n", True),
    ("a_tabbed_blank_piece_after_a_wide_line_separator_at_the_structural_level", "S36-2", "a: 1\u2028\t\nb: 2\n", True),
    ("a_tabbed_blank_piece_after_a_single_quoted_scalars_closing_quote", "S36-2", "a: 'abc'\u2028\t\nb: 2\n", True),
    ("a_tabbed_blank_piece_after_a_double_quoted_scalars_closing_quote", "S36-2", "a: \"abc\"\u2028\t\nb: 2\n", True),
    ("a_tabbed_blank_piece_after_a_quoted_scalar_across_a_paragraph_separator", "S36-2", "a: 'abc'\u2029\t\nb: 2\n", True),
    ("a_tabbed_piece_with_spaces_after_the_tab_after_a_quoted_scalar", "S36-2", "a: 'abc'\u2028\t  \nb: 2\n", True),
    ("a_tabbed_comment_piece_after_a_quoted_scalar", "S36-2", "a: 'abc'\u2028\t# x\nb: 2\n", True),
    ("a_tabbed_blank_piece_after_a_root_quoted_scalar", "S36-2", "'abc'\u2028\t\n", True),
    ("a_tabbed_blank_piece_after_a_quoted_scalar_standing_as_a_sequence_entry", "S36-2", "- 'abc'\u2028\t\n- 2\n", True),
    ("a_tabbed_blank_piece_after_a_quoted_key", "S36-2", "'abc'\u2028\t\n: 1\n", True),
    ("a_contentless_tabbed_line_continuing_a_plain_scalar_in_a_flow_sequence", "S36-2", "a: [abc\n\t\n  def]\n", True),
    ("a_contentless_tabbed_line_continuing_a_plain_scalar_in_a_flow_mapping", "S36-2", "a: {k: abc\n\t\n  def}\n", True),
    ("a_contentless_tabbed_line_behind_spaces_continuing_a_plain_scalar_in_a_flow_sequence", "S36-2", "a: [abc\n  \t\n  def]\n", True),
    ("a_tabbed_comment_line_continuing_a_plain_scalar_in_a_flow_sequence", "S36-2", "a: [abc\n\t# note\n  def]\n", True),
    ("a_contentless_tabbed_line_continuing_a_plain_scalar_in_a_nested_flow_sequence", "S36-2", "a: [[abc\n\t\n  def]]\n", True),
    ("a_contentless_tabbed_line_continuing_a_plain_scalar_before_a_flow_close", "S36-2", "a: [abc\n\t\n]\n", True),
    ("a_contentless_tabbed_line_continuing_a_plain_scalar_in_a_root_flow_sequence", "S36-2", "[abc\n\t\ndef]\n", True),
    ("a_tabbed_blank_piece_after_a_wide_break_continuing_a_plain_scalar_in_a_flow_sequence", "S36-2", "a: [abc\u2028\t\n, 2]\n", True),
    ("a_tab_only_line_inside_a_literal_blocks_span", "S36-3", "a: |\n  x\n\t\n  y\n", True),
    ("a_spaces_and_tab_line_falling_short_of_the_block_indentation", "S36-3", "a: |\n    x\n  \t\n    y\n", True),
    ("a_tabbed_blank_line_before_a_blocks_first_content_line", "S36-3", "a: |\n\t\n  x\n", True),
    ("a_tabbed_blank_line_before_a_blocks_first_content_line_under_an_indicator", "S36-3", "a: |2\n\t\n  x\n", True),
    ("a_tabbed_comment_line_between_a_plain_scalars_continuation_lines", "S36-3", "a: abc\n\t# note\n  def\n", True),
    ("a_tabbed_content_line_at_the_structural_level", "S36-4", "a: 1\n\tb: 2\n", True),
    ("a_spaces_and_tab_line_composing_as_block_content", "S36-4", "a: |\n  echo hi\n  \techo bye\n", False),
    ("a_tabbed_comment_shaped_line_inside_a_blocks_extent", "S36-4", "a: |\n  x\n  \t# not a comment\n", False),
    ("a_spaces_and_tab_line_after_the_content_whose_spaces_reach_the_block_indentation", "S36-4", "a: |\n  x\n  \t\n", False),
    ("a_spaces_and_tab_line_before_the_first_content_line_whose_spaces_reach", "S36-4", "a: |\n  \t\n  x\n", False),
    ("a_spaces_and_tab_line_among_the_content_whose_spaces_exceed_the_block_indentation", "S36-4", "a: |\n  x\n    \t y\n  z\n", False),
    ("a_blank_tabbed_line_inside_a_single_quoted_scalar", "S36-4", "a: 'abc\n\t\n  def'\n", False),
    ("a_blank_tabbed_line_inside_a_double_quoted_scalar", "S36-4", "a: \"abc\n\t\n  def\"\n", False),
    ("a_blank_tabbed_line_behind_spaces_inside_a_quoted_scalar", "S36-4", "a: 'abc\n  \t\n  def'\n", False),
    ("a_tabbed_comment_shaped_line_inside_a_quoted_scalar", "S36-4", "a: 'abc\n\t# x\n  def'\n", False),
    ("a_blank_tabbed_line_inside_a_quoted_scalar_standing_open_in_a_flow_collection", "S36-4", "{k: 'abc\n\t\n  def'}\n", False),
    ("a_tabbed_blank_line_after_a_wide_break_inside_a_quoted_scalar", "S36-4", "a: 'abc\u2028\t\n  def'\n", False),
    ("an_untabbed_blank_line_between_two_mapping_entries", "S36-6", "a: 1\n\nb: 2\n", False),
]


def encode(value):
    """The port's recorded encoding of a value, as tests carry it."""
    if value is None:
        return {"t": "null"}
    if isinstance(value, bool):
        return {"t": "bool", "v": value}
    if isinstance(value, int):
        return {"t": "int", "v": str(value)}
    if isinstance(value, str):
        return {"t": "text", "v": value}
    if isinstance(value, list):
        return {"t": "list", "v": [encode(item) for item in value]}
    if isinstance(value, dict):
        return {
            "t": "map",
            "v": [[encode(key), encode(item)] for key, item in value.items()],
        }
    raise ValueError(f"no recorded encoding for {type(value)}")


def main() -> int:
    out = []
    for name, source, doc, refusal in CASES:
        try:
            value = yaml.safe_load(doc)
        except yaml.YAMLError:
            value = None
            python_error = True
        else:
            python_error = False
        if python_error != refusal:
            print(f"case {name} parts from its stated standing", file=sys.stderr)
            return 1
        case = {
            "input": doc,
            "kind": "contentless_tab",
            "name": name,
            "source": source,
        }
        if python_error:
            case["python_error"] = "PyYAML refuses the document"
        else:
            case["expected_value"] = encode(value)
        out.append(case)
    payload = {
        "cases": out,
        "generated_by": "tools/gen_slice36.py against PyYAML 6.0.1, every case a shared standing",
    }
    with open("tests/conformance/slice36_cases.json", "w", encoding="utf-8") as fh:
        json.dump(payload, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(f"wrote {len(out)} cases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
