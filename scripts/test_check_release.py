"""Regression tests for release checks. No registry access or real tags required."""

import io
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import check_release as check


class CheckoutTests(unittest.TestCase):
    def test_rejects_dirty_checkout_or_mismatched_tag(self):
        for responses, tag, message in [
            (["?? unreviewed"], None, "clean checkout"),
            (["", "head"], "v1.0.0", "version tag"),
            (["", "head"], "v0.2.0-rc1", "version tag"),
            (["", "head", "other"], "v0.2.0", "checkout differ"),
        ]:
            with self.subTest(tag=tag), patch.object(check, "git", side_effect=responses):
                with self.assertRaisesRegex(SystemExit, message):
                    check.check_checkout("0.2.0", tag)

    def test_requires_tagged_revision_on_main(self):
        with patch.object(check, "git", side_effect=["", "head", "head"]), \
                patch.object(subprocess, "run") as run:
            run.side_effect = subprocess.CalledProcessError(1, "git")
            with self.assertRaises(subprocess.CalledProcessError):
                check.check_checkout("0.2.0", "v0.2.0")
            run.assert_called_once_with(
                ["git", "merge-base", "--is-ancestor", "head", "refs/remotes/origin/main"],
                cwd=check.ROOT, check=True,
            )

    def test_registry_starter_has_no_git_or_path_fallback(self):
        host = tomllib.loads(check.registry_manifest("0.2.0"))
        self.assertEqual(host["dependencies"]["bevy_ferracotta"],
                         {"version": "=0.2.0", "features": ["editor"]})


class LockTests(unittest.TestCase):
    def test_rejects_a_different_checksum_or_unreviewed_dependency(self):
        root = ("ferracotta", "0.2.0", None, None)
        good = ("ferracotta_core", "0.2.0", check.REGISTRY, "a" * 64)
        with patch.object(check, "locked_packages", return_value={root, good}):
            check.check_lock(None, "ferracotta", "0.2.0", {good})
            for approved in [set(), {(*good[:3], "b" * 64)}]:
                with self.assertRaisesRegex(SystemExit, "Unaudited"):
                    check.check_lock(None, "ferracotta", "0.2.0", approved)

    def test_index_lookup_error_is_fatal_even_with_zero_exit_code(self):
        result = subprocess.CompletedProcess([], 0, stdout="error: index lookup failed\n")
        with patch.object(subprocess, "run", return_value=result), patch("builtins.print"):
            with self.assertRaisesRegex(SystemExit, "Incomplete"):
                check.audit_workspace()


class PackageTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        path = self.root / "crates/bevy_ferracotta"
        path.mkdir(parents=True)
        tracked = ["README.md", "LICENSE-MIT", "LICENSE-APACHE", "Cargo.toml", "lib.rs"]
        for name in tracked:
            (path / name).write_bytes(b"original")
        self.index = "\0".join("crates/bevy_ferracotta/" + name for name in tracked)
        self.files = {name: b"original" for name in tracked}
        self.files["Cargo.toml.orig"] = self.files["Cargo.toml"]
        self.files["Cargo.toml"] = (
            b'[package]\nname = "bevy_ferracotta"\nversion = "0.2.0"\n'
            b'[dependencies.ferracotta_core]\nversion = "0.2.0"\n'
        )
        self.files["Cargo.lock"] = b""
        self.files[".cargo_vcs_info.json"] = json.dumps({
            "git": {"sha1": "head"}, "path_in_vcs": "crates/bevy_ferracotta",
        }).encode()

    def unpack(self, *, head="head"):
        archive = self.root / "test.crate"
        with tarfile.open(archive, "w:gz") as bundle:
            for name, data in self.files.items():
                item = tarfile.TarInfo("bevy_ferracotta-0.2.0/" + name)
                item.size = len(data)
                bundle.addfile(item, io.BytesIO(data))
        with patch.object(check, "ROOT", self.root), patch.object(check, "git", return_value=self.index):
            check.unpack(archive, self.root / "dest", "bevy_ferracotta", "0.2.0", head)

    def test_tracked_sources(self):
        self.unpack()

    def test_missing_file(self):
        del self.files["LICENSE-APACHE"]
        with self.assertRaisesRegex(SystemExit, "missing"):
            self.unpack()

    def test_modified_file(self):
        self.files["lib.rs"] = b"altered"
        with self.assertRaisesRegex(SystemExit, "differs"):
            self.unpack()

    def test_unsafe_entry(self):
        self.files["../outside"] = b""
        with self.assertRaisesRegex(SystemExit, "unsafe"):
            self.unpack()
        self.assertFalse((self.root / "outside").exists())

    def test_other_revision(self):
        with self.assertRaisesRegex(SystemExit, "source revision"):
            self.unpack(head="other")

    def test_local_dependency(self):
        self.files["Cargo.toml"] += b'path = "../ferracotta_core"\n'
        with self.assertRaisesRegex(SystemExit, "registry"):
            self.unpack()


if __name__ == "__main__":
    unittest.main()
