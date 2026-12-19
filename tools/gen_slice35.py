# Regenerate tests/conformance/slice35_cases.json.
# Run: python3 tools/gen_slice35.py tests/conformance/slice35_cases.json
# Requires PyYAML 6.0.1, the arbiter slice 35 records against.
# Each case names the slice 35 obligation it stands under in
# its source field. A case marked "python_error" is one
# PyYAML itself refuses; the runner then asserts the port
# refuses it too. A case marked "port_alone" is one whose
# reading the port holds alone under the wide standing
# S35-3 states; the case records the value PyYAML reads
# and the value the port reads beside it, and the runner
# asserts the port reads its recorded value. Every other
# case records the value PyYAML reads, and the runner
# asserts the port reads the same.
import datetime
import json
import sys

import yaml

CASES = [
    ("a_single_quoted_mapping_value_with_a_tabbed_continuation", "S35-2",
     "key: 'abc\n\tdef'\n", None, None),
    ("a_double_quoted_mapping_value_with_a_tabbed_continuation", "S35-2",
     "key: \"abc\n\tdef\"\n", None, None),
    ("a_tab_behind_spaces_in_a_continuation_line", "S35-2",
     "key: 'abc\n  \tdef'\n", None, None),
    ("a_double_tab_in_a_continuation_line", "S35-2",
     "key: 'abc\n\t\tdef'\n", None, None),
    ("a_quoted_sequence_entry_with_a_tabbed_continuation", "S35-2",
     "- 'abc\n\tdef'\n- 2\n", None, None),
    ("a_quoted_nested_mapping_value_with_a_tabbed_continuation", "S35-2",
     "outer:\n  key: 'abc\n\tdef'\n", None, None),
    ("a_quoted_scalar_at_the_root_with_a_tabbed_continuation", "S35-2",
     "'abc\n\tdef'\n", None, None),
    ("a_tabbed_second_continuation_line", "S35-2",
     "key: 'abc\n  def\n\tghi'\n", None, None),
    ("a_blank_tabbed_line_inside_a_quoted_scalar", "S35-2",
     "key: 'abc\n\t\n  def'\n", None, None),
    ("a_double_quoted_escape_on_a_tabbed_continuation_line", "S35-2",
     "key: \"abc\n\tdef\\n ghi\"\n", None, None),
    ("an_escaped_quote_on_a_tabbed_continuation_line", "S35-2",
     "key: 'abc\n\tde''f'\n", None, None),
    ("an_explicit_key_with_a_tabbed_continuation", "S35-2",
     "? 'abc\n\tdef'\n: 1\n", None, None),
    ("an_untabbed_quoted_continuation", "S35-6",
     "key: 'abc\n  def'\n", None, None),
    ("a_flow_mapping_value_with_a_tabbed_continuation", "S35-3",
     "{k: 'abc\n\tdef'}\n", None, None),
    ("a_flow_sequence_entry_with_a_tabbed_continuation", "S35-3",
     "a: ['abc\n\tdef', 2]\n", None, None),
    ("a_quoted_scalar_in_a_nested_flow_collection_with_a_tabbed_continuation", "S35-3",
     "a: {k: ['abc\n\tdef']}\n", None, None),
    ("two_quoted_scalars_in_one_flow_sequence_with_tabbed_continuations", "S35-3",
     "a: ['abc\n\tdef', 'ghi\n\tjkl']\n", None, None),
    ("a_wide_break_piece_with_a_tab_in_a_flow_collection", "S35-3",
     "{k: 'abc\u2028\tdef'}\n", None, None),
    ("a_blank_tabbed_line_inside_a_flow_quoted_scalar", "S35-3",
     "{k: 'abc\n\t\n  def'}\n", None, None),
    ("a_wide_break_piece_with_a_tab_in_a_block_reading", "S35-3",
     "key: 'abc\u2028\tdef'\n", "port_alone", {"key": "abc\u2028\tdef"}),
    ("a_wide_break_piece_with_spaces_and_a_tab_in_a_block_reading", "S35-3",
     "key: 'abc\u2028  \tdef'\n", "port_alone", {"key": "abc\u2028  \tdef"}),
    ("a_paragraph_separator_piece_with_a_tab_in_a_block_reading", "S35-3",
     "key: 'abc\u2029\tdef'\n", "port_alone", {"key": "abc\u2029\tdef"}),
    ("a_tab_inside_a_continuation_lines_text", "S35-4",
     "key: 'abc\n\tde\tf'\n", None, None),
    ("a_tabbed_continuation_line_of_a_plain_scalar", "S35-4",
     "key: abc\n\tdef\n", "python_error", None),
    ("a_tabbed_line_standing_before_a_flow_entry", "S35-4",
     "a: [1,\n\t2]\n", "python_error", None),
    ("a_tabbed_line_an_entry_stands_on_after_a_quoted_scalar", "S35-4",
     "a: ['abc\n\tdef',\n\t'ghi']\n", "python_error", None),
    ("a_tabbed_line_before_a_flow_closing_bracket", "S35-4",
     "a: [1, 2\n\t]\n", "python_error", None),
    ("a_flow_key_with_a_tabbed_continuation", "S35-4",
     "{'abc\n\tdef': 1}\n", "python_error", None),
    ("a_block_key_with_a_tabbed_continuation", "S35-4",
     "'abc\n\tdef': 1\n", "python_error", None),
    ("a_flow_key_split_by_a_wide_break_with_a_tabbed_piece", "S35-4",
     "{'abc\u2028\tdef': 1}\n", "python_error", None),
    ("a_flow_key_split_by_a_wide_break_with_an_untabbed_piece", "S35-4",
     "{'abc\u2028def': 1}\n", "python_error", None),
    ("a_flow_key_split_by_a_wide_break_with_a_spaced_piece", "S35-4",
     "{'abc\u2028  def': 1}\n", "python_error", None),
    ("a_flow_key_split_by_a_paragraph_separator_with_a_tabbed_piece", "S35-4",
     "{'abc\u2029\tdef': 1}\n", "python_error", None),
    ("a_flow_key_split_by_a_paragraph_separator_with_an_untabbed_piece", "S35-4",
     "{'abc\u2029def': 1}\n", "python_error", None),
    ("a_double_quoted_flow_key_split_by_a_wide_break_with_a_tabbed_piece", "S35-4",
     "{\"abc\u2028\tdef\": 1}\n", "python_error", None),
    ("a_flow_sequence_pair_key_split_by_a_wide_break_with_a_tabbed_piece", "S35-4",
     "['abc\u2028\tdef': 1]\n", "python_error", None),
    ("a_flow_sequence_pair_key_split_by_a_wide_break_with_an_untabbed_piece", "S35-4",
     "['abc\u2028def': 1]\n", "python_error", None),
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
for name, source, doc, refusal, port_value in CASES:
    case = {"kind": "quoted_tab_continuation", "name": name, "source": source, "input": doc}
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
            "under the slice 35 standings"
        )
    elif refusal == "port_alone":
        case["expected_value"] = enc(yaml.safe_load(doc))
        case["port_value"] = enc(port_value)
        case["provenance"] = (
            "PyYAML folds the piece's leading blanks away and the port reads the "
            "piece as its own line's text under the wide standing S35-3 states, "
            "the tab standing as its spaces stand"
        )
    else:
        case["expected_value"] = enc(yaml.safe_load(doc))
    cases.append(case)

out = {
    "generated_by": "tools/gen_slice35.py in this repo, run against PyYAML 6.0.1; regenerate by running it again, never by editing recordings by hand",
    "cases": cases,
}
path = sys.argv[1]
with open(path, "w", encoding="utf-8") as f:
    json.dump(out, f, indent=1, sort_keys=True)
    f.write("\n")
print("wrote", len(cases), "cases to", path)
