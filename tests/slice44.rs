//! The slice 44 pins the contract names: a graft
//! standing stands in the trace parse beside the root
//! state, set at a pivot_root line from the second
//! argument settled in the state before the call under
//! S44-2, judging a spelling whose settlement crosses
//! the graft point in the grafted tree under S44-3,
//! carrying the directory and root settings under
//! S44-4, spent and set again by a later pivot under
//! S44-5, dropped by an umount2 line under S44-6 with
//! umount2 standing in the capture set and the
//! reassembly family, shared and copied and dropped
//! with the root state under S44-7, with the unchanged
//! past holding under S44-8.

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
    let base = std::env::temp_dir().join(format!("blindgate-slice44-{}-{n}", std::process::id()));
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

/// The standard graft fixture. The old root stands at
/// project, the new root at project/sub, the decoy at
/// the put_old spelling inside the new root's own tree,
/// and the files the crossings read standing in the
/// trees the kernel reads them in.
fn graft_tree() -> Tree {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/deep/filedeep.txt", "deep filedeep\n");
    write(&tree, "project/inner/fileinner.txt", "inner fileinner\n");
    write(&tree, "project/sub/file_new.txt", "sub file new\n");
    write(&tree, "project/sub/file2.txt", "sub file2\n");
    write(&tree, "project/sub/old/file2.txt", "decoy file2\n");
    write(
        &tree,
        "project/sub/deep/old/file2.txt",
        "deep decoy file2\n",
    );
    write(&tree, "project/oldsub/file_via.txt", "oldsub file via\n");
    tree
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
fn test_a_pivot_root_grafts_the_old_root_at_the_put_old_directory() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_pivot_root_in_the_dot_form_grafts_the_old_root() {
    let tree = graft_tree();
    let trace = "100 chdir(\"sub\") = 0\n\
                 100 pivot_root(\".\", \"old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_pivot_root_with_a_multi_component_put_old_grafts_at_that_directory() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/deep/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/deep/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_put_old_spelled_through_a_symlink_grafts_at_the_resolved_directory() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file_new.txt", "sub file new\n");
    write(
        &tree,
        "project/sub/real/old/file2.txt",
        "real decoy file2\n",
    );
    #[cfg(unix)]
    std::os::unix::fs::symlink("real", tree.base.join("project/sub/link"))
        .expect("the pin link stands");
    if !cfg!(unix) {
        eprintln!("the pin stands skipped off Unix, its fixture stands through a symlink");
        return;
    }
    let trace = "100 pivot_root(\"sub\", \"sub/link/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/link/old/file2.txt\", O_RDONLY) = 3\n\
                 100 openat(AT_FDCWD, \"/real/old/file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_split_pivot_root_pair_grafts_the_old_root_at_the_resumed_line() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\" <unfinished ...>\n\
                 100 <... pivot_root resumed>) = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_put_old_landing_outside_the_new_root_grafts_nothing() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"other/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/old/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_put_old_naming_the_new_root_itself_grafts_nothing() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_failed_pivot_root_grafts_nothing() {
    let tree = graft_tree();
    let trace =
        "100 pivot_root(\"sub\", \"sub/missing\") = -1 ENOENT (No such file or directory)\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_absolute_spelling_through_the_mount_counts_with_no_decoy_standing() {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/sub/file_new.txt", "sub file new\n");
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_relative_spelling_through_the_mount_reads_the_old_roots_file() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_dot_segment_spelling_through_the_mount_reads_the_old_roots_file() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old/deep/../file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_descriptor_opened_through_the_mount_records_the_old_roots_directory() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat(3, \"file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_relative_spelling_from_a_descriptor_inside_the_mount_reads_in_the_old_root() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old/deep\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat(3, \"filedeep.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["deep/filedeep.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_climb_out_of_the_mount_from_a_descriptor_reads_the_new_roots_file() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat(3, \"../file_new.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file_new.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chdir_through_the_mount_stands_in_the_old_root() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 chdir(\"/old/deep\") = 0\n\
                 100 openat(AT_FDCWD, \"filedeep.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["deep/filedeep.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chroot_named_through_the_mount_sets_the_root_in_the_old_root() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 chroot(\"/old/deep\") = 0\n\
                 100 openat(AT_FDCWD, \"/filedeep.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["deep/filedeep.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_second_pivot_at_the_graft_point_makes_the_old_root_the_root() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 pivot_root(\"/old\", \"/old/inner\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_the_carried_graft_of_a_spent_pivot_still_reads() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 pivot_root(\"/old\", \"/old/inner\") = 0\n\
                 100 openat(AT_FDCWD, \"/inner/file_new.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file_new.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_spent_graft_point_reads_the_directory_standing_under_it() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 pivot_root(\"/old\", \"/old/inner\") = 0\n\
                 100 openat(AT_FDCWD, \"/inner/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/old/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_second_pivot_under_a_graft_roots_the_directory_it_names() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 pivot_root(\"/old/oldsub\", \"/old/oldsub/old2\") = 0\n\
                 100 openat(AT_FDCWD, \"/file_via.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["oldsub/file_via.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_the_graft_a_second_pivot_sets_reads_the_root_it_replaced() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 pivot_root(\"/old/oldsub\", \"/old/oldsub/old2\") = 0\n\
                 100 openat(AT_FDCWD, \"/old2/file_new.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file_new.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_chain_of_two_grafts_reads_the_first_old_root() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 pivot_root(\"/old/oldsub\", \"/old/oldsub/old2\") = 0\n\
                 100 openat(AT_FDCWD, \"/old2/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_root_set_through_a_mount_names_no_directory_of_the_put_old_tree() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 chroot(\"/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_climb_out_of_a_grafted_tree_under_a_later_root_crosses_back() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 chdir(\"/old/deep\") = 0\n\
                 100 openat(AT_FDCWD, \"../../old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_umount_of_the_graft_point_drops_the_graft() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 umount2(\"/old\", 0) = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/old/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_detach_umount_of_the_graft_point_drops_the_graft() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 umount2(\"/old\", MNT_DETACH) = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/old/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_split_umount_pair_drops_the_graft_at_the_resumed_line() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 umount2(\"/old\", <unfinished ...>\n\
                 100 <... umount2 resumed> 0) = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/old/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_umount_of_a_directory_holding_no_graft_moves_nothing() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 umount2(\"/inner\", 0) = 0\n\
                 100 openat(AT_FDCWD, \"/file_new.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file_new.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_pivot_after_an_umount_grafts_fresh_at_the_new_point() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 umount2(\"/old\", 0) = 0\n\
                 100 pivot_root(\"/old\", \"/old/inner\") = 0\n\
                 100 openat(AT_FDCWD, \"/inner/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_the_live_capture_set_records_umount2() {
    let text = fs::read_to_string(repo_root().join("src/entries.rs"))
        .expect("the entries file stands in the repo");
    let start = text.find("trace=").expect("the capture set stands spelled");
    let rest = &text[start + "trace=".len()..];
    let list = rest.split('"').next().expect("the capture list stands");
    let names: Vec<&str> = list.split(',').collect();
    assert!(
        names.contains(&"umount2"),
        "the capture set names umount2, standing as {list}"
    );
}

#[test]
fn test_a_clone_fs_child_reads_through_the_parents_graft() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 clone(child_stack=NULL, flags=CLONE_FS|SIGCHLD) = 101\n\
                 101 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3\n\
                 101 umount2(\"/old\", 0) = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt", "sub/old/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_clone_without_clone_fs_copies_the_graft_standing() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 clone(child_stack=NULL, flags=SIGCHLD) = 101\n\
                 101 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3\n\
                 101 umount2(\"/old\", 0) = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_exec_line_moves_no_graft() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 execve(\"/bin/true\", [\"true\"], 0x555 /* 0 vars */) = 0\n\
                 100 openat(AT_FDCWD, \"/file_new.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file_new.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_exit_line_drops_the_graft_standing_of_its_process() {
    let tree = graft_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3\n\
                 100 +++ exited with 0 +++\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4\n\
                 100 openat(AT_FDCWD, \"sub/old/file2.txt\", O_RDONLY) = 5";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt", "sub/old/file2.txt"]));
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
