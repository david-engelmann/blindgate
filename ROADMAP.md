# Blindgate Roadmap

This roadmap tracks shipped milestones and planned launch follow-ups under the contract-first program in [CONTRACT.md](CONTRACT.md). Closed round records live in the program records repository.

## Shipped (`v0.15.0` through `v0.23.0`)

- **Core syscall reconstruction (`v0.15.0`, Slices 1 through 26)** Pure-Rust `strace` parser, per-PID directory and descriptor tracking across `clone`/`fork`/`vfork`/`clone3` and `execve`, canonical `--root` symlink containment, PyYAML-arbitrated YAML subset readers, and `blindgate-evidence/1`.
- **Cross-platform builds and CI checks (`v0.16.0`, Slice 27)** Linux, macOS, and Windows builds, `-V`/`--version`, and `--check` CI enforcement exit code.
- **Live `--run` remainder and Windows scope (`v0.17.0`, Slice 28)** Remainder separation, platform temp capture files, and Windows slash-domain scoping.
- **Shell completions and Operator Guide (`v0.18.0`, Slice 29)** Zero-dependency `--completions` for `bash`, `zsh`, `fish`, and `powershell`.
- **Supply-chain hardening (`v0.19.0`, Slice 30)** `cargo-deny` CI checks and Windows release `.zip` archives.
- **YAML block tabs and `openat2` resolve (`v0.20.0` and `v0.21.0`, Slices 31 and 32)** Tabbed block scalar content and kernel-probed `RESOLVE_BENEATH`, `RESOLVE_IN_ROOT`, and `RESOLVE_NO_SYMLINKS` modeling.
- **Evidence CLI door (`v0.22.0`, Slice 33)** Direct `--evidence` flag emitting pinned `blindgate-evidence/1` documents and deterministic release archives.
- **Launch perfection (`v0.23.0`, Slice 34)** `TraceFs` and `VirtualFs` in-memory scoping, `wasm32-unknown-unknown` support, zero-server browser WASM Syscall Playground, reusable `action.yml`, Windows `install.ps1`, Homebrew formula, reproducible `examples/bench.rs`, agent skill and plugin manifests, deterministic brand media, and 12-chapter handbook.

## Planned Beyond `v0.23.0`

- **Registry distribution** Publish `blindgate` on `crates.io` via OIDC Trusted Publishing and maintain a live Homebrew tap update on release tags.
- **Additional `openat2` and tracer surfaces** Evaluate `RESOLVE_NO_XDEV` and `RESOLVE_NO_MAGICLINKS` as real kernel trace corpora demand.
- **Downstream Gate Truth integration** Deepen `blindgate-evidence/1` workflow examples pairing `stillgate`, `finaltree`, `blindgate`, and `tameshi`.
