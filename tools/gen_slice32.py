# Regenerate tests/conformance/slice32_cases.json.
# Run: python3 tools/gen_slice32.py tests/conformance/slice32_cases.json
# Each case names the slice 32 obligation it stands under in
# its source field, and its expected answers are authored
# from the contract text, no implementation read for them.
# Before writing, the generator re-probes the kernel of this
# machine in its raw syscall form over a synthetic tree and
# fails loudly where the runtime disagrees with a premise a
# case rests on, the arbiter check standing in the form the
# slice 31 generator runs against PyYAML.
import ctypes
import errno
import json
import os
import sys
import tempfile

SYS_openat2 = 437
O_RDONLY = 0
O_DIRECTORY = 0o100000
NO_SYMLINKS = 0x04
BENEATH = 0x08
IN_ROOT = 0x10
NO_MAGICLINKS = 0x02

libc = ctypes.CDLL(None, use_errno=True)


class OpenHow(ctypes.Structure):
    _fields_ = [("flags", ctypes.c_uint64), ("mode", ctypes.c_uint64),
                ("resolve", ctypes.c_uint64)]


def raw_openat2(dirfd, path, flags, resolve):
    how = OpenHow(flags, 0, resolve)
    ret = libc.syscall(SYS_openat2, dirfd, path.encode(), ctypes.byref(how),
                       ctypes.sizeof(how))
    return ret, ctypes.get_errno()


def premise_tree():
    base = tempfile.mkdtemp(prefix="blindgate-gen32-")
    root = os.path.join(base, "project")
    os.makedirs(os.path.join(root, "sub"))

    def w(path, text):
        with open(path, "w") as f:
            f.write(text)

    w(os.path.join(root, "secret.txt"), "root secret\n")
    w(os.path.join(root, "sub", "secret.txt"), "sub secret\n")
    w(os.path.join(root, "sub", "inner.txt"), "sub inner\n")
    os.symlink("sub", os.path.join(root, "innerlink"))
    os.symlink(os.path.join(root, "sub"), os.path.join(root, "dirlink"))
    nested = os.path.join(root, root.lstrip("/"), "sub")
    os.makedirs(nested)
    w(os.path.join(nested, "inner.txt"), "nested inner\n")
    return base, root


def check_premises():
    base, root = premise_tree()
    root_fd = os.open(root, O_RDONLY | O_DIRECTORY)
    sub_fd = os.open(os.path.join(root, "sub"), O_RDONLY | O_DIRECTORY)

    def expect(label, dirfd, path, flags, resolve, want):
        fd, err = raw_openat2(dirfd, path, flags, resolve)
        if want == "ok":
            if fd < 0:
                raise SystemExit(f"premise {label} failed: errno {err}")
            os.close(fd)
        elif fd >= 0 or err != want:
            raise SystemExit(f"premise {label} failed: fd {fd} errno {err}")

    expect("beneath climb refused", root_fd, "../secret.txt", O_RDONLY,
           BENEATH, errno.EXDEV)
    expect("beneath settle at the boundary", root_fd, "sub/../secret.txt",
           O_RDONLY, BENEATH, "ok")
    expect("in_root absolute spelling rebased", sub_fd, "/secret.txt",
           O_RDONLY, IN_ROOT, "ok")
    expect("in_root absolute target rebased", root_fd, "dirlink/inner.txt",
           O_RDONLY, IN_ROOT, "ok")
    expect("no_symlinks link refused", root_fd, "innerlink/inner.txt",
           O_RDONLY, NO_SYMLINKS, errno.ELOOP)
    expect("no_symlinks climb reads", sub_fd, "../secret.txt", O_RDONLY,
           NO_SYMLINKS, "ok")
    held = os.open(os.path.join(root, "secret.txt"), O_RDONLY)
    expect("no_magiclinks magic link refused", -100, f"/proc/self/fd/{held}",
           O_RDONLY, NO_MAGICLINKS, errno.ELOOP)
    os.close(held)
    expect("the pair refused whole", sub_fd, "/secret.txt", O_RDONLY,
           BENEATH | IN_ROOT, errno.EINVAL)
    os.close(root_fd)
    os.close(sub_fd)


def mkdir(path):
    return {"mkdir": path}


def write(path, text):
    return {"write": [path, text]}


def symlink(target, path):
    return {"symlink": [target, path]}


