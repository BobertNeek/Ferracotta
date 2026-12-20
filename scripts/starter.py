"""Package a complete, pinned Bevy host project from a public revision."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile


ROOT = Path(__file__).resolve().parents[1]
TARGET = Path(os.getenv("CARGO_TARGET_DIR", ROOT / "target")).resolve()
SOURCE = ROOT / "templates"


def main():
    packages = TARGET / "packages"
    packages.mkdir(parents=True, exist_ok=True)
    output = packages / "Ferracotta-Bevy-starter.zip"
    if output.exists():
        raise SystemExit(f"Move {output} before rebuilding.")

    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        app = Path(tmp) / "Tidepool"
        app.mkdir()
        shutil.copy2(SOURCE / "Cargo.toml.in", app / "Cargo.toml")
        shutil.copy2(SOURCE / "README.md", app / "README.md")
        for name in ("Cargo.lock", "rust-toolchain.toml", "LICENSE-MIT", "LICENSE-APACHE"):
            shutil.copy2(ROOT / name, app / name)
        for name in ("src", "tidepool"):
            shutil.copytree(SOURCE / name, app / name)
        (app / ".gitignore").write_text("/target\n", encoding="utf-8")

        # Start with the tested Bevy versions. Resolve the editor against the
        # public revision and exercise each feature set outside the source workspace.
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
