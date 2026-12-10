# CLI Reference

`blindgate` reads process arguments as raw bytes and provides deterministic exit codes for local inspection and CI gates.

## Synopsis

```text
usage: blindgate [-h] [-V] --workflow WORKFLOW --config CONFIG [--trace TRACE]
                 [--trace-for JOB=PATH] [--run ...] [--json] [--evidence] [--check] [--root ROOT] [--completions SHELL]
```

## Options

| Flag | Value | Description |
| --- | --- | --- |
| `-h`, `--help` | None | Print help text and exit `0` |
| `-V`, `--version` | None | Print crate name and version and exit `0` |
| `--workflow` | `WORKFLOW` | GitHub Actions workflow YAML file declaring jobs |
| `--config` | `CONFIG` | Check and surface config (`.yml`, `.yaml`, or `.json`) |
| `--trace` | `TRACE` | Shared `strace` log for checks lacking own or override traces |
| `--trace-for` | `JOB=PATH` | Repeatable per-job trace override (relative to config folder) |
| `--run` | `...` | Live command executed under Linux `strace` |
| `--json` | None | Render sorted-key JSON report (mutually exclusive with `--evidence`) |
| `--evidence` | None | Render pinned `blindgate-evidence/1` JSON document |
| `--check` | None | Exit `1` if any check is `unproven` or `empty read set` |
| `--root` | `ROOT` | Canonical root boundary (defaults to current working directory) |
| `--completions` | `SHELL` | Print completion script for `bash`, `zsh`, `fish`, or `powershell` |

## Exit Codes

- `0` Analysis succeeded (and under `--check`, every check finished `proven`), or `--help` / `--version` / `--completions` answered.
- `1` `--check` was set and at least one check finished `unproven` or `empty read set`.
- `2` Argument error, ambiguous flag prefix, invalid workflow/config/trace, unknown job, or missing `strace` under `--run`.

## Unambiguous Long Flag Prefixes

`blindgate` accepts unique long-flag prefixes (`--v` for `--version`, `--ev` for `--evidence`, `--ch` for `--check`, `--con` for `--config`, `--comp` for `--completions`). Ambiguous prefixes such as `--c` or `--co` or `--tr` refuse with exit `2`. Place `blindgate` flags ahead of `--run`, because spaced `--run` stops ambiguity prescanning, drops a single leading `--` immediately after `--run` if present, and forwards every remaining token (including later `--` separators) to the child process.
