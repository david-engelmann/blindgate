# Regenerate tests/conformance/slice43_cases.json.
# Run: python3 tools/gen_slice43.py tests/conformance/slice43_cases.json
# Each case names the slice 43 obligation it stands under in
# its source field, and its expected answers are authored
# from the contract text, no implementation read for them.
# Before writing, the generator re-probes the kernel of this
# machine over a synthetic tree and fails loudly where the
# runtime disagrees with a premise a case rests on. The
# chroot premises run in a forked child because a chroot is
# irreversible in the process that takes it, and the
# pivot_root premises run in a mount namespace under
# unshare, the form the grounding's probes took.
import ctypes
import errno
import json
import os
import subprocess
import sys
import tempfile

SYS_pivot_root = 155

libc = ctypes.CDLL("libc.so.6", use_errno=True)


def premise_tree():
    base = tempfile.mkdtemp(prefix="blindgate-gen43-")
    root = os.path.join(base, "project")
    os.makedirs(os.path.join(root, "sub", "deep"))

    def w(path, text):
        with open(path, "w") as f:
            f.write(text)

    w(os.path.join(root, "file.txt"), "root file\n")
    w(os.path.join(root, "sub", "file2.txt"), "sub file2\n")
    w(os.path.join(root, "sub", "deep", "file3.txt"), "deep file3\n")
    return base, root


def check_chroot_premises():
    base, root = premise_tree()
    r, w = os.pipe()
    pid = os.fork()
    if pid == 0:
        os.close(r)
        os.chdir(root)
        if libc.chroot(os.path.join(root, "sub").encode()) != 0:
            e = ctypes.get_errno()
            os.write(w, f"CHROOT FAILED errno {e}\n".encode())
            os._exit(1)
        out = []
        fd = os.open("/file2.txt", os.O_RDONLY)
        out.append("ABS /file2.txt -> " + os.read(fd, 64).decode().strip())
        os.close(fd)
        fd = os.open("sub/file2.txt", os.O_RDONLY)
        out.append("REL sub/file2.txt -> " + os.read(fd, 64).decode().strip())
        os.close(fd)
        fd = os.open("/deep", os.O_RDONLY | os.O_DIRECTORY)
        fd2 = os.open("file3.txt", os.O_RDONLY, dir_fd=fd)
        out.append("DIRFD /deep then file3.txt -> "
                   + os.read(fd2, 64).decode().strip())
        os.close(fd2)
        os.close(fd)
        os.write(w, ("\n".join(out) + "\n").encode())
        os._exit(0)
    os.close(w)
    data = b""
    while True:
        chunk = os.read(r, 4096)
        if not chunk:
            break
        data += chunk
    os.waitpid(pid, 0)
    text = data.decode()
    for want in ("ABS /file2.txt -> sub file2",
                 "REL sub/file2.txt -> sub file2",
                 "DIRFD /deep then file3.txt -> deep file3"):
        if want not in text:
            raise SystemExit(f"premise chroot failed: wanted {want!r} in {text!r}")
    r2, w2 = os.pipe()
    pid2 = os.fork()
    if pid2 == 0:
        os.close(r2)
        try:
            os.chroot(os.path.join(root, "gone"))
            os.write(w2, b"FAILED CHROOT SUCCEEDED\n")
        except OSError as ex:
            os.write(w2, f"FAILED CHROOT errno {ex.errno}\n".encode())
        os._exit(0)
    os.close(w2)
    data = b""
    while True:
        chunk = os.read(r2, 4096)
        if not chunk:
            break
        data += chunk
    os.waitpid(pid2, 0)
    if f"FAILED CHROOT errno {errno.ENOENT}".encode() not in data:
        raise SystemExit(f"premise failed chroot failed: {data!r}")
    r3, w3 = os.pipe()
    pid3 = os.fork()
    if pid3 == 0:
        os.close(r3)
        os.chdir(root)
        if libc.chroot(os.path.join(root, "sub").encode()) != 0:
            e = ctypes.get_errno()
            os.write(w3, f"CHROOT FAILED errno {e}\n".encode())
            os._exit(1)
        out = []
        os.chdir("sub")
        fd = os.open("../file2.txt", os.O_RDONLY)
        out.append("CROSS AT ROOT ../file2.txt -> "
                   + os.read(fd, 64).decode().strip())
        os.close(fd)
        os.chdir("deep")
        fd = os.open("../../file2.txt", os.O_RDONLY)
        out.append("CROSS DEEP ../../file2.txt -> "
                   + os.read(fd, 64).decode().strip())
        os.close(fd)
        os.chdir("/")
        os.chdir("..")
        fd = os.open("file2.txt", os.O_RDONLY)
        out.append("CHDIR DOTDOT AT ROOT file2.txt -> "
                   + os.read(fd, 64).decode().strip())
        os.close(fd)
        os.chdir("/deep")
        fd = os.open("file3.txt", os.O_RDONLY)
        out.append("ABS CHDIR /deep file3.txt -> "
                   + os.read(fd, 64).decode().strip())
        os.close(fd)
        os.write(w3, ("\n".join(out) + "\n").encode())
        os._exit(0)
    os.close(w3)
    data = b""
    while True:
        chunk = os.read(r3, 4096)
        if not chunk:
            break
        data += chunk
    os.waitpid(pid3, 0)
    text = data.decode()
    for want in ("CROSS AT ROOT ../file2.txt -> sub file2",
                 "CROSS DEEP ../../file2.txt -> sub file2",
                 "CHDIR DOTDOT AT ROOT file2.txt -> sub file2",
                 "ABS CHDIR /deep file3.txt -> deep file3"):
        if want not in text:
            raise SystemExit(
                f"premise chroot clamp failed: wanted {want!r} in {text!r}")


