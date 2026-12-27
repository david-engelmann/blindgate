# Regenerate tests/conformance/slice44_cases.json.
# Run: python3 tools/gen_slice44.py tests/conformance/slice44_cases.json
# Each case names the slice 44 obligation it stands under in
# its source field, and its expected answers are authored
# from the contract text, no implementation read for them.
# Before writing, the generator re-probes the kernel of this
# machine over a synthetic tree and fails loudly where the
# runtime disagrees with a premise a case rests on. The
# pivot_root premises run in a mount namespace under
# unshare, each script binding the tree on itself and
# chrooting into it so the process root is the gate tree,
# the form the grounding's probes took.
import ctypes
import json
import os
import subprocess
import sys
import tempfile

libc = ctypes.CDLL("libc.so.6", use_errno=True)


def premise_tree():
    base = tempfile.mkdtemp(prefix="blindgate-gen44-")
    root = os.path.join(base, "project")

    def w(path, text):
        full = os.path.join(base, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w") as f:
            f.write(text)

    w("project/file2.txt", "root file2\n")
    w("project/deep/filedeep.txt", "deep filedeep\n")
    w("project/inner/fileinner.txt", "inner fileinner\n")
    w("project/sub/file_new.txt", "sub file new\n")
    w("project/sub/file2.txt", "sub file2\n")
    w("project/sub/old/file2.txt", "decoy file2\n")
    w("project/sub/deep/old/file2.txt", "deep decoy file2\n")
    w("project/oldsub/file_via.txt", "oldsub file via\n")
    w("project/sub/real/old/file2.txt", "real decoy file2\n")
    os.makedirs(os.path.join(root, "oldsub", "old2"), exist_ok=True)
    os.symlink("real", os.path.join(root, "sub", "link"))
    os.symlink("/file_new.txt", os.path.join(root, "deep", "link"))
    return base, root


# The shared prelude of every premise script. The tree is
# bound on itself and the new root on itself, and the
# script chroots into the tree so the root a pivot moves
# is the gate tree itself, the standing the port models.
PRELUDE = r'''
import ctypes, os, subprocess, sys
libc = ctypes.CDLL("libc.so.6", use_errno=True)
root = sys.argv[1]
sub = os.path.join(root, "sub")
subprocess.run(["mount", "--bind", root, root], check=True)
subprocess.run(["mount", "--bind", sub, sub], check=True)
os.chroot(root)
os.chdir("/")
'''

PIVOT_READ_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("ABS /old/file2.txt ->", open("/old/file2.txt").read().strip())
print("ABS /file_new.txt ->", open("/file_new.txt").read().strip())
'''

PIVOT_PRE_CALL_SCRIPT = PRELUDE + r'''
ret = libc.syscall(155, b"sub", b"old")
print("PRECALL pivot(sub, old) ret", ret, "errno", ctypes.get_errno())
'''

PIVOT_DOT_SCRIPT = PRELUDE + r'''
os.chdir("/sub")
if libc.syscall(155, b".", b"old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("DOT /old/file2.txt ->", open("/old/file2.txt").read().strip())
'''

PIVOT_MULTI_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/deep/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("MULTI /deep/old/file2.txt ->", open("/deep/old/file2.txt").read().strip())
'''

PIVOT_SPEND_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT1 FAILED errno", ctypes.get_errno())
    sys.exit(1)
if libc.syscall(155, b"/old", b"/old/inner") != 0:
    print("PIVOT2 FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("SPEND /file2.txt ->", open("/file2.txt").read().strip())
print("SPEND /inner/file_new.txt ->", open("/inner/file_new.txt").read().strip())
print("SPEND /inner/old/file2.txt ->", open("/inner/old/file2.txt").read().strip())
try:
    open("/file_new.txt").read()
    print("SPEND /file_new.txt -> READ")
except OSError as ex:
    print("SPEND /file_new.txt -> errno", ex.errno)
'''

# The chain premise binds oldsub on itself as well, the
# second pivot's new root standing as a mount point the
# way the grounding's chain probe arranged it.
PRELUDE_CHAIN = PRELUDE.replace(
    'os.chroot(root)',
    'subprocess.run(["mount", "--bind", os.path.join(root, "oldsub"), '
    'os.path.join(root, "oldsub")], check=True)\nos.chroot(root)')

PIVOT_CHAIN_SCRIPT = PRELUDE_CHAIN + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT1 FAILED errno", ctypes.get_errno())
    sys.exit(1)
if libc.syscall(155, b"/old/oldsub", b"/old/oldsub/old2") != 0:
    print("PIVOT2 FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("CHAIN /file_via.txt ->", open("/file_via.txt").read().strip())
print("CHAIN /old2/file_new.txt ->", open("/old2/file_new.txt").read().strip())
print("CHAIN /old2/old/file2.txt ->", open("/old2/old/file2.txt").read().strip())
'''

UMOUNT_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
if libc.syscall(166, b"/old", 0) != 0:
    print("UMOUNT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("UMOUNT /old/file2.txt ->", open("/old/file2.txt").read().strip())
'''

UMOUNT_DETACH_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
os.chdir("/old/deep")
if libc.syscall(166, b"/old", 2) != 0:
    print("UMOUNT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("DETACH relative filedeep.txt ->", open("filedeep.txt").read().strip())
os.chdir("/")
print("DETACH /old/file2.txt ->", open("/old/file2.txt").read().strip())
'''

CLIMB_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
os.chdir("/old/deep")
print("CLIMB ../../old/file2.txt ->", open("../../old/file2.txt").read().strip())
'''

CHROOT_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
if libc.chroot(b"/old/deep") != 0:
    print("CHROOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
os.chdir("/")
print("CHROOT /filedeep.txt ->", open("/filedeep.txt").read().strip())
'''

SYMLINK_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/link/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("LINK /link/old/file2.txt ->", open("/link/old/file2.txt").read().strip())
print("LINK /real/old/file2.txt ->", open("/real/old/file2.txt").read().strip())
'''

RECROSS_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("RECROSS /old/sub/old/file2.txt ->", open("/old/sub/old/file2.txt").read().strip())
'''

ABS_LINK_SCRIPT = PRELUDE + r'''
if libc.syscall(155, b"sub", b"sub/old") != 0:
    print("PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
os.chdir("/old/deep")
print("ABSLINK link ->", open("link").read().strip())
'''

DEGENERATE_SCRIPT = PRELUDE + r'''
ret = libc.syscall(155, b"sub", b"sub/missing")
print("MISSING pivot ret", ret, "errno", ctypes.get_errno())
if libc.syscall(155, b"sub", b"sub") != 0:
    print("DEGENERATE PIVOT FAILED errno", ctypes.get_errno())
    sys.exit(1)
print("DEGENERATE /file2.txt ->", open("/file2.txt").read().strip())
'''


def run_ns(script, root):
    out = subprocess.run(
        ["unshare", "-rm", sys.executable, "-c", script, root],
        capture_output=True, text=True)
    if out.returncode != 0:
        raise SystemExit(
            f"premise script failed: rc {out.returncode} "
            f"stdout {out.stdout!r} stderr {out.stderr[-400:]!r}")
    return out.stdout


def check_premises():
    _, root = premise_tree()
    out = run_ns(PIVOT_READ_SCRIPT, root)
    for want in ("ABS /old/file2.txt -> root file2",
                 "ABS /file_new.txt -> sub file new"):
        if want not in out:
            raise SystemExit(f"premise pivot read failed: wanted {want!r} in {out!r}")
    out = run_ns(PIVOT_PRE_CALL_SCRIPT, root)
    if "PRECALL pivot(sub, old) ret 0" in out:
        raise SystemExit(f"premise pre-call resolution failed: {out!r}")
    out = run_ns(PIVOT_DOT_SCRIPT, root)
    if "DOT /old/file2.txt -> root file2" not in out:
        raise SystemExit(f"premise dot form failed: {out!r}")
    out = run_ns(PIVOT_MULTI_SCRIPT, root)
    if "MULTI /deep/old/file2.txt -> root file2" not in out:
        raise SystemExit(f"premise multi component failed: {out!r}")
    out = run_ns(PIVOT_SPEND_SCRIPT, root)
    for want in ("SPEND /file2.txt -> root file2",
                 "SPEND /inner/file_new.txt -> sub file new",
                 "SPEND /inner/old/file2.txt -> decoy file2",
                 "SPEND /file_new.txt -> errno"):
        if want not in out:
            raise SystemExit(f"premise spend failed: wanted {want!r} in {out!r}")
    out = run_ns(PIVOT_CHAIN_SCRIPT, root)
    for want in ("CHAIN /file_via.txt -> oldsub file via",
                 "CHAIN /old2/file_new.txt -> sub file new",
                 "CHAIN /old2/old/file2.txt -> root file2"):
        if want not in out:
            raise SystemExit(f"premise chain failed: wanted {want!r} in {out!r}")
    out = run_ns(UMOUNT_SCRIPT, root)
    if "UMOUNT /old/file2.txt -> decoy file2" not in out:
        raise SystemExit(f"premise umount failed: {out!r}")
    out = run_ns(UMOUNT_DETACH_SCRIPT, root)
    for want in ("DETACH relative filedeep.txt -> deep filedeep",
                 "DETACH /old/file2.txt -> decoy file2"):
        if want not in out:
            raise SystemExit(f"premise detach failed: wanted {want!r} in {out!r}")
    out = run_ns(CLIMB_SCRIPT, root)
    if "CLIMB ../../old/file2.txt -> root file2" not in out:
        raise SystemExit(f"premise climb failed: {out!r}")
    out = run_ns(CHROOT_SCRIPT, root)
    if "CHROOT /filedeep.txt -> deep filedeep" not in out:
        raise SystemExit(f"premise chroot failed: {out!r}")
    out = run_ns(SYMLINK_SCRIPT, root)
    for want in ("LINK /link/old/file2.txt -> root file2",
                 "LINK /real/old/file2.txt -> root file2"):
        if want not in out:
            raise SystemExit(f"premise symlink failed: wanted {want!r} in {out!r}")
    out = run_ns(RECROSS_SCRIPT, root)
    if "RECROSS /old/sub/old/file2.txt -> decoy file2" not in out:
        raise SystemExit(f"premise recross failed: {out!r}")
    out = run_ns(ABS_LINK_SCRIPT, root)
    if "ABSLINK link -> sub file new" not in out:
        raise SystemExit(f"premise absolute symlink failed: {out!r}")
    out = run_ns(DEGENERATE_SCRIPT, root)
    if "MISSING pivot ret 0" in out:
        raise SystemExit(f"premise missing put_old failed: {out!r}")
    if "DEGENERATE /file2.txt -> sub file2" not in out:
        raise SystemExit(f"premise degenerate failed: {out!r}")


def write(path, text):
    return {"write": [path, text]}


def symlink(target, path):
    return {"symlink": [target, path]}


STD = [
    write("project/file2.txt", "root file2\n"),
    write("project/deep/filedeep.txt", "deep filedeep\n"),
    write("project/inner/fileinner.txt", "inner fileinner\n"),
    write("project/sub/file_new.txt", "sub file new\n"),
    write("project/sub/file2.txt", "sub file2\n"),
    write("project/sub/old/file2.txt", "decoy file2\n"),
    write("project/sub/deep/old/file2.txt", "deep decoy file2\n"),
    write("project/oldsub/file_via.txt", "oldsub file via\n"),
]

PIVOT = "100 pivot_root(\"sub\", \"sub/old\") = 0\n"

CASES = [
    {"name": "absolute_spelling_through_the_mount_counts", "kind": "graft",
     "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "absolute_spelling_through_the_mount_counts_with_no_decoy_standing",
     "kind": "graft", "source": "S44-3",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file_new.txt", "sub file new\n")],
     "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "dot_form_pivot_grafts_the_old_root", "kind": "graft",
     "source": "S44-2", "setup": STD, "root": "project",
     "trace": "100 chdir(\"sub\") = 0\n"
              "100 pivot_root(\".\", \"old\") = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "multi_component_put_old_grafts_at_that_directory", "kind": "graft",
     "source": "S44-2", "setup": STD, "root": "project",
     "trace": "100 pivot_root(\"sub\", \"sub/deep/old\") = 0\n"
              "100 openat(AT_FDCWD, \"/deep/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "put_old_through_a_symlink_grafts_at_the_resolved_directory",
     "kind": "graft", "source": "S44-2",
     "setup": [write("project/file2.txt", "root file2\n"),
               write("project/sub/file_new.txt", "sub file new\n"),
               write("project/sub/real/old/file2.txt", "real decoy file2\n"),
               symlink("real", "project/sub/link")],
     "root": "project",
     "trace": "100 pivot_root(\"sub\", \"sub/link/old\") = 0\n"
              "100 openat(AT_FDCWD, \"/link/old/file2.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"/real/old/file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "split_pivot_pair_grafts_at_the_resumed_line", "kind": "graft",
     "source": "S44-2", "setup": STD, "root": "project",
     "trace": "100 pivot_root(\"sub\", \"sub/old\" <unfinished ...>\n"
              "100 <... pivot_root resumed>) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "put_old_outside_the_new_root_grafts_nothing", "kind": "graft",
     "source": "S44-2", "setup": STD, "root": "project",
     "trace": "100 pivot_root(\"sub\", \"other/old\") = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/old/file2.txt"], "expected_outside": []},
    {"name": "put_old_naming_the_new_root_grafts_nothing", "kind": "graft",
     "source": "S44-2", "setup": STD, "root": "project",
     "trace": "100 pivot_root(\"sub\", \"sub\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "failed_pivot_grafts_nothing", "kind": "graft",
     "source": "S44-2", "setup": STD, "root": "project",
     "trace": "100 pivot_root(\"sub\", \"sub/missing\") = -1 ENOENT (No such file or directory)\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": [], "expected_outside": []},
    {"name": "relative_spelling_through_the_mount_reads_the_old_roots_file",
     "kind": "graft", "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "dot_segments_through_the_mount_settle_in_the_old_root",
     "kind": "graft", "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/old/deep/../file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "descriptor_through_the_mount_records_the_old_root", "kind": "graft",
     "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/old\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat(3, \"file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "relative_spelling_from_a_descriptor_inside_the_mount",
     "kind": "graft", "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/old/deep\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat(3, \"filedeep.txt\", O_RDONLY) = 4",
     "expected_reads": ["deep/filedeep.txt"], "expected_outside": []},
    {"name": "climb_out_of_the_mount_from_a_descriptor_reads_the_new_roots_file",
     "kind": "graft", "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/old\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat(3, \"../file_new.txt\", O_RDONLY) = 4",
     "expected_reads": ["sub/file_new.txt"], "expected_outside": []},
    {"name": "chdir_through_the_mount_stands_in_the_old_root", "kind": "graft",
     "source": "S44-4", "setup": STD, "root": "project",
     "trace": PIVOT + "100 chdir(\"/old/deep\") = 0\n"
              "100 openat(AT_FDCWD, \"filedeep.txt\", O_RDONLY) = 3",
     "expected_reads": ["deep/filedeep.txt"], "expected_outside": []},
    {"name": "chroot_through_the_mount_sets_the_root_in_the_old_root",
     "kind": "graft", "source": "S44-4", "setup": STD, "root": "project",
     "trace": PIVOT + "100 chroot(\"/old/deep\") = 0\n"
              "100 openat(AT_FDCWD, \"/filedeep.txt\", O_RDONLY) = 3",
     "expected_reads": ["deep/filedeep.txt"], "expected_outside": []},
    {"name": "second_pivot_at_the_graft_point_promotes_the_grafted_tree",
     "kind": "graft", "source": "S44-5", "setup": STD, "root": "project",
     "trace": PIVOT + "100 pivot_root(\"/old\", \"/old/inner\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"/inner/file_new.txt\", O_RDONLY) = 4\n"
              "100 openat(AT_FDCWD, \"/inner/old/file2.txt\", O_RDONLY) = 5",
     "expected_reads": ["file2.txt", "sub/file_new.txt", "sub/old/file2.txt"],
     "expected_outside": []},
    {"name": "second_pivot_under_a_graft_spends_nothing", "kind": "graft",
     "source": "S44-5", "setup": STD, "root": "project",
     "trace": PIVOT + "100 pivot_root(\"/old/oldsub\", \"/old/oldsub/old2\") = 0\n"
              "100 openat(AT_FDCWD, \"/file_via.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"/old2/file_new.txt\", O_RDONLY) = 4\n"
              "100 openat(AT_FDCWD, \"/old2/old/file2.txt\", O_RDONLY) = 5",
     "expected_reads": ["file2.txt", "oldsub/file_via.txt", "sub/file_new.txt"],
     "expected_outside": []},
    {"name": "root_set_through_a_mount_names_the_grafted_tree", "kind": "graft",
     "source": "S44-5", "setup": STD, "root": "project",
     "trace": PIVOT + "100 chroot(\"/old\") = 0\n"
              "100 openat(AT_FDCWD, \"/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "climb_out_of_a_grafted_tree_crosses_back", "kind": "graft",
     "source": "S44-5", "setup": STD, "root": "project",
     "trace": PIVOT + "100 chdir(\"/old/deep\") = 0\n"
              "100 openat(AT_FDCWD, \"../../old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "umount_of_the_point_drops_the_graft", "kind": "graft",
     "source": "S44-6", "setup": STD, "root": "project",
     "trace": PIVOT + "100 umount2(\"/old\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/old/file2.txt"], "expected_outside": []},
    {"name": "detach_umount_of_the_point_drops_the_graft", "kind": "graft",
     "source": "S44-6", "setup": STD, "root": "project",
     "trace": PIVOT + "100 umount2(\"/old\", MNT_DETACH) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/old/file2.txt"], "expected_outside": []},
    {"name": "split_umount_pair_drops_the_graft", "kind": "graft",
     "source": "S44-6", "setup": STD, "root": "project",
     "trace": PIVOT + "100 umount2(\"/old\", <unfinished ...>\n"
              "100 <... umount2 resumed> 0) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/old/file2.txt"], "expected_outside": []},
    {"name": "umount_of_a_directory_holding_no_graft_keeps_the_graft",
     "kind": "graft", "source": "S44-6", "setup": STD, "root": "project",
     "trace": PIVOT + "100 umount2(\"/inner\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "pivot_after_an_umount_grafts_fresh_at_the_new_point",
     "kind": "graft", "source": "S44-6", "setup": STD, "root": "project",
     "trace": PIVOT + "100 umount2(\"/old\", 0) = 0\n"
              "100 pivot_root(\"/old\", \"/old/inner\") = 0\n"
              "100 openat(AT_FDCWD, \"/inner/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file2.txt"], "expected_outside": []},
    {"name": "clone_fs_child_reads_through_the_parents_graft", "kind": "graft",
     "source": "S44-7", "setup": STD, "root": "project",
     "trace": PIVOT + "100 clone(child_stack=NULL, flags=CLONE_FS|SIGCHLD) = 101\n"
              "101 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3\n"
              "101 umount2(\"/old\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt", "sub/old/file2.txt"],
     "expected_outside": []},
    {"name": "clone_without_clone_fs_copies_the_graft_standing", "kind": "graft",
     "source": "S44-7", "setup": STD, "root": "project",
     "trace": PIVOT + "100 clone(child_stack=NULL, flags=SIGCHLD) = 101\n"
              "101 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3\n"
              "101 umount2(\"/old\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "exec_between_pivot_and_read_keeps_the_graft", "kind": "graft",
     "source": "S44-7", "setup": STD, "root": "project",
     "trace": PIVOT + "100 execve(\"/bin/true\", [\"true\"], 0x555 /* 0 vars */) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "exit_line_drops_the_graft_standing", "kind": "graft",
     "source": "S44-7", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3\n"
              "100 +++ exited with 0 +++\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4\n"
              "100 openat(AT_FDCWD, \"sub/old/file2.txt\", O_RDONLY) = 5",
     "expected_reads": ["file2.txt", "sub/old/file2.txt"],
     "expected_outside": []},
    {"name": "mount_line_read_past_and_the_graft_stands", "kind": "graft",
     "source": "S44-1", "setup": STD, "root": "project",
     "trace": PIVOT + "100 mount(\"/old/other\", \"/old\", 0x0, MS_BIND, 0x0) = -1 ENOENT (No such file or directory)\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "a_read_the_promoted_root_does_not_hold_stands_dropped",
     "kind": "graft", "source": "S44-5", "setup": STD, "root": "project",
     "trace": PIVOT + "100 pivot_root(\"/old\", \"/old/inner\") = 0\n"
              "100 openat(AT_FDCWD, \"/file_new.txt\", O_RDONLY) = -1 ENOENT (No such file or directory)",
     "expected_reads": [], "expected_outside": []},
    {"name": "the_new_roots_own_file_reads_as_it_reads", "kind": "graft",
     "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/file_new.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/file_new.txt"], "expected_outside": []},
    {"name": "a_recrossing_of_the_point_inside_the_grafted_tree_reads_the_decoy",
     "kind": "graft", "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat(AT_FDCWD, \"/old/sub/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/old/file2.txt"], "expected_outside": []},
    {"name": "an_absolute_symlink_in_a_grafted_tree_restarts_at_the_standing_root",
     "kind": "graft", "source": "S44-3",
     "setup": STD + [symlink("/file_new.txt", "project/deep/link")],
     "root": "project",
     "trace": PIVOT + "100 chdir(\"/old/deep\") = 0\n"
              "100 openat(AT_FDCWD, \"link\", O_RDONLY) = 3",
     "expected_reads": ["sub/file_new.txt"], "expected_outside": []},
    {"name": "a_no_symlinks_landing_crosses_the_graft", "kind": "graft",
     "source": "S44-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 openat2(AT_FDCWD, \"/old/file2.txt\", "
              "{flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "a_base_left_standing_in_a_dropped_tree_keeps_its_floor",
     "kind": "graft", "source": "S44-6", "setup": STD, "root": "project",
     "trace": PIVOT + "100 chdir(\"/old\") = 0\n"
              "100 umount2(\"/old\", MNT_DETACH) = 0\n"
              "100 openat(AT_FDCWD, \"../file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "an_umount_target_reaching_a_point_through_a_graft_drops_it",
     "kind": "graft", "source": "S44-6", "setup": STD, "root": "project",
     "trace": PIVOT + "100 pivot_root(\"/old/oldsub\", \"/old/oldsub/old2\") = 0\n"
              "100 umount2(\"/old2/old\", MNT_DETACH) = 0\n"
              "100 openat(AT_FDCWD, \"/old2/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["sub/old/file2.txt"], "expected_outside": []},
]


def main():
    check_premises()
    out = {
        "generated_by": "the slice 44 obligations, authored from the contract "
                        "text and the kernel probes taken on this machine at "
                        "the round's grounding, no implementation read for "
                        "the expected answers; regenerate with "
                        "tools/gen_slice44.py, never by editing recordings "
                        "by hand",
        "cases": CASES,
    }
    path = sys.argv[1]
    with open(path, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1, sort_keys=True)
        f.write("\n")
    print("wrote", len(CASES), "cases to", path)


if __name__ == "__main__":
    main()
