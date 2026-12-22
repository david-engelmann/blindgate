#!/usr/bin/env python3
"""Generate tests/conformance/slice40_cases.json.

Run from the repository root: python3 tools/gen_slice40.py

The slice 40 battery is recorded against PyYAML 6.0.1. Every case but
two is a shared standing, and that provenance stands stated here once
rather than case by case. A block scalar header standing alone on a
line of its own is judged in the arbiter against the indentation of
the block the scalar stands in, the scanner's least indentation
standing at one past that block's indentation and never at the header
line's own column, so the family whose content stands aligned with
the header reads in the arbiter, and the port reads it on the
determination's basis standing at the enclosing structure's
indentation. A scalar carrying no content line under keep chomping
keeps in the arbiter one break for each blank line standing after its
header, and the port keeps them on the assembly's accounting. A
reading case records the value PyYAML reads, in the port's recorded
encoding. A refusal case records python_error where PyYAML refuses
the document. The two cases whose refusal is the port's alone, the
header standing at the structure's own indentation under a key and
after a dash standing alone, stand in the battery as refusals of the
port alone with their provenance line on each case saying so, the
header line not being taken as a value by the value routes under
S40-6. The generator refuses to write the battery when a case parts
from the standing its name states.
"""

import datetime
import json
import sys

import yaml

# (name, source obligation, document, standing)
# The standing is False for a reading, True for a refusal PyYAML
# shares, and "port_refuses" for a refusal of the port alone.
CASES = [
    ("a_literal_bare_header_under_a_key_reads", "S40-2", "k:\n  |\n  x\n", False),
    ("a_folded_bare_header_under_a_key_reads", "S40-2", "k:\n  >\n  x\n  y\n", False),
    ("a_strip_bare_header_under_a_key_reads", "S40-2", "k:\n  |-\n  x\n", False),
    ("a_keep_bare_header_under_a_key_reads", "S40-2", "k:\n  |+\n  x\n", False),
    ("a_bare_header_in_a_nested_mapping_reads", "S40-2", "a:\n  b:\n    |\n    x\n", False),
    ("a_header_deeper_than_its_content_reads", "S40-2", "k:\n    |\n  x\n", False),
    ("a_bare_header_with_a_sibling_after_it_reads", "S40-2", "k:\n  |\n  x\nj: 1\n", False),
    ("a_comment_line_between_key_and_header_reads", "S40-2", "k:\n  # note\n  |\n  x\n", False),
    ("a_bare_header_after_a_dash_alone_reads", "S40-2", "-\n  |\n  x\n", False),
    ("a_bare_header_in_a_sequence_entrys_mapping_reads", "S40-2", "- k:\n    |\n    x\n", False),
    ("two_bare_headers_in_one_sequence_read", "S40-2", "-\n  |\n  a\n-\n  |\n  b\n", False),
    ("two_bare_headers_in_one_mapping_read", "S40-2", "a:\n  |\n  x\nb:\n  |\n  y\n", False),
    ("a_bare_header_carrying_a_comment_reads", "S40-2", "k:\n  | # note\n  x\n", False),
    ("a_bare_header_as_a_sequence_entrys_second_key_reads", "S40-2", "- a: 1\n  b:\n    |\n    x\n", False),
    ("a_bare_header_under_a_quoted_key_reads", "S40-2", "'k':\n  |\n  x\n", False),
    ("a_bare_header_with_an_internal_blank_reads", "S40-2", "k:\n  |\n  x\n\n  y\n", False),
    ("a_folded_strip_bare_header_reads", "S40-2", "k:\n  >-\n  x\n", False),
    ("sequence_shaped_content_under_a_bare_header_reads", "S40-2", "k:\n  |\n  - a\n", False),
    ("content_between_the_structure_and_the_header_reads", "S40-2", "k:\n  |\n x\n", False),
    ("a_bare_header_after_an_explicit_key_reads", "S40-2", "? k\n:\n  |\n  x\n", False),
    ("a_bare_header_behind_an_anchor_on_the_key_line_reads", "S40-2", "k: &a\n  |\n  x\n", False),
    ("a_bare_header_behind_a_tag_on_the_key_line_reads", "S40-2", "k: !!str\n  |\n  x\n", False),
    ("a_bare_header_after_a_document_marker_reads", "S40-2", "---\n  |\n  x\n", False),
    ("a_bare_header_after_a_directive_reads", "S40-2", "%YAML 1.2\n---\n  |\n  x\n", False),
    ("a_comment_shaped_content_line_under_a_bare_header_reads", "S40-2", "k:\n  |\n  # c\n", False),
    ("a_comment_shaped_content_line_with_a_sibling_after_it_reads", "S40-2", "k:\n  |\n  # c\nj: 1\n", False),
    ("a_tabbed_content_line_under_a_bare_header_reads", "S40-2", "k:\n  |\n  \tx\n", False),
    ("a_narrow_blank_before_a_bare_headers_content_reads", "S40-3", "k:\n  |\n \n  x\n", False),
    ("a_contentless_keep_with_one_blank_before_the_end_reads", "S40-4", "k: |+\n\n", False),
    ("a_contentless_keep_with_two_blanks_before_the_end_reads", "S40-4", "k: |+\n\n\n", False),
    ("a_contentless_keep_with_one_blank_before_a_sibling_reads", "S40-4", "k: |+\n\nj: 1\n", False),
    ("a_contentless_keep_with_two_blanks_before_a_sibling_reads", "S40-4", "k: |+\n\n\nj: 1\n", False),
    ("a_contentless_folded_keep_before_a_sibling_reads", "S40-4", "k: >+\n\nj: 1\n", False),
    ("a_contentless_keep_at_the_root_with_one_blank_reads", "S40-4", "|+\n\n", False),
    ("a_contentless_keep_at_the_root_with_two_blanks_reads", "S40-4", "|+\n\n\n", False),
    ("a_contentless_keep_in_a_sequence_reads", "S40-4", "- |+\n\n- 1\n", False),
    ("a_contentless_keep_with_two_blanks_in_a_sequence_reads", "S40-4", "- |+\n\n\n- 2\n", False),
    ("a_contentless_keep_with_a_wide_blank_before_a_sibling_reads", "S40-4", "k: |+\n    \nj: 1\n", False),
    ("a_contentless_keep_on_the_digit_route_reads", "S40-4", "k: |2+\n\n\nj: 1\n", False),
    ("a_contentless_keep_on_the_bare_header_route_reads", "S40-4", "k:\n  |+\n\n\nj: 1\n", False),
    ("a_contentless_keep_in_crlf_form_reads", "S40-4", "k: |+\r\n\r\nj: 1\r\n", False),
    ("a_content_line_at_the_structures_indentation_refuses", "S40-3", "k:\n  |\nx\n", True),
    ("a_root_header_whose_content_stands_at_column_zero_refuses", "S40-3", "|\nx\n", True),
    ("a_wide_blank_before_a_bare_headers_content_refuses", "S40-3", "k:\n  |\n      \n  x\n", True),
    ("a_wide_blank_before_a_key_line_headers_content_refuses", "S40-3", "k: |\n      \n  x\n", True),
    ("a_tabbed_line_behind_a_wide_blank_refuses", "S40-3", "k:\n  |\n      \n  \tx\n", True),
    ("a_header_at_the_keys_own_indentation_refuses_in_the_port_alone", "S40-6", "k:\n|\n x\n", "port_refuses"),
    ("a_header_at_the_sequences_own_indentation_refuses_in_the_port_alone", "S40-6", "-\n|\n x\n", "port_refuses"),
]