PIVOT_SCRIPT = r'''
import ctypes, os, subprocess, sys
root = sys.argv[1]
sub = os.path.join(root, "sub")
subprocess.run(["mount", "--bind", sub, sub], check=True)
os.makedirs(os.path.join(sub, "old"), exist_ok=True)
os.chdir(root)
libc = ctypes.CDLL("libc.so.6", use_errno=True)
ret = libc.syscall(155, b"sub", b"sub/old")
if ret != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
os.chdir("/")
print("PIVOT ABS /file2.txt ->", open("/file2.txt").read().strip())
'''


PIVOT_CWD_SCRIPT = r'''
import ctypes, os, subprocess, sys
root = sys.argv[1]
sub = os.path.join(root, "sub")
subprocess.run(["mount", "--bind", sub, sub], check=True)
os.makedirs(os.path.join(sub, "old"), exist_ok=True)
os.chdir("/")
libc = ctypes.CDLL("libc.so.6", use_errno=True)
ret = libc.syscall(155, sub.encode(),
               os.path.join(sub, "old").encode())
if ret != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("PIVOT CWD AT OLD ROOT file2.txt ->", open("file2.txt").read().strip())
'''


PIVOT_CWD_ELSEWHERE_SCRIPT = r'''
import ctypes, os, subprocess, sys
root = sys.argv[1]
sub = os.path.join(root, "sub")
subprocess.run(["mount", "--bind", sub, sub], check=True)
os.makedirs(os.path.join(sub, "old"), exist_ok=True)
os.chdir(root)
libc = ctypes.CDLL("libc.so.6", use_errno=True)
ret = libc.syscall(155, sub.encode(),
               os.path.join(sub, "old").encode())
if ret != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("PIVOT CWD ELSEWHERE file.txt ->", open("file.txt").read().strip())
'''


def check_pivot_premises():
    base, root = premise_tree()
    out = subprocess.run(
        ["unshare", "-rm", sys.executable, "-c", PIVOT_SCRIPT, root],
        capture_output=True, text=True)
    if out.returncode != 0 or "PIVOT ABS /file2.txt -> sub file2" not in out.stdout:
        raise SystemExit(
            f"premise pivot_root failed: rc {out.returncode} "
            f"stdout {out.stdout!r} stderr {out.stderr[-400:]!r}")
    out = subprocess.run(
        ["unshare", "-rm", sys.executable, "-c", PIVOT_CWD_SCRIPT, root],
        capture_output=True, text=True)
    want = "PIVOT CWD AT OLD ROOT file2.txt -> sub file2"
    if out.returncode != 0 or want not in out.stdout:
        raise SystemExit(
            f"premise pivot_root cwd move failed: rc {out.returncode} "
            f"stdout {out.stdout!r} stderr {out.stderr[-400:]!r}")
    out = subprocess.run(
        ["unshare", "-rm", sys.executable, "-c",
         PIVOT_CWD_ELSEWHERE_SCRIPT, root],
        capture_output=True, text=True)
    want = "PIVOT CWD ELSEWHERE file.txt -> root file"
    if out.returncode != 0 or want not in out.stdout:
        raise SystemExit(
            f"premise pivot_root cwd elsewhere failed: rc {out.returncode} "
            f"stdout {out.stdout!r} stderr {out.stderr[-400:]!r}")


