use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

/// Filesystem abstraction used during syscall path resolution and directory tracking.
pub trait TraceFs {
    /// Return the symlink target if `path` is a symbolic link, or `None` otherwise.
    fn read_link(&self, path: &str) -> Option<String>;

    /// Return whether `path` resolves to an existing directory.
    fn is_dir(&self, path: &str) -> bool;
}

/// Real operating-system filesystem implementation of [`TraceFs`].
#[derive(Debug, Clone, Copy, Default)]
pub struct OsFs;

impl TraceFs for OsFs {
    fn read_link(&self, path: &str) -> Option<String> {
        let is_link = fs::symlink_metadata(path)
            .map(|meta| meta.file_type().is_symlink())
            .unwrap_or(false);
        if !is_link {
            return None;
        }
        Some(
            fs::read_link(path)
                .map(|target| target.to_string_lossy().into_owned())
                .unwrap_or_default(),
        )
    }

    fn is_dir(&self, path: &str) -> bool {
        Path::new(path).is_dir()
    }
}

/// Pure in-memory filesystem implementation of [`TraceFs`] for tests and `wasm32`.
#[derive(Debug, Clone, Default)]
pub struct VirtualFs {
    dirs: BTreeSet<String>,
    symlinks: BTreeMap<String, String>,
}

impl VirtualFs {
    /// Construct an empty virtual filesystem containing only `"/"`.
    pub fn new() -> Self {
        let mut dirs = BTreeSet::new();
        dirs.insert("/".to_string());
        Self {
            dirs,
            symlinks: BTreeMap::new(),
        }
    }

    /// Register a directory path and its parent directories.
    pub fn add_dir(&mut self, path: &str) -> &mut Self {
        let folded = slash_fold(path);
        if folded.is_empty() {
            return self;
        }
        let resolved = realpath_with_fs(&folded, self);
        self.insert_dir_ancestors(&resolved, true);
        self
    }

    /// Register a symbolic link at `link_path` pointing to `target`.
    pub fn add_symlink(&mut self, link_path: &str, target: &str) -> &mut Self {
        let folded = slash_fold(link_path);
        if folded.is_empty() {
            return self;
        }
        let normalized = normpath(&folded);
        self.dirs.retain(|d| !is_within(d, &normalized));
        self.insert_dir_ancestors(&normalized, false);
        self.symlinks.insert(normalized, slash_fold(target));
        self
    }

    fn insert_dir_ancestors(&mut self, normalized: &str, include_leaf: bool) {
        let mut current = normalized.to_string();
        let mut is_leaf = true;
        loop {
            if (!is_leaf || include_leaf) && !self.symlinks.contains_key(&current) {
                self.dirs.insert(current.clone());
            }
            let bytes = current.as_bytes();
            let is_drive_root = bytes.len() == 3
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && bytes[2] == b'/';
            if current == "/" || is_drive_root {
                break;
            }
            let raw_parent = lexical_parent(&current);
            let parent = if bytes.len() > 3
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && raw_parent.len() == 2
                && raw_parent.as_bytes()[1] == b':'
            {
                format!("{raw_parent}/")
            } else {
                raw_parent
            };
            if parent == current {
                break;
            }
            current = parent;
            is_leaf = false;
        }
    }
}

impl TraceFs for VirtualFs {
    fn read_link(&self, path: &str) -> Option<String> {
        let key = normpath(&slash_fold(path));
        self.symlinks.get(&key).cloned()
    }

    fn is_dir(&self, path: &str) -> bool {
        let resolved = realpath_with_fs(&slash_fold(path), self);
        self.dirs.contains(&resolved) && !self.symlinks.contains_key(&resolved)
    }
}

/// Settle the dot segments of an absolute path lexically.
pub fn normpath(path: &str) -> String {
    let (prefix, rest) = match path.as_bytes() {
        [drive, b':', ..] if drive.is_ascii_alphabetic() => (&path[..2], &path[2..]),
        _ => ("", path),
    };
    let mut stack: Vec<&str> = Vec::new();
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            part => stack.push(part),
        }
    }
    format!("{prefix}/{}", stack.join("/"))
}

