# GitHub Actions and CI Integration

Wire `blindgate` into any Linux GitHub Actions workflow using the reusable composite action `david-engelmann/blindgate@v0.23.0` or standalone `strace -f` capture steps.

## Reusable Composite Action

The root `action.yml` installs the SHA-256-verified release binary, runs `blindgate --check`, writes a Markdown verdict table to `$GITHUB_STEP_SUMMARY`, and optionally writes a `blindgate-evidence/1` file for downstream Gate Truth steps.

```yaml
name: verify-ci-coverage

on:
  pull_request:

permissions:
  contents: read

jobs:
  docs-check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install strace
        run: sudo apt-get update && sudo apt-get install -y strace
      - name: Run docs check under strace
        run: |
          strace -f -e trace=open,openat,openat2,chdir,fchdir,close,close_range,dup,dup2,dup3,fcntl,clone,fork,vfork,clone3,execve,execveat -o /tmp/docs-check.trace -- python scripts/check_docs.py
      - name: Prove docs-check actually opened docs
        uses: david-engelmann/blindgate@v0.23.0
        with:
          workflow: .github/workflows/verify-ci-coverage.yml
          config: .github/blindgate.yml
          trace-for: |
            docs-check=/tmp/docs-check.trace
          check: "true"
          evidence-out: blindgate-evidence.json
```

## Action Inputs and Outputs

| Input | Default | Purpose |
| --- | --- | --- |
| `workflow` | Required | Workflow YAML path declaring jobs |
| `config` | Required | Config `.yml`/`.yaml`/`.json` naming checks and surfaces |
| `trace` | Empty | Shared `strace` log path |
| `trace-for` | Empty | Newline-separated `JOB=PATH` overrides |
| `root` | `.` | Repository root boundary |
| `check` | `"true"` | Fail workflow step with exit `1` on unproven or empty verdicts |
| `evidence-out` | Empty | Optional file path for `blindgate-evidence/1` output |
| `version` | `v0.23.0` | Release tag to install |
| `summary` | `"true"` | Append verdict table to `$GITHUB_STEP_SUMMARY` |

Outputs exported on `steps.<id>.outputs` are `exit-code`, `verdict-summary`, `evidence-path`, and `json-report`.

## Cross-Job Trace Artifacts

When multiple jobs run on separate Linux runners, each job can upload its `strace` log as a workflow artifact and one downstream audit job can verify all checks together with `--trace-for`. Because offline trace analysis works on Linux, macOS, and Windows, engineers can also download CI trace artifacts and inspect escapes locally.
