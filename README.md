<p align="center">
  <a href="https://github.com/david-engelmann/blindgate">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/blindgate-lockup-dark.svg">
      <img src="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/blindgate-lockup-light.svg" alt="blindgate" height="56">
    </picture>
  </a>
</p>

<h3 align="center">Trace what a CI gate actually opened at the syscall level and diff it against its claimed surface.</h3>

<p align="center">A CI check named <code>docs-check</code> or <code>migration-lint</code> can exit <code>0</code> for months while reading zero files in the folder it claims to guard. <code>blindgate</code> reconstructs the exact file read set from Linux <code>strace</code> logs across forked processes, relative <code>openat</code> descriptors, and symlinks, convicting any check whose reads miss its claimed surface.</p>

<p align="center">
  <a href="https://github.com/david-engelmann/blindgate/blob/main/docs/GUIDE.md"><b>Operator Guide</b></a> |
  <a href="https://david-engelmann.github.io/blindgate/">Published Docs</a> |
  <a href="https://github.com/david-engelmann/blindgate/tree/main/examples">Examples</a> |
  <a href="https://github.com/david-engelmann/blindgate/blob/main/docs/ARCHITECTURE.md">Architecture</a> |
  <a href="https://github.com/david-engelmann/blindgate/blob/main/docs/FORMATS.md">Wire Formats</a> |
  <a href="https://github.com/david-engelmann/blindgate/blob/main/docs/COMPARISON.md">Comparison</a> |
  <a href="https://github.com/david-engelmann/blindgate/blob/main/docs/FAQ.md">FAQ</a> |
  <a href="https://github.com/david-engelmann/blindgate/releases">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/blindgate/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/blindgate/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://david-engelmann.github.io/blindgate/"><img src="https://img.shields.io/badge/docs-GitHub%20Pages-0284c7" alt="Published docs"></a>
  <a href="https://github.com/david-engelmann/blindgate/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.87-informational" alt="MSRV 1.87"></a>
  <a href="https://github.com/david-engelmann/blindgate/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/money-shot.gif" alt="blindgate terminal showcase over synthetic examples" width="900">
</p>

<p align="center"><sub>Every terminal line above comes from running the blindgate release binary against examples/.</sub></p>

## Run it in 30 seconds

Clone the repo, install the prebuilt release binary, and point it at the synthetic inputs in `examples/` (a workflow with two jobs, a config naming the surface each check claims, and one recorded `strace -f` log).

```sh
git clone https://github.com/david-engelmann/blindgate.git
cd blindgate
curl -fsSL https://raw.githubusercontent.com/david-engelmann/blindgate/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
blindgate --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples
```

