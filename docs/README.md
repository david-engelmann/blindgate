# blindgate Documentation

Blindgate asks what a CI run actually read at the OS syscall boundary and compares that read set against the surface each check claims to certify.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/how-it-works-light.svg" alt="How blindgate works" width="900">
  </picture>
</p>

## Handbook Contents

- [Overview](../README.md) Launch overview, 30-second first run, and scope boundary.
- [Examples](../examples/README.md) The synthetic two-check inputs, with the shared-trace, per-job, and `--evidence` commands and the reports they print.
- [Syscall Playground](PLAYGROUND.md) Zero-server WebAssembly playground running `blindgate` in browser memory.
- [Operator Guide](GUIDE.md) Step-by-step installation, CLI flags, environment preparation, and copy-pasteable GitHub Actions workflows.
- [CLI Reference](CLI.md) Complete flag table, unambiguous prefix rules, and deterministic exit codes.
- [GitHub Actions and CI](CI.md) Reusable `david-engelmann/blindgate@v0.23.0` composite action, job summaries, and cross-job trace artifacts.
- [Architecture](ARCHITECTURE.md) Internal pipeline stages, `TraceFs` and `VirtualFs` isolation invariants, and Gate Truth suite boundaries.
- [Wire Formats](FORMATS.md) Deterministic JSON and human-readable report schemas, status enumerations, and stability rules.
- [Benchmarks](BENCHMARKS.md) Reproducible throughput measurements from `examples/bench.rs`.
- [Comparison](COMPARISON.md) Technical comparison against traditional coverage, linters, mutation frameworks, and sibling Gate Truth tools.
- [FAQ](FAQ.md) Direct answers to common engineering, performance, and CI adoption questions.
- [Changelog](../CHANGELOG.md), [Security Policy](../SECURITY.md), and [Contributing](../CONTRIBUTING.md) Release history, security boundaries, and contribution gates.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/blindgate/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite" width="900">
  </picture>
</p>
