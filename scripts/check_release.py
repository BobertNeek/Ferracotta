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
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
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


def locked_packages(lock):
    """Include source and checksum so a version number alone is never sufficient."""
    return {(pkg["name"], pkg["version"], pkg.get("source"), pkg.get("checksum"))
            for pkg in tomllib.loads(lock.read_text(encoding="utf-8"))["package"]}


def check_lock(lock, name, version, approved):
    packages = locked_packages(lock)
    require((name, version, None, None) in packages, f"Wrong lockfile for {name}")
    unknown = packages - approved - {(name, version, None, None)}
    require(not unknown, f"Unaudited dependencies in {name}: {sorted(p[:2] for p in unknown)}")


def audit_workspace():
    # cargo-audit 0.23 can report an index lookup error and still return success.
    result = subprocess.run(
        ["cargo", "audit", "--color", "never", "--deny", "unsound", "--deny", "yanked"],
        cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    )
    print(result.stdout, end="")
    result.check_returncode()
    require(not re.search(r"^\s*error:", result.stdout, re.MULTILINE), "Incomplete dependency audit.")
    return {p for p in locked_packages(ROOT / "Cargo.lock") if p[2] == REGISTRY and p[3]}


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
    subprocess.run(["cargo", "build", "--locked", "--workspace", "--all-features", "--bins"],
                   cwd=work, env=env, check=True)
    for name in ("ferracotta", "ferracotta-studio"):
        binary = target_dir / "debug" / (name + (".exe" if os.name == "nt" else ""))
        output = subprocess.check_output([binary, "--version"], cwd=work, text=True)
        require(output.strip() == version, f"Unexpected version from {name}")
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
    approved = audit_workspace()
    with tempfile.TemporaryDirectory(prefix="ferracotta-packages-") as scratch:
        work = Path(scratch)
        subprocess.run(["cargo", "package", "--workspace", "--locked", "--no-verify",
                        "--target-dir", str(work / "build")], cwd=ROOT, check=True)
        records = []
        for name in CRATES:
            archive = work / "build" / "package" / f"{name}-{version}.crate"
            dest = work / "crates" / name
            unpack(archive, dest, name, version, head)
            # Only already audited registry entries or byte-identical sibling archives
            # are allowed. Unpublished siblings cannot have a registry yank status.
            lock = dest / "Cargo.lock"
            check_lock(lock, name, version, approved)
            subprocess.run(["cargo", "audit", "--no-fetch", "--no-yanked", "--deny", "unsound",
                            "--file", str(lock)], cwd=ROOT, check=True)
            digest = hashlib.sha256(archive.read_bytes()).hexdigest()
            approved.add((name, version, REGISTRY, digest))
            records.append(f"{digest}  {archive.name}\n")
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
