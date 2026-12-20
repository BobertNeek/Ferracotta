"""Package a complete Bevy host project from a public revision or published crates."""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib
import zipfile


ROOT = Path(__file__).resolve().parents[1]
TARGET = Path(os.getenv("CARGO_TARGET_DIR", ROOT / "target")).resolve()
SOURCE = ROOT / "templates"


def registry_manifest(version):
    """Use the exact registry release instead of the pre-release Git pin."""
    manifest = (SOURCE / "Cargo.toml.in").read_text(encoding="utf-8")
    manifest, count = re.subn(
        r'(?m)^(bevy_ferracotta = \{ )git = "[^"]+", rev = "[a-f0-9]{40}", ',
        rf'\g<1>version = "={version}", ', manifest,
    )
    if count != 1:
        raise ValueError("Expected one pinned bevy_ferracotta dependency")
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--registry", action="store_true", help="Use the published workspace version")
    args = parser.parse_args()
    packages = TARGET / "packages"
    packages.mkdir(parents=True, exist_ok=True)
    output = packages / "Ferracotta-Bevy-starter.zip"
    if output.exists():
        raise SystemExit(f"Move {output} before rebuilding.")

    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        app = Path(tmp) / "Tidepool"
        app.mkdir()
        if args.registry:
            workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
            manifest = registry_manifest(workspace["package"]["version"])
            (app / "Cargo.toml").write_text(manifest, encoding="utf-8")
        else:
            shutil.copy2(SOURCE / "Cargo.toml.in", app / "Cargo.toml")
        shutil.copy2(SOURCE / "README.md", app / "README.md")
        for name in ("Cargo.lock", "rust-toolchain.toml", "LICENSE-MIT", "LICENSE-APACHE"):
            shutil.copy2(ROOT / name, app / name)
        for name in ("src", "tidepool"):
            shutil.copytree(SOURCE / name, app / name)
        (app / ".gitignore").write_text("/target\n", encoding="utf-8")

        # Start with the tested Bevy versions, then exercise each menu outside the workspace.
        env = {**os.environ, "CARGO_TARGET_DIR": str(TARGET)}
        build = ["cargo", "build", "--release"]
        for options in ([], ["--locked"], ["--locked", "--features", "fixed"]):
            subprocess.run(build + options, check=True, cwd=app, env=env)

        archive = Path(tmp) / output.name
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as z:
            for file in sorted(app.rglob("*")):
                if file.is_file():
                    z.write(file, file.relative_to(tmp))
        archive.rename(output)
        print(f"Built {output}")


if __name__ == "__main__":
    main()
