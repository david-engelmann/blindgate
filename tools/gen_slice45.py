# Regenerate tests/conformance/slice45_cases.json.
# Run: python3 tools/gen_slice45.py tests/conformance/slice45_cases.json
# Each case names the slice 45 obligation it stands under in
# its source field, and its expected answers are authored
# from the contract text, no implementation read for them.
# Before writing, the generator re-probes the kernel of this
# machine over a synthetic tree and fails loudly where the
# runtime disagrees with a premise a case rests on. The
# mount premises run in a mount namespace under unshare,
# each script chrooting into the tree so the process root
# is the gate tree, the form the grounding's kernel probes
# took.
import json
import os
import subprocess
import sys
import tempfile


def premise_tree():
    base = tempfile.mkdtemp(prefix="blindgate-gen45-")
    root = os.path.join(base, "project")

    def w(path, text):
        full = os.path.join(base, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w") as f:
            f.write(text)

    w("project/file2.txt", "ROOT\n")
    w("project/src/fileS.txt", "SRC\n")
    w("project/src/deep/fileD.txt", "SRCDEEP\n")
    w("project/mnt/fileS.txt", "DECOY\n")
    w("project/mnt/deep/fileD.txt", "DECOYD\n")
    w("project/plain/covered.txt", "COVERED\n")
    w("project/sfile.txt", "SFILE\n")
    w("project/tfile.txt", "TDECOY\n")
    w("project/other/file2.txt", "OTHER\n")
    w("project/sub/file_new.txt", "SUBNEW\n")
    w("project/sub/old/file2.txt", "SUBDECOY\n")
    for rel in ("src/inner", "mnt2", "moved", "sub/mnt", "sub/moved"):
        os.makedirs(os.path.join(root, rel), exist_ok=True)
    return base, root


# The shared prelude of every premise script. The tree is
# bound on itself and the script chroots into it so the
# root the calls move in is the gate tree itself, the
# standing the port models.
PRELUDE = r'''
import ctypes, os, sys
libc = ctypes.CDLL("libc.so.6", use_errno=True)
root = sys.argv[1]

MS_BIND = 4096
MS_REC = 16384
MS_MOVE = 8192
MS_REMOUNT = 32
MS_PRIVATE = 1 << 18
MS_SHARED = 1 << 20

def mount(source, target, fstype, flags, data=None):
    ret = libc.syscall(165, source, target, fstype, flags, data)
    if ret != 0:
        raise OSError(ctypes.get_errno(), "mount failed", (source, target, flags))

mount(os.fsencode(root), os.fsencode(root), None, MS_BIND)
os.chroot(root)
os.chdir("/")

def umount2(target, flags=0):
    ret = libc.syscall(166, target, flags)
    if ret != 0:
        raise OSError(ctypes.get_errno(), "umount2 failed", target)

def pivot_root(new, old):
    ret = libc.syscall(155, new, old)
    if ret != 0:
        raise OSError(ctypes.get_errno(), "pivot_root failed", (new, old))

def read(path):
    try:
        with open(path) as f:
            return f.read().strip()
    except OSError as ex:
        return f"ERR({ex.errno})"
'''

BIND_SCRIPT = PRELUDE + r'''
mount(b"src", b"mnt", None, MS_BIND)
print("BIND /mnt/fileS.txt ->", read("/mnt/fileS.txt"))
print("BIND /mnt/deep/fileD.txt ->", read("/mnt/deep/fileD.txt"))
'''

REC_SCRIPT = PRELUDE + r'''
mount(b"tmpfs", b"src/inner", b"tmpfs", 0)
with open("/src/inner/file2.txt", "w") as f:
    f.write("INNER\n")
mount(b"src", b"mnt", None, MS_BIND)
print("REC plain /mnt/inner/file2.txt ->", read("/mnt/inner/file2.txt"))
mount(b"src", b"mnt2", None, MS_BIND | MS_REC)
print("REC recursive /mnt2/inner/file2.txt ->", read("/mnt2/inner/file2.txt"))
print("REC recursive /mnt2/fileS.txt ->", read("/mnt2/fileS.txt"))
'''

FILE_BIND_SCRIPT = PRELUDE + r'''
mount(b"sfile.txt", b"tfile.txt", None, MS_BIND)
print("FILEBIND /tfile.txt ->", read("/tfile.txt"))
'''

SHADOW_SCRIPT = PRELUDE + r'''
mount(b"tmpfs", b"plain", b"tmpfs", 0)
print("SHADOW covered /plain/covered.txt ->", read("/plain/covered.txt"))
with open("/plain/covered.txt", "w") as f:
    f.write("FRESH\n")
print("SHADOW written then read /plain/covered.txt ->", read("/plain/covered.txt"))
with open("/plain/new.txt", "w") as f:
    f.write("NEWFILE\n")
print("SHADOW written file /plain/new.txt ->", read("/plain/new.txt"))
'''

MOVE_SCRIPT = PRELUDE + r'''
mount(b"src", b"mnt", None, MS_BIND)
mount(b"mnt", b"moved", None, MS_MOVE)
print("MOVE new point /moved/fileS.txt ->", read("/moved/fileS.txt"))
print("MOVE spent point /mnt/fileS.txt ->", read("/mnt/fileS.txt"))
'''

BIND_OVER_GRAFT_SCRIPT = PRELUDE + r'''
mount(b"sub", b"sub", None, MS_BIND)
pivot_root(b"sub", b"sub/old")
mount(b"/old/other", b"/old", None, MS_BIND)
print("BOG /old/file2.txt ->", read("/old/file2.txt"))
umount2(b"/old")
print("BOG after umount /old/file2.txt ->", read("/old/file2.txt"))
'''

GRAFT_OVER_BIND_SCRIPT = PRELUDE + r'''
mount(b"sub", b"sub", None, MS_BIND)
mount(b"other", b"sub/old", None, MS_BIND)
pivot_root(b"sub", b"sub/old")
print("GOB /old/file2.txt ->", read("/old/file2.txt"))
umount2(b"/old")
print("GOB after umount /old/file2.txt ->", read("/old/file2.txt"))
'''

ROOT_BIND_SCRIPT = PRELUDE + r'''
mount(b".", b"mnt", None, MS_BIND)
print("ROOTBIND /mnt/file2.txt ->", read("/mnt/file2.txt"))
print("ROOTBIND plain nested /mnt/mnt/file2.txt ->", read("/mnt/mnt/file2.txt"))
mount(b".", b"mnt2", None, MS_BIND | MS_REC)
print("ROOTBIND recursive nested /mnt2/mnt/file2.txt ->", read("/mnt2/mnt/file2.txt"))
'''

SOURCE_THROUGH_GRAFT_SCRIPT = PRELUDE + r'''
mount(b"sub", b"sub", None, MS_BIND)
pivot_root(b"sub", b"sub/old")
mount(b"/old/src", b"/mnt", None, MS_BIND)
print("STG /mnt/fileS.txt ->", read("/mnt/fileS.txt"))
'''

MOVE_GRAFT_SCRIPT = PRELUDE + r'''
mount(b"sub", b"sub", None, MS_BIND)
pivot_root(b"sub", b"sub/old")
mount(b"/old", b"/moved", None, MS_MOVE)
print("MOVEGRAFT new point /moved/file2.txt ->", read("/moved/file2.txt"))
print("MOVEGRAFT spent point /old/file2.txt ->", read("/old/file2.txt"))
'''

QUIET_LINES_SCRIPT = PRELUDE + r'''
mount(b"src", b"mnt", None, MS_BIND)
try:
    mount(None, b"mnt", None, MS_REMOUNT | MS_BIND)
except OSError:
    # The remount of a host backed bind stands refused
    # on this box, the grounding's own m6 standing, and
    # the reading after the line is the premise either
    # way, a remount moving no tree standing.
    pass
print("QUIET after remount /mnt/fileS.txt ->", read("/mnt/fileS.txt"))
mount(None, b"mnt", None, MS_SHARED)
print("QUIET after propagation /mnt/fileS.txt ->", read("/mnt/fileS.txt"))
mount(b"none", b"/", b"tmpfs", MS_REC | MS_PRIVATE)
print("QUIET after private line /mnt/fileS.txt ->", read("/mnt/fileS.txt"))
ret = libc.syscall(165, b"missing", b"mnt2", None, MS_BIND, None)
print("QUIET failed bind ret is nonzero ->", ret != 0)
print("QUIET after failed mount /mnt2/fileS.txt ->", read("/mnt2/fileS.txt"))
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
    out = run_ns(BIND_SCRIPT, root)
    for want in ("BIND /mnt/fileS.txt -> SRC",
                 "BIND /mnt/deep/fileD.txt -> SRCDEEP"):
        if want not in out:
            raise SystemExit(f"premise bind failed: wanted {want!r} in {out!r}")
    out = run_ns(REC_SCRIPT, root)
    for want in ("REC plain /mnt/inner/file2.txt -> ERR(2)",
                 "REC recursive /mnt2/inner/file2.txt -> INNER",
                 "REC recursive /mnt2/fileS.txt -> SRC"):
        if want not in out:
            raise SystemExit(f"premise recursion failed: wanted {want!r} in {out!r}")
    out = run_ns(FILE_BIND_SCRIPT, root)
    if "FILEBIND /tfile.txt -> SFILE" not in out:
        raise SystemExit(f"premise file bind failed: {out!r}")
    out = run_ns(SHADOW_SCRIPT, root)
    for want in ("SHADOW covered /plain/covered.txt -> ERR(2)",
                 "SHADOW written then read /plain/covered.txt -> FRESH",
                 "SHADOW written file /plain/new.txt -> NEWFILE"):
        if want not in out:
            raise SystemExit(f"premise shadow failed: wanted {want!r} in {out!r}")
    out = run_ns(MOVE_SCRIPT, root)
    for want in ("MOVE new point /moved/fileS.txt -> SRC",
                 "MOVE spent point /mnt/fileS.txt -> DECOY"):
        if want not in out:
            raise SystemExit(f"premise move failed: wanted {want!r} in {out!r}")
    out = run_ns(BIND_OVER_GRAFT_SCRIPT, root)
    for want in ("BOG /old/file2.txt -> OTHER",
                 "BOG after umount /old/file2.txt -> ROOT"):
        if want not in out:
            raise SystemExit(f"premise bind over graft failed: wanted {want!r} in {out!r}")
    out = run_ns(GRAFT_OVER_BIND_SCRIPT, root)
    for want in ("GOB /old/file2.txt -> ROOT",
                 "GOB after umount /old/file2.txt -> OTHER"):
        if want not in out:
            raise SystemExit(f"premise graft over bind failed: wanted {want!r} in {out!r}")
    out = run_ns(ROOT_BIND_SCRIPT, root)
    for want in ("ROOTBIND /mnt/file2.txt -> ROOT",
                 "ROOTBIND plain nested /mnt/mnt/file2.txt -> ERR(2)",
                 "ROOTBIND recursive nested /mnt2/mnt/file2.txt -> ROOT"):
        if want not in out:
            raise SystemExit(f"premise root bind failed: wanted {want!r} in {out!r}")
    out = run_ns(SOURCE_THROUGH_GRAFT_SCRIPT, root)
    if "STG /mnt/fileS.txt -> SRC" not in out:
        raise SystemExit(f"premise source through graft failed: {out!r}")
    out = run_ns(MOVE_GRAFT_SCRIPT, root)
    for want in ("MOVEGRAFT new point /moved/file2.txt -> ROOT",
                 "MOVEGRAFT spent point /old/file2.txt -> SUBDECOY"):
        if want not in out:
            raise SystemExit(f"premise move of graft failed: wanted {want!r} in {out!r}")
    out = run_ns(QUIET_LINES_SCRIPT, root)
    for want in ("QUIET after remount /mnt/fileS.txt -> SRC",
                 "QUIET after propagation /mnt/fileS.txt -> SRC",
                 "QUIET after private line /mnt/fileS.txt -> SRC",
                 "QUIET failed bind ret is nonzero -> True",
                 "QUIET after failed mount /mnt2/fileS.txt -> ERR(2)"):
        if want not in out:
            raise SystemExit(f"premise quiet lines failed: wanted {want!r} in {out!r}")


def write(path, text):
    return {"write": [path, text]}


def mkdir(path):
    return {"mkdir": path}


STD = [
    write("project/file2.txt", "ROOT\n"),
    write("project/src/fileS.txt", "SRC\n"),
    write("project/src/deep/fileD.txt", "SRCDEEP\n"),
    write("project/mnt/fileS.txt", "DECOY\n"),
    write("project/mnt/deep/fileD.txt", "DECOYD\n"),
    write("project/plain/covered.txt", "COVERED\n"),
    write("project/sfile.txt", "SFILE\n"),
    write("project/tfile.txt", "TDECOY\n"),
    write("project/other/file2.txt", "OTHER\n"),
    write("project/sub/file_new.txt", "SUBNEW\n"),
    write("project/sub/old/file2.txt", "SUBDECOY\n"),
    mkdir("project/src/inner"),
    mkdir("project/mnt2"),
    mkdir("project/moved"),
    mkdir("project/sub/mnt"),
]

BIND = "100 mount(\"{ROOT}/src\", \"{ROOT}/mnt\", NULL, MS_BIND, NULL) = 0\n"
SHADOW = "100 mount(\"tmpfs\", \"{ROOT}/plain\", \"tmpfs\", 0, NULL) = 0\n"
PIVOT = "100 pivot_root(\"sub\", \"sub/old\") = 0\n"

CASES = [
    {"name": "a_split_mount_line_arises_nothing", "kind": "mount",
     "source": "S45-2", "setup": STD, "root": "project",
     "trace": "100 mount(\"{ROOT}/src\", \"{ROOT}/mnt\" <unfinished ...>\n"
              "100 <... mount resumed>, NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["mnt/fileS.txt"], "expected_outside": []},
    {"name": "a_bind_line_whose_type_stands_as_a_bare_address_arises",
     "kind": "mount", "source": "S45-2", "setup": STD, "root": "project",
     "trace": "100 mount(\"{ROOT}/src\", \"{ROOT}/mnt\", 0xb390c8, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_shadow_line_whose_data_stands_cut_short_arises",
     "kind": "mount", "source": "S45-2", "setup": STD, "root": "project",
     "trace": "100 mount(\"devpts\", \"{ROOT}/plain\", \"devpts\", MS_NOSUID|MS_NOEXEC, \"newinstance,ptmxmode=0666,mode=6\"...) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/plain/covered.txt\", O_RDONLY) = 3",
     "expected_reads": [], "expected_outside": []},
    {"name": "a_bind_line_whose_data_stands_as_a_bare_address_arises",
     "kind": "mount", "source": "S45-2", "setup": STD, "root": "project",
     "trace": "100 mount(\"{ROOT}/src\", \"{ROOT}/mnt\", NULL, MS_BIND, 0x7f9c) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_failed_mount_line_arises_nothing", "kind": "mount",
     "source": "S45-2", "setup": STD, "root": "project",
     "trace": "100 mount(\"{ROOT}/missing\", \"{ROOT}/mnt\", NULL, MS_BIND, NULL) = -1 ENOENT (No such file or directory)\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["mnt/fileS.txt"], "expected_outside": []},
    {"name": "an_absolute_spelling_through_a_bind_reads_the_source_tree",
     "kind": "mount", "source": "S45-3", "setup": STD, "root": "project",
     "trace": BIND + "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_relative_spelling_through_a_bind_reads_the_source_tree",
     "kind": "mount", "source": "S45-3", "setup": STD, "root": "project",
     "trace": "100 mount(\"src\", \"mnt\", NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_descriptor_through_a_bind_records_the_source_directory",
     "kind": "mount", "source": "S45-3", "setup": STD, "root": "project",
     "trace": BIND + "100 openat(AT_FDCWD, \"{ROOT}/mnt\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat(3, \"fileS.txt\", O_RDONLY) = 4",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_bind_of_a_file_judges_that_spelling", "kind": "mount",
     "source": "S45-3", "setup": STD, "root": "project",
     "trace": "100 mount(\"{ROOT}/sfile.txt\", \"{ROOT}/tfile.txt\", NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/tfile.txt\", O_RDONLY) = 3",
     "expected_reads": ["sfile.txt"], "expected_outside": []},
    {"name": "a_plain_bind_leaves_a_submount_point_judging_the_source_directory",
     "kind": "mount", "source": "S45-3",
     "setup": STD + [write("project/src/inner/file2.txt", "INNEROWN\n")],
     "root": "project",
     "trace": BIND + "100 openat(AT_FDCWD, \"{ROOT}/mnt/inner/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/inner/file2.txt"], "expected_outside": []},
    {"name": "a_recursive_bind_copies_a_shadow_standing_in_the_source_tree",
     "kind": "mount", "source": "S45-3", "setup": STD, "root": "project",
     "trace": "100 mount(\"tmpfs\", \"{ROOT}/src/inner\", \"tmpfs\", 0, NULL) = 0\n"
              "100 mount(\"{ROOT}/src\", \"{ROOT}/mnt2\", NULL, MS_BIND|MS_REC, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt2/inner/file2.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt2/fileS.txt\", O_RDONLY) = 4",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_bind_under_a_bind_judges_through_both", "kind": "mount",
     "source": "S45-3", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"{ROOT}/other\", \"{ROOT}/mnt/deep\", NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/deep/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["other/file2.txt"], "expected_outside": []},
    {"name": "a_bind_of_the_root_judges_the_whole_tree_at_the_point",
     "kind": "mount", "source": "S45-3", "setup": STD, "root": "project",
     "trace": "100 mount(\"{ROOT}\", \"{ROOT}/mnt\", NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["file2.txt"], "expected_outside": []},
    {"name": "a_bind_whose_source_settles_through_a_graft_reads_the_source_tree",
     "kind": "mount", "source": "S45-3", "setup": STD, "root": "project",
     "trace": PIVOT + "100 mount(\"/old/src\", \"/mnt\", NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_bind_with_the_silent_and_magic_flags_arises", "kind": "mount",
     "source": "S45-3", "setup": STD, "root": "project",
     "trace": "100 mount(\"{ROOT}/src\", \"{ROOT}/mnt\", NULL, MS_BIND|MS_SILENT|MS_MGC_VAL, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_bind_line_with_a_null_source_arises_nothing", "kind": "mount",
     "source": "S45-3", "setup": STD, "root": "project",
     "trace": "100 mount(NULL, \"{ROOT}/mnt\", NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["mnt/fileS.txt"], "expected_outside": []},
    {"name": "a_write_then_a_read_under_a_shadow_names_no_gate_file",
     "kind": "mount", "source": "S45-4", "setup": STD, "root": "project",
     "trace": SHADOW + "100 openat(AT_FDCWD, \"{ROOT}/plain/covered.txt\", O_WRONLY|O_CREAT|O_TRUNC) = 3\n"
              "100 openat(AT_FDCWD, \"{ROOT}/plain/covered.txt\", O_RDONLY) = 4",
     "expected_reads": [], "expected_outside": []},
    {"name": "a_file_written_under_a_shadow_and_read_names_nothing",
     "kind": "mount", "source": "S45-4", "setup": STD, "root": "project",
     "trace": SHADOW + "100 openat(AT_FDCWD, \"{ROOT}/plain/new.txt\", O_WRONLY|O_CREAT|O_TRUNC) = 3\n"
              "100 openat(AT_FDCWD, \"{ROOT}/plain/new.txt\", O_RDONLY) = 4",
     "expected_reads": [], "expected_outside": []},
    {"name": "a_descriptor_recorded_under_a_shadow_names_nothing_from_it",
     "kind": "mount", "source": "S45-4", "setup": STD, "root": "project",
     "trace": SHADOW + "100 openat(AT_FDCWD, \"{ROOT}/plain\", O_RDONLY|O_DIRECTORY) = 4\n"
              "100 openat(4, \"new.txt\", O_RDONLY) = 5",
     "expected_reads": [], "expected_outside": []},
    {"name": "a_shadow_stacked_over_a_bind_covers_the_bind_while_it_stands",
     "kind": "mount", "source": "S45-4", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"tmpfs\", \"{ROOT}/mnt\", \"tmpfs\", 0, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": [], "expected_outside": []},
    {"name": "an_umount_dropping_a_shadow_revives_the_covered_tree",
     "kind": "mount", "source": "S45-4", "setup": STD, "root": "project",
     "trace": SHADOW + "100 umount2(\"{ROOT}/plain\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/plain/covered.txt\", O_RDONLY) = 3",
     "expected_reads": ["plain/covered.txt"], "expected_outside": []},
    {"name": "a_shadow_over_a_graft_point_names_nothing_through_it",
     "kind": "mount", "source": "S45-4", "setup": STD, "root": "project",
     "trace": PIVOT + "100 mount(\"tmpfs\", \"/old\", \"tmpfs\", 0, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": [], "expected_outside": []},
    {"name": "a_remount_line_after_a_bind_leaves_the_reading_as_the_bind_leaves_it",
     "kind": "mount", "source": "S45-5", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(NULL, \"{ROOT}/mnt\", NULL, MS_REMOUNT|MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "propagation_lines_leave_every_reading_as_it_stood",
     "kind": "mount", "source": "S45-5", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(NULL, \"{ROOT}/mnt\", NULL, MS_SHARED, NULL) = 0\n"
              "100 mount(NULL, \"{ROOT}/mnt\", NULL, MS_PRIVATE, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_bare_address_type_with_neither_bind_nor_move_arises_nothing",
     "kind": "mount", "source": "S45-5", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"none\", \"/\", 0xb390c8, MS_REC|MS_PRIVATE, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_null_type_with_neither_bind_nor_move_arises_nothing",
     "kind": "mount", "source": "S45-5", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"{ROOT}/other\", \"{ROOT}/mnt\", NULL, MS_REC|MS_PRIVATE, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_move_carries_a_binding_to_the_new_point", "kind": "mount",
     "source": "S45-6", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"{ROOT}/mnt\", \"{ROOT}/moved\", NULL, MS_MOVE, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/moved/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_move_carries_a_shadow_to_the_new_point", "kind": "mount",
     "source": "S45-6", "setup": STD, "root": "project",
     "trace": SHADOW + "100 mount(\"{ROOT}/plain\", \"{ROOT}/moved\", NULL, MS_MOVE, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/moved/covered.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"{ROOT}/plain/covered.txt\", O_RDONLY) = 4",
     "expected_reads": ["plain/covered.txt"], "expected_outside": []},
    {"name": "the_spent_point_of_a_move_reads_the_directory_standing_under_it",
     "kind": "mount", "source": "S45-6", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"{ROOT}/mnt\", \"{ROOT}/moved\", NULL, MS_MOVE, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["mnt/fileS.txt"], "expected_outside": []},
    {"name": "a_move_of_a_point_carrying_no_standing_moves_nothing",
     "kind": "mount", "source": "S45-6", "setup": STD, "root": "project",
     "trace": "100 mount(\"{ROOT}/plain\", \"{ROOT}/moved\", NULL, MS_MOVE, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/plain/covered.txt\", O_RDONLY) = 3",
     "expected_reads": ["plain/covered.txt"], "expected_outside": []},
    {"name": "a_move_carries_a_graft_to_the_new_point", "kind": "mount",
     "source": "S45-6",
     "setup": STD + [mkdir("project/sub/moved")], "root": "project",
     "trace": PIVOT + "100 mount(\"/old\", \"/moved\", NULL, MS_MOVE, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"/moved/file2.txt\", O_RDONLY) = 3\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt", "sub/old/file2.txt"], "expected_outside": []},
    {"name": "a_bind_over_a_graft_point_shadows_the_graft", "kind": "mount",
     "source": "S45-7", "setup": STD, "root": "project",
     "trace": PIVOT + "100 mount(\"/old/other\", \"/old\", NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["other/file2.txt"], "expected_outside": []},
    {"name": "a_graft_dropped_with_a_bind_beneath_revives_the_bind",
     "kind": "mount", "source": "S45-7", "setup": STD, "root": "project",
     "trace": "100 mount(\"other\", \"sub/old\", NULL, MS_BIND, NULL) = 0\n"
              + PIVOT
              + "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 3\n"
              "100 umount2(\"/old\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"/old/file2.txt\", O_RDONLY) = 4",
     "expected_reads": ["file2.txt", "other/file2.txt"], "expected_outside": []},
    {"name": "stacked_binds_judge_by_the_top_bind", "kind": "mount",
     "source": "S45-7", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"{ROOT}/other\", \"{ROOT}/mnt\", NULL, MS_BIND, NULL) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/file2.txt\", O_RDONLY) = 3",
     "expected_reads": ["other/file2.txt"], "expected_outside": []},
    {"name": "one_umount_pops_one_standing_of_two_stacked", "kind": "mount",
     "source": "S45-7", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"{ROOT}/other\", \"{ROOT}/mnt\", NULL, MS_BIND, NULL) = 0\n"
              "100 umount2(\"{ROOT}/mnt\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "an_umount_dropping_a_shadow_stacked_over_a_bind_revives_the_bind",
     "kind": "mount", "source": "S45-7", "setup": STD, "root": "project",
     "trace": BIND + "100 mount(\"tmpfs\", \"{ROOT}/mnt\", \"tmpfs\", 0, NULL) = 0\n"
              "100 umount2(\"{ROOT}/mnt\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "an_umount_of_a_bind_point_drops_the_binding", "kind": "mount",
     "source": "S45-7", "setup": STD, "root": "project",
     "trace": BIND + "100 umount2(\"{ROOT}/mnt\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["mnt/fileS.txt"], "expected_outside": []},
    {"name": "an_exec_line_moves_no_binding", "kind": "mount",
     "source": "S45-8", "setup": STD, "root": "project",
     "trace": BIND + "100 execve(\"/bin/true\", [\"true\"], 0x555 /* 0 vars */) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "a_clone_fs_child_reads_through_the_parents_binding",
     "kind": "mount", "source": "S45-8", "setup": STD, "root": "project",
     "trace": BIND + "100 clone(child_stack=NULL, flags=CLONE_FS|SIGCHLD) = 101\n"
              "101 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3\n"
              "101 umount2(\"{ROOT}/mnt\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 4",
     "expected_reads": ["mnt/fileS.txt", "src/fileS.txt"], "expected_outside": []},
    {"name": "a_clone_without_clone_fs_copies_the_binding_standing",
     "kind": "mount", "source": "S45-8", "setup": STD, "root": "project",
     "trace": BIND + "100 clone(child_stack=NULL, flags=SIGCHLD) = 101\n"
              "101 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3\n"
              "101 umount2(\"{ROOT}/mnt\", 0) = 0\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 4",
     "expected_reads": ["src/fileS.txt"], "expected_outside": []},
    {"name": "an_exit_line_drops_the_binding_standing", "kind": "mount",
     "source": "S45-8", "setup": STD, "root": "project",
     "trace": BIND + "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 3\n"
              "100 +++ exited with 0 +++\n"
              "100 openat(AT_FDCWD, \"{ROOT}/mnt/fileS.txt\", O_RDONLY) = 4",
     "expected_reads": ["mnt/fileS.txt", "src/fileS.txt"], "expected_outside": []},
]


def main():
    check_premises()
    out = {
        "generated_by": "the slice 45 obligations, authored from the contract "
                        "text and the kernel probes taken on this machine at "
                        "the round's grounding, no implementation read for "
                        "the expected answers; regenerate with "
                        "tools/gen_slice45.py, never by editing recordings "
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
