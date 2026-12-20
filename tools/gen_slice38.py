#!/usr/bin/env python3
"""Generate tests/conformance/slice38_cases.json.

Run from the repository root: python3 tools/gen_slice38.py

The slice 38 battery is recorded against PyYAML 6.0.1. Every case is
a shared standing, and that provenance stands stated here once
rather than case by case. A reading case records the value PyYAML
reads, in the port's recorded encoding. A refusal case records
python_error where PyYAML refuses the document. The battery carries
no case whose standing is the port's alone in either direction. The
one standing of the slice that stands in no case is the contentless
block scalar under keep chomping, which reads empty in the port
where the arbiter keeps the leading breaks at any blank width
alike, being neither a shared reading nor a shared refusal nor a
refusal of the port alone, and it stands in the contract's prose
alone under S38-6. The generator refuses to write the battery when
a case parts from the standing its name states.
"""

import datetime
import json
import sys

import yaml

# (name, source obligation, document, standing)
# The standing is False for a reading and True for a refusal
# PyYAML shares.
CASES = [
    ("a_blank_line_narrower_than_the_first_content_line_reads", "S38-3", "k: |\n \n  x\n", False),
    ("a_blank_line_at_the_first_content_lines_width_reads", "S38-3", "k: |\n  \n  x\n", False),
    ("an_empty_blank_line_before_the_first_content_line_reads", "S38-3", "k: |\n\n  x\n", False),
    ("a_wide_blank_before_a_block_with_no_content_line_reads", "S38-3", "k: |\n      \nj: 1\n", False),
    ("a_first_content_line_deeper_than_a_wide_blank_governs", "S38-3", "k: |\n      \n        x\n", False),
    ("a_first_content_line_at_a_wide_blanks_width_reads", "S38-3", "k: |\n      \n      x\n", False),
    ("the_blank_measure_standing_in_the_content_lines_own_run_reads", "S38-3", "k: |\n \n      x\n", False),
    ("a_wide_blank_before_a_stripped_block_with_no_content_line_reads", "S38-3", "k: |-\n      \nj: 1\n", False),
    ("a_wide_blank_before_a_folded_block_with_no_content_line_reads", "S38-3", "k: >\n      \nj: 1\n", False),
    ("a_scalar_left_empty_before_a_sequences_next_entry_reads", "S38-3", "- |\n      \n- x\n", False),
    ("a_digit_reads_a_wider_blanks_excess_as_content", "S38-6", "k: |2\n      \n  x\n", False),
    ("a_digit_reads_past_a_narrower_blank", "S38-6", "k: |2\n \n  x\n", False),
    ("a_digit_of_four_reads_a_wider_blanks_excess_as_content", "S38-6", "k: |4\n      \n    x\n", False),
    ("a_tabbed_line_with_fewer_spaces_than_the_content_reads", "S38-4", "k: |\n \t\n  x\n", False),
    ("a_tabbed_line_with_spaces_matching_the_content_reads", "S38-4", "k: |\n  \t\n  x\n", False),
    ("a_tabbed_comment_shaped_line_taken_up_as_content_reads", "S38-4", "k: |\n \t# c\n  x\n", False),
    ("a_tabbed_content_line_at_the_widest_blank_reads", "S38-4", "k: |\n      \n      \tx\n", False),
    ("a_tabbed_content_line_matching_a_blank_reads", "S38-4", "k: |\n  \n  \tx\n", False),
    ("a_wide_blank_before_a_nested_mappings_first_entry_reads", "S38-6", "k:\n      \n  x: 1\n", False),
    ("a_wide_blank_before_a_plain_scalar_value_reads", "S38-6", "k:\n      \n  plain\n", False),
    ("a_blank_line_wider_than_the_first_content_line_refuses", "S38-2", "k: |\n      \n  x\n", True),
    ("a_wide_blank_before_a_deeper_first_content_line_refuses", "S38-2", "k: |\n      \n    x\n", True),
    ("the_widest_blank_standing_last_governs", "S38-2", "k: |\n \n      \n  x\n", True),
    ("the_widest_blank_standing_first_governs", "S38-2", "k: |\n      \n \n  x\n", True),
    ("a_blank_line_wider_than_a_folded_blocks_first_content_line_refuses", "S38-2", "k: >\n      \n  x\n", True),
    ("a_blank_line_wider_than_a_root_blocks_first_content_line_refuses", "S38-2", "|\n      \n  x\n", True),
    ("a_blank_line_wider_than_a_sequence_entrys_first_content_line_refuses", "S38-2", "- |\n      \n  x\n", True),
    ("a_blank_line_wider_than_a_nested_blocks_first_content_line_refuses", "S38-2", "a:\n  k: |\n        \n    x\n", True),
    ("a_wide_blank_under_strip_chomping_refuses", "S38-2", "k: |-\n      \n  x\n", True),
    ("a_wide_blank_under_keep_chomping_refuses", "S38-2", "k: |+\n      \n  x\n", True),
    ("a_wide_blank_before_two_content_lines_refuses", "S38-2", "k: |\n      \n  x\n  y\n", True),
    ("a_wide_blank_before_a_minimal_first_content_line_refuses", "S38-2", "k: |\n      \n x\n", True),
    ("a_wide_blank_before_the_first_of_two_sequence_scalars_refuses", "S38-2", "- |\n        \n    x\n- |\n  y\n", True),
    ("an_excluded_line_spelled_as_a_sequence_entry_refuses", "S38-2", "- |\n      \n  - x\n", True),
    ("an_excluded_line_with_a_sibling_entry_after_it_refuses", "S38-2", "a:\n  k: |\n        \n    x\n  j: 1\n", True),
    ("an_excluded_line_spelled_as_a_mapping_at_the_root_refuses", "S38-2", "|\n      \n  x: 1\n", True),
    ("a_wide_blank_under_a_deeply_indented_header_refuses", "S38-2", "a:\n    k: |\n          \n     x\n", True),
    ("a_wide_blank_in_crlf_form_refuses", "S38-2", "k: |\r\n      \r\n  x\r\n", True),
    ("a_wide_blank_before_the_second_of_two_block_scalars_refuses", "S38-2", "a: |\n  x\nb: |\n      \n  y\n", True),
    ("an_excluded_line_spelled_as_a_mapping_entry_in_a_sequence_refuses", "S38-2", "- |\n      \n  x: 1\n", True),
    ("a_wide_blank_under_an_anchored_header_refuses", "S38-2", "k: &a |\n      \n  x\n", True),
    ("a_wide_blank_with_the_document_ending_without_a_break_refuses", "S38-2", "k: |\n      \n  x", True),
    ("a_wide_blank_before_plain_text_content_refuses", "S38-2", "k: |\n      \n  plain text here\n", True),
    ("the_first_of_two_block_scalars_excluded_refuses", "S38-2", "a: |\n      \n  x\nb: 2\n", True),
    ("a_spaces_and_tab_line_before_the_first_content_line_refuses", "S38-5", "k: |\n   \t\n  x\n", True),
    ("a_no_break_space_line_excluded_under_a_key_refuses", "S38-2", "k: |\n      \n  \u00a0\nj: 1\n", True),
    ("a_no_break_space_line_excluded_at_the_root_refuses", "S38-2", "|\n      \n  \u00a0\n", True),
    ("a_no_break_space_line_at_column_zero_refuses", "S38-2", "k: |\n      \n\u00a0\nj: 1\n", True),
    ("a_no_break_space_line_at_column_zero_at_the_root_refuses", "S38-2", "|\n      \n\u00a0\n", True),
    ("a_no_break_space_line_at_column_zero_in_a_sequence_refuses", "S38-2", "- |\n      \n\u00a0\n- b\n", True),
    ("a_no_break_space_line_at_the_headers_indentation_refuses", "S38-2", "a:\n  k: |\n        \n  \u00a0\nj: 1\n", True),
    ("a_no_break_space_line_at_the_headers_indentation_with_a_sibling_refuses", "S38-2", "a:\n  k: |\n        \n  \u00a0\n  j: 1\n", True),
    ("a_no_break_space_comment_line_excluded_under_a_key_refuses", "S38-2", "k: |\n      \n  \u00a0# c\nj: 1\n", True),
    ("a_no_break_space_comment_line_excluded_in_a_sequence_refuses", "S38-2", "- |\n      \n  \u00a0# c\n- b\n", True),
    ("a_no_break_space_standing_before_a_spaced_hash_refuses", "S38-2", "k: |\n      \n  \u00a0 # c\nj: 1\n", True),
    ("an_em_space_comment_line_excluded_under_a_key_refuses", "S38-2", "k: |\n      \n  \u2003# c\nj: 1\n", True),
    ("a_no_break_space_comment_line_at_column_zero_refuses", "S38-2", "k: |\n      \n\u00a0# c\nj: 1\n", True),
    ("a_plain_comment_line_excluded_by_the_determination_reads", "S38-6", "k: |\n      \n  # c\nj: 1\n", False),
    ("a_no_break_space_comment_line_standing_as_content_reads", "S38-2", "k: |\n  \u00a0# c\n", False),
]