def check_premises():
    check_chroot_premises()
    check_pivot_premises()


def mkdir(path):
    return {"mkdir": path}


def write(path, text):
    return {"write": [path, text]}


def symlink(target, path):
    return {"symlink": [target, path]}


CASES = [
    {"name": "absolute_read_after_chroot_counts", "kind": "root_change",
     "source": "S43-3",
     "setup": [write("project/sub/file2.txt", "sub file2\n"),
               write("project/file.txt", "root file\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "absolute_read_lands_at_its_rebased_place", "kind": "root_change",
     "source": "S43-3",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 chroot(\"{ROOT}/sub\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "descriptor_opened_by_absolute_spelling_records_the_rebased_directory",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/deep/file3.txt", "deep file3\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"/deep\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat(3, \"file3.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/deep/file3.txt"], "expected_outside": []},
    {"name": "climbing_absolute_spelling_settles_at_the_root",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/file2.txt", "sub file2\n"),
               write("project/file2.txt", "root file2\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"/../file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "second_chroot_resolves_under_the_first_root",
     "kind": "root_change", "source": "S43-2",
     "setup": [write("project/sub/inner/file4.txt", "inner file4\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 chroot(\"/inner\") = 0\n"
              "100 openat(AT_FDCWD, \"/file4.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/inner/file4.txt"], "expected_outside": []},
    {"name": "pivot_root_absolute_read_counts_at_its_rebased_place",
     "kind": "root_change", "source": "S43-2",
     "setup": [write("project/sub/file2.txt", "sub file2\n"),
               write("project/file2.txt", "root file2\n")],
     "root": "project",
     "trace": "100 pivot_root(\"sub\", \"old\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "clone_fs_shares_the_root_state", "kind": "root_change",
     "source": "S43-4",
     "setup": [write("project/sub/file2.txt", "sub file2\n"),
               write("project/deep/onlydeep.txt", "deep only\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 clone(child_stack=NULL, flags=CLONE_FS|SIGCHLD) = 101\n"
              "101 chroot(\"deep\") = 0\n"
              "100 openat(AT_FDCWD, \"/onlydeep.txt\", O_RDONLY) = 3",
     "expected_reads": ["deep/onlydeep.txt"], "expected_outside": []},
    {"name": "clone_without_clone_fs_copies_the_root_state",
     "kind": "root_change", "source": "S43-4",
     "setup": [write("project/sub/file2.txt", "sub file2\n"),
               write("project/sub/deep/file6.txt", "deep file6\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 clone(child_stack=NULL, flags=SIGCHLD) = 101\n"
              "101 chroot(\"/deep\") = 0\n"
              "101 openat(AT_FDCWD, \"/file6.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/deep/file6.txt", "sub/file2.txt"],
     "expected_outside": []},
    {"name": "exit_line_drops_the_root_state", "kind": "root_change",
     "source": "S43-4",
     "setup": [write("project/sub/before.txt", "sub before\n"),
               write("project/sub/file.txt", "sub file\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"/before.txt\", O_RDONLY) = 3\n"
              "100 +++ exited with 0 +++\n"
              "100 openat(AT_FDCWD, \"/file.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/before.txt"], "expected_outside": []},
    {"name": "split_chroot_pair_sets_the_root_state", "kind": "root_change",
     "source": "S43-5",
     "setup": [write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\" <unfinished ...>\n"
              "100 <... chroot resumed>) = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "split_pivot_root_pair_sets_the_root_state",
     "kind": "root_change", "source": "S43-5",
     "setup": [write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 pivot_root(\"sub\", \"old\" <unfinished ...>\n"
              "100 <... pivot_root resumed>) = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "failed_chroot_sets_no_root_state", "kind": "root_change",
     "source": "S43-2",
     "setup": [write("project/file.txt", "root file\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = -1 EPERM (Operation not permitted)\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"file.txt\", O_RDONLY) = 4",
     "expected_reads": ["file.txt"], "expected_outside": []},
    {"name": "chroot_without_a_recorded_return_sets_no_root_state",
     "kind": "root_change", "source": "S43-2",
     "setup": [write("project/file.txt", "root file\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = ?\n"
              "100 openat(AT_FDCWD, \"/file.txt\", O_RDONLY) = 3",
     "expected_reads": [], "expected_outside": []},
    {"name": "relative_read_after_chroot_reads_as_today",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "chroot_outside_the_root_leaves_absolute_reads_dropped",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("outside/secret.txt", "outside secret\n"),
               write("project/file.txt", "root file\n")],
     "root": "project",
     "trace": "100 chroot(\"{BASE}/outside\") = 0\n"
              "100 openat(AT_FDCWD, \"/secret.txt\", O_RDONLY) = 3",
     "expected_reads": [], "expected_outside": []},
    {"name": "chroot_to_a_missing_directory_rebases_by_its_settled_path",
     "kind": "root_change", "source": "S43-2",
     "setup": [write("project/file.txt", "root file\n")],
     "root": "project",
     "trace": "100 chroot(\"gone\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["gone/file2.txt"], "expected_outside": []},
    {"name": "spaced_clone_flag_list_shares_the_descriptor_table",
     "kind": "root_change", "source": "S43-6",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 clone(child_stack=NULL, flags=SIGCHLD | CLONE_FILES) = 101\n"
              "101 close(3) = 0\n"
              "100 fchdir(3) = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "spaced_clone_flag_list_shares_the_directory_state",
     "kind": "root_change", "source": "S43-6",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 clone(child_stack=NULL, flags=SIGCHLD | CLONE_FS) = 101\n"
              "101 chdir(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "unspaced_flag_list_reads_as_it_reads_today",
     "kind": "root_change", "source": "S43-6",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 clone(child_stack=NULL, flags=SIGCHLD|CLONE_FILES) = 101\n"
              "101 close(3) = 0\n"
              "100 fchdir(3) = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "relative_symlink_under_the_root_settles_inside_it",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/real.txt", "sub real\n"),
               symlink("real.txt", "project/sub/link.txt")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"/link.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/real.txt"], "expected_outside": []},
    {"name": "absolute_symlink_target_rebases_at_the_root",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/target.txt", "sub target\n"),
               symlink("/target.txt", "project/sub/alink.txt")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"/alink.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/target.txt"], "expected_outside": []},
    {"name": "descriptor_recorded_before_the_chroot_keeps_its_directory",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/file3.txt", "sub file3\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 chroot(\"sub\") = 0\n"
              "100 openat(3, \"file3.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/file3.txt"], "expected_outside": []},
    {"name": "chroot_then_exec_keeps_the_root_state", "kind": "root_change",
     "source": "S43-4",
     "setup": [write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 execve(\"/bin/true\", [\"/bin/true\"], 0x0) = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "chroot_parent_name_at_the_root_stays_at_the_root",
     "kind": "root_change", "source": "S43-2",
     "setup": [write("project/sub/file.txt", "sub file\n"),
               write("project/file.txt", "root file\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 chdir(\"sub\") = 0\n"
              "100 chroot(\"..\") = 0\n"
              "100 openat(AT_FDCWD, \"/file.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file.txt"], "expected_outside": []},
    {"name": "openat2_no_symlinks_absolute_read_under_a_chroot_settles_under_the_root",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/file.txt", "sub file\n"),
               write("project/file.txt", "root file\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 openat2(AT_FDCWD, \"/file.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 3",
     "expected_reads": ["sub/file.txt"], "expected_outside": []},
    {"name": "flag_list_with_an_empty_token_keeps_the_standing_reading",
     "kind": "root_change", "source": "S43-6",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 clone(child_stack=NULL, flags=SIGCHLD| |CLONE_FS) = 101\n"
              "101 chdir(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "spaced_clone3_flag_list_shares_the_directory_state",
     "kind": "root_change", "source": "S43-6",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 clone3({flags=SIGCHLD | CLONE_FS, exit_signal=SIGCHLD} => {parent_tid=[101]}, 88) = 101\n"
              "101 chdir(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "spaced_kept_clone_half_shares_the_directory_state",
     "kind": "root_change", "source": "S43-6",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 clone(child_stack=NULL, flags=SIGCHLD | CLONE_FS, <unfinished ...>\n"
              "100 <... clone resumed>) = 101\n"
              "101 chdir(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "spaced_kept_clone3_half_shares_the_directory_state",
     "kind": "root_change", "source": "S43-6",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 clone3({flags=SIGCHLD | CLONE_FS, <unfinished ...>\n"
              "100 <... clone3 resumed> => {parent_tid=[101]}, 88) = 101\n"
              "101 chdir(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "split_pivot_root_pair_split_before_the_comma_sets_the_root_state",
     "kind": "root_change", "source": "S43-5",
     "setup": [write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 pivot_root(\"sub\" <unfinished ...>\n"
              "100 <... pivot_root resumed>, \"old\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "split_pivot_root_pair_split_after_the_comma_sets_the_root_state",
     "kind": "root_change", "source": "S43-5",
     "setup": [write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 pivot_root(\"sub\", <unfinished ...>\n"
              "100 <... pivot_root resumed> \"old\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "relative_spelling_crossing_the_root_settles_at_the_root",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/file2.txt", "sub file2\n"),
               write("project/file2.txt", "root file2\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 chdir(\"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"../file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "relative_spelling_crossing_from_deep_under_the_root_settles_at_the_root",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/file2.txt", "sub file2\n"),
               write("project/file2.txt", "root file2\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 chdir(\"sub\") = 0\n"
              "100 chdir(\"inner\") = 0\n"
              "100 openat(AT_FDCWD, \"../../file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "chdir_parent_step_at_the_root_stays_at_the_root",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/file2.txt", "sub file2\n"),
               write("project/sub/top.txt", "sub top\n"),
               write("project/top.txt", "root top\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 chdir(\"sub\") = 0\n"
              "100 chdir(\"..\") = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"top.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/file2.txt", "sub/top.txt"],
     "expected_outside": []},
    {"name": "absolute_chdir_target_under_a_standing_root_settles_under_the_root",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/deep/file3.txt", "deep file3\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 chdir(\"/deep\") = 0\n"
              "100 openat(AT_FDCWD, \"file3.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/deep/file3.txt"], "expected_outside": []},
    {"name": "absolute_chdir_climb_under_a_standing_root_settles_at_the_root",
     "kind": "root_change", "source": "S43-3",
     "setup": [write("project/sub/deep/file3.txt", "deep file3\n")],
     "root": "project",
     "trace": "100 chroot(\"sub\") = 0\n"
              "100 chdir(\"/../deep\") = 0\n"
              "100 openat(AT_FDCWD, \"file3.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/deep/file3.txt"], "expected_outside": []},
    {"name": "pivot_root_moves_the_directory_in_force_from_the_old_root",
     "kind": "root_change", "source": "S43-2",
     "setup": [write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 pivot_root(\"sub\", \"old\") = 0\n"
              "100 openat(AT_FDCWD, \"file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "pivot_root_leaves_the_directory_in_force_standing_elsewhere",
     "kind": "root_change", "source": "S43-2",
     "setup": [write("project/other/file.txt", "other file\n"),
               write("project/sub/file2.txt", "sub file2\n")],
     "root": "project",
     "trace": "100 chdir(\"other\") = 0\n"
              "100 pivot_root(\"{ROOT}/sub\", \"old\") = 0\n"
              "100 openat(AT_FDCWD, \"file.txt\", O_RDONLY) = 3",
     "expected_reads": ["other/file.txt"], "expected_outside": []},
]


def main():
    check_premises()
    out = {
        "generated_by": "the slice 43 obligations, authored from the contract "
                        "text and the kernel probes and strace 6.8 captures "
                        "taken on this machine at the round's grounding, no "
                        "implementation read for the expected answers; "
                        "regenerate with tools/gen_slice43.py, never by "
                        "editing recordings by hand",
        "cases": CASES,
    }
    path = sys.argv[1]
    with open(path, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1, sort_keys=True)
        f.write("\n")
    print("wrote", len(CASES), "cases to", path)


if __name__ == "__main__":
    main()
