//! The slice 45 pins the contract names: a mount
//! standing stands in the trace parse beside the root
//! state and the graft standing, a binding arising at a
//! mount line whose flags carry MS_BIND and not
//! MS_REMOUNT under S45-3, judged by the crossing rule
//! of S44-3 at every site and carrying the copies of
//! its source tree's standings where its flags carry
//! MS_REC, a shadow arising at a plain mount line under
//! S45-4 naming no file of the reading tree, the lines
//! that move no standing standing under S45-5, a move
//! carrying the top standing at its source under S45-6,
//! the stack at a point and the generalized drop under
//! S45-7, mount standing in the capture set and read
//! whole or not at all under S45-2, and the sharing and
//! lifetime and unchanged past under S45-8.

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
    let base = std::env::temp_dir().join(format!("blindgate-slice45-{}-{n}", std::process::id()));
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

fn mkdir(tree: &Tree, rel: &str) {
    fs::create_dir_all(tree.base.join(rel)).expect("the pin directory stands");
}

/// The standard mount fixture, the distilled tree of
/// the grounding's port probes. The source tree stands
/// at project/src with its deep directory and its empty
/// inner directory, the decoy tree at project/mnt
/// holding a file of the source file's own name, the
/// covered directory at project/plain, a file and its
/// decoy for the file bind, the other tree a recursive
/// bind copies from, and the graft arm's trees under
/// project/sub.
fn mount_tree() -> Tree {
    let tree = fresh_tree();
    write(&tree, "project/file2.txt", "root file2\n");
    write(&tree, "project/src/fileS.txt", "source fileS\n");
    write(&tree, "project/src/deep/fileD.txt", "deep fileD\n");
    write(&tree, "project/mnt/fileS.txt", "decoy fileS\n");
    write(&tree, "project/mnt/deep/fileD.txt", "mnt deep fileD\n");
    write(&tree, "project/plain/covered.txt", "covered file\n");
    write(&tree, "project/sfile.txt", "source file\n");
    write(&tree, "project/tfile.txt", "decoy target file\n");
    write(&tree, "project/other/file2.txt", "other file2\n");
    write(&tree, "project/sub/file_new.txt", "sub file new\n");
    write(&tree, "project/sub/old/file2.txt", "decoy file2\n");
    mkdir(&tree, "project/src/inner");
    mkdir(&tree, "project/mnt2");
    mkdir(&tree, "project/moved");
    mkdir(&tree, "project/sub/mnt");
    tree
}

fn judge(tree: &Tree, trace: &str) -> (Vec<String>, Vec<String>) {
    let read = parse_trace(trace, &tree.root).expect("the trace reads");
    (read.reads, read.outside_reads)
}

