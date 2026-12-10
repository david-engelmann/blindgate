//! Reproducible throughput benchmark for blindgate trace parsing and evidence emission.

use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use blindgate::{
    analyse_judged, parse_config_str, parse_trace_with_fs, parse_workflow_jobs_str,
    render_evidence, Judgement, TraceSource, VirtualFs, SOURCE_SHARED_TRACE,
};

const WORKFLOW: &str = "\
name: benchmark-ci
on: [pull_request]
jobs:
  unit-tests:
    runs-on: ubuntu-latest
    steps:
      - run: pytest -q
  docs-check:
    runs-on: ubuntu-latest
    steps:
      - run: python scripts/check_docs.py
";

const CONFIG: &str = "\
checks:
  - name: unit tests
    job: unit-tests
    surface:
      - \"src/**\"
      - \"tests/**\"
  - name: docs check
    job: docs-check
    surface:
      - \"docs/*.md\"
";

fn build_synthetic_trace(lines: usize) -> String {
    let mut out = String::with_capacity(lines * 92);
    out.push_str("100 openat(AT_FDCWD, \"src\", O_RDONLY|O_DIRECTORY|O_CLOEXEC) = 3\n");
    out.push_str("100 dup2(3, 10) = 10\n");
    out.push_str("100 clone(child_stack=NULL, flags=CLONE_VM|CLONE_VFORK|SIGCHLD) = 101\n");
    out.push_str("101 fchdir(10) = 0\n");
    out.push_str("101 openat(AT_FDCWD, \"escape.md\", O_RDONLY) = 4\n");
    out.push_str("101 openat2(10, \"../tests/test_core.py\", {flags=O_RDONLY|O_CLOEXEC, resolve=RESOLVE_IN_ROOT}, 24) = 5\n");

    let mut i = 6usize;
    while i < lines {
        let pid = 100 + (i % 4);
        match i % 5 {
            0 => {
                out.push_str(&format!(
                    "{pid} openat(AT_FDCWD, \"src/mod_{}.py\", O_RDONLY|O_CLOEXEC) = 6\n",
                    i % 32
                ));
            }
            1 => {
                out.push_str(&format!(
                    "{pid} openat(AT_FDCWD, \"tests/test_{}.py\", O_RDONLY) = 7\n",
                    i % 16
                ));
            }
            2 => {
                out.push_str(&format!(
                    "{pid} openat(AT_FDCWD, \"/usr/lib/python3/mod_{}.so\", O_RDONLY) = -1 ENOENT (No such file or directory)\n",
                    i % 8
                ));
            }
            3 => {
                out.push_str(&format!(
                    "{pid} openat(AT_FDCWD, \"src\", O_RDONLY|O_PATH|O_DIRECTORY) = 8\n"
                ));
            }
            _ => {
                out.push_str(&format!(
                    "{pid} openat(AT_FDCWD, \"notes/note_{}.txt\", O_RDONLY) = 9\n",
                    i % 12
                ));
            }
        }
        i += 1;
    }
    out
}

fn build_virtual_fs() -> VirtualFs {
    let mut vfs = VirtualFs::new();
    vfs.add_dir("/workspace");
    vfs.add_dir("/workspace/src");
    vfs.add_dir("/workspace/tests");
    vfs.add_dir("/workspace/notes");
    vfs.add_symlink("/workspace/src/escape.md", "/etc/passwd");
    vfs
}

fn bench_parse(label: &str, trace: &str, line_count: usize, iterations: usize, fs: &VirtualFs) {
    let root = Path::new("/workspace");
    // Warm up once before timing.
    let warm = parse_trace_with_fs(trace, root, true, fs).expect("warm trace parses");
    black_box(&warm);

    let start = Instant::now();
    for _ in 0..iterations {
        let parsed = parse_trace_with_fs(black_box(trace), root, true, fs).expect("trace parses");
        black_box(parsed);
    }
    let elapsed = start.elapsed();
    let total_secs = elapsed.as_secs_f64();
    let us_per_run = (total_secs * 1_000_000.0) / iterations as f64;
    let lines_per_sec = (line_count * iterations) as f64 / total_secs;
    println!(
        "{label:<24} lines={line_count:<6} iters={iterations:<5} us/run={us_per_run:>8.1}  syscalls/sec={lines_per_sec:>10.0}  reads={}  outside={}",
        warm.reads.len(),
        warm.outside_reads.len()
    );
}

fn main() {
    let vfs = build_virtual_fs();
    let trace_1k = build_synthetic_trace(1_000);
    let trace_10k = build_synthetic_trace(10_000);
    let root = Path::new("/workspace");

    println!(
        "blindgate v{} benchmark (synthetic VirtualFs)",
        env!("CARGO_PKG_VERSION")
    );
    bench_parse("parse_1k", &trace_1k, 1_000, 200, &vfs);
    bench_parse("parse_10k", &trace_10k, 10_000, 30, &vfs);

    let iters = 200usize;
    let start = Instant::now();
    let mut last_bytes = 0usize;
    for _ in 0..iters {
        let jobs = parse_workflow_jobs_str(WORKFLOW, "workflow.yml").expect("workflow parses");
        let checks = parse_config_str(CONFIG, "blindgate.yml", false).expect("config parses");
        assert!(checks.iter().all(|c| jobs.contains(&c.job)));
        let parsed = parse_trace_with_fs(&trace_1k, root, true, &vfs).expect("trace parses");
        let mut judged = Vec::with_capacity(checks.len());
        for _ in &checks {
            judged.push(Judgement::new(
                parsed.reads.clone(),
                Some(TraceSource {
                    kind: SOURCE_SHARED_TRACE.to_string(),
                    detail: "trace.log".to_string(),
                }),
                parsed.outside_reads.clone(),
            ));
        }
        let results = analyse_judged(&checks, &judged).expect("analysis succeeds");
        let ev = render_evidence(&results);
        last_bytes = ev.len();
        black_box(ev);
    }
    let elapsed = start.elapsed();
    let us_per_run = (elapsed.as_secs_f64() * 1_000_000.0) / iters as f64;
    let lines_per_sec = (1_000 * iters) as f64 / elapsed.as_secs_f64();
    println!(
        "{:<24} lines={:<6} iters={:<5} us/run={:>8.1}  syscalls/sec={:>10.0}  evidence_bytes={}",
        "e2e_1k_evidence", 1_000, iters, us_per_run, lines_per_sec, last_bytes
    );
}