def encode(value):
    """The port's recorded encoding of a value, as tests carry it."""
    if value is None:
        return {"t": "null"}
    if isinstance(value, bool):
        return {"t": "bool", "v": value}
    if isinstance(value, int):
        return {"t": "int", "v": str(value)}
    if isinstance(value, float):
        return {"t": "float", "v": repr(value)}
    if isinstance(value, (datetime.date, datetime.datetime)):
        return {"t": "timestamp", "v": str(value)}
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
    for name, source, doc, standing in CASES:
        try:
            value = yaml.safe_load(doc)
        except yaml.YAMLError:
            python_error = True
        else:
            python_error = False
        case = {
            "input": doc,
            "kind": "block_indent_determination",
            "name": name,
            "source": source,
        }
        if python_error != standing:
            print(f"case {name} parts from its stated standing", file=sys.stderr)
            return 1
        if python_error:
            case["python_error"] = "PyYAML refuses the document"
        else:
            case["expected_value"] = encode(value)
        out.append(case)
    payload = {
        "cases": out,
        "generated_by": "tools/gen_slice38.py against PyYAML 6.0.1, every case a shared standing",
    }
    with open("tests/conformance/slice38_cases.json", "w", encoding="utf-8") as fh:
        json.dump(payload, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(f"wrote {len(out)} cases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
