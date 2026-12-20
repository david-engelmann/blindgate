#!/usr/bin/env python3
"""Generate tests/conformance/slice39_cases.json.

Run from the repository root: python3 tools/gen_slice39.py

The slice 39 battery is recorded against PyYAML 6.0.1. Every case is
a shared standing, and that provenance stands stated here once
rather than case by case. An element of an omap or pairs sequence
arriving by alias is judged in the arbiter on the anchor node's
flattened written count, the merge pairs first and then the pairs as
written, no pair removed for repeating a key, so the family whose
anchor's flattened count stands at any number other than one while
its composed mapping carries one entry refuses in the arbiter, and
the port refuses it on the standing recorded at the anchor's
composition. A reading case records the value PyYAML reads, in the
port's recorded encoding, the generator rendering the arbiter's pair
as the one pair mapping it composes to in the port. A refusal case
records python_error where PyYAML refuses the document. No case in
this battery stands as a refusal of the port alone in either
direction. The generator refuses to write the battery when a case
parts from the standing its name states.
"""

import datetime
import json
import sys

import yaml

# (name, source obligation, document, standing)
# The standing is False for a reading and True for a refusal PyYAML
# shares.
CASES = [
    ("an_aliased_pair_with_a_flow_anchor_carrying_a_repeated_key", "S39-3", "m: &m {x: 1, x: 2}\nb: !!omap [*m]\n", True),
    ("an_aliased_pair_under_pairs_with_a_flow_anchor_carrying_a_repeated_key", "S39-3", "m: &m {x: 1, x: 2}\nb: !!pairs [*m]\n", True),
    ("an_aliased_pair_with_a_block_anchor_carrying_a_repeated_key", "S39-3", "m: &m\n  x: 1\n  x: 2\nb: !!omap\n  - *m\n", True),
    ("an_aliased_pair_under_pairs_with_a_block_anchor", "S39-3", "m: &m\n  x: 1\n  x: 2\nb: !!pairs\n  - *m\n", True),
    ("an_anchor_whose_key_stands_written_three_times", "S39-3", "m: &m {x: 1, x: 2, x: 3}\nb: !!omap [*m]\n", True),
    ("an_aliased_pair_standing_after_a_spelled_element", "S39-3", "m: &m {x: 1, x: 2}\nb: !!omap [{a: 1}, *m]\n", True),
    ("two_aliases_to_one_anchor_carrying_a_repeated_key", "S39-3", "m: &m {x: 1, x: 2}\nb: !!omap [*m, *m]\n", True),
    ("a_good_alias_standing_before_a_bad_alias", "S39-3", "g: &g {p: 1}\nm: &m {x: 1, x: 2}\nb: !!omap [*g, *m]\n", True),
    ("an_aliased_pair_nested_one_level_down", "S39-3", "m: &m {x: 1, x: 2}\nb: !!omap [{a: !!omap [*m]}]\n", True),
    ("an_aliased_pair_nested_two_levels_down", "S39-3", "m: &m {x: 1, x: 2}\nb: !!omap [{a: !!omap [{c: !!omap [*m]}]}]\n", True),
    ("an_anchor_whose_spelled_merge_value_writes_a_key_twice", "S39-4", "m: &m {<<: {p: 1, p: 2}}\nb: !!omap [*m]\n", True),
    ("an_anchor_whose_merge_value_arrives_by_alias_carrying_two_entries", "S39-4", "a1: &a1 {p: 1, p: 2}\nm: &m {<<: *a1}\nb: !!omap [*m]\n", True),
    ("a_merge_sequence_whose_element_arrives_by_alias", "S39-4", "a1: &a1 {p: 1, p: 2}\nm: &m {<<: [*a1]}\nb: !!omap [*m]\n", True),
    ("a_merge_sequence_whose_element_carries_a_merge", "S39-4", "m: &m {<<: [{<<: {p: 1, p: 2}}]}\nb: !!omap [*m]\n", True),
    ("a_merge_count_recursing_through_three_levels", "S39-4", "m: &m {<<: [{<<: [{<<: {p: 1, p: 2}}]}]}\nb: !!omap [*m]\n", True),
    ("an_anchor_gathering_one_key_from_two_aliased_sources", "S39-4", "a1: &a1 {p: 1}\na2: &a2 {p: 2}\nm: &m {<<: [*a1, *a2]}\nb: !!omap [*m]\n", True),
    ("an_anchor_gathering_one_key_from_two_spelled_sources", "S39-4", "m: &m {<<: [{p: 1}, {p: 2}]}\nb: !!omap [*m]\n", True),
    ("a_merge_reached_through_a_chain_of_two_aliases", "S39-4", "a1: &a1 {p: 1, p: 2}\na2: &a2 {<<: *a1}\nm: &m {<<: *a2}\nb: !!omap [*m]\n", True),
    ("a_merge_sequence_mixing_an_aliased_source_with_a_spelled_one", "S39-4", "a1: &a1 {p: 1, p: 2}\nm: &m {<<: [*a1, {q: 1}]}\nb: !!omap [*m]\n", True),
    ("a_merge_value_arriving_by_alias_to_an_anchored_sequence", "S39-4", "s: &s [{p: 1}, {p: 2}]\nm: &m {<<: *s}\nb: !!omap [*m]\n", True),
    ("a_merge_value_arriving_by_alias_to_an_anchored_block_sequence", "S39-4", "s: &s\n  - {x: 1, x: 2}\nm: &m {<<: *s}\nb: !!omap [*m]\n", True),
    ("an_anchor_in_the_numeric_key_family", "S39-4", "m: &m {true: 1, 1: 2}\nb: !!omap [*m]\n", True),
    ("an_anchor_written_in_explicit_key_spelling", "S39-4", "m: &m\n  ? x\n  : 1\n  ? x\n  : 2\nb: !!omap [*m]\n", True),
    ("an_anchor_completed_standing_alone_on_a_dash_line", "S39-2", "list:\n  - &m\n    x: 1\n    x: 2\nb: !!omap [*m]\n", True),
    ("a_flow_merge_value_spelled_inside_a_block_anchor", "S39-2", "m: &m\n  <<: {p: 1, p: 2}\nb: !!omap [*m]\n", True),
    ("an_anchor_completed_inside_a_flow_mapping_on_a_block_sequence", "S39-2", "list:\n  - &m {x: 1, x: 2}\nb: !!omap [*m]\n", True),
    ("a_flow_anchor_with_a_flow_merge_value_standing_nested", "S39-2", "outer:\n  m: &m {<<: {p: 1, p: 2}}\nb: !!omap [*m]\n", True),
    ("an_aliased_pair_whose_anchor_carries_one_entry_reads", "S39-3", "m: &m {x: 1}\nb: !!omap [*m]\n", False),
    ("an_aliased_pair_with_a_block_anchor_carrying_one_entry_reads", "S39-3", "m: &m\n  x: 1\nb: !!omap\n  - *m\n  - a: 2\n", False),
    ("a_lone_merge_in_the_anchor_reads_as_an_aliased_pair", "S39-3", "a1: &a1 {p: 1}\nm: &m {<<: *a1}\nb: !!omap [*m]\n", False),
    ("an_anchored_pair_aliased_inside_its_own_sequence_reads", "S39-3", "b: !!omap [&m {x: 1}, *m]\n", False),
    ("a_collapse_inside_an_aliased_pairs_value_reads", "S39-4", "inner: &i {p: 1, p: 2}\nm: &m {a: *i}\nb: !!omap [*m]\n", False),
    ("an_anchored_judged_sequence_aliased_whole_reads", "S39-5", "m: &m {x: 1}\nb: &b !!omap [*m]\nc: *b\n", False),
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
    if isinstance(value, tuple):
        # The pair rendering rule of S39-7. The arbiter's pair, a
        # two tuple of its key and its value, renders as the one
        # pair mapping it composes to in the port.
        key, item = value
        return {"t": "map", "v": [[encode(key), encode(item)]]}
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
            "kind": "aliased_pair",
            "name": name,
            "source": source,
        }
        if python_error != standing:
            print(f"case {name} parts from its stated standing", file=sys.stderr)
            return 1
        elif python_error:
            case["python_error"] = "PyYAML refuses the document"
        else:
            case["expected_value"] = encode(value)
        out.append(case)
    payload = {
        "cases": out,
        "generated_by": "tools/gen_slice39.py against PyYAML 6.0.1, every case a shared standing",
    }
    with open("tests/conformance/slice39_cases.json", "w", encoding="utf-8") as fh:
        json.dump(payload, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(f"wrote {len(out)} cases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