The installer covers Linux and macOS. On Windows, build from source with the `cargo install` command under [Install](#install) and run the last command the same way. The installer prints one `installed blindgate (v0.22.0, aarch64-apple-darwin) to ...` line on an Apple silicon Mac, and the last command prints the report below, byte for byte the same as `examples/report.txt`.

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

`unit tests` is proven because its run read files under `src/` and `tests/`. `docs check` is unproven because its run read four files and none of them match `docs/*.md`. The report exits `0`. Add `--check` to exit `1` when any check is unproven or has an empty read set, which is how a CI job fails on it.

```sh
blindgate --check --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples > /dev/null; echo "exit $?"
```

```
exit 1
```

Pass `--json` for the sorted-key JSON document (`examples/report.json`), `--evidence` for the pinned `blindgate-evidence/1` downstream JSON document, `--trace-for JOB=PATH` to give one job its own trace, or `--run <command...>` on Linux to capture a live run under `strace`. A `trace` field on each check in the config does the same from the file, as `examples/per-job/` shows.

## What it covers

Blindgate captures what a CI job actually opened and pairs that read set with the surface the check claims to cover. A gate whose read set never touches its surface is reported as unproven, and an empty read set is named outright. The boundary with its siblings is one sentence. Stillgate asks whether it ran, finaltree asks what it ran on, blindgate asks what it read.

| Area | In scope | Out of scope |
| --- | --- | --- |
| Inputs | A GitHub Actions workflow file, a YAML or JSON config naming each check, its job and its claimed surface, and a Linux `strace` log or a live `--run` command | Other CI systems' workflow formats and other tracers' log formats |
| What counts as a read | Successful `O_RDONLY` or `O_RDWR` opens that resolve inside `--root`, followed across forked processes, relative `openat` descriptors, `chdir` and symlinks | Failed syscalls, `O_PATH` and `O_DIRECTORY` metadata opens, and paths written outside `--root`, which are dropped |
| Symlink escapes | Reads that start inside `--root` and resolve outside it are listed as `outside_reads` | Escaped reads never satisfy a claimed surface |
| Surfaces | Glob patterns (`*`, `?`, `[...]`) and directory prefixes, matched case-sensitively | Judging whether the check did anything useful with a file it read |
| Verdicts | `proven`, `unproven`, `empty read set`, rendered as text, `--json`, or `--evidence` (`blindgate-evidence/1`) | Whether the check ran at all (stillgate) or on which tree (finaltree) |
| Platforms | Offline analysis of recorded traces (`--trace`, `--trace-for`) on Linux, macOS and Windows | Live capture (`--run`) anywhere but Linux with `strace` on `PATH` |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/how-it-works-light.svg" alt="How blindgate reconstructs syscall read sets" width="900">
  </picture>
</p>

## Install

Releases carry prebuilt `.tar.gz` archives for Linux and macOS (`x86_64` and `aarch64`) plus a Windows `x86_64` `.zip` archive on the [Releases](https://github.com/david-engelmann/blindgate/releases) page. On Linux and macOS, `install.sh` downloads the latest release archive, verifies its SHA-256 digest, and installs `blindgate` into `$HOME/.local/bin` (override with `BLINDGATE_INSTALL_DIR` or pin a tag with `BLINDGATE_VERSION`). On Windows, extract the release `.zip` or install from source with Cargo below.

To build from source instead, use Cargo with Rust 1.87 or newer.

```sh
cargo install --git https://github.com/david-engelmann/blindgate --locked
```

From a checkout of this repo, `cargo build --release --locked` leaves the binary at `target/release/blindgate`.

## Recording traces in CI

When you record a trace yourself inside a Linux CI job for offline analysis, pass `-f` and the full descriptor and process syscall set so child processes and relative `openat` descriptors resolve.

```sh
strace -f -e trace=open,openat,openat2,chdir,fchdir,close,close_range,dup,dup2,dup3,fcntl,clone,fork,vfork,clone3,execve,execveat -o trace.log -- pytest -q
```

`examples/github-actions-blindgate.yml` is a complete single-job workflow that records a `pytest` run this way and checks that the run read its claimed surface, and the [Operator Guide](https://github.com/david-engelmann/blindgate/blob/main/docs/GUIDE.md) walks through it. `blindgate --completions bash` (or `zsh`, `fish`, `powershell`) prints a shell completion script.

## Verification

The Linux CI job runs the test suite, the format check and the linter. The macOS and Windows jobs build and run the tests. To run the same checks locally, plus a packaging check, use these commands.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo package --locked
```

## The Gate Truth Suite

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite architecture" width="900">
  </picture>
</p>

| Tool | Question answered | Primary evidence |
| --- | --- | --- |
| [stillgate](https://github.com/david-engelmann/stillgate) | Did the required check actually run? | Branch protection, workflow YAML, and job history |
| [finaltree](https://github.com/david-engelmann/finaltree) | What exact tree did the gate run on? | Working-tree SHA-256 fingerprint bound to stamped logs |
| [blindgate](https://github.com/david-engelmann/blindgate) | What files did the gate actually read? | Linux `strace` descriptor and path reconstruction |
| [ostensible](https://github.com/david-engelmann/ostensible) | Can the test actually fail? | Static tautology scan and `pytest` mutations |
| [canaryfield](https://github.com/david-engelmann/canaryfield) | Does the harness catch planted defects? | Seeded defect classes scored across real gates |
| [greenharvest](https://github.com/david-engelmann/greenharvest) | Which tests earn their CI runtime? | Exact rational value ranking and reversible quarantine |

## Documentation

| If you want to... | Read |
| --- | --- |
| Browse the searchable handbook with diagrams | [Published documentation](https://david-engelmann.github.io/blindgate/) |
| Install, wire it into CI, and read every option and exit code | [Operator Guide](https://github.com/david-engelmann/blindgate/blob/main/docs/GUIDE.md) |
| Run the inputs and reports behind the first run above | [Examples](https://github.com/david-engelmann/blindgate/tree/main/examples) |
| Understand parser bounds, engine phases, and containment invariants | [Architecture](https://github.com/david-engelmann/blindgate/blob/main/docs/ARCHITECTURE.md) |
| Integrate the text, JSON, or `blindgate-evidence/1` formats into other tools | [Wire Formats](https://github.com/david-engelmann/blindgate/blob/main/docs/FORMATS.md) |
| Compare `blindgate` against existing linters, coverage, and mutators | [Comparison](https://github.com/david-engelmann/blindgate/blob/main/docs/COMPARISON.md) and [FAQ](https://github.com/david-engelmann/blindgate/blob/main/docs/FAQ.md) |
| Review threat boundaries, vulnerability reporting, and contribution gates | [Security Policy](https://github.com/david-engelmann/blindgate/blob/main/SECURITY.md) and [Contributing](https://github.com/david-engelmann/blindgate/blob/main/CONTRIBUTING.md) |

## Status

The local seed is done and the repo stands on GitHub. The 403 refusals the seed week recorded no longer hold, and work lands through pull requests. The contract in CONTRACT.md holds the obligations for this repo. AGENTS.md stands in this repo, the canonical template of the program with this repo's annex below its marked line.

The tool is the Rust crate alone, and the Python package it replaces is retired. The crate opened as slice 1 with the reader model, the line classification, the canonical scoping, and the openat reading, and the port slices that followed carried the parse entry whole, the file reading entries and the live capture, the config and workflow and analysis and report modules, and the evidence format those results imply. The command line stands in the crate's binary shell, scanning its arguments under the model the contract states, and the example reports under examples regenerate byte identical on every head. The gate is cargo test, and the suite carries the conformance batteries the Python package produced over its own recordings beside the crate's own tests.

Pinned formats stand at blindgate-evidence/1.

## Licence

MIT. See LICENSE.
