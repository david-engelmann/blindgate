//! The slice 32 pins the contract names: a successful
//! openat2 is judged by the settlement its resolve rule
//! states, clamped at the descriptor's directory under
//! S32-3, under that directory standing as root under
//! S32-4, and by its lexical settlement alone under
//! S32-5, the rules composing under S32-6, the bounds
//! that spend nothing holding under S32-7, and the
//! unchanged past holding under S32-8.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use blindgate::parse_trace;

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Tree {
    base: PathBuf,
    root: PathBuf,
}

fn fresh_tree() -> Tree {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!("blindgate-slice32-{}-{n}", std::process::id()));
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

#[cfg(unix)]
fn link(tree: &Tree, target: &str, rel: &str) {
    let link_path = tree.base.join(rel);
    fs::create_dir_all(link_path.parent().expect("the link parent stands"))
        .expect("the link parent is made");
    std::os::unix::fs::symlink(target, &link_path).expect("the pin link stands");
}

fn judge(tree: &Tree, trace: &str) -> (Vec<String>, Vec<String>) {
    let read = parse_trace(trace, &tree.root).expect("the trace reads");
    (read.reads, read.outside_reads)
}

// Mechanical consequence of Slice 33 strict clippy ptr_arg fix.
fn outside_spelling(path: &Path) -> String {
    let text = path.to_string_lossy().into_owned();
    if cfg!(windows) {
        let body = text
            .strip_prefix("\\\\?\\")
            .or_else(|| text.strip_prefix("\\\\.\\"))
            .unwrap_or(&text);
        return body.replace('\\', "/");
    }
    text
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn test_an_openat2_beneath_a_climbing_spelling_reads_at_its_clamped_landing() {
    let tree = fresh_tree();
    write(&tree, "project/secret.txt", "root secret\n");
    write(&tree, "secret.txt", "parent secret\n");
    let trace = "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat2(3, \"../secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["secret.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_beneath_directory_open_records_the_clamped_directory() {
    let tree = fresh_tree();
    write(&tree, "project/sub/file.txt", "sub file\n");
    write(&tree, "project/file.txt", "root file\n");
    let trace = "100 openat2(AT_FDCWD, \".\", {flags=O_RDONLY|O_DIRECTORY, resolve=0}, 24) = 3\n\
                 100 openat2(3, \"../sub\", {flags=O_RDONLY|O_DIRECTORY, resolve=RESOLVE_BENEATH}, 24) = 4\n\
                 100 openat(4, \"file.txt\", O_RDONLY) = 5";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/file.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_beneath_symlink_target_settles_inside_its_descriptor() {
    if !cfg!(unix) {
        return;
    }
    let tree = fresh_tree();
    write(&tree, "project/escape.txt", "root escape\n");
    write(&tree, "escape.txt", "parent escape\n");
    #[cfg(unix)]
    link(&tree, "../escape.txt", "project/escapelink");
    let trace = "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat2(3, \"escapelink\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["escape.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_in_root_absolute_spelling_reads_under_its_descriptor() {
    let tree = fresh_tree();
    write(&tree, "project/sub/secret.txt", "sub secret\n");
    let trace = "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat2(3, \"/secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/secret.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_in_root_climb_settles_at_its_descriptor() {
    let tree = fresh_tree();
    write(&tree, "project/sub/clamped.txt", "sub clamped\n");
    write(&tree, "project/clamped.txt", "root clamped\n");
    let trace = "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat2(3, \"../clamped.txt\", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["sub/clamped.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_in_root_absolute_symlink_target_rebases_at_its_descriptor() {
    if !cfg!(unix) {
        return;
    }
    let tree = fresh_tree();
    write(&tree, "project/sub/inner.txt", "sub inner\n");
    let root_text = tree.root.to_string_lossy().into_owned();
    let tail = root_text.trim_start_matches('/').to_string();
    write(
        &tree,
        &format!("project/{tail}/sub/inner.txt"),
        "nested inner\n",
    );
    #[cfg(unix)]
    link(
        &tree,
        &tree.root.join("sub").to_string_lossy(),
        "project/dirlink",
    );
    let trace = "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat2(3, \"dirlink/inner.txt\", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&[&format!("{tail}/sub/inner.txt")]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_no_symlinks_read_is_judged_by_its_lexical_settlement() {
    if !cfg!(unix) {
        return;
    }
    let tree = fresh_tree();
    write(&tree, "outside/secret.txt", "outside secret\n");
    #[cfg(unix)]
    link(&tree, "../outside", "project/linkdir");
    let trace = "100 openat2(AT_FDCWD, \"linkdir/secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["linkdir/secret.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_beneath_and_no_symlinks_compose_at_the_clamped_settlement() {
    if !cfg!(unix) {
        return;
    }
    let tree = fresh_tree();
    write(&tree, "outside/secret.txt", "outside secret\n");
    #[cfg(unix)]
    link(&tree, "../outside", "project/linkdir");
    let trace = "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat2(3, \"../linkdir/secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS}, 24) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["linkdir/secret.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_with_a_zero_resolve_reads_as_it_reads_today() {
    let tree = fresh_tree();
    write(&tree, "project/secret.txt", "root secret\n");
    write(&tree, "secret.txt", "parent secret\n");
    let trace = "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat2(3, \"../secret.txt\", {flags=O_RDONLY, resolve=0}, 24) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(
        outside,
        vec![outside_spelling(&tree.base.join("secret.txt"))]
    );
}

#[test]
fn test_a_failed_openat2_under_resolve_flags_judges_nothing() {
    let tree = fresh_tree();
    write(&tree, "project/secret.txt", "root secret\n");
    let trace = "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n\
                 100 openat2(3, \"../secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = -1 EXDEV (Invalid cross-device link)";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_with_no_resolve_field_reads_as_it_reads_today() {
    let tree = fresh_tree();
    write(&tree, "project/src/app.py", "x = 1\n");
    let trace = "100 openat2(AT_FDCWD, \"src/app.py\", {flags=O_RDONLY}, 24) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&["src/app.py"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_with_no_xdev_alone_reads_as_it_reads_today() {
    let tree = fresh_tree();
    write(&tree, "project/sub/inner.txt", "sub inner\n");
    let plain = "100 openat2(AT_FDCWD, \"sub/inner.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_XDEV}, 24) = 3";
    let (reads, outside) = judge(&tree, plain);
    assert_eq!(reads, strings(&["sub/inner.txt"]));
    assert_eq!(outside, strings(&[]));
    if !cfg!(unix) {
        return;
    }
    #[cfg(unix)]
    link(&tree, "sub", "project/innerlink");
    let through_link = "100 openat2(AT_FDCWD, \"innerlink/inner.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_XDEV}, 24) = 4";
    let (reads, outside) = judge(&tree, through_link);
    assert_eq!(reads, strings(&["sub/inner.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_beneath_parent_step_after_a_symlink_component_settles_through_the_link() {
    if !cfg!(unix) {
        return;
    }
    let tree = fresh_tree();
    write(&tree, "project/sub/deep/keep.txt", "keep\n");
    write(&tree, "project/sub/secret.txt", "sub secret\n");
    write(&tree, "project/secret.txt", "root secret\n");
    #[cfg(unix)]
    link(&tree, "sub/deep", "project/hop");
    let beneath = "100 openat2(AT_FDCWD, \"hop/../secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = 3";
    let (reads, outside) = judge(&tree, beneath);
    assert_eq!(reads, strings(&["sub/secret.txt"]));
    assert_eq!(outside, strings(&[]));
    let in_root = "100 openat2(AT_FDCWD, \"hop/../secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 3";
    let (reads, outside) = judge(&tree, in_root);
    assert_eq!(reads, strings(&["sub/secret.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_no_symlinks_read_landing_on_its_own_directory_names_no_file() {
    if !cfg!(unix) {
        return;
    }
    let tree = fresh_tree();
    write(&tree, "project/src/app.py", "print(1)\n");
    write(&tree, "outside/secret.txt", "outside\n");
    #[cfg(unix)]
    link(&tree, "../outside", "project/linkdir");
    let trace = "100 openat2(AT_FDCWD, \"linkdir\", {flags=O_RDONLY|O_DIRECTORY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 3\n\
                 100 openat2(3, \".\", {flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 4";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_with_a_numeric_resolve_reads_by_its_bits() {
    let tree = fresh_tree();
    write(&tree, "project/secret.txt", "root secret\n");
    write(&tree, "project/sub/secret.txt", "sub secret\n");
    let decimal = "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n\
                   100 openat2(3, \"../secret.txt\", {flags=O_RDONLY, resolve=8}, 24) = 4";
    let (reads, outside) = judge(&tree, decimal);
    assert_eq!(reads, strings(&["secret.txt"]));
    assert_eq!(outside, strings(&[]));
    let hexadecimal = "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n\
                       100 openat2(3, \"/secret.txt\", {flags=O_RDONLY, resolve=0x10}, 24) = 4";
    let (reads, outside) = judge(&tree, hexadecimal);
    assert_eq!(reads, strings(&["sub/secret.txt"]));
    assert_eq!(outside, strings(&[]));
}

#[test]
fn test_an_openat2_with_an_unreadable_resolve_value_judges_nothing() {
    let tree = fresh_tree();
    write(&tree, "project/src/app.py", "print(1)\n");
    let trace = "100 openat2(AT_FDCWD, \"src/app.py\", {flags=O_RDONLY, resolve=}, 24) = 3";
    let (reads, outside) = judge(&tree, trace);
    assert_eq!(reads, strings(&[]));
    assert_eq!(outside, strings(&[]));
}