/// Whether the pin stands skipped off Unix.
///
/// The mount pins of the host spelled idiom read their
/// standings from mount lines spelled at the host root,
/// the strace form of a Unix capture, and the reader's
/// standing design judges a drive spelled host path by
/// its canonical resolution alone, the crossings of a
/// standing standing in the namespace spelled idiom
/// there, so a pin of the host spelled idiom proves its
/// shape on Unix and stands skipped off it, in the form
/// slice 44's symlink pin stands skipped.
fn off_unix() -> bool {
    if !cfg!(unix) {
        eprintln!(
            "the pin stands skipped off Unix, its trace stands in the host spelled mount form"
        );
        return true;
    }
    false
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Spell a path the way a trace log spells it.
///
/// A trace log quotes its path strings, and a backslash
/// or a quote inside one stands escaped there, so a root
/// spelled with backslashes enters the recorded trace
/// text doubled, and the reading decodes it back to the
/// path itself. On a slash platform the spelling is the
/// path unchanged.
fn escape_for_trace(path: &str) -> String {
    path.replace('\\', "\\\\").replace('"', "\\\"")
}

fn root_text(tree: &Tree) -> String {
    escape_for_trace(&tree.root.to_string_lossy())
}

#[test]
fn test_the_live_capture_set_records_mount() {
    let text = fs::read_to_string(repo_root().join("src/entries.rs"))
        .expect("the entries file stands in the repo");
    let start = text.find("trace=").expect("the capture set stands spelled");
    let rest = &text[start + "trace=".len()..];
    let list = rest.split('"').next().expect("the capture list stands");
    let names: Vec<&str> = list.split(',').collect();
    assert!(
        names.contains(&"mount"),
        "the capture set names mount, standing as {list}"
    );
}

#[test]
fn test_a_bind_line_whose_filesystem_type_stands_as_a_bare_address_arises_its_binding() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", 0xb390c8, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_plain_mount_line_whose_data_stands_cut_short_arises_its_shadow() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/plain\", \"tmpfs\", 0, \"size=16m,mode=0755,uid=0,gid=0,shm\"...) = 0\n\
         100 openat(AT_FDCWD, \"{r}/plain/covered.txt\", O_WRONLY|O_CREAT|O_TRUNC) = 3\n\
         100 openat(AT_FDCWD, \"{r}/plain/covered.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_split_mount_line_arises_nothing() {
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL <unfinished ...>\n\
         100 <... mount resumed>) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["mnt/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_absolute_spelling_through_a_bind_reads_the_source_tree() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_descriptor_opened_through_a_bind_records_the_source_directory() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt\", O_RDONLY|O_DIRECTORY) = 3\n\
         100 openat(3, \"fileS.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_relative_spelling_through_a_bind_reads_the_source_tree() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_bind_of_a_file_judges_that_spelling() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/sfile.txt\", \"{r}/tfile.txt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/tfile.txt\", O_RDONLY) = 3\n\
         100 openat(AT_FDCWD, \"{r}/tfile.txt/fileS.txt\", O_RDONLY) = -1 ENOTDIR (Not a directory)"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["sfile.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_recursive_bind_copies_a_standing_submount() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/other\", \"{r}/src/inner\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"{r}/src\", \"{r}/mnt2\", NULL, MS_BIND|MS_REC, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt2/inner/file2.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["other/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_plain_bind_leaves_a_submount_point_judging_the_source_directory() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/other\", \"{r}/src/inner\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/inner/file2.txt\", O_RDONLY) = -1 ENOENT (No such file or directory)"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_bind_under_a_standing_bind_judges_through_both() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"{r}/src/deep\", \"{r}/mnt/deep2\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/deep2/fileD.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/deep/fileD.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_bind_of_the_root_judges_the_whole_tree_at_the_point() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/file2.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_bind_whose_source_settles_through_a_graft_reads_the_source_tree() {
    let tree = mount_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 mount(\"/old/src\", \"/mnt\", NULL, MS_BIND, NULL) = 0\n\
                 100 openat(AT_FDCWD, \"/mnt/fileS.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_bind_whose_flags_carry_the_silent_and_magic_names_arises() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND|MS_REC|MS_SILENT|MS_MGC_VAL, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_write_then_a_read_under_a_shadow_names_no_gate_file() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/plain\", \"tmpfs\", 0, \"size=16m\") = 0\n\
         100 openat(AT_FDCWD, \"{r}/plain/covered.txt\", O_WRONLY|O_CREAT|O_TRUNC) = 3\n\
         100 openat(AT_FDCWD, \"{r}/plain/covered.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_file_written_under_a_shadow_and_read_names_nothing() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/plain\", \"tmpfs\", 0, \"size=16m\") = 0\n\
         100 openat(AT_FDCWD, \"{r}/plain/new.txt\", O_WRONLY|O_CREAT|O_TRUNC) = 3\n\
         100 openat(AT_FDCWD, \"{r}/plain/new.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_descriptor_recorded_under_a_shadow_names_nothing_from_it() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/plain\", \"tmpfs\", 0, \"size=16m\") = 0\n\
         100 openat(AT_FDCWD, \"{r}/plain/new.txt\", O_WRONLY|O_CREAT|O_TRUNC) = 3\n\
         100 openat(AT_FDCWD, \"{r}/plain\", O_RDONLY|O_DIRECTORY) = 4\n\
         100 openat(4, \"new.txt\", O_RDONLY) = 5"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_shadow_stacked_over_a_bind_covers_the_bind_while_it_stands() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"tmpfs\", \"{r}/mnt\", \"tmpfs\", 0, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_WRONLY|O_CREAT|O_TRUNC) = 3\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_umount_dropping_a_shadow_revives_the_covered_tree() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/plain\", \"tmpfs\", 0, \"size=16m\") = 0\n\
         100 umount2(\"{r}/plain\", 0) = 0\n\
         100 openat(AT_FDCWD, \"{r}/plain/covered.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["plain/covered.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_remount_line_after_a_bind_leaves_the_reading_as_the_bind_leaves_it() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"none\", \"{r}/mnt\", NULL, MS_RDONLY|MS_REMOUNT|MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_propagation_lines_leave_every_reading_as_it_stood() {
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"none\", \"/\", NULL, MS_REC|MS_PRIVATE, NULL) = 0\n\
         100 mount(NULL, \"{r}/mnt\", NULL, MS_SHARED, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/file2.txt\", O_RDONLY) = 3\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["file2.txt", "mnt/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_move_carries_a_binding_to_the_new_point() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"{r}/mnt\", \"{r}/moved\", NULL, MS_MOVE, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/moved/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_the_spent_point_of_a_move_reads_the_directory_standing_under_it() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"{r}/mnt\", \"{r}/moved\", NULL, MS_MOVE, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["mnt/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_move_of_a_point_carrying_no_standing_moves_nothing() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/plain\", \"{r}/moved\", NULL, MS_MOVE, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/plain/covered.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["plain/covered.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_move_carries_a_shadow_to_the_new_point() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/plain\", \"tmpfs\", 0, \"size=16m\") = 0\n\
         100 mount(\"{r}/plain\", \"{r}/moved\", NULL, MS_MOVE, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/moved/covered.txt\", O_WRONLY|O_CREAT|O_TRUNC) = 3\n\
         100 openat(AT_FDCWD, \"{r}/moved/covered.txt\", O_RDONLY) = 4\n\
         100 openat(AT_FDCWD, \"{r}/plain/covered.txt\", O_RDONLY) = 5"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["plain/covered.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_bind_over_a_graft_point_shadows_the_graft() {
    let tree = mount_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 mount(\"/old/other\", \"/old\", NULL, MS_BIND, NULL) = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["other/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_graft_dropped_with_a_bind_beneath_revives_the_bind() {
    let tree = mount_tree();
    let trace = "100 mount(\"other\", \"sub/old\", NULL, MS_BIND, NULL) = 0\n\
                 100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3\n\
                 100 umount2(\"/old\", 0) = 0\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt", "other/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_stacked_binds_judge_by_the_top_bind() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"{r}/other\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = -1 ENOENT (No such file or directory)\n\
         100 openat(AT_FDCWD, \"{r}/mnt/file2.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["other/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_one_umount_pops_one_standing_of_two_stacked() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"{r}/other\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 umount2(\"{r}/mnt\", 0) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_umount_of_a_bind_point_drops_the_binding() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 umount2(\"{r}/mnt\", 0) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["mnt/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_umount_dropping_a_shadow_stacked_over_a_bind_revives_the_bind() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"tmpfs\", \"{r}/mnt\", \"tmpfs\", 0, NULL) = 0\n\
         100 umount2(\"{r}/mnt\", 0) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_exec_line_moves_no_binding() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 execve(\"/bin/true\", [\"true\"], 0x555 /* 0 vars */) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_clone_fs_child_reads_through_the_parents_binding() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 clone(child_stack=NULL, flags=CLONE_FS|SIGCHLD) = 101\n\
         101 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3\n\
         101 umount2(\"{r}/mnt\", 0) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["mnt/fileS.txt", "src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_clone_without_clone_fs_copies_the_binding_standing() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 clone(child_stack=NULL, flags=SIGCHLD) = 101\n\
         101 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3\n\
         101 umount2(\"{r}/mnt\", 0) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 4"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_exit_line_drops_the_binding_standing() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3\n\
         100 +++ exited with 0 +++\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 4\n\
         100 openat(AT_FDCWD, \"mnt/fileS.txt\", O_RDONLY) = 5"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["mnt/fileS.txt", "src/fileS.txt"]));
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
fn test_a_bind_whose_source_stands_under_a_shadow_names_nothing_below_its_point() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    write(&tree, "project/tgt/fileX.txt", "decoy fileX\n");
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/plain\", \"tmpfs\", 0, \"size=16m\") = 0\n\
         100 mount(\"{r}/plain/sub\", \"{r}/tgt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/tgt/fileX.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_bind_of_a_shadows_root_names_nothing_below_its_point() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/src\", \"tmpfs\", 0, \"size=16m\") = 0\n\
         100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/w.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_recursive_bind_of_a_shadows_root_names_nothing_below_its_point() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"tmpfs\", \"{r}/src\", \"tmpfs\", 0, \"size=16m\") = 0\n\
         100 mount(\"{r}/src\", \"{r}/mnt2\", NULL, MS_BIND|MS_REC, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt2/w.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_plain_bind_reads_the_source_directory_file_at_a_submount_point() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    write(&tree, "project/src/deep2/file2.txt", "source deep2 file2\n");
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/other\", \"{r}/src/deep2\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/deep2/file2.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/deep2/file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_propagation_line_with_a_named_type_at_a_mount_point_arises_no_shadow() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"none\", \"{r}/mnt\", \"tmpfs\", MS_PRIVATE, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_propagation_line_with_a_named_type_at_the_root_arises_no_shadow() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"none\", \"{r}\", \"tmpfs\", MS_PRIVATE, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/file2.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["file2.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_recursive_propagation_line_with_a_named_type_arises_no_shadow() {
    if off_unix() {
        return;
    }
    let tree = mount_tree();
    let r = root_text(&tree);
    let trace = format!(
        "100 mount(\"{r}/src\", \"{r}/mnt\", NULL, MS_BIND, NULL) = 0\n\
         100 mount(\"none\", \"{r}\", \"tmpfs\", MS_REC|MS_PRIVATE, NULL) = 0\n\
         100 openat(AT_FDCWD, \"{r}/mnt/fileS.txt\", O_RDONLY) = 3"
    );
    let (reads, outside) = judge(&tree, &trace);
    assert_eq!(reads, strings(&["src/fileS.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_pivot_after_a_self_bind_grafts_the_old_root() {
    let tree = mount_tree();
    let trace = "100 mount(\"sub\", \"sub\", NULL, MS_BIND, NULL) = 0\n\
                 100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 openat(AT_FDCWD, \"/file_new.txt\", O_RDONLY) = 3\n\
                 100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["file2.txt", "sub/file_new.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_a_second_pivot_whose_put_old_crosses_a_binding_grafts_the_old_root() {
    let tree = mount_tree();
    let trace = "100 pivot_root(\"sub\", \"sub/old\") = 0\n\
                 100 mount(\"/old/other\", \"/old\", 0x0, MS_BIND, 0x0) = 0\n\
                 100 pivot_root(\"/old\", \"/old/put\") = 0\n\
                 100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3\n\
                 100 openat(AT_FDCWD, \"/put/file_new.txt\", O_RDONLY) = 4\n\
                 100 openat(AT_FDCWD, \"/put/old/file2.txt\", O_RDONLY) = 5\n\
                 100 umount2(\"/put/old\", 0) = 0\n\
                 100 openat(AT_FDCWD, \"/put/old/file2.txt\", O_RDONLY) = 6";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(
        reads,
        strings(&[
            "file2.txt",
            "other/file2.txt",
            "sub/file_new.txt",
            "sub/old/file2.txt"
        ])
    );
    assert_eq!(outside, strings(&[]));
}