/// Fold a Windows spelled path into the slash domain.
///
/// A path that opens with a drive letter is a Windows
/// spelling, and its backslashes are separators, so they
/// fold to the slash the domain reads. A verbatim prefix
/// ahead of the drive it names folds away with the prefix,
/// the prefix being a spelling of the same drive, which is
/// the form a canonicalized root carries on Windows. Any
/// other spelling stands exactly as it stands, so a slash
/// platform's reading is byte for byte the reading it has
/// today, a backslash inside a POSIX name among them.
pub fn slash_fold(text: &str) -> String {
    let bytes = text.as_bytes();
    let body = if bytes.len() >= 6
        && bytes[0] == b'\\'
        && bytes[1] == b'\\'
        && (bytes[2] == b'?' || bytes[2] == b'.')
        && bytes[3] == b'\\'
        && bytes[4].is_ascii_alphabetic()
        && bytes[5] == b':'
    {
        &text[4..]
    } else {
        text
    };
    let body_bytes = body.as_bytes();
    if body_bytes.len() >= 2 && body_bytes[0].is_ascii_alphabetic() && body_bytes[1] == b':' {
        return body.replace('\\', "/");
    }
    text.to_string()
}

/// Whether a spelling stands absolute in the slash domain.
///
/// A spelling is absolute when it opens with the slash or
/// with a drive letter and the separator behind it, the
/// two absolute forms the domain reads.
pub fn domain_absolute(text: &str) -> bool {
    if text.starts_with('/') {
        return true;
    }
    let bytes = text.as_bytes();
    bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/'
}

pub fn posix_join(first: &str, second: &str) -> String {
    if second.starts_with('/') {
        return second.to_string();
    }
    if first.is_empty() || first.ends_with('/') {
        format!("{first}{second}")
    } else {
        format!("{first}/{second}")
    }
}

fn posix_split(path: &str) -> (String, String) {
    let at = path.rfind('/').map(|index| index + 1).unwrap_or(0);
    let (head, tail) = (&path[..at], &path[at..]);
    let head = if !head.is_empty() && !head.bytes().all(|byte| byte == b'/') {
        head.trim_end_matches('/')
    } else {
        head
    };
    (head.to_string(), tail.to_string())
}

/// Resolve a path the way Python os.path.realpath resolves it.
///
/// The walk settles one component at a time against the
/// filesystem, the way the Python walk settles them. A
/// component that is a symlink is followed by resolving its
/// target against the directory the link stands in, and the
/// walk remembers every link path it has resolved, so a chain
/// of any length resolves to its target and a link met a second
/// time answers from the memory. A link met again while its own
/// resolution is still open is a loop, and there the walk rests
/// the way the Python rests, returning the link as it was
/// spelled with the rest of the path joined unchanged behind
/// it, so a loop names the spelling it was entered by.
pub fn realpath(path: &str) -> String {
    realpath_with_fs(path, &OsFs)
}

/// Resolve a path canonically against a [`TraceFs`] implementation.
pub fn realpath_with_fs(path: &str, fs: &dyn TraceFs) -> String {
    let mut seen: HashMap<String, Option<String>> = HashMap::new();
    let (resolved, _) = join_real_path_with_fs("", path, &mut seen, fs);
    normpath(&resolved)
}

fn join_real_path_with_fs(
    path: &str,
    rest: &str,
    seen: &mut HashMap<String, Option<String>>,
    fs: &dyn TraceFs,
) -> (String, bool) {
    let mut path = path.to_string();
    let mut rest = rest;
    if let Some(stripped) = rest.strip_prefix('/') {
        rest = stripped;
        path = "/".to_string();
    }
    while !rest.is_empty() {
        let (name, remainder) = match rest.find('/') {
            Some(index) => (&rest[..index], &rest[index + 1..]),
            None => (rest, ""),
        };
        rest = remainder;
        if name.is_empty() || name == "." {
            continue;
        }
        if name == ".." {
            if path.is_empty() {
                path = "..".to_string();
            } else {
                let (head, tail) = posix_split(&path);
                path = if tail == ".." {
                    posix_join(&posix_join(&head, ".."), "..")
                } else {
                    head
                };
            }
            continue;
        }
        let newpath = posix_join(&path, name);
        let Some(target) = fs.read_link(&newpath) else {
            path = newpath;
            continue;
        };
        match seen.get(&newpath) {
            Some(Some(resolved)) => {
                path = resolved.clone();
                continue;
            }
            Some(None) => return (posix_join(&newpath, rest), false),
            None => {}
        }
        seen.insert(newpath.clone(), None);
        let (resolved, ok) = join_real_path_with_fs(&path, &target, seen, fs);
        if !ok {
            return (posix_join(&resolved, rest), false);
        }
        seen.insert(newpath, Some(resolved.clone()));
        path = resolved;
    }
    (path, true)
}

