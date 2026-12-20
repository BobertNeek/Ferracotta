"""Verify the crates Cargo will distribute. Never uploads or modifies release tags."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

from starter import registry_manifest

ROOT = Path(__file__).resolve().parents[1]
CRATES = ("ferracotta_core", "bevy_ferracotta", "ferracotta")
GENERATED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json"}


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT).decode("utf-8").rstrip("\n")


def check_checkout(version, tag):
    require(not git("status", "--porcelain"), "Release checks require a clean checkout.")
    head = git("rev-parse", "HEAD")
    if tag is not None:
        require(re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag) and tag == f"v{version}",
                "Select the version tag that matches the workspace.")
        require(git("rev-parse", "--verify", f"refs/tags/{tag}^{{commit}}") == head,
                "The release tag and checkout differ.")
        subprocess.run(["git", "merge-base", "--is-ancestor", head, "refs/remotes/origin/main"],
                       cwd=ROOT, check=True)
    return head


def unpack(archive, dest, name, version, head):
    """Only materialize ordinary files in the expected crate directory."""
    root = ROOT / "crates" / name
    prefix = f"crates/{name}/"
    tracked = {p.removeprefix(prefix) for p in git("ls-files", "-z", "--", prefix).split("\0") if p}
    expected = (tracked - {"Cargo.toml"}) | GENERATED
    require({"README.md", "LICENSE-MIT", "LICENSE-APACHE"} <= tracked,
            f"{name} needs its README and both licenses.")
    expected_root = f"{name}-{version}/"
    with tarfile.open(archive, "r:gz") as bundle:
        for item in bundle:
            rel = item.name.removeprefix(expected_root)
            require(item.isfile() and item.name.startswith(expected_root) and rel in expected,
                    f"Unexpected, duplicate or unsafe archive entry {item.name}")
            expected.remove(rel)
            data = bundle.extractfile(item).read()
            if rel not in GENERATED or rel == "Cargo.toml.orig":
                original = root / ("Cargo.toml" if rel == "Cargo.toml.orig" else rel)
                require(not original.is_symlink() and data == original.read_bytes(),
                        f"{item.name} differs from the checkout")
            target = dest / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as output:
                output.write(data)
    require(not expected, f"{name} is missing {sorted(expected)}")
    vcs = json.loads((dest / ".cargo_vcs_info.json").read_bytes())
    require(vcs["git"]["sha1"] == head and not vcs["git"].get("dirty")
            and vcs["path_in_vcs"] == f"crates/{name}", f"Wrong source revision for {name}")
    manifest = tomllib.loads((dest / "Cargo.toml").read_text(encoding="utf-8"))
    pkg = manifest["package"]
    require(pkg["name"] == name and pkg["version"] == version, f"Wrong package identity for {name}")
    for sibling in CRATES[:CRATES.index(name)]:
        dep = manifest["dependencies"][sibling]
        require(dep["version"] == version and "path" not in dep and "git" not in dep,
                f"{name} must use the matching registry release of {sibling}")


def test_archives(work, version, target_dir):
    # The consumer sees exactly the distributed files, with registry siblings
    # supplied locally until the version is available on crates.io.
    patches = "[patch.crates-io]\n" + "".join(
        f'{name} = {{ path = "crates/{name}" }}\n' for name in CRATES[:2]
    )
    (work / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["crates/*"]\nresolver = "2"\n\n' + patches, encoding="utf-8"
    )
    for filename in ("Cargo.lock", "rust-toolchain.toml"):
        shutil.copyfile(ROOT / filename, work / filename)
    env = {**os.environ, "CARGO_TARGET_DIR": str(target_dir)}
    subprocess.run(["cargo", "test", "--locked", "--workspace", "--all-features"],
                   cwd=work, env=env, check=True)
    host = work / "host"
    for folder in ("src", "tidepool"):
        shutil.copytree(ROOT / "templates" / folder, host / folder)
    (host / "Cargo.toml").write_text(registry_manifest(version) + "\n" + patches.replace(
        'path = "crates/', 'path = "../crates/'), encoding="utf-8")
    shutil.copyfile(ROOT / "Cargo.lock", host / "Cargo.lock")
    for options in ([], ["--locked", "--features", "fixed"]):
        subprocess.run(["cargo", "check", *options], cwd=host, env=env, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", help="Also verify this existing tag and its ancestry on origin/main")
    parser.add_argument("--test", action="store_true", help="Test unpacked crates and both Tidepool menus")
    parser.add_argument("--digest", type=Path, help="Write the SHA-256 of the sorted sha256sum output")
    args = parser.parse_args()
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    version = workspace["package"]["version"]
    require(set(workspace["members"]) == {f"crates/{n}" for n in CRATES},
            "Review workspace membership before packaging.")
    head = check_checkout(version, args.tag)
    audit = ["cargo", "audit", "--deny", "unsound", "--deny", "yanked"]
    subprocess.run(audit, cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory(prefix="ferracotta-packages-") as scratch:
        work = Path(scratch)
        subprocess.run(["cargo", "package", "--workspace", "--locked", "--no-verify",
                        "--target-dir", str(work / "build")], cwd=ROOT, check=True)
        records = []
        for name in CRATES:
            archive = work / "build" / "package" / f"{name}-{version}.crate"
            dest = work / "crates" / name
            unpack(archive, dest, name, version, head)
            subprocess.run([*audit, "--no-fetch", "--file", str(dest / "Cargo.lock")], cwd=ROOT, check=True)
            records.append(f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n")
        if args.test:
            info = subprocess.check_output(["cargo", "metadata", "--no-deps", "--locked",
                                            "--format-version", "1"], cwd=ROOT)
            test_archives(work, version, Path(json.loads(info)["target_directory"]))
        require(check_checkout(version, args.tag) == head, "Checkout changed during verification.")
        checksums = "".join(sorted(records, key=lambda record: record.split()[1]))
        print(f"Verified {head}\n{checksums}", end="")
        if args.digest:
            args.digest.write_text(hashlib.sha256(checksums.encode()).hexdigest() + "\n", encoding="ascii")


if __name__ == "__main__":
    main()
