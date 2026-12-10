//! Blindgate asks what a CI gate read while it ran.
//!
//! Given a GitHub Actions workflow file, a config that names each
//! check and the surface it claims, and either a recorded Linux
//! `strace` log or a live capture, the library reconstructs the
//! read set inside the repository root and judges each check
//! `proven`, `unproven`, or `empty read set`.
//!
//! Library callers typically load checks with [`load_config`] and
//! job identifiers with [`load_workflow_jobs`], build a read set
//! with [`read_set_from_log_file`] or [`parse_strace_log`], judge
//! with [`analyse`], and render with [`render_text`],
//! [`render_json`], or [`render_evidence`] (`blindgate-evidence/1`).
//!
//! The reader model in `model` is what a trace read produces. The
//! line classification in `classify` decides whether a text holds
//! a recognizable strace line. Canonical scoping in `scope`
//! resolves a traced path against the root. The parse entry in
//! `parse` turns trace text into that reader model, including
//! directory and descriptor state, split-line reassembly, fork
//! seeding, and exec closings. The entries in `entries` read a
//! trace from a file and capture a live run over the parse.
//!
//! The value model in `value` is what the config and workflow
//! documents read into. The subset reader in `yaml` reads YAML
//! documents. The readers in `config` and `workflow` validate
//! those documents into checks and job ids. The judgements in
//! `analysis` pair checks with read sets and decide verdicts.
//! The renderings in `report` produce the text and JSON reports
//! and the `blindgate-evidence/1` document. The static texts in
//! `completions` are the shell completion scripts the binary
//! prints. The command line lives in the crate's binary.

pub mod analysis;
pub mod classify;
pub mod completions;
pub mod config;
pub mod entries;
pub mod errors;
pub mod model;
pub mod parse;
pub mod report;
mod repr_table;
pub mod scope;
pub mod value;
pub mod workflow;
pub mod yaml;

pub use crate::analysis::{
    analyse, analyse_judged, analyse_with_outside, path_matches_surface, verdict_for, Judgement,
    JudgementPart, SOURCE_OWN_TRACE, SOURCE_SHARED_RUN, SOURCE_SHARED_TRACE,
};
pub use crate::classify::{looks_like_strace, refuse_unshaped_trace};
pub use crate::config::{load_config, parse_config_str, unknown_jobs};
pub use crate::entries::{
    read_set_from_log_file, read_trace_from_log_file, resolve_root, run_traced,
};
pub use crate::errors::BlindgateError;
pub use crate::model::{
    Check, CheckResult, TraceRead, TraceSource, VERDICT_EMPTY, VERDICT_PROVEN, VERDICT_UNPROVEN,
};
pub use crate::parse::{
    parse_strace_log, parse_strace_log_with_fs, parse_trace, parse_trace_with_fs,
    parse_trace_with_switch,
};
pub use crate::report::{
    evidence_document, render_evidence, render_json, render_text, report_to_dict, result_to_dict,
    source_text,
};
pub use crate::scope::{
    canonical_scoped_based_with_fs, realpath_with_fs, OsFs, TraceFs, VirtualFs,
};
pub use crate::value::{parse_json, IntVal, Value};
pub use crate::workflow::{load_workflow_jobs, parse_workflow_jobs_str};
pub use crate::yaml::parse_yaml;
