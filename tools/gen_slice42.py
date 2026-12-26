#!/usr/bin/env python3
"""Generate tests/conformance/slice42_cases.json.

Run from the repository root: python3 tools/gen_slice42.py

The slice 42 battery is recorded against PyYAML 6.0.1. Every case but
one is a shared standing, and that provenance stands stated here once
rather than case by case. A tag standing on an element mapping of an
anchored sequence a merge reading consumed is never consulted by the
arbiter's flattening, which consumes a merge value by its node kind
alone, and the element node is not destroyed by its splicing. It
remains an element of the anchored sequence node, and when that node
is later constructed at a reading of the anchor by alias its elements
are constructed in turn and the element tag's constructor runs then,
refusing where the kind the tag demands does not stand on the mapping
the element composes to. The port records those carried tags in a
descendant tag record on the anchor beside the deferred tag record,
accrued at the anchored sequence's own element positions as the
sequence composes, and judges them at the first reading outside the
frontier through the kind check against a map, except where the
anchor's own deferred tag taken at that reading is an omap or pairs
tag, in which case the recorded tags stand taken and unjudged entire,
the judged constructors never constructing their element nodes. A
reading case records the value PyYAML reads, in the port's recorded
encoding. A refusal case records python_error where PyYAML refuses
the document. The one case whose refusal is the port's alone stands
in the battery as a refusal of the port alone with its provenance
line on the case saying so, the set tag standing on an element, the
arbiter reading a set the value model does not carry. The generator
refuses to write the battery when a case parts from the standing its
name states.
"""

import datetime
import json
import sys

import yaml

