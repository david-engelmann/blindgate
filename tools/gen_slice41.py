#!/usr/bin/env python3
"""Generate tests/conformance/slice41_cases.json.

Run from the repository root: python3 tools/gen_slice41.py

The slice 41 battery is recorded against PyYAML 6.0.1. Every case but
two is a shared standing, and that provenance stands stated here once
rather than case by case. A nested anchor whose mapping carries a
merge key is judged by the arbiter on its construction schedule, the
collection constructors filling in the round numbered by their depth
plus one and a mapping's flattening running only inside its own
filling, so an anchor standing deeper than a judged sequence and
carrying a merge reaches the judged filling unflattened and refuses,
and the port refuses it on the anchor table's records and its cure
bank. A tag standing on a merge value is consumed by the arbiter by
the value's node kind alone, its tag never consulted anywhere in the
merge graph, and the port consumes it the same way on the frontier
the merge reading carries, an anchor the frontier consumes carrying
the tag as a deferred record to its first reading outside the
frontier. A reading case records the value PyYAML reads, in the
port's recorded encoding. A refusal case records python_error where
PyYAML refuses the document. The two cases whose refusal is the
port's alone stand in the battery as refusals of the port alone with
their provenance line on each case saying so, the alias standing as
a flow pair's key under the collection key standings, and the
residual shape of S41-7, a merge use standing after the judged
sequence in the document and shallower than it, whose flattening the
arbiter's schedule runs first on grounds invisible in composition
order. One probe of the grounding, NA21, stands in the battery as an
ordinary reading. Its anchor stands shallower than its judged
sequence, so it reads on depth grounds alone, and the residual
family's discriminating shape stands as the case NA42 the grounding
added on the same probe evidence. The generator refuses to write
the battery when a case parts from the standing its name states.
"""

import datetime
import json
import sys

import yaml

