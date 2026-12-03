//! The slice 30 pins the contract names: the changelog
//! standing current under S30-1, cargo deny running in
//! CI under S30-2, and the windows target standing in
//! the release matrix under S30-3.

use std::path::PathBuf;

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(path).expect("the pinned file reads")
}

#[test]
fn test_the_changelog_names_the_sixteenth_release() {
    let changelog = read("CHANGELOG.md");
    assert!(
        changelog.contains("## 0.16.0 on 2026-11-30"),
        "the changelog names the sixteenth release"
    );
    assert!(
        changelog.contains("Complete slice 27"),
        "the sixteenth entry names its slice"
    );
}

#[test]
fn test_the_changelog_names_the_seventeenth_release() {
    let changelog = read("CHANGELOG.md");
    assert!(
        changelog.contains("## 0.17.0 on 2026-11-30"),
        "the changelog names the seventeenth release"
    );
    assert!(
        changelog.contains("Complete slice 28"),
        "the seventeenth entry names its slice"
    );
}

#[test]
fn test_the_changelog_names_the_eighteenth_release() {
    let changelog = read("CHANGELOG.md");
    assert!(
        changelog.contains("## 0.18.0 on 2026-11-30"),
        "the changelog names the eighteenth release"
    );
    assert!(
        changelog.contains("Complete slice 29"),
        "the eighteenth entry names its slice"
    );
    let at = |heading: &str| changelog.find(heading).expect("the heading stands");
    assert!(
        at("## 0.18.0") < at("## 0.17.0")
            && at("## 0.17.0") < at("## 0.16.0")
            && at("## 0.16.0") < at("## 0.15.0"),
        "the entries stand newest first"
    );
}

#[test]
fn test_the_ci_carries_a_cargo_deny_job() {
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("cargo deny check"),
        "the CI workflow carries a cargo deny job"
    );
    assert!(
        ci.contains("EmbarkStudios/cargo-deny-action"),
        "the deny job runs the cargo deny action"
    );
    assert!(
        ci.contains("command: check"),
        "the deny job runs the check command"
    );
}

#[test]
fn test_the_release_matrix_carries_the_windows_target() {
    let release = read(".github/workflows/release.yml");
    assert!(
        release.contains("x86_64-pc-windows-msvc"),
        "the release matrix carries the windows target"
    );
    let at = release
        .find("x86_64-pc-windows-msvc")
        .expect("the windows target stands");
    assert!(
        release[at..].contains("archive: zip"),
        "the windows entry carries the zip archive kind"
    );
    assert!(
        release.contains("release-assets/*.zip"),
        "the attestation names the zip archives"
    );
}