# (name, source obligation, document, standing)
# The standing is False for a reading, True for a refusal PyYAML
# shares, and "port_refuses" for a refusal of the port alone.
CASES = [
    ("a_str_tag_on_an_element_refuses_at_the_later_reading", "S42-2", "b: {<<: &s [!!str {x: 1}]}\nc: *s\n", True),
    ("an_int_tag_on_an_element_refuses_at_the_later_reading", "S42-2", "b: {<<: &s [!!int {x: 1}]}\nc: *s\n", True),
    ("a_bool_tag_on_an_element_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!!bool {x: 1}]}\nc: *s\n", True),
    ("a_null_tag_on_an_element_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!!null {x: 1}]}\nc: *s\n", True),
    ("a_float_tag_on_an_element_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!!float {x: 1}]}\nc: *s\n", True),
    ("a_timestamp_tag_on_an_element_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!!timestamp {x: 1}]}\nc: *s\n", True),
    ("a_seq_tag_on_an_element_refuses_at_the_later_reading", "S42-2", "b: {<<: &s [!!seq {x: 1}]}\nc: *s\n", True),
    ("a_map_tag_on_an_element_reads", "S42-3", "b: {<<: &s [!!map {x: 1}]}\nc: *s\n", False),
    ("an_omap_tag_on_an_element_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!!omap {x: 1}]}\nc: *s\n", True),
    ("a_pairs_tag_on_an_element_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!!pairs {x: 1}]}\nc: *s\n", True),
    ("a_str_tag_on_an_element_refuses_on_the_block_merge_route", "S42-3", "b:\n  <<: &s [!!str {x: 1}]\nc:\n  - *s\n", True),
    ("a_tag_on_the_second_element_refuses_at_the_later_reading", "S42-2", "b: {<<: &s [{a: 1}, !!str {x: 1}]}\nc: *s\n", True),
    ("a_str_tag_on_an_element_refuses_at_a_flow_mapping_value_use", "S42-3", "b: {<<: &s [!!str {x: 1}]}\nc: {d: *s}\n", True),
    ("a_later_use_standing_as_an_explicit_key_refuses", "S42-5", "b: {<<: &s [!!str {x: 1}]}\n? *s\n: v\n", True),
    ("a_str_tag_on_an_element_refuses_at_the_plain_use_after_a_merge_use", "S42-3", "b: {<<: &s [!!str {x: 1}]}\nc: {<<: *s}\nd: *s\n", True),
    ("an_element_tag_with_no_later_use_reads", "S42-6", "b: {<<: &s [!!str {x: 1}]}\n", False),
    ("an_element_tag_with_a_merge_only_later_use_reads", "S42-3", "b: {<<: &s [!!str {x: 1}]}\nc: {<<: *s}\n", False),
    ("a_str_tag_on_an_element_refuses_behind_a_deeper_frontier", "S42-2", "b: {<<: {<<: &s [!!str {x: 1}]}}\nc: *s\n", True),
    ("an_element_tag_under_the_sequences_own_omap_tag_reads", "S42-3", "b: {<<: &s !!omap [!!str {x: 1}]}\nc: *s\n", False),
    ("an_element_str_tag_refuses_under_the_sequences_own_seq_tag", "S42-3", "b: {<<: &s !!seq [!!str {x: 1}]}\nc: *s\n", True),
    ("the_sequences_own_str_tag_refuses_on_its_own_record", "S42-4", "b: {<<: &s !!str [!!int {x: 1}]}\nc: *s\n", True),
    ("the_sequences_own_omap_tag_refuses_a_two_pair_element", "S42-4", "b: {<<: &s !!omap [!!str {x: 1, y: 2}]}\nc: *s\n", True),
    ("an_element_arriving_by_alias_carries_its_anchors_deferred_tag", "S42-2", "a: {<<: &t !!str {x: 1}}\nb: {<<: &s [*t]}\nc: *s\n", True),
    ("an_unknown_tag_on_an_element_refuses", "S42-4", "b: {<<: &s [!foo {x: 1}]}\nc: *s\n", True),
    ("a_set_tag_on_an_element_refuses_in_the_port_alone", "S42-4", "b: {<<: &s [!!set {x: 1}]}\nc: *s\n", "port_refuses"),
    ("a_tag_inside_an_elements_own_merge_value_reads", "S42-2", "b: {<<: &s [{<<: [!!str {y: 2}], x: 1}]}\nc: *s\n", False),
    ("a_tag_inside_an_anchored_mappings_merge_graph_reads", "S42-2", "b: {<<: &m {<<: [!!str {x: 1}]}}\nc: *m\n", False),
    ("a_tag_on_an_elements_key_reads", "S42-4", "b: {<<: &s [{!!str 1: v}]}\nc: *s\n", False),
    ("a_str_tag_on_a_scalar_element_refuses_at_the_merge", "S42-4", "b: {<<: &s [!!str 5]}\nc: *s\n", True),
    ("the_str_tag_among_two_elements_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!!map {a: 1}, !!str {x: 1}]}\nc: *s\n", True),
    ("a_later_use_standing_as_a_judged_element_refuses", "S42-5", "b: {<<: &s [!!str {x: 1}]}\nc: !!omap [*s]\n", True),
    ("a_verbatim_str_tag_on_an_element_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!<tag:yaml.org,2002:str> {x: 1}]}\nc: *s\n", True),
    ("an_anchored_elements_tag_refuses_at_the_outer_reading", "S42-2", "b: {<<: &s [&e !!str {x: 1}]}\nc: *s\n", True),
    ("an_anchored_element_refuses_at_its_own_anchor", "S42-4", "b: {<<: &s [&e !!str {x: 1}]}\nd: *e\nc: *s\n", True),
    ("a_tag_two_levels_down_refuses_at_composition", "S42-4", "b: {<<: &s [{k: [!!str {x: 1}]}]}\nc: *s\n", True),
    ("a_tag_inside_an_anchored_mappings_ordinary_value_refuses_at_composition", "S42-4", "b: {<<: &m {k: [!!str {x: 1}]}}\nc: *m\n", True),
    ("a_str_tag_on_an_element_refuses_in_a_block_spelled_sequence", "S42-3", "b:\n  <<: &s\n    - !!str {x: 1}\nc: *s\n", True),
    ("an_anchored_element_refuses_at_its_own_use_after_a_merge_use", "S42-4", "b: {<<: &s [&e !!str {x: 1}]}\nc: {<<: *s}\nd: *e\n", True),
    ("a_str_tag_on_an_element_refuses_at_a_flow_pair_value_use", "S42-3", "b: {<<: &s [!!str {x: 1}]}\nc: [{k: *s}]\n", True),
    ("a_str_tag_on_an_element_refuses_at_a_bare_flow_pair_value_use", "S42-3", "b: {<<: &s [!!str {x: 1}]}\nc: [k: *s]\n", True),
    ("a_str_tag_on_an_element_refuses_in_a_root_sequence", "S42-3", "- {<<: &s [!!str {x: 1}]}\n- *s\n", True),
    ("an_omap_tag_on_a_sequence_element_value_refuses_at_the_merge", "S42-4", "b: {<<: &s [!!omap [{x: 1}]]}\nc: *s\n", True),
    ("a_str_tag_on_an_element_refuses_at_a_pairs_judged_use", "S42-5", "b: {<<: &s [!!str {x: 1}]}\nc: !!pairs [*s]\n", True),
    ("an_element_tag_under_the_sequences_own_pairs_tag_reads", "S42-3", "b: {<<: &s !!pairs [!!str {x: 1}]}\nc: *s\n", False),
    ("the_sequences_own_map_tag_refuses_on_its_own_record", "S42-4", "b: {<<: &s !!map [!!str {x: 1}]}\nc: *s\n", True),
    ("a_str_tag_on_an_element_refuses_on_the_explicit_entry_route", "S42-2", "b:\n  ? <<\n  : &s [!!str {x: 1}]\nc: *s\n", True),
    ("a_contained_anchor_detached_by_an_elements_merge_reads", "S42-2", "b: {<<: &s [{<<: &n !!str {y: 2}, x: 1}]}\nc: *s\n", False),
    ("two_plain_uses_under_the_sequences_own_omap_tag_read", "S42-3", "b: {<<: &s !!omap [!!str {x: 1}]}\nc: *s\nd: *s\n", False),
    ("a_merge_use_then_a_plain_use_under_the_sequences_own_omap_tag_reads", "S42-3", "b: {<<: &s !!omap [!!str {x: 1}]}\nc: {<<: *s}\nd: *s\n", False),
    ("an_unconsumed_anchored_sequence_refuses_at_composition", "S42-4", "b: &s [!!str {x: 1}]\nc: *s\n", True),
    ("a_str_tag_on_a_two_pair_element_refuses_at_the_later_reading", "S42-3", "b: {<<: &s [!!str {x: 1, y: 2}]}\nc: *s\n", True),
    ("a_second_elements_tag_under_the_sequences_own_omap_tag_reads", "S42-3", "b: {<<: &s !!omap [{a: 1}, !!str {x: 1}]}\nc: *s\n", False),
]

PORT_ALONE_PROVENANCE_BY_NAME = {
    "a_set_tag_on_an_element_refuses_in_the_port_alone": (
        "PyYAML reads the document, the set tag standing on the "
        "element composing to a set the arbiter carries; the port "
        "refuses it in the words a tag the subset does not read "
        "stands in the document, the set tag standing unread under "
        "S21-4 as the value model does not carry a set"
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
            "kind": "descendant_tag",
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
        "generated_by": "tools/gen_slice42.py against PyYAML 6.0.1, every case but the one named a shared standing",
    }
    with open("tests/conformance/slice42_cases.json", "w", encoding="utf-8") as fh:
        json.dump(payload, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(f"wrote {len(out)} cases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
