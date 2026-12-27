//! The slice 43 pins the contract names: a root state
//! stands in the trace parse beside the directory state,
//! set by a chroot or pivot_root line with a recorded
//! success under S43-2, judging an absolute spelling by
//! its settlement under the root under S43-3, shared and
//! copied and dropped with the directory state under
//! S43-4, the two calls joining the reassembly family
//! and the capture set under S43-5, and the spaced flag
//! list rider standing under S43-6, with the unchanged
//! past holding under S43-7.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use blindgate::parse_trace;

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Tree {
    base: PathBuf,
    root: PathBuf,
}

fn fresh_tree() -> Tree {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!("blindgate-slice43-{}-{n}", std::process::id()));
    let root = base.join("project");
    fs::create_dir_all(&root).expect("the pin tree stands");
    let root = fs::canonicalize(&root).expect("the pin root resolves");
    let base = root.parent().expect("the pin base stands").to_path_buf();
    Tree { base, root }
}

fn write(tree: &Tree, rel: &str, text: &str) {
    let target = tree.base.join(rel);
    fs::create_dir_all(target.parent().expect("the write parent stands"))
        .expect("the write parent is made");
    fs::write(&target, text).expect("the pin file stands");
}

fn judge(tree: &Tree, trace: &str) -> (Vec<String>, Vec<String>) {
    let read = parse_trace(trace, &tree.root).expect("the trace reads");
    (read.reads, read.outside_reads)
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn test_a_chroot_then_an_absolute_read_on_the_surface_counts() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/file.txt", "root file\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chroot_then_an_absolute_read_lands_at_its_rebased_place() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let root = tree
        .root
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let trace = format!(
        "100 chroot(\"{root}/sub\") = 0\n\
         100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chroot_descriptor_opened_by_absolute_spelling_records_the_rebased_directory() {
    let tree = fresh_tree();
    write(&tree, "project/sub/deep/file3.txt", "deep file3\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"/deep\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat(3, \"file3.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/deep/file3.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chroot_climbing_absolute_spelling_settles_at_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/file2.txt", "root file2\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"/../file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_second_chroot_resolves_its_name_under_the_first_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/inner/file4.txt", "inner file4\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chroot(\"/inner\") = 0\n\
                 100 openat(AT_FDCWD, \"/file4.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/inner/file4.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_pivot_root_then_an_absolute_read_counts_at_its_rebased_place() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/file2.txt", "root file2\n");
    let trace = "100 pivot_root(\"sub\", \"old\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_clone_fs_after_a_chroot_shares_the_root_state() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/deep/onlydeep.txt", "deep only\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 clone(child_stack=NULL, flags=CLONE_FS|SIGCHLD) = 101\n\
                 101 chroot(\"deep\") = 0\n\
                 100 openat(AT_FDCWD, \"/onlydeep.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["deep/onlydeep.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_clone_without_clone_fs_copies_the_root_state() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/sub/deep/file6.txt", "deep file6\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 clone(child_stack=NULL, flags=SIGCHLD) = 101\n\
                 101 chroot(\"/deep\") = 0\n\
                 101 openat(AT_FDCWD, \"/file6.txt\", O_RDONLY) = 3\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/deep/file6.txt", "sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_exit_line_drops_the_root_state_of_its_process() {
    let tree = fresh_tree();
    write(&tree, "project/sub/before.txt", "sub before\n");
    write(&tree, "project/sub/file.txt", "sub file\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"/before.txt\", O_RDONLY) = 3\n\
                 100 +++ exited with 0 +++\n\
                 100 openat(AT_FDCWD, \"/file.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/before.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_split_chroot_pair_sets_the_root_state_at_the_resumed_line() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 chroot(\"sub\" <unfinished ...>\n\
                 100 <... chroot resumed>) = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_split_pivot_root_pair_sets_the_root_state_at_the_resumed_line() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 pivot_root(\"sub\", \"old\" <unfinished ...>\n\
                 100 <... pivot_root resumed>) = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_the_live_capture_set_records_chroot_and_pivot_root() {
    let text = fs::read_to_string(repo_root().join("src/entries.rs"))
        .expect("the entries file stands in the repo");
    let start = text.find("trace=").expect("the capture set stands spelled");
    let rest = &text[start + "trace=".len()..];
    let list = rest.split('"').next().expect("the capture list stands");
    let names: Vec<&str> = list.split(',').collect();
    assert!(
        names.contains(&"chroot"),
        "the capture set names chroot, standing as {list}"
    );
    assert!(
        names.contains(&"pivot_root"),
        "the capture set names pivot_root, standing as {list}"
    );
}

#[test]
fn test_a_chroot_to_a_directory_missing_at_read_time_still_rebases_by_its_settled_path() {
    let tree = fresh_tree();
    write(&tree, "project/file.txt", "root file\n");
    let trace = "100 chroot(\"gone\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["gone/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_spaced_clone_flag_list_shares_the_descriptor_table() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 clone(child_stack=NULL, flags=SIGCHLD | CLONE_FILES) = 101\n\
                 101 close(3) = 0\n\
                 100 fchdir(3) = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_spaced_clone_flag_list_shares_the_directory_state() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 clone(child_stack=NULL, flags=SIGCHLD | CLONE_FS) = 101\n\
                 101 chdir(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_failed_chroot_sets_no_root_state() {
    let tree = fresh_tree();
    write(&tree, "project/file.txt", "root file\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 chroot(\"sub\") = -1 EPERM (Operation not permitted)\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3\n\
                 100 openat(AT_FDCWD, \"file.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chroot_without_a_recorded_return_sets_no_root_state() {
    let tree = fresh_tree();
    write(&tree, "project/file.txt", "root file\n");
    let trace = "100 chroot(\"sub\") = ?\n\
                 100 openat(AT_FDCWD, \"/file.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_relative_read_after_a_chroot_reads_as_it_reads_today() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chroot_into_a_directory_outside_the_root_leaves_absolute_reads_dropped_unnamed() {
    let tree = fresh_tree();
    write(&tree, "outside/secret.txt", "outside secret\n");
    write(&tree, "project/file.txt", "root file\n");
    let base = tree
        .base
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let trace = format!(
        "100 chroot(\"{base}/outside\") = 0\n\
         100 openat(AT_FDCWD, \"/secret.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_unspaced_flag_list_reads_as_it_reads_today() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 clone(child_stack=NULL, flags=SIGCHLD|CLONE_FILES) = 101\n\
                 101 close(3) = 0\n\
                 100 fchdir(3) = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chroot_parent_name_at_the_root_stays_at_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file.txt", "sub file\n");
    write(&tree, "project/file.txt", "root file\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chdir(\"sub\") = 0\n\
                 100 chroot(\"..\") = 0\n\
                 100 openat(AT_FDCWD, \"/file.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_no_symlinks_absolute_read_under_a_chroot_settles_under_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file.txt", "sub file\n");
    write(&tree, "project/file.txt", "root file\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 openat2(AT_FDCWD, \"/file.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_flag_list_with_an_empty_token_keeps_the_standing_reading() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 clone(child_stack=NULL, flags=SIGCHLD| |CLONE_FS) = 101\n\
                 101 chdir(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_spaced_clone3_flag_list_shares_the_directory_state() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 clone3({flags=SIGCHLD | CLONE_FS, exit_signal=SIGCHLD} => {parent_tid=[101]}, 88) = 101\n\
                 101 chdir(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_spaced_kept_clone_half_shares_the_directory_state() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 clone(child_stack=NULL, flags=SIGCHLD | CLONE_FS, <unfinished ...>\n\
                 100 <... clone resumed>) = 101\n\
                 101 chdir(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_spaced_kept_clone3_half_shares_the_directory_state() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 clone3({flags=SIGCHLD | CLONE_FS, <unfinished ...>\n\
                 100 <... clone3 resumed> => {parent_tid=[101]}, 88) = 101\n\
                 101 chdir(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_the_example_reports_stand_byte_identical() {
    let root = repo_root();
    let expected_txt = fs::read_to_string(root.join("examples/report.txt")).expect("report.txt");
    let expected_json = fs::read_to_string(root.join("examples/report.json")).expect("report.json");
    let run = |args: &[&str]| -> (i32, String) {
        let output = Command::new(env!("CARGO_BIN_EXE_blindgate"))
            .args(args)
            .current_dir(&root)
            .output()
            .expect("the binary runs");
        (
            output.status.code().expect("the binary exits with a code"),
            String::from_utf8_lossy(&output.stdout).into_owned(),
        )
    };
    let (code_t, out_t) = run(&[
        "--workflow",
        "examples/workflow.yml",
        "--config",
        "examples/blindgate.yml",
        "--trace",
        "examples/trace.log",
        "--root",
        "examples",
    ]);
    assert_eq!(code_t, 0);
    assert_eq!(out_t, expected_txt);
    let (code_j, out_j) = run(&[
        "--json",
        "--workflow",
        "examples/workflow.yml",
        "--config",
        "examples/blindgate.yml",
        "--trace",
        "examples/trace.log",
        "--root",
        "examples",
    ]);
    assert_eq!(code_j, 0);
    assert_eq!(out_j, expected_json);
}

#[test]
fn test_a_split_pivot_root_pair_split_before_the_comma_sets_the_root_state() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 pivot_root(\"sub\" <unfinished ...>\n\
                 100 <... pivot_root resumed>, \"old\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_split_pivot_root_pair_split_after_the_comma_sets_the_root_state() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 pivot_root(\"sub\", <unfinished ...>\n\
                 100 <... pivot_root resumed> \"old\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_relative_spelling_crossing_the_root_settles_at_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/file2.txt", "root file2\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chdir(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"../file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_relative_spelling_crossing_from_deep_under_the_root_settles_at_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/file2.txt", "root file2\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chdir(\"sub\") = 0\n\
                 100 chdir(\"inner\") = 0\n\
                 100 openat(AT_FDCWD, \"../../file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chdir_parent_step_at_the_root_stays_at_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/sub/top.txt", "sub top\n");
    write(&tree, "project/top.txt", "root top\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chdir(\"sub\") = 0\n\
                 100 chdir(\"..\") = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 3\n\
                 100 openat(AT_FDCWD, \"top.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt", "sub/top.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_relative_spelling_crossing_from_a_descriptor_at_the_root_settles_at_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/file2.txt", "root file2\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"/\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat(3, \"../file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_crossing_directory_open_records_the_directory_the_clamp_names() {
    let tree = fresh_tree();
    write(&tree, "project/sub/deep/file3.txt", "deep file3\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chdir(\"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"../deep\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat(3, \"file3.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/deep/file3.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_absolute_chdir_target_under_a_standing_root_settles_under_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/deep/file3.txt", "deep file3\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chdir(\"/deep\") = 0\n\
                 100 openat(AT_FDCWD, \"file3.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/deep/file3.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_absolute_chdir_climb_under_a_standing_root_settles_at_the_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/deep/file3.txt", "deep file3\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chdir(\"/../deep\") = 0\n\
                 100 openat(AT_FDCWD, \"file3.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/deep/file3.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_pivot_root_moves_the_directory_in_force_from_the_old_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let trace = "100 pivot_root(\"sub\", \"old\") = 0\n\
                 100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_pivot_root_moves_the_directory_standing_at_a_stood_root() {
    let tree = fresh_tree();
    write(&tree, "project/sub/inner/file.txt", "inner file\n");
    write(&tree, "project/sub/file.txt", "sub file\n");
    let trace = "100 chroot(\"sub\") = 0\n\
                 100 chdir(\"sub\") = 0\n\
                 100 pivot_root(\"/inner\", \"old\") = 0\n\
                 100 openat(AT_FDCWD, \"file.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/inner/file.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_pivot_root_leaves_the_directory_in_force_standing_elsewhere() {
    let tree = fresh_tree();
    write(&tree, "project/other/file.txt", "other file\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    let root = tree
        .root
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let trace = format!(
        "100 chdir(\"other\") = 0\n\
         100 pivot_root(\"{root}/sub\", \"old\") = 0\n\
         100 openat(AT_FDCWD, \"file.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["other/file.txt"]));
    assert_eq!(outside, strings(&[]));
}
