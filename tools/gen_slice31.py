# Regenerate tests/conformance/slice31_cases.json.
# Run: python3 tools/gen_slice31.py tests/conformance/slice31_cases.json
# Requires PyYAML 6.0.1, the arbiter slice 31 records against.
# Each case names the slice 31 obligation it stands under in
# its source field. A case marked "python_error" is one
# PyYAML itself refuses; the runner then asserts the port
# refuses it too. A case marked "port_refuses" is one
# PyYAML reads and the port refuses under the stated limit
# S31-6 records; the runner then asserts the port refuses
# it. Every other case records the value PyYAML reads, and
# the runner asserts the port reads the same.
import datetime
import json
import sys

import yaml

CASES = [
    ("a_literal_block_with_a_tabbed_content_line", "S31-2",
     "run: |\n  echo one\n  \techo two\n  echo three\n", None),
    ("a_folded_block_with_a_tabbed_content_line", "S31-4",
     "note: >\n  alpha beta\n  \tgamma delta\n  epsilon zeta\n", None),
    ("a_block_scalar_as_a_sequence_entry", "S31-2",
     "- |\n  first\n  \tsecond\n", None),
    ("a_block_scalar_as_a_nested_mapping_value", "S31-2",
     "outer:\n  inner: |\n    first\n    \tsecond\n", None),
    ("a_tabbed_first_content_line", "S31-3",
     "run: |\n  \tfirst line\n    second line\n", None),
    ("a_tabbed_line_after_blank_lines", "S31-3",
     "run: |\n  first\n\n  \tafter blank\n", None),
    ("an_explicit_indentation_indicator_with_tabbed_content", "S31-3",
     "run: |2\n   first\n   \tsecond\n", None),
    ("a_tab_then_spaces_in_content", "S31-2",
     "run: |\n  first\n  \t  second\n", None),
    ("a_deeper_line_with_a_tab_after_its_excess_spaces", "S31-2",
     "run: |\n  first\n    \tdeep\n  last\n", None),
    ("a_whitespace_line_holding_a_tab_inside_a_block", "S31-3",
     "run: |\n  first\n  \t\n  second\n", None),
    ("a_whitespace_line_holding_a_tab_before_the_first_content_line", "S31-3",
     "run: |2\n  \t\n   first\n", None),
    ("a_comment_shaped_tabbed_content_line", "S31-2",
     "run: |\n  first\n  \t# not a comment\n", None),
    ("strip_chomping_with_a_tabbed_last_line", "S31-2",
     "run: |-\n  first\n  \tlast\n", None),
    ("keep_chomping_with_a_tabbed_last_line", "S31-2",
     "run: |+\n  first\n  \tlast\n\n\n", None),
    ("a_block_scalar_at_the_document_root", "S31-2",
     "|\n  first\n  \tsecond\n", None),
    ("two_tabbed_lines_in_a_row_in_a_folded_block", "S31-4",
     "note: >\n  alpha\n  \tone\n  \ttwo\n  beta\n", None),
    ("a_tabbed_blank_shaped_line_in_a_folded_block", "S31-4",
     "note: >\n  alpha\n  \t\n  beta\n", None),
    ("a_workflow_run_step_with_a_tabbed_content_line", "S31-2",
     "jobs:\n  build:\n    steps:\n      - run: |\n          echo start\n          \tmake thing\n          echo done\n", None),
    ("a_tab_before_the_block_indentation_completes", "S31-5",
     "run: |\n    first\n  \tsecond\n    third\n", "python_error"),
    ("a_tab_at_the_head_of_a_line_inside_a_block", "S31-5",
     "run: |\n    first\n\tsecond\n    third\n", "python_error"),
    ("a_tab_in_a_structural_line", "S31-5",
     "a: 1\n\tb: 2\n", "python_error"),
    ("a_tab_in_a_block_scalar_header_line", "S31-5",
     "a:\n  \trun: |\n    x\n", "python_error"),
    ("a_tabbed_plain_scalar_continuation", "S31-6",
     "a: one\n  \ttwo\n", "python_error"),
    ("a_tabbed_line_in_a_flow_collections_span", "S31-5",
     "a: [1,\n  \t2]\n", "python_error"),
    # Slice 35 retires the quoted half of S31-6, so this
    # case stands as a reading from that slice on, its
    # mark changed from port_refuses with the retirement
    # as the named mechanical consequence S35-6 records.
    ("a_tabbed_quoted_scalar_continuation", "S31-6",
     "a: \"one\n  \ttwo\"\n", None),
    ("a_tab_past_a_content_lines_first_non_space_character", "S31-5",
     "run: |\n  echo a\tb\n", None),
    ("a_tabbed_first_content_line_short_of_a_wider_blank_line", "S31-3",
     "k: |\n    \n  \tfoo\n", "python_error"),
    ("a_tabbed_first_content_line_short_of_a_much_wider_blank_line", "S31-3",
     "k: |\n      \n    \tfoo\n", "python_error"),
    ("a_tabbed_first_content_line_matching_a_wider_blank_line", "S31-3",
     "k: |\n    \n    \tfoo\n", None),
    ("a_tabbed_first_content_line_passing_a_wider_blank_line", "S31-3",
     "k: |\n    \n      \tfoo\n", None),
    ("a_tabbed_first_content_line_short_of_the_widest_of_two_blank_lines", "S31-3",
     "k: |\n  \n      \n   \tfoo\n", "python_error"),
    ("a_tabbed_first_content_line_short_of_a_wider_blank_line_in_a_folded_block", "S31-3",
     "k: >\n    \n  \tfoo\n", "python_error"),
    ("a_tabbed_first_content_line_short_of_a_wider_blank_line_in_a_nested_value", "S31-3",
     "a:\n  k: |\n      \n    \tfoo\n", "python_error"),
    ("a_tabbed_first_content_line_under_an_indicator_past_a_wider_blank_line", "S31-3",
     "k: |2\n    \n  \tfoo\n", None),
    ("a_tabbed_line_after_a_wide_blank_line_inside_a_block", "S31-3",
     "k: |\n  a\n      \n  \tb\n", None),
    ("a_tabbed_line_at_the_document_root_with_no_spaces_before_its_tab", "S31-3",
     "|\n\tfoo\n", "python_error"),
    ("a_tabbed_line_at_the_document_root_with_one_space_before_its_tab", "S31-3",
     "|\n \tfoo\n", None),
]


