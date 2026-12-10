# Benchmarks

Throughput and end-to-end latency are measured deterministically with [examples/bench.rs](../examples/bench.rs) against synthetic multi-process traces backed by `VirtualFs` (covering `clone`, `dup2`, `fchdir`, `openat`, `openat2` resolve modeling, symlink escapes into `outside_reads`, metadata-only opens, and `ENOENT` failures).

## Measured Results (`v0.23.0`, Apple Silicon Release Build)

```text
blindgate v0.23.0 benchmark (synthetic VirtualFs)
parse_1k                 lines=1000   iters=200   us/run= 19417.7  syscalls/sec=     51499  reads=61  outside=1
parse_10k                lines=10000  iters=30    us/run=180317.3  syscalls/sec=     55458  reads=61  outside=1
e2e_1k_evidence          lines=1000   iters=200   us/run= 16999.6  syscalls/sec=     58825  evidence_bytes=482
```

## Reproduce Locally

```sh
cargo run --release --example bench
```

## Notes

- Using `VirtualFs` eliminates host filesystem syscall jitter inside the inner loop while exercising full canonical path resolution, symlink escape detection, descriptor tracking, and `openat2` settlement.
- `e2e_1k_evidence` includes YAML workflow parsing, YAML config validation, trace parsing, check analysis, and `blindgate-evidence/1` JSON rendering.
