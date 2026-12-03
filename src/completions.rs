//! The shell completion scripts the completions door prints.
//!
//! Each script is a static text the binary carries, zero
//! dependency in every shell, naming every long flag of the
//! parser's flag table. The valued flags complete file paths
//! at their value positions in each shell's ordinary
//! spelling, and the completions flag completes its shell
//! names at its own.

/// The completion script for one shell, by its door name.
pub fn script(shell: &str) -> Option<&'static str> {
    match shell {
        "bash" => Some(BASH),
        "zsh" => Some(ZSH),
        "fish" => Some(FISH),
        "powershell" => Some(POWERSHELL),
        _ => None,
    }
}

const BASH: &str = "\
# bash completion for blindgate
_blindgate() {
    local cur prev line eq_prefix
    COMPREPLY=()
    eq_prefix=\"\"
    cur=\"${COMP_WORDS[COMP_CWORD]}\"
    if [ \"$COMP_CWORD\" -gt 0 ]; then
        prev=\"${COMP_WORDS[COMP_CWORD-1]}\"
    else
        prev=\"\"
    fi
    if [[ \"$cur\" == \"=\" && \"$COMP_CWORD\" -ge 1 ]]; then
        prev=\"${COMP_WORDS[COMP_CWORD-1]}\"
        cur=\"\"
    elif [[ \"$prev\" == \"=\" && \"$COMP_CWORD\" -ge 2 ]]; then
        prev=\"${COMP_WORDS[COMP_CWORD-2]}\"
    elif [[ \"$cur\" == --*=* ]]; then
        prev=\"${cur%%=*}\"
        eq_prefix=\"${prev}=\"
        cur=\"${cur#*=}\"
    fi
    case \"$prev\" in
        --workflow|--config|--trace|--trace-for)
            while IFS= read -r line; do COMPREPLY+=(\"${eq_prefix}${line}\"); done < <(compgen -f -- \"$cur\")
            compopt -o filenames 2>/dev/null || true
            return 0
            ;;
        --root)
            while IFS= read -r line; do COMPREPLY+=(\"${eq_prefix}${line}\"); done < <(compgen -d -- \"$cur\")
            compopt -o filenames 2>/dev/null || true
            return 0
            ;;
        --completions)
            while IFS= read -r line; do COMPREPLY+=(\"${eq_prefix}${line}\"); done < <(compgen -W \"bash zsh fish powershell\" -- \"$cur\")
            return 0
            ;;
    esac
    if [[ \"$cur\" == -* ]]; then
        COMPREPLY=( $(compgen -W \"--help --workflow --config --trace --trace-for --run --json --evidence --root --version --check --completions\" -- \"$cur\") )
        return 0
    fi
    while IFS= read -r line; do COMPREPLY+=(\"$line\"); done < <(compgen -f -- \"$cur\")
    compopt -o filenames 2>/dev/null || true
    return 0
}
complete -F _blindgate blindgate
";

const ZSH: &str = "\
#compdef blindgate

_blindgate_trace_for() {
    compset -P '*='
    _files
}

_blindgate() {
    _arguments \\
        '(-h --help)'{-h,--help}'[show this help message and exit]' \\
        '(-V --version)'{-V,--version}'[print the version and exit]' \\
        '--workflow=[GitHub Actions workflow file]:workflow file:_files' \\
        '--config=[config file declaring the checks]:config file:_files' \\
        '--trace=[an existing strace openat log to analyse]:trace file:_files' \\
        '--trace-for=[a per job strace log that overrides the config trace]:job path:_blindgate_trace_for' \\
        '--run[a command to run under strace and analyse]:command:_command_names' \\
        '--json[render the report as JSON]' \\
        '--evidence[render the blindgate-evidence/1 JSON document]' \\
        '--check[exit 1 when a check is unproven or empty]' \\
        '--root=[repo root the read set is scoped to]:root directory:_files -/' \\
        '--completions=[print a shell completion script and exit]:shell:(bash zsh fish powershell)'
}

_blindgate \"$@\"
";

const FISH: &str = "\
complete -c blindgate -s h -l help -d \"show this help message and exit\"
complete -c blindgate -s V -l version -d \"print the version and exit\"
complete -c blindgate -l workflow -r -d \"GitHub Actions workflow file\"
complete -c blindgate -l config -r -d \"config file declaring the checks\"
complete -c blindgate -l trace -r -d \"an existing strace openat log to analyse\"
complete -c blindgate -l trace-for -r -d \"a per job strace log that overrides the config trace\"
complete -c blindgate -l run -d \"a command to run under strace and analyse\"
complete -c blindgate -l json -d \"render the report as JSON\"
complete -c blindgate -l evidence -d \"render the blindgate-evidence/1 JSON document\"
complete -c blindgate -l check -d \"exit 1 when a check is unproven or empty\"
complete -c blindgate -l root -r -d \"repo root the read set is scoped to\"
complete -c blindgate -l completions -x -a \"bash zsh fish powershell\" -d \"print a shell completion script and exit\"
";

const POWERSHELL: &str = "\
Register-ArgumentCompleter -CommandName blindgate -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $flags = @(
        '--help',
        '--workflow',
        '--config',
        '--trace',
        '--trace-for',
        '--run',
        '--json',
        '--evidence',
        '--root',
        '--version',
        '--check',
        '--completions'
    )
    $previous = $commandAst.CommandElements |
        Select-Object -Skip 1 |
        Where-Object { $_.Extent.EndOffset -lt $cursorPosition } |
        Select-Object -Last 1
    if ($previous -and $previous.Extent.Text -eq '--completions') {
        'bash', 'zsh', 'fish', 'powershell' |
            Where-Object { $_ -like \"$wordToComplete*\" } |
            ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
            }
        return
    }
    if ($previous -and $previous.Extent.Text -in @('--workflow', '--config', '--trace', '--trace-for', '--root')) {
        Get-ChildItem -Path \"$wordToComplete*\" -ErrorAction SilentlyContinue |
            ForEach-Object {
                $val = if ($_.FullName -match \"[\\s']\") { \"'\" + ($_.FullName -replace \"'\", \"''\") + \"'\" } else { $_.FullName }
                [System.Management.Automation.CompletionResult]::new($val, $_.Name, 'ParameterValue', $_.FullName)
            }
        return
    }
    $flags |
        Where-Object { $_ -like \"$wordToComplete*\" } |
        ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_)
        }
}
";
