# Examples

These inputs are the synthetic two-check gate used in the README first run. `workflow.yml` declares the `unit-tests` and `docs-check` jobs. `blindgate.yml` names the surface each check claims. `trace.log` is a recorded `strace -f` log shared by both checks. `report.txt` and `report.json` are the text and JSON reports the current release binary prints for that shared log.

`per-job/` is the same workflow with a `trace` field on each check, pointing at `trace-unit.log` and `trace-docs.log`. `github-actions-blindgate.yml` is a complete single-job GitHub Actions workflow that records a `pytest` run this way and checks that the run read its claimed surface.

## Shared trace

From a checkout of this repository, with `blindgate` on `PATH`.

```sh
blindgate --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples
```

The command exits `0` and prints this report, byte for byte the same as `examples/report.txt`.

```
blindgate report
================

check            unit tests
job              unit-tests
verdict          proven
claimed surface
    src/**
    tests/**
read set
    notes.txt
    src/app.py
    src/util.py
    tests/test_app.py
reads in surface
    src/app.py
    src/util.py
    tests/test_app.py

check            docs check
job              docs-check
verdict          unproven
claimed surface
    docs/*.md
read set
    notes.txt
    src/app.py
    src/util.py
    tests/test_app.py
reads in surface
    none

```

`unit tests` is proven because its run read files under `src/` and `tests/`. `docs check` is unproven because its run read four files and none of them match `docs/*.md`.

```sh
blindgate --check --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples > /dev/null; echo "exit $?"
```

```
exit 1
```

```sh
blindgate --json --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples
```

That command exits `0` and prints the sorted-key JSON document standing in `examples/report.json`.

```sh
blindgate --evidence --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples
```

That command exits `0` and prints the pinned `blindgate-evidence/1` JSON document below.

```json
{
  "format": "blindgate-evidence/1",
  "traces": [
    {
      "check": "unit tests",
      "detail": "shared trace examples/trace.log",
      "observation": "read",
      "surface": "src/**"
    },
    {
      "check": "unit tests",
      "detail": "shared trace examples/trace.log",
      "observation": "read",
      "surface": "tests/**"
    },
    {
      "check": "docs check",
      "detail": "shared trace examples/trace.log",
      "observation": "not read",
      "surface": "docs/*.md"
    }
  ]
}
```

## Per-job traces

Relative `trace` paths in the config resolve against the directory that holds the config file. `--root` is still the synthetic tree in `examples/`.

```sh
blindgate --workflow examples/per-job/workflow.yml --config examples/per-job/blindgate.yml --root examples
```

The command exits `0` and prints this report, byte for byte the same as `examples/per-job/report.txt`.

```
blindgate report
================

check            unit tests
job              unit-tests
trace source     own trace file trace-unit.log
verdict          proven
claimed surface
    src/**
    tests/**
read set
    src/app.py
    src/util.py
    tests/test_app.py
reads in surface
    src/app.py
    src/util.py
    tests/test_app.py

check            docs check
job              docs-check
trace source     own trace file trace-docs.log
verdict          empty read set
claimed surface
    docs/*.md
read set
    none
reads in surface
    none

```

```sh
blindgate --check --workflow examples/per-job/workflow.yml --config examples/per-job/blindgate.yml --root examples > /dev/null; echo "exit $?"
```

```
exit 1
```