CASES = [
    {"name": "beneath_clamped_climb_read_is_counted", "kind": "openat2_resolve",
     "source": "S32-3",
     "setup": [write("project/secret.txt", "root secret\n"),
               write("secret.txt", "parent secret\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = 4",
     "expected_reads": ["secret.txt"], "expected_outside": []},
    {"name": "beneath_climb_from_a_subdirectory_descriptor_is_counted",
     "kind": "openat2_resolve", "source": "S32-3",
     "setup": [write("project/sub/rootfile.txt", "sub rootfile\n"),
               write("project/rootfile.txt", "root rootfile\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../rootfile.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = 4",
     "expected_reads": ["sub/rootfile.txt"], "expected_outside": []},
    {"name": "beneath_absolute_spelling_stands_under_the_standing_reading",
     "kind": "openat2_resolve", "source": "S32-3",
     "setup": [write("project/secret.txt", "root secret\n")],
     "root": "project",
     "trace": "100 openat2(AT_FDCWD, \"{ROOT}/secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = 3",
     "expected_reads": ["secret.txt"], "expected_outside": []},
    {"name": "beneath_symlink_target_settles_at_the_descriptor",
     "kind": "openat2_resolve", "source": "S32-3",
     "setup": [write("project/escape.txt", "root escape\n"),
               write("escape.txt", "parent escape\n"),
               symlink("../escape.txt", "project/escapelink")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"escapelink\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = 4",
     "expected_reads": ["escape.txt"], "expected_outside": []},
    {"name": "beneath_directory_open_records_the_clamped_directory",
     "kind": "openat2_resolve", "source": "S32-3",
     "setup": [write("project/sub/file.txt", "sub file\n"),
               write("project/file.txt", "root file\n")],
     "root": "project",
     "trace": "100 openat2(AT_FDCWD, \".\", {flags=O_RDONLY|O_DIRECTORY, resolve=0}, 24) = 3\n"
              "100 openat2(3, \"../sub\", {flags=O_RDONLY|O_DIRECTORY, resolve=RESOLVE_BENEATH}, 24) = 4\n"
              "100 openat(4, \"file.txt\", O_RDONLY) = 5",
     "expected_reads": ["sub/file.txt"], "expected_outside": []},
    {"name": "in_root_absolute_spelling_reads_under_the_descriptor",
     "kind": "openat2_resolve", "source": "S32-4",
     "setup": [write("project/sub/secret.txt", "sub secret\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"/secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 4",
     "expected_reads": ["sub/secret.txt"], "expected_outside": []},
    {"name": "in_root_climb_settles_at_the_descriptor",
     "kind": "openat2_resolve", "source": "S32-4",
     "setup": [write("project/sub/clamped.txt", "sub clamped\n"),
               write("project/clamped.txt", "root clamped\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../clamped.txt\", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 4",
     "expected_reads": ["sub/clamped.txt"], "expected_outside": []},
    {"name": "in_root_parent_steps_alone_open_the_descriptor_directory",
     "kind": "openat2_resolve", "source": "S32-4",
     "setup": [write("project/sub/inner.txt", "sub inner\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../..\", {flags=O_RDONLY|O_DIRECTORY, resolve=RESOLVE_IN_ROOT}, 24) = 4\n"
              "100 openat(4, \"inner.txt\", O_RDONLY) = 5",
     "expected_reads": ["sub/inner.txt"], "expected_outside": []},
    {"name": "no_symlinks_read_is_judged_by_its_settlement",
     "kind": "openat2_resolve", "source": "S32-5",
     "setup": [write("outside/secret.txt", "outside secret\n"),
               symlink("../outside", "project/linkdir")],
     "root": "project",
     "trace": "100 openat2(AT_FDCWD, \"linkdir/secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 3",
     "expected_reads": ["linkdir/secret.txt"], "expected_outside": []},
    {"name": "no_symlinks_climb_reads_at_its_settlement",
     "kind": "openat2_resolve", "source": "S32-5",
     "setup": [write("project/secret.txt", "root secret\n"),
               mkdir("project/sub")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 4",
     "expected_reads": ["secret.txt"], "expected_outside": []},
    {"name": "beneath_and_no_symlinks_compose_at_the_clamped_settlement",
     "kind": "openat2_resolve", "source": "S32-6",
     "setup": [write("outside/secret.txt", "outside secret\n"),
               symlink("../outside", "project/linkdir")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../linkdir/secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS}, 24) = 4",
     "expected_reads": ["linkdir/secret.txt"], "expected_outside": []},
    {"name": "beneath_and_in_root_together_read_under_in_root",
     "kind": "openat2_resolve", "source": "S32-6",
     "setup": [write("project/sub/secret.txt", "sub secret\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"/secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH|RESOLVE_IN_ROOT}, 24) = 4",
     "expected_reads": ["sub/secret.txt"], "expected_outside": []},
    {"name": "zero_resolve_climb_names_the_outside_read",
     "kind": "openat2_resolve", "source": "S32-8",
     "setup": [write("project/secret.txt", "root secret\n"),
               write("secret.txt", "parent secret\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../secret.txt\", {flags=O_RDONLY, resolve=0}, 24) = 4",
     "expected_reads": [], "expected_outside": ["{BASE}/secret.txt"]},
    {"name": "failed_beneath_open_judges_nothing",
     "kind": "openat2_resolve", "source": "S32-8",
     "setup": [write("project/secret.txt", "root secret\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \".\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = -1 EXDEV (Invalid cross-device link)",
     "expected_reads": [], "expected_outside": []},
    {"name": "no_resolve_field_read_is_counted",
     "kind": "openat2_resolve", "source": "S32-2",
     "setup": [write("project/src/app.py", "x = 1\n")],
     "root": "project",
     "trace": "100 openat2(AT_FDCWD, \"src/app.py\", {flags=O_RDONLY}, 24) = 3",
     "expected_reads": ["src/app.py"], "expected_outside": []},
    {"name": "mode_standing_beside_resolve_is_read_past",
     "kind": "openat2_resolve", "source": "S32-2",
     "setup": [write("project/sub/inner.txt", "sub inner\n"),
               write("project/inner.txt", "root inner\n")],
     "root": "project",
     "trace": "100 openat(AT_FDCWD, \"sub\", O_RDONLY|O_DIRECTORY) = 3\n"
              "100 openat2(3, \"../inner.txt\", {flags=O_RDONLY, mode=0644, resolve=RESOLVE_IN_ROOT}, 24) = 4",
     "expected_reads": ["sub/inner.txt"], "expected_outside": []},
    {"name": "no_xdev_alone_follows_the_link_as_today",
     "kind": "openat2_resolve", "source": "S32-7",
     "setup": [write("project/sub/inner.txt", "sub inner\n"),
               symlink("sub", "project/innerlink")],
     "root": "project",
     "trace": "100 openat2(AT_FDCWD, \"innerlink/inner.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_XDEV}, 24) = 3",
     "expected_reads": ["sub/inner.txt"], "expected_outside": []},
    {"name": "no_magiclinks_alone_read_is_counted",
     "kind": "openat2_resolve", "source": "S32-7",
     "setup": [write("project/sub/inner.txt", "sub inner\n")],
     "root": "project",
     "trace": "100 openat2(AT_FDCWD, \"sub/inner.txt\", {flags=O_RDONLY, resolve=RESOLVE_NO_MAGICLINKS}, 24) = 3",
     "expected_reads": ["sub/inner.txt"], "expected_outside": []},
    {"name": "parent_step_after_a_symlink_component_settles_through_the_link",
     "kind": "openat2_resolve", "source": "S32-3",
     "setup": [write("project/sub/deep/keep.txt", "keep\n"),
               write("project/sub/secret.txt", "sub secret\n"),
               write("project/secret.txt", "root secret\n"),
               symlink("sub/deep", "project/hop")],
     "root": "project",
     "trace": "100 openat2(AT_FDCWD, \"hop/../secret.txt\", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = 3",
     "expected_reads": ["sub/secret.txt"], "expected_outside": []},
    {"name": "no_symlinks_read_landing_on_its_own_directory_names_no_file",
     "kind": "openat2_resolve", "source": "S32-5",
     "setup": [write("project/src/app.py", "print(1)\n"),
               write("outside/secret.txt", "outside\n"),
               symlink("../outside", "project/linkdir")],
     "root": "project",
     "trace": "100 openat2(AT_FDCWD, \"linkdir\", {flags=O_RDONLY|O_DIRECTORY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 3\n"
              "100 openat2(3, \".\", {flags=O_RDONLY, resolve=RESOLVE_NO_SYMLINKS}, 24) = 4",
     "expected_reads": [], "expected_outside": []},
]


def main():
    check_premises()
    out = {
        "generated_by": "the slice 32 obligations, authored from the contract "
                        "text and the kernel probes and strace 6.8 captures "
                        "taken on this machine at the round's scoping, no "
                        "implementation read for the expected answers; "
                        "regenerate with tools/gen_slice32.py, never by "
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