def enc(value):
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
        return {"t": "list", "v": [enc(v) for v in value]}
    if isinstance(value, dict):
        return {"t": "map", "v": [[enc(k), enc(v)] for k, v in value.items()]}
    raise SystemExit("unencodable value: %r" % (value,))


cases = []
for name, source, doc, refusal in CASES:
    case = {"kind": "block_scalar_tab", "name": name, "source": source, "input": doc}
    if refusal == "python_error":
        try:
            yaml.safe_load(doc)
        except Exception:
            pass
        else:
            raise SystemExit("case %s was expected to fail in PyYAML and did not" % name)
        case["python_error"] = "PyYAML refuses the document"
        case["provenance"] = (
            "PyYAML refuses the document and the port refuses it in its own words "
            "under the slice 31 standings"
        )
    elif refusal == "port_refuses":
        case["expected_value"] = enc(yaml.safe_load(doc))
        case["port_refuses"] = True
        case["provenance"] = (
            "PyYAML reads the document and the port refuses it in its own words "
            "under the stated limit S31-6 records"
        )
    else:
        case["expected_value"] = enc(yaml.safe_load(doc))
    cases.append(case)

out = {
    "generated_by": "tools/gen_slice31.py in this repo, run against PyYAML 6.0.1; regenerate by running it again, never by editing recordings by hand",
    "cases": cases,
}
path = sys.argv[1]
with open(path, "w", encoding="utf-8") as f:
    json.dump(out, f, indent=1, sort_keys=True)
    f.write("\n")
print("wrote", len(cases), "cases to", path)