pub fn is_within(path: &str, root: &str) -> bool {
    if root == "/" {
        return path.starts_with('/');
    }
    path == root
        || path
            .strip_prefix(root)
            .is_some_and(|rest| rest.starts_with('/'))
}

pub fn relative_to(path: &str, root: &str) -> Option<String> {
    if root == "/" {
        return Some(path.trim_start_matches('/').to_string());
    }
    path.strip_prefix(&format!("{root}/")).map(str::to_string)
}

fn lexical_parent(path: &str) -> String {
    // The Python takes the parent of a path after its trailing
    // separator drops, so the parent of a path spelled with a
    // trailing slash is the parent of the path it spells, never
    // the path itself.
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/".to_string();
    }
    match trimmed.rfind('/') {
        Some(0) | None => "/".to_string(),
        Some(index) => trimmed[..index].to_string(),
    }
}

/// Resolve a traced path canonically and scope it to the root.
///
/// Returns a pair. The first item is the resolved path relative
/// to the root when the path lands inside the root, else None.
/// The second item is the resolved absolute path when the path
/// is an outside read, else None. Canonical resolution follows
/// symlink components on disk and settles dot segments, so a
/// path is judged by where it actually lands. A path that
/// resolves to the root itself names no file inside it and
/// lands in neither item.
///
/// An outside read is a path whose written form lands inside
/// the root once dot segments settle lexically, yet whose
/// canonical resolution lands outside it, which is the shape
/// of an escape through a symlink. The same naming covers a
/// path spelled through an alias of the root itself, when the
/// directory the path hangs from resolves inside the root
/// while the path itself resolves outside it. A path that was
/// already outside the root in its written form and hangs from
/// a directory outside the root, the way system library opens
/// are, is dropped unnamed.
pub fn canonical_scoped(raw: &str, root: &str) -> (Option<String>, Option<String>) {
    canonical_scoped_based(raw, root, None)
}

/// Resolve a traced path taken against a base directory.
///
/// The base is the directory in force for the process that
/// opened the path, or the directory a recorded descriptor
/// names, and a relative path is taken against it instead of
/// the root. A path that resolves to the base itself names no
/// file inside it and lands in neither item, the same resting
/// the root itself gets. With no base standing, this is the
/// slice 1 reading the root alone gives.
pub fn canonical_scoped_based(
    raw: &str,
    root: &str,
    base: Option<&str>,
) -> (Option<String>, Option<String>) {
    canonical_scoped_based_with_fs(raw, root, base, &OsFs)
}

