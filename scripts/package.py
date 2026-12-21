"""Package the release for this host. Run from the repository root after cargo build."""
from collections import defaultdict
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
OS = {"win32": "Windows", "linux": "Linux", "darwin": "macOS"}[sys.platform]
ARCH = {"amd64": "x86_64", "arm64": "aarch64"}.get(platform.machine().lower(), platform.machine().lower())
NAME = f"Ferracotta-{OS}-{ARCH}"
EXE = ".exe" if OS == "Windows" else ""


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, encoding="utf-8")


def notices(folder):
    """Collect packaged license files from the dependency set used on this host."""
    triple = re.search(r"^host: (.+)$", output("rustc", "-vV"), re.M)[1]
    metadata = json.loads(output("cargo", "metadata", "--locked", "--format-version", "1",
                                 "--filter-platform", triple))
    tree = output("cargo", "tree", "--color", "never", "--locked", "-p", "ferracotta", "--edges", "normal",
                  "--prefix", "none", "--format", "{p}")
    used = set(re.findall(r"^(\S+) v(\S+)", tree, re.M))
    if not any(name == "bevy" for name, _ in used):
        raise RuntimeError("No Bevy dependencies in Cargo tree")
    licenses = defaultdict(set)
    lines = ["Ferracotta dependencies", ""]
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        name, version = package["name"], package["version"]
        if (name, version) not in used or not package["source"]:
            continue
        source = Path(package["manifest_path"]).parent
        label = f"{name} {version}"
        lines.append(f"{label}   {package['license'] or 'See crate'}   https://crates.io/crates/{name}/{version}")
        paths = [p for p in source.iterdir() if p.name.lower().startswith(("license", "licence", "copying", "notice", "copyright"))]
        if package["license_file"]:
            paths.append(source / package["license_file"])
        # Some crates put their text in a licenses/ directory.
        for path in paths:
            for item in sorted(path.rglob("*")) if path.is_dir() else [path]:
                if item.is_file() and not item.is_symlink() and item.resolve().is_relative_to(source.resolve()):
                    licenses[item.read_text(encoding="utf-8", errors="replace").strip()].add(label)
    for text, labels in licenses.items():
        lines.extend(["", "-" * 72, ", ".join(sorted(labels)), "", text])
    (folder / "Dependencies.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


def mac_app(folder, studio, version, tmp):
    app = folder / "Ferracotta Studio.app"
    contents = app / "Contents"
    resources = contents / "Resources"
    resources.mkdir(parents=True)
    (contents / "MacOS").mkdir()
    shutil.copy2(studio, contents / "MacOS" / "ferracotta-studio")
    iconset = tmp / "Kilnivore.iconset"
    iconset.mkdir()
    for size in (16, 32, 128, 256, 512):
        for factor, suffix in [(1, ""), (2, "@2x")]:
            subprocess.run(["sips", "-z", str(size * factor), str(size * factor), ROOT / "art/studio.png", "--out",
                            iconset / f"icon_{size}x{size}{suffix}.png"], check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["iconutil", "-c", "icns", iconset, "-o", resources / "Kilnivore.icns"], check=True)
    info = {
        "CFBundleIdentifier": "io.github.bobertneek.ferracotta",
        "CFBundleName": "Ferracotta Studio", "CFBundleExecutable": "ferracotta-studio",
        "CFBundlePackageType": "APPL", "CFBundleIconFile": "Kilnivore.icns",
        "CFBundleVersion": version, "CFBundleShortVersionString": version,
        "NSHighResolutionCapable": True,
    }
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    subprocess.run(["codesign", "--force", "--sign", "-", app], check=True)
    subprocess.run(["codesign", "--verify", "--deep", "--strict", app], check=True)
    return contents / "MacOS" / "ferracotta-studio"


def check_windows_icons(entry, cli):
    """Check the resources Explorer uses, including the CLI's alternate Studio icon."""
    import ctypes
    extract = ctypes.windll.shell32.ExtractIconExW
    destroy = ctypes.windll.user32.DestroyIcon
    for path, groups in ((entry, 1), (cli, 2)):
        if extract(str(path), -1, None, None, 0) < groups:
            raise RuntimeError(f"Missing Windows icon resources in {path.name}")
        for index in range(groups):
            large, small = ctypes.c_void_p(), ctypes.c_void_p()
            try:
                extract(str(path), index, ctypes.byref(large), ctypes.byref(small), 1)
                if not large.value or not small.value:
                    raise RuntimeError(f"Could not load small and large icons for {path.name}")
            finally:
                for icon in (large, small):
                    if icon.value:
                        destroy(icon)


def bundle_skill(folder, exe):
    """Use the installed CLI's copy, including on hosts that install with Cargo."""
    root = folder / "skills"
    result = json.loads(subprocess.check_output([exe, "--export-skill", root], cwd=folder, timeout=60))
    skill = root / "ferracotta-use"
    if not result["ok"] or Path(result["directory"]) != skill:
        raise RuntimeError("Could not export the Ferracotta skill")
    for name in ("SKILL.md", "agents/openai.yaml"):
        source = ROOT / "crates" / "ferracotta" / "skills" / "ferracotta-use" / name
        if (skill / name).read_bytes() != source.read_bytes():
            raise RuntimeError(f"Bundled skill differs from its source in {name}")


def check_session(folder, exe, tmp):
    """Replay a document edit, posed preview, surface pick and recovery over one pipe."""
    view = {"yaw": 25, "elevation": 15, "pose": "signaling", "time": 0.8, "size": [240, 180]}
    preview = tmp / "pose.png"
    commands = [
        {"cmd": "inspect"},
        {"cmd": "apply", "program": {"version": 1, "operations": [{"op": "theme", "index": 1}]}},
        {"cmd": "render", "view": view, "path": str(preview)},
        {"cmd": "pick", "view": view, "pixel": [120, 90]},
        {"cmd": "diagnose"},
        {"cmd": "undo"},
        {"cmd": "redo"},
        {"cmd": "quit"},
    ]
    lines = "".join(json.dumps(cmd) + "\n" for cmd in commands)
    raw = subprocess.check_output([exe, "--session", "--library", tmp / "Library"], cwd=folder,
                                  input=lines.encode(), timeout=120)
    replies = [json.loads(line) for line in raw.splitlines()]
    if len(replies) != len(commands) or not all(r["ok"] for r in replies):
        raise RuntimeError(f"Session failed: {[r.get('error') for r in replies]}")
    before, after = replies[0]["digest"], replies[1]["digest"]
    if before == after or replies[5]["digest"] != before or replies[6]["digest"] != after:
        raise RuntimeError("Session history lost a document change")
    if not preview.read_bytes().startswith(b"\x89PNG") or not replies[3]["hit"] or not replies[4]["diagnostics"]["instances"]:
        raise RuntimeError("Missing session preview, surface hit or geometry")


def check(folder, exe, tmp):
    """Use the packaged CLI outside the repository, with no existing library."""
    def cli(*args):
        raw = subprocess.check_output([exe, "--library", tmp / "Library", *args], cwd=folder, timeout=120)
        return json.loads(raw)

    check_session(folder, exe, tmp)
    original = cli("kilnivore.png", "--inspect")
    if original["name"] != "Kilnivore" or not original["attachments"]:
        raise RuntimeError("Invalid example card")
    bundle = tmp / "Cinders"
    cli("kilnivore.png", "--apply", "cinders.fedit", "--bundle", bundle)
    card = cli(bundle / "card.png", "--inspect")
    doc = cli(bundle / "creature.json", "--inspect")
    if card["name"] != "Cinders" or card["digest"] != doc["digest"] or doc["digest"] == original["digest"]:
        raise RuntimeError("Edited card did not round-trip")
    if (bundle / "rig.glb").read_bytes()[:4] != b"glTF":
        raise RuntimeError("Expected a GLB export")
    demo = cli("tidepool/starter.png", "--attach", "tidepool/Parts/sail.fpart", "--dry-run")
    if demo["name"] != "Ripple" or not any(a["vertices"] for a in demo["attachments"]):
        raise RuntimeError("The game template must load its custom fin")
    available = cli("--list-parts")["parts"]
    catalog = {row["id"] for row in available if row["source"] == "catalog"}
    samples = {row["id"] for row in available if row["source"] == "sample"}
    parts_dir = tmp / "Library" / "Parts"
    previous = set(parts_dir.glob("*.fpart"))
    for name in ("Ochre", "Forest", "Pip", "Bramble", "Nova", "Riptide", "Caldera"):
        creature = cli(f"creatures/{name}.png", "--inspect")
        selected = cli("--starter", name.lower(), "--inspect")
        cli(f"creatures/{name}.png", "--export", tmp / f"{name}.json")
        if set(parts_dir.glob("*.fpart")) != previous:
            raise RuntimeError(f"Exporting {name} populated My Parts")
        if selected["digest"] != creature["digest"]:
            raise RuntimeError(f"The bundled {name} differs from its editable card")
        if creature["name"] != name or not creature["attachments"]:
            raise RuntimeError(f"Could not read the {name} example")
        for attachment in creature["attachments"]:
            if not attachment["vertices"] and not attachment["region"] and attachment["part"] not in catalog:
                raise RuntimeError(f"{name} requires an unknown part: {attachment['part']}")
    parts = sorted((folder / "creatures" / "Parts").glob("*.fpart"))
    tidepool = sorted((folder / "tidepool" / "Parts").glob("*.fpart"))
    expected = {"sample-" + part.stem for part in parts}
    expected.add("sample-tidepool-sail")
    if len(parts) != 21 or len(tidepool) < 6 or samples != expected:
        raise RuntimeError("The Studio tray must match the curated download and the Tidepool sail")
    for part in tidepool:
        trial = cli("--starter", "blank", "--attach", part, "--dry-run")
        if part.stem == "sail":
            embedded = cli("--starter", "blank", "--attach", "sample-tidepool-sail", "--dry-run")
            if embedded["digest"] != trial["digest"]:
                raise RuntimeError("The bundled Tidepool sail differs from its .fpart")
    for part in parts:
        trial = cli("--starter", "blank", "--attach", part, "--dry-run")
        attachment, = trial["attachments"]
        embedded = cli("--starter", "blank", "--attach", "sample-" + part.stem, "--dry-run")
        if embedded["digest"] != trial["digest"]:
            raise RuntimeError(f"The bundled {part.stem} differs from its .fpart")
        if not attachment["vertices"] and attachment["part"] not in catalog:
            raise RuntimeError(f"Missing geometry in {part.name}")
        if attachment["tag"]["label"] != json.loads(part.read_text(encoding="utf-8"))["name"]:
            raise RuntimeError(f"Could not place {part.name}")
    print("Verified bundled cards, edits, PNG, JSON, GLB and custom parts", card["digest"])


def main():
    if Path.cwd() != ROOT:
        sys.exit("Run python scripts/package.py from the repository root")
    out = TARGET / "packages"
    out.mkdir(exist_ok=True, parents=True)
    fmt = "gztar" if OS == "Linux" else "zip"
    suffix = ".tar.gz" if fmt == "gztar" else ".zip"
    dest = out / (NAME + suffix)
    if dest.exists():
        sys.exit(f"Output already exists. Move {dest} before rebuilding.")
    with tempfile.TemporaryDirectory(dir=TARGET) as work:
        tmp = Path(work)
        folder = tmp / "Ferracotta"
        licenses = folder / "Licenses"
        licenses.mkdir(parents=True)
        tools = folder / "Tools" if OS == "Windows" else folder
        tools.mkdir(exist_ok=True)
        cli = tools / ("ferracotta" + EXE)
        shutil.copy2(TARGET / "release" / cli.name, cli)
        studio = TARGET / "release" / ("ferracotta-studio" + EXE)
        version = output(cli, "--version").strip()
        if OS == "macOS":
            entry = mac_app(folder, studio, version, tmp)
        else:
            entry = folder / ("Ferracotta Studio.exe" if OS == "Windows" else "ferracotta-studio")
            shutil.copy2(studio, entry)
        shutil.copyfile(ROOT / "CLI.md", tools / "CLI.md")
        bundle_skill(folder, cli)
        if OS == "Linux":
            shutil.copyfile(ROOT / "art/studio.png", folder / "ferracotta.png")
        for name in ("kilnivore.png", "cinders.fedit"):
            shutil.copyfile(ROOT / name, folder / name)
        shutil.copytree(ROOT / "templates" / "tidepool", folder / "tidepool")
        shutil.copytree(ROOT / "examples" / "creatures", folder / "creatures")
        for name in ("LICENSE-MIT", "LICENSE-APACHE"):
            target = name + ".txt" if OS == "Windows" else name
            shutil.copyfile(ROOT / name, licenses / target)
        shutil.copyfile(ROOT / "crates/bevy_ferracotta/src/editor/fonts/FiraSans-License.txt",
                        licenses / "FiraSans-License.txt")
        notices(licenses)
        guide = (ROOT / "docs/start.txt").read_text(encoding="utf-8")
        launch = {"Windows": ("Double-click Ferracotta Studio.exe to open the creature editor.\n"
                              "For scripts, open PowerShell here and run .\\Tools\\ferracotta.exe --help.\n"
                              "The command reference is in Tools\\CLI.md."),
                  "macOS": "Drag Ferracotta Studio.app to Applications and open it.",
                  "Linux": "Open a terminal in this folder and run ./ferracotta-studio."}[OS]
        if OS == "Windows":
            guide = guide.replace("./ferracotta ", ".\\Tools\\ferracotta.exe ")
            if list(folder.glob("*.exe")) != [entry] or any(p.suffix != ".txt" for p in licenses.iterdir()):
                raise RuntimeError("Expected one Windows launcher and plain text licenses")
            check_windows_icons(entry, cli)
        (folder / "Start here.txt").write_text(guide.replace("{launch}", launch), encoding="utf-8")
        check(folder, cli, tmp)
        # Both executables parse files and use the same editor. Check the GUI
        # launcher without requiring a GPU on the Windows and macOS builders.
        subprocess.run([entry, "kilnivore.png", "--inspect", "--library", tmp / "Library"], cwd=folder,
                       check=True, stdout=subprocess.DEVNULL, timeout=60)
        archive = shutil.make_archive(str(tmp / NAME), fmt, tmp, folder.name)
        Path(archive).rename(dest)
        print(f"Built {dest.name} for {ARCH}, version {version}")


if __name__ == "__main__":
    main()
