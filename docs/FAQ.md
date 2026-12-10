# Frequently Asked Questions

## Does Blindgate require Linux?

Only `--run` (live `strace` capture) requires Linux `strace` on `PATH`. Offline trace analysis (`--trace` and `--trace-for`) does not need `strace` locally and runs on Linux, macOS, and Windows. Because traced paths are resolved canonically against `--root` on the analysis machine, analyze offline traces against a matching `--root` directory layout (see the canonical containment rules in [GUIDE.md](GUIDE.md)) so traced reads do not resolve outside `--root` and report `empty read set`.

## Why does `Cargo.toml` specify `rust-version = "1.87"`?

Blindgate's pure-Rust YAML and conformance modules use stabilized Rust 1.87 standard-library integer methods (`is_multiple_of`), verified clean under `cargo clippy -- -D clippy::incompatible_msrv`.

## Do `stat`, `access`, or directory listings count as reading a file?

No. Blindgate intentionally counts only successful read-bearing file descriptor opens (`O_RDONLY` or `O_RDWR` without `O_PATH` or `O_DIRECTORY`). Listing a directory or checking `stat` metadata on `docs/guide.md` without opening its bytes never earns a `proven` verdict.

## What happens if a symlink inside my repo points to `/etc/passwd`?

Blindgate resolves paths canonically against `--root`. Because the written path started inside `--root` and escaped outside `--root` after symlink resolution, `/etc/passwd` is recorded under `outside_reads` rather than `read_set` and cannot satisfy any claimed surface pattern.

## How do I pass child command flags like `--root` or `--` under `--run`?

Place `blindgate` flags such as `--json`, `--evidence`, `--check`, and `--root` before `--run`, then pass the child command afterward. Spaced `--run` consumes every remaining token raw, drops a single leading `--` immediately after `--run` if present, and preserves any `--` inside the child command. For example, run `blindgate --workflow ci.yml --config blindgate.yml --check --run -- pytest -- --slow`.

## Can I test `blindgate` in a browser without installing anything?

Yes. The [Syscall Playground](https://david-engelmann.github.io/blindgate/playground/) compiles the real Rust `blindgate` engine (`VirtualFs` and `parse_trace_with_fs`) to WebAssembly and evaluates workflows, configs, `strace -f` logs, virtual directories, and symlink escapes locally in browser memory.