/// Resolve a traced path taken against a base directory using a [`TraceFs`] implementation.
pub fn canonical_scoped_based_with_fs(
    raw: &str,
    root: &str,
    base: Option<&str>,
    fs: &dyn TraceFs,
) -> (Option<String>, Option<String>) {
    if raw.is_empty() {
        return (None, None);
    }
    let raw = slash_fold(raw);
    let root = slash_fold(root);
    let base = base.map(slash_fold);
    let candidate = if domain_absolute(&raw) {
        raw.clone()
    } else {
        match &base {
            Some(base) => posix_join(base, &raw),
            None => posix_join(&root, &raw),
        }
    };
    let root = root.as_str();
    let base = base.as_deref();
    let written = normpath(&candidate);
    let written_inside = is_within(&written, root);
    let resolved = realpath_with_fs(&candidate, fs);
    if resolved == root {
        return (None, None);
    }
    if let Some(base) = base {
        if resolved == realpath_with_fs(base, fs) {
            return (None, None);
        }
    }
    if let Some(relative) = relative_to(&resolved, root) {
        return (Some(relative), None);
    }
    let parent_resolved = realpath_with_fs(&lexical_parent(&candidate), fs);
    if written_inside || is_within(&parent_resolved, root) {
        return (None, Some(resolved));
    }
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn fresh_dir() -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("blindgate-scope-test-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::canonicalize(&dir).unwrap()
    }

    #[test]
    fn normpath_settles_dot_segments() {
        assert_eq!(normpath("/a/b/../c/./d"), "/a/c/d");
        assert_eq!(normpath("/a/../../b"), "/b");
        assert_eq!(normpath("/"), "/");
    }

    #[cfg(unix)]
    #[test]
    fn realpath_follows_a_symlink_and_a_dangling_tail() {
        let base = fresh_dir();
        let outside = base.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.txt"), "x").unwrap();
        let project = base.join("project");
        fs::create_dir_all(&project).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.txt"), project.join("escape.txt")).unwrap();
        std::os::unix::fs::symlink(outside.join("missing.txt"), project.join("dangling")).unwrap();
        let base = base.to_string_lossy().into_owned();
        assert_eq!(
            realpath(&format!("{base}/project/escape.txt")),
            format!("{base}/outside/secret.txt")
        );
        assert_eq!(
            realpath(&format!("{base}/project/dangling")),
            format!("{base}/outside/missing.txt")
        );
        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn lexical_parent_drops_a_trailing_separator_first() {
        assert_eq!(lexical_parent("/a/b/"), "/a");
        assert_eq!(lexical_parent("/a/b"), "/a");
        assert_eq!(lexical_parent("/a/"), "/");
        assert_eq!(lexical_parent("/"), "/");
    }

    #[cfg(unix)]
    #[test]
    fn realpath_resolves_a_chain_of_any_length() {
        let base = fresh_dir();
        let project = base.join("project");
        fs::create_dir_all(project.join("src")).unwrap();
        fs::write(project.join("src/app.py"), "x").unwrap();
        let names: Vec<String> = (1..=50).map(|n| format!("link{n:02}")).collect();
        for (index, name) in names.iter().enumerate() {
            let target = names
                .get(index + 1)
                .map_or("src/app.py", |next| next.as_str());
            std::os::unix::fs::symlink(target, project.join(name)).unwrap();
        }
        let base = base.to_string_lossy().into_owned();
        assert_eq!(
            realpath(&format!("{base}/project/link01")),
            format!("{base}/project/src/app.py")
        );
        fs::remove_dir_all(&base).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn realpath_rests_on_the_spelling_a_loop_was_entered_by() {
        let base = fresh_dir();
        let project = base.join("project");
        fs::create_dir_all(&project).unwrap();
        std::os::unix::fs::symlink("triob", project.join("trioa")).unwrap();
        std::os::unix::fs::symlink("trioc", project.join("triob")).unwrap();
        std::os::unix::fs::symlink("trioa", project.join("trioc")).unwrap();
        std::os::unix::fs::symlink("selfl", project.join("selfl")).unwrap();
        let base = base.to_string_lossy().into_owned();
        for name in ["trioa", "triob", "trioc", "selfl"] {
            assert_eq!(
                realpath(&format!("{base}/project/{name}")),
                format!("{base}/project/{name}"),
                "loop entry {name}"
            );
        }
        assert_eq!(
            realpath(&format!("{base}/project/trioa/tail.txt")),
            format!("{base}/project/trioa/tail.txt")
        );
        fs::remove_dir_all(&base).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn canonical_scoped_names_a_trailing_slash_alias_escape() {
        let base = fresh_dir();
        let outside = base.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.txt"), "x").unwrap();
        let project = base.join("project");
        fs::create_dir_all(&project).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.txt"), project.join("escape.txt")).unwrap();
        std::os::unix::fs::symlink(&project, base.join("rootlink")).unwrap();
        let root = project.to_string_lossy().into_owned();
        let base = base.to_string_lossy().into_owned();
        assert_eq!(
            canonical_scoped(&format!("{base}/rootlink/escape.txt/"), &root),
            (None, Some(format!("{base}/outside/secret.txt")))
        );
        fs::remove_dir_all(&base).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn canonical_scoped_names_an_escape_and_reports_an_inside_read() {
        let base = fresh_dir();
        let outside = base.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.txt"), "x").unwrap();
        let project = base.join("project");
        fs::create_dir_all(project.join("docs")).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.txt"), project.join("escape.txt")).unwrap();
        let root = project.to_string_lossy().into_owned();
        let base = base.to_string_lossy().into_owned();
        assert_eq!(
            canonical_scoped("escape.txt", &root),
            (None, Some(format!("{base}/outside/secret.txt")))
        );
        assert_eq!(
            canonical_scoped("docs/real.md", &root),
            (Some("docs/real.md".to_string()), None)
        );
        assert_eq!(canonical_scoped(".", &root), (None, None));
        assert_eq!(canonical_scoped("/etc/hostname", &root), (None, None));
        fs::remove_dir_all(&base).unwrap();
    }
}