PORT_ALONE_PROVENANCE_BY_NAME = {
    "a_header_at_the_keys_own_indentation_refuses_in_the_port_alone": (
        "PyYAML reads the value under the key; the port refuses it "
        "in the words a mapping entry carries no colon, the header "
        "standing at the structure's own indentation not being taken "
        "as a value by the value routes under S40-6, the family's "
        "edge shape in its key spelling, that the arbiter reads and "
        "the port refuses"
    ),
    "a_header_at_the_sequences_own_indentation_refuses_in_the_port_alone": (
        "PyYAML reads the entry; the port refuses it in the words "
        "content stands after the document ends, the header standing "
        "at the structure's own indentation not being taken as a "
        "value by the value routes under S40-6, the family's edge "
        "shape in its sequence spelling, that the arbiter reads and "
        "the port refuses"
    ),
}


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
            "kind": "block_scalar_bare_header",
            "name": name,
            "source": source,
        }
        if standing == "port_refuses":
            if python_error:
                print(f"case {name} parts from its stated standing", file=sys.stderr)
                return 1
            case["port_refuses"] = True
            case["provenance"] = PORT_ALONE_PROVENANCE_BY_NAME[name]
        elif python_error != standing:
            print(f"case {name} parts from its stated standing", file=sys.stderr)
            return 1
        elif python_error:
            case["python_error"] = "PyYAML refuses the document"
        else:
            case["expected_value"] = encode(value)
        out.append(case)
    payload = {
        "cases": out,
        "generated_by": "tools/gen_slice40.py against PyYAML 6.0.1, every case but the two named a shared standing",
    }
    with open("tests/conformance/slice40_cases.json", "w", encoding="utf-8") as fh:
        json.dump(payload, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(f"wrote {len(out)} cases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
