#!/usr/bin/env python3
"""Generate tests/conformance/slice37_cases.json.

Run from the repository root: python3 tools/gen_slice37.py

The slice 37 battery is recorded against PyYAML 6.0.1. Every case but
three is a shared standing, and that provenance stands stated here
once rather than case by case. An omap or pairs value composes in the
arbiter to a list of pairs in document order, and the port reads it as
the list of one pair mappings the standing model carries, each pair
standing in its own mapping in the list. A reading case records the
value PyYAML reads, in the port's recorded encoding, the generator
rendering the arbiter's pair as the one pair mapping it composes to in
the port. A refusal case records python_error where PyYAML refuses the
document. The three cases whose refusal is the port's alone, the
pairs whose key is a collection under S37-4, the list key in the
braced spelling and in the explicit flow spelling and the mapping
key in the braced spelling, stand in the battery as refusals of the
port alone with their provenance line on each case saying so. The
generator refuses to write the battery when a case parts from the
standing its name states.
"""

import datetime
import json
import sys

import yaml

# (name, source obligation, document, standing)
# The standing is False for a reading, True for a refusal PyYAML
# shares, and "port_refuses" for a refusal of the port alone.
CASES = [
    ("an_omap_tag_reads_a_block_sequence_of_pairs", "S37-3", "a: !!omap\n  - x: 1\n  - y: 2\n", False),
    ("a_pairs_tag_reads_a_block_sequence_of_pairs", "S37-3", "a: !!pairs\n  - x: 1\n  - y: 2\n", False),
    ("an_omap_tag_reads_a_flow_sequence_of_pairs", "S37-3", "a: !!omap [{x: 1}, {y: 2}]\n", False),
    ("a_pairs_tag_reads_a_flow_sequence_at_the_root", "S37-3", "!!pairs [{x: 1}, {y: 2}]\n", False),
    ("an_omap_tag_reads_a_repeated_key_across_pairs", "S37-3", "a: !!omap [{x: 1}, {x: 2}]\n", False),
    ("a_pairs_tag_reads_a_repeated_key_across_pairs", "S37-3", "a: !!pairs [{x: 1}, {x: 2}]\n", False),
    ("an_omap_tag_reads_an_empty_sequence", "S37-3", "a: !!omap []\n", False),
    ("a_pairs_tag_reads_an_empty_sequence", "S37-3", "a: !!pairs []\n", False),
    ("nested_pair_sequences_read_in_both_directions", "S37-3", "a: !!omap [{x: !!pairs [{y: 2}]}]\nb: !!pairs [{x: !!omap [{y: 2}]}]\n", False),
    ("a_pair_whose_value_is_a_collection_and_a_pair_whose_value_is_null", "S37-3", "a: !!omap [{x: [1, 2]}, {y: null}]\n", False),
    ("a_pair_whose_value_is_a_block_scalars_text", "S37-3", "a: !!omap\n  - x: |\n      text\n", False),
    ("pairs_with_an_int_key_a_bool_key_and_a_timestamp_key", "S37-3", "a: !!omap [{42: x}, {true: y}, {2024-01-02: z}]\n", False),
    ("the_verbatim_spelling_reads_and_an_anchor_stands_inside_a_pair", "S37-3", "a: !<tag:yaml.org,2002:omap> [{x: &v 1}, {y: *v}]\n", False),
    ("a_pair_carrying_two_entries_in_flow", "S37-4", "a: !!omap [{x: 1, y: 2}]\n", True),
    ("a_pair_carrying_two_entries_in_block", "S37-4", "a: !!omap\n  - x: 1\n    y: 2\n", True),
    ("a_pair_carrying_no_entry", "S37-4", "a: !!omap [{}]\n", True),
    ("an_element_that_is_a_scalar", "S37-4", "a: !!omap [x]\n", True),
    ("an_element_that_is_a_sequence", "S37-4", "a: !!omap [[x]]\n", True),
    ("the_tag_standing_on_a_scalar", "S37-4", "a: !!omap x\n", True),
    ("the_tag_standing_on_a_mapping", "S37-4", "a: !!omap {x: 1}\n", True),
    ("the_tag_standing_with_no_value_after_it", "S37-4", "a: !!omap\n", True),
    ("a_repeated_key_inside_a_pair_in_flow", "S37-4", "a: !!omap [{x: 1, x: 2}]\n", True),
    ("a_repeated_key_inside_a_pair_in_block", "S37-4", "a: !!omap\n  - x: 1\n    x: 2\n", True),
    ("a_merge_key_inside_a_pair_in_flow", "S37-4", "x: !!omap [{<<: {p: 1}}]\n", True),
    ("a_merge_key_inside_a_pair_in_block", "S37-4", "b: &b {p: 1}\nx: !!omap\n  - <<: *b\n", True),
    ("a_pair_whose_key_is_a_collection", "S37-4", "a: !!omap [{[1]: 2}]\n", "port_refuses"),
    ("a_merge_key_in_an_unbraced_flow_pair", "S37-4", "a: !!omap [<<: {p: 1}]\n", True),
    ("a_merge_key_on_an_explicit_flow_pair", "S37-4", "a: !!omap [? <<: {p: 1}]\n", True),
    ("a_merge_key_with_a_scalar_value_in_flow", "S37-4", "a: !!omap [{<<: 1}]\n", True),
    ("a_merge_key_with_a_scalar_value_in_block", "S37-4", "a: !!omap\n  - <<: 1\n", True),
    ("a_collection_key_on_an_explicit_flow_pair", "S37-4", "a: !!omap [? [1]: 2]\n", "port_refuses"),
    ("a_pair_whose_key_is_a_mapping", "S37-4", "a: !!omap [{{x: 1}: 2}]\n", "port_refuses"),
]

PORT_ALONE_PROVENANCE = (
    "PyYAML reads the pair with the list standing as its key; the port "
    "refuses it as a collection standing as a key refuses everywhere in "
    "the subset, the model's keys standing as scalars under PORT4-1, "
    "the one shape of this slice, in its two spellings, that the "
    "arbiter reads and the port refuses under S37-4"
)

PORT_ALONE_PROVENANCE_BY_NAME = {
    "a_pair_whose_key_is_a_mapping": (
        "PyYAML reads the pair with the mapping standing as its key; "
        "the port refuses it as a collection standing as a key "
        "refuses everywhere in the subset, the model's keys standing "
        "as scalars under PORT4-1, the boundary shape of S37-4 in its "
        "braced mapping spelling, standing beside the same shape in "
        "its list spellings, that the arbiter reads and the port "
        "refuses"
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
        # The pair rendering rule of S37-6. The arbiter's pair, a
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
            "kind": "tagged_pair_sequence",
            "name": name,
            "source": source,
        }
        if standing == "port_refuses":
            if python_error:
                print(f"case {name} parts from its stated standing", file=sys.stderr)
                return 1
            case["port_refuses"] = True
            case["provenance"] = PORT_ALONE_PROVENANCE_BY_NAME.get(
                name, PORT_ALONE_PROVENANCE
            )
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
        "generated_by": "tools/gen_slice37.py against PyYAML 6.0.1, every case but the one named a shared standing",
    }
    with open("tests/conformance/slice37_cases.json", "w", encoding="utf-8") as fh:
        json.dump(payload, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(f"wrote {len(out)} cases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