# (name, source obligation, document, standing)
# The standing is False for a reading, True for a refusal PyYAML
# shares, and "port_refuses" for a refusal of the port alone.
CASES = [
    ("a_top_level_anchor_carrying_a_merge_reads_as_a_judged_element", "S41-2", "m: &m {<<: {x: 1}}\nb: !!omap [*m]\n", False),
    ("a_nested_anchor_carrying_a_merge_refuses_as_a_judged_element", "S41-2", "outer:\n  m: &m {<<: {x: 1}}\nb: !!omap [*m]\n", True),
    ("a_nested_anchor_carrying_a_merge_refuses_under_the_pairs_tag", "S41-2", "outer:\n  m: &m {<<: {x: 1}}\nb: !!pairs [*m]\n", True),
    ("a_nested_anchor_under_a_flow_outer_mapping_refuses", "S41-2", "outer: {m: &m {<<: {x: 1}}}\nb: !!omap [*m]\n", True),
    ("an_anchor_at_the_judged_sequences_depth_in_one_mapping_reads", "S41-2", "outer:\n  m: &m {<<: {x: 1}}\n  b: !!omap [*m]\n", False),
    ("an_anchor_at_the_judged_sequences_depth_across_siblings_reads", "S41-2", "a:\n  m: &m {<<: {x: 1}}\nb:\n  c: !!omap [*m]\n", False),
    ("an_anchor_standing_as_a_sequence_element_at_the_root_reads", "S41-2", "- &m {<<: {x: 1}}\n- !!omap [*m]\n", False),
    ("an_anchor_inside_a_sequence_elements_mapping_refuses", "S41-2", "outer:\n  - &m {<<: {x: 1}}\nb: !!omap [*m]\n", True),
    ("an_anchor_nested_twice_refuses", "S41-2", "a:\n  b:\n    m: &m {<<: {x: 1}}\nc: !!omap [*m]\n", True),
    ("an_anchor_shallower_than_the_judged_sequence_reads", "S41-2", "m: &m {<<: {x: 1}}\na:\n  b: !!omap [*m]\n", False),
    ("an_anchor_carrying_no_merge_reads_as_a_judged_element", "S41-2", "outer:\n  m: &m {x: 1}\nb: !!omap [*m]\n", False),
    ("a_nested_anchor_read_by_an_unjudged_alias_reads", "S41-2", "outer:\n  m: &m {<<: {x: 1}}\nb: [*m]\n", False),
    ("an_anchor_whose_count_stands_at_two_refuses", "S41-2", "outer:\n  m: &m {<<: {x: 1}, x: 2}\nb: !!omap [*m]\n", True),
    ("an_anchor_whose_merge_arrives_by_alias_refuses", "S41-2", "t: &t {x: 1}\nouter:\n  m: &m {<<: *t}\nb: !!omap [*m]\n", True),
    ("an_anchor_whose_merge_is_spelled_as_a_sequence_refuses", "S41-2", "outer:\n  m: &m {<<: [{x: 1}]}\nb: !!omap [*m]\n", True),
    ("an_anchor_whose_merge_value_carries_its_own_merge_refuses", "S41-2", "outer:\n  m: &m {<<: {<<: {x: 1}}}\nb: !!omap [*m]\n", True),
    ("an_anchor_whose_merge_value_is_an_anchored_mapping_refuses", "S41-2", "outer:\n  m: &m {<<: &n {x: 1}}\nb: !!omap [*m]\n", True),
    ("an_anchor_whose_merge_contributes_nothing_beside_one_pair_refuses", "S41-2", "outer:\n  m: &m {<<: {}, x: 1}\nb: !!omap [*m]\n", True),
    ("an_anchor_with_two_merges_standing_at_a_raw_two_refuses", "S41-2", "outer:\n  m: &m {<<: {x: 1}, <<: {}}\nb: !!omap [*m]\n", True),
    ("a_shallower_merge_use_standing_before_cures_the_anchor", "S41-3", "top:\n  m: &m {<<: {x: 1}}\nuse: {<<: *m}\nb: !!omap [*m]\n", False),
    ("a_later_merge_use_standing_after_a_shallower_anchor_leaves_it_reading", "S41-7", "top:\n  m: &m {<<: {x: 1}}\n  deep:\n    b: !!omap [*m]\nuse: {<<: *m}\n", False),
    ("a_merge_use_deeper_than_the_judged_sequence_does_not_cure", "S41-3", "top:\n  m: &m {<<: {x: 1}}\n  use: {<<: *m}\nb: !!omap [*m]\n", True),
    ("an_anchor_standing_as_a_flow_pairs_value_refuses_at_the_pairs_depth", "S41-3", "s: [k: &m {<<: {x: 1}}]\na:\n  b: !!omap [*m]\n", True),
    ("an_anchor_standing_in_key_position_refuses", "S41-2", "outer:\n  ? &m {<<: {x: 1}}\n  : v\nb: !!omap [*m]\n", True),
    ("a_nested_anchor_in_block_spelling_refuses", "S41-2", "outer:\n  m: &m\n    <<: {x: 1}\nb: !!omap [*m]\n", True),
    ("an_anchor_whose_merge_value_is_an_anchored_sequence_refuses", "S41-2", "outer:\n  m: &m {<<: &n [{x: 1}]}\nb: !!omap [*m]\n", True),
    ("a_nested_anchor_consumed_as_a_merge_source_reads_unjudged", "S41-2", "outer:\n  m: &m {<<: {x: 1}}\nb: {<<: *m}\n", False),
    ("a_judged_sequence_inside_the_anchors_own_composition_refuses", "S41-2", "outer:\n  m: &m {<<: {x: 1}, b: !!omap [*m]}\n", True),
    ("a_nested_anchor_refuses_before_a_block_spelled_judged_sequence", "S41-2", "outer:\n  m: &m {<<: {x: 1}}\nb: !!omap\n  - *m\n", True),
    ("a_nested_anchor_in_a_wholly_flow_document_refuses", "S41-2", "{outer: {m: &m {<<: {x: 1}}}, b: !!omap [*m]}\n", True),
    ("a_nested_anchor_refuses_under_pairs_with_a_flow_outer_mapping", "S41-2", "outer: {m: &m {<<: {x: 1}}}\nb: !!pairs [*m]\n", True),
    ("a_quoted_merge_spelling_inside_a_nested_anchor_reads_as_an_ordinary_key", "S41-3", "outer:\n  m: &m {'<<': {x: 1}}\nb: !!omap [*m]\n", False),
    ("a_scalar_merge_value_nested_in_the_anchor_refuses", "S41-2", "outer:\n  m: &m {<<: 5}\nb: !!omap [*m]\n", True),
    ("a_scalar_merge_value_at_the_top_level_refuses", "S41-2", "m: &m {<<: 5}\nb: !!omap [*m]\n", True),
    ("an_anchor_inside_a_block_sequence_elements_mapping_refuses", "S41-2", "- k:\n    m: &m {<<: {x: 1}}\n- !!omap [*m]\n", True),
    ("an_anchor_at_the_judged_sequences_depth_in_one_flow_mapping_reads", "S41-2", "outer: {m: &m {<<: {x: 1}}, b: !!omap [*m]}\n", False),
    ("an_anchor_across_two_subtrees_refuses", "S41-2", "a:\n  b:\n    m: &m {<<: {x: 1}}\nc:\n  d: !!omap [*m]\n", True),
    ("an_anchor_shallower_than_its_judged_sequence_reads_with_no_later_use", "S41-2", "a:\n  m: &m {<<: {x: 1}}\nb:\n  c:\n    d: !!omap [*m]\n", False),
    ("an_alias_standing_as_a_flow_pairs_key_refuses_in_the_port_alone", "S41-2", "outer:\n  m: &m {<<: {x: 1}}\nb: !!omap [{*m: v}]\n", "port_refuses"),
    ("a_merge_use_cures_through_an_anchored_sequence_merge_value", "S41-3", "top:\n  seq: &s [&m {<<: {x: 1}}]\nuse: {<<: *s}\nb: !!omap [*m]\n", False),
    ("a_merge_use_standing_after_the_judged_sequence_does_not_cure", "S41-3", "top:\n  m: &m {<<: {x: 1}}\nb: !!omap [*m]\nuse: {<<: *m}\n", True),
    ("a_later_shallower_merge_use_leaves_a_deeper_anchor_refused_in_the_port_alone", "S41-7", "a:\n  b:\n    m: &m {<<: {x: 1}}\nc:\n  d: !!omap [*m]\nuse: {<<: *m}\n", "port_refuses"),
    ("a_tagged_merge_sequence_whose_element_arrives_by_alias_reads", "S41-4", "t: &t {x: 1, y: 2}\nb: {<<: !!omap [*t]}\n", False),
    ("a_tagged_merge_sequence_under_the_pairs_tag_reads", "S41-4", "t: &t {x: 1, y: 2}\nb: {<<: !!pairs [*t]}\n", False),
    ("a_tagged_merge_value_in_block_spelling_reads", "S41-4", "t: &t {x: 1, y: 2}\nb:\n  <<: !!omap\n    - *t\n", False),
    ("a_tagged_merge_sequence_with_a_spelled_element_reads", "S41-4", "b: {<<: !!omap [{x: 1, y: 2}]}\n", False),
    ("a_tagged_sequence_standing_inside_a_merge_sequence_refuses", "S41-4", "t: &t {x: 1, y: 2}\nu: &u {z: 3}\nb: {<<: [!!omap [*t], *u]}\n", True),
    ("a_tagged_mapping_standing_as_the_merge_value_reads", "S41-4", "b: {<<: !!omap {x: 1, y: 2}}\n", False),
    ("a_tagged_mapping_standing_as_the_merge_value_under_pairs_reads", "S41-4", "b: {<<: !!pairs {x: 1, y: 2}}\n", False),
    ("a_map_tag_on_a_mapping_merge_value_reads", "S41-4", "b: {<<: !!map {x: 1, y: 2}}\n", False),
    ("a_seq_tag_on_a_sequence_merge_value_reads", "S41-4", "b: {<<: !!seq [{x: 1}]}\n", False),
    ("a_str_tag_on_a_mapping_merge_value_reads", "S41-4", "b: {<<: !!str {x: 1, y: 2}}\n", False),
    ("an_int_tag_on_a_scalar_merge_value_refuses", "S41-4", "b: {<<: !!int 5}\n", True),
    ("a_tagged_merge_spelling_in_flow_stands_as_an_ordinary_key", "S41-6", "t: &t {x: 1}\nb: {!!str <<: *t}\n", False),
    ("a_tagged_merge_spelling_in_block_stands_as_an_ordinary_key", "S41-6", "t: &t {x: 1}\n!!str <<: *t\n", False),
    ("an_anchored_tagged_merge_value_with_no_later_use_reads", "S41-5", "t: &t {x: 1, y: 2}\nb: {<<: &a !!omap [*t]}\n", False),
    ("an_anchored_tagged_merge_value_refuses_at_its_later_use", "S41-5", "t: &t {x: 1, y: 2}\nb: {<<: &a !!omap [*t]}\nc: *a\n", True),
    ("a_tagged_merge_sequence_whose_element_stands_at_one_reads", "S41-4", "t: &t {x: 1}\nb: {<<: !!omap [*t]}\n", False),
    ("a_tagged_merge_sequence_of_two_spelled_single_entries_reads", "S41-4", "b: {<<: !!omap [{x: 1}, {y: 2}]}\n", False),
    ("a_tagged_sequence_standing_as_an_ordinary_value_inside_a_frontier_mapping_refuses", "S41-4", "t: &t {x: 1, y: 2}\nb: {<<: {x: !!omap [*t]}}\n", True),
    ("a_tagged_merge_value_on_an_explicit_entry_reads", "S41-4", "t: &t {x: 1, y: 2}\n? <<\n: !!omap [*t]\n", False),
    ("a_tagged_merge_value_behind_a_frontier_merge_reads", "S41-4", "t: &t {x: 1, y: 2}\nb: {<<: {<<: !!omap [*t], y: 9}}\n", False),
    ("a_judged_element_carrying_a_merge_key_refuses", "S41-4", "t: &t {x: 1, y: 2}\nb: !!omap [{<<: !!omap [*t]}]\n", True),
    ("an_empty_tagged_merge_value_reads", "S41-4", "b: {<<: !!omap []}\n", False),
    ("a_tagged_merge_value_with_spelled_elements_in_block_spelling_reads", "S41-4", "b:\n  <<: !!omap\n    - {x: 1, y: 2}\n", False),
    ("a_tagged_mapping_inside_a_merge_sequence_reads", "S41-4", "b: {<<: [!!omap {x: 1, y: 2}]}\n", False),
    ("an_untagged_anchored_merge_sequence_read_by_alias_afterwards_reads", "S41-5", "t: &t {x: 1, y: 2}\nb: {<<: &a [*t]}\nc: *a\n", False),
    ("a_tagged_merge_sequence_of_mixed_elements_reads", "S41-4", "t: &t {x: 1}\nb: {<<: !!pairs [*t, {y: 2}]}\n", False),
    ("a_tagged_merge_sequence_on_the_key_line_in_block_spelling_reads", "S41-4", "t: &t {x: 1, y: 2}\nb:\n  <<: !!omap [*t]\n", False),
    ("a_tagged_merge_value_beside_an_ordinary_entry_reads", "S41-4", "t: &t {x: 1, y: 2}\nb: {<<: !!omap [*t], z: 3}\n", False),
    ("a_tagged_merge_spelling_on_an_explicit_entry_stands_as_an_ordinary_key", "S41-6", "t: &t {x: 1}\n? !!str <<\n: *t\n", False),
]

PORT_ALONE_PROVENANCE_BY_NAME = {
    "an_alias_standing_as_a_flow_pairs_key_refuses_in_the_port_alone": (
        "PyYAML reads the alias standing as a flow pair's key and "
        "builds the pair; the port refuses it in the words an alias "
        "names a collection standing as a key, which the subset "
        "does not carry, under the collection key standings, the "
        "alias never standing consulted as a judged element because "
        "it stands as a key"
    ),
    "a_later_shallower_merge_use_leaves_a_deeper_anchor_refused_in_the_port_alone": (
        "PyYAML reads the document, the merge use standing after "
        "the judged sequence in the document and shallower than it "
        "flattening the anchor in a filling the arbiter's schedule "
        "runs first; the port refuses it in the another kind "
        "wording, its cure bank standing built in document order "
        "and holding no entry the later use could bank before the "
        "consultation, under the stated limit of S41-7"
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
            "kind": "merge_value_frontier",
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
        "generated_by": "tools/gen_slice41.py against PyYAML 6.0.1, every case but the two named a shared standing",
    }
    with open("tests/conformance/slice41_cases.json", "w", encoding="utf-8") as fh:
        json.dump(payload, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(f"wrote {len(out)} cases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
