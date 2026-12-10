# Syscall Playground

The [Blindgate Syscall Playground](https://david-engelmann.github.io/blindgate/playground/) runs the real Rust `blindgate` engine compiled to `wasm32-unknown-unknown` inside browser memory. Zero server calls, zero API keys, and zero local setup are required.

## What Runs Inside the Browser

The browser page loads `blindgate_playground.wasm`, which calls `blindgate::parse_workflow_jobs_str`, `blindgate::parse_config_str`, `blindgate::parse_trace_with_fs` backed by `blindgate::VirtualFs`, `blindgate::analyse_judged`, and the official text, JSON, and `blindgate-evidence/1` renderers. Verdicts, `read_set`, `reads_in_surface`, and `outside_reads` match the native CLI byte for byte.

## Six Curated Presets

1. **Green CI Blindspot** Mirrors `examples/`, proving `unit-tests` while convicting `docs-check` as `unproven`.
2. **Per-Job Mixed Verdicts** Mirrors `examples/per-job/`, combining a `proven` check and an `empty read set` check from separate trace buffers.
3. **Symlink Escape Trap** Maps `docs/guide.md` to `/etc/passwd` in `VirtualFs` so the read isolates into `outside_reads` rather than proving `docs/*.md`.
4. **Fork + `dup2` + `O_CLOEXEC`** Demonstrates per-PID directory inheritance, duplicated directory descriptors, `fchdir`, and close-on-exec descriptor closing across `execve`.
5. **`openat2` Resolve Flags** Demonstrates `RESOLVE_IN_ROOT` rebasing, `RESOLVE_BENEATH` clamped relative opens alongside an `EXDEV` refusal, and `RESOLVE_NO_SYMLINKS` lexical containment.
6. **Metadata-Only Trap** Shows why `O_PATH`, `O_DIRECTORY`, `O_WRONLY`, and `ENOENT` opens yield `empty read set`.

## Local Build

```sh
wasm-pack build playground --target web --out-dir target/pkg --no-opt
```
