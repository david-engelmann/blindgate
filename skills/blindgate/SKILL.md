---
name: blindgate
description: Audit CI checks at the Linux syscall boundary using blindgate, reconstruct file read sets from strace -f logs, catch unproven gates or symlink escapes, and emit blindgate-evidence/1 JSON.
---

# Blindgate CI Syscall Audit Skill

Use `blindgate` whenever you need to prove which files a CI check actually opened for reading and diff that read set against the surface the check claims to guard.

## When to Use This Skill

- A CI check exits `0` and you want kernel-level proof that it read files inside its claimed glob or directory prefix.
- You are diagnosing a silent green gate (`unproven` or `empty read set`) or checking for symlink escapes outside `--root` (`outside_reads`).
- You want to wire `david-engelmann/blindgate` into GitHub Actions or export `blindgate-evidence/1` JSON for downstream Gate Truth tools.

## Quick Commands

Run offline verification against a workflow, config, and recorded `strace -f` log on Linux, macOS, or Windows.

```sh
blindgate --workflow .github/workflows/ci.yml --config blindgate.yml --trace trace.log --check
```

Emit pinned `blindgate-evidence/1` JSON.

```sh
blindgate --workflow .github/workflows/ci.yml --config blindgate.yml --trace trace.log --evidence > blindgate-evidence.json
```

Capture a live run on Linux with `strace` on `PATH`.

```sh
blindgate --workflow .github/workflows/ci.yml --config blindgate.yml --check --run -- pytest -q
```

Record a trace inside Linux CI for offline inspection.

```sh
strace -f -e trace=open,openat,openat2,chdir,fchdir,close,close_range,dup,dup2,dup3,fcntl,clone,fork,vfork,clone3,execve,execveat -o trace.log -- pytest -q
```

## Interpreting Verdicts

- `proven` At least one successful read-bearing open (`O_RDONLY` or `O_RDWR`, excluding `O_PATH` and `O_DIRECTORY`) resolved inside `--root` and matched a pattern in `claimed_surface`.
- `unproven` The check read files inside `--root`, yet zero matched `claimed_surface`. Inspect `read_set` vs `claimed_surface` for working-directory drift or broken globs.
- `empty read set` Zero reads resolved inside `--root` (for example failed opens, metadata-only `stat` calls, or missing `-f` on `strace`).
- `outside_reads` Paths whose written form or inside-opened directory descriptor started inside `--root` and escaped outside `--root` through symlink resolution. Outside reads never satisfy a claimed surface.

## Exit Codes

- `0` Analysis succeeded (and under `--check`, every check finished `proven`).
- `1` `--check` was set and at least one check finished `unproven` or `empty read set`.
- `2` Argument refusal, missing or invalid config/workflow/trace file, or missing `strace` under `--run`.
