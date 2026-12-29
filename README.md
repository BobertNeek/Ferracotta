# Ferracotta

[![CI](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml/badge.svg)](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/ferracotta)](https://crates.io/crates/ferracotta)
[![Release](https://img.shields.io/github/v/release/BobertNeek/Ferracotta)](https://github.com/BobertNeek/Ferracotta/releases/latest)
[![Bevy 0.20.1](https://img.shields.io/badge/Bevy-0.20.1-232326?logo=rust)](crates/bevy_ferracotta/README.md)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-c85a32)](LICENSE-MIT)

**A free, open-source Spore-style 3D creature creator and Bevy plugin written in Rust.**

Pull out a spine, snap on built-in parts or import your own 3D models (`.blend`, `.glb`, `.obj`, `.fbx`), brush on volumetric fur shells, and hit Test Drive. Procedural IK rigs the joints and walks whatever anatomy you build over uneven terrain.

Run **Ferracotta Studio** as a standalone desktop app, export rigged glTF/GLB and Blender files, or drop **`bevy_ferracotta`** into a **Bevy 0.20.1** game as a runtime renderer or a completely reskinned, white-label character creator.

[Website](https://bobertneek.github.io/Ferracotta/) · [Download Studio](https://github.com/BobertNeek/Ferracotta/releases/latest) · [crates.io](https://crates.io/crates/ferracotta) · [docs.rs](https://docs.rs/bevy_ferracotta) · [Embed in a Bevy game](docs/embedding.md) · [Controls & Blender](docs/studio.md) · [CLI & Scripting](CLI.md) · [Share creatures](https://github.com/BobertNeek/Ferracotta/discussions) · [Security](SECURITY.md)

![Ferracotta Studio animated demo: sculpting Kilnivore, ceramic glaze makeover, baby life-stage form, volumetric shell fur, live procedural IK walk, and the unbranded neutral theme](docs/demo.gif)

## What it does

Spore's creature creator shipped in 2008, stayed locked in a proprietary binary, and never had fur. Ferracotta brings that spine-and-parts workflow to an open-source Rust and Bevy toolset:

- **Smooth-min SDF spines & Surface Nets meshing** — Drag vertebrae to bend, thicken, or elongate a body; the torso meshes cleanly on the fly in pure Rust (`ferracotta_core`) with no external engine lock-in.
- **Import your own 3D parts or choose from 132 in the tray** — Drop a `.blend`, `.glb`, `.gltf`, `.obj`, or `.fbx` onto Studio to save a reusable, bilaterally mirrored `.fpart` in your tray, or register external Bevy `.glb` scenes in code. Drag any part onto the body for a live 3D preview before placing it. Turn off the built-in catalog (`"builtin_parts": false`) to ship a game with 100% your own art — or start from 110 visible catalog parts and 22 curated sample pieces.
- **Coats, patterns & volumetric shell fur** — 11 surface materials (including multi-layer fur shells, woolly, feathery, scales, slime, chitin, bark, crystal, and terracotta), 8 coat patterns, wetness/trim/growth/comb brushes, and per-part finishes.
- **Procedural IK & GPU-skinned animation** — Drag on two legs, four legs, or a coiled tail and the solver rigs the joints, keeps limbs grounded above the floor, and walks over ramps and uneven terrain.
- **5 linked life-stage forms & the Sculptiary** — Auto-generate and hand-edit *baby, adult female, adult male, pregnant,* and *elder* variants from one blueprint, then cross-breed any two creatures in the Sculptiary.
- **Editable PNG creature cards** — Save a whole 5-form family (including imported meshes) inside an ordinary PNG portrait. Drop the PNG back into Studio or a Bevy game and it opens live.
- **Blender & rigged glTF/GLB exchange** — Slice whole imported models into editable body parts in **Identify parts**, export `.blend` files, or export rigged `.glb` meshes with Walk and Greet clips without installing Blender.
- **Embeddable, brand-free Bevy 0.20.1 character creator** — Keep the default smoked-brick kiln look, flip to neutral in one line, or lock players into your game's own palette, icons, starter creature, and approved parts.

## Try Studio right now

No Rust, Bevy, or Blender needed for the desktop downloads. Each package includes Studio, the `ferracotta` CLI, an editable Kilnivore card, a sample edit script, and a sample in-game menu template.

| Your computer | Download (v0.2.0) |
| --- | --- |
| Windows · Intel or AMD | [Studio for Windows](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/Ferracotta-Windows-x86_64.zip) |
| Mac · Apple silicon | [Studio for Apple silicon](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/Ferracotta-macOS-aarch64.zip) |
| Mac · Intel | [Studio for Intel Macs](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/Ferracotta-macOS-x86_64.zip) |
| Linux · Intel or AMD | [Debian / Ubuntu (.deb)](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/Ferracotta-Linux-x86_64.deb) · [tar.gz](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/Ferracotta-Linux-x86_64.tar.gz) |
| Linux · ARM64 | [Debian / Ubuntu (.deb)](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/Ferracotta-Linux-aarch64.deb) · [tar.gz](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/Ferracotta-Linux-aarch64.tar.gz) |

The Windows executables are unsigned. The Mac app has an ad hoc signature and no Apple notarization.

[Release notes](https://github.com/BobertNeek/Ferracotta/releases/tag/v0.2.0) · [SHA-256 checksums](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/SHA256SUMS) · [Install Studio](docs/studio.md#install-studio) · [Uninstall Studio](docs/studio.md#uninstall-studio) · [Code signing policy](docs/code-signing.md)

### Install 0.2.0 with Cargo

[Studio and the CLI](https://crates.io/crates/ferracotta/0.2.0) use Bevy 0.20.1. The 0.1.0 plugin targets Bevy 0.18. See [Migrating to 0.2](docs/migrating-to-0.2.md) for API changes.

With Rust 1.100.1 and [Bevy's system dependencies](https://github.com/bevyengine/bevy/blob/v0.20.1/docs/linux_dependencies.md) installed, run

```sh
cargo install --locked --version '=0.2.0' ferracotta
ferracotta-studio
```

Run `cargo uninstall ferracotta` to remove both launchers. For development, [build from a checkout](CONTRIBUTING.md#run-from-source).

Every editing tool works with the mouse — shortcuts are optional and listed in [Controls & Blender](docs/studio.md).

**Ctrl + Shift + S** (Command on Mac) writes an editable PNG creature card with all five forms and any imported meshes. Drag [kilnivore.png](kilnivore.png) straight back onto Studio to verify the round-trip. Send the raw file when sharing — Discord, chat apps, and anything that resizes or re-encodes PNGs will silently strip the embedded blueprint.

## Put a character creator inside your Bevy game

Test it inside a standalone **Bevy 0.20.1** project before touching your own code. [Download the Tidepool starter](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/Ferracotta-Bevy-starter.zip), extract it and run `cargo run --locked --release` in the `Tidepool` folder. See the [starter guide](templates/README.md) for setup. Press **E** to open the editor, make an edit, and accept or cancel — your camera, lighting, and world state stay untouched. Build with `--features fixed` to compile a custom part and three locked paint swatches straight into the game binary.

To add the in-game creator to an existing Bevy 0.20.1 project:

```sh
cargo add bevy_ferracotta@0.2.0 --features editor
```

Install your template once after `DefaultPlugins`, then open a session whenever your game enters character creation:

```rust
use bevy::prelude::*;
use bevy_ferracotta::prelude::*;

fn install_creator(app: &mut App) -> Result<(), String> {
    StudioTemplate::unbranded().install(app)?;
    app.add_systems(Startup, |mut session: ResMut<StudioSession>| {
        session.open().expect("open character creator");
    });
    Ok(())
}
```

See [examples/game.rs](crates/bevy_ferracotta/examples/game.rs) for the full accept/cancel loop, or load a custom folder with `StudioTemplate::from_directory("assets/creator")?` (sample folder layout in [templates/tidepool](templates/tidepool)).

![Unbranded neutral Studio theme with generic icons and volumetric shell fur](docs/neutral-studio.png)

In code, `StudioTemplate::default()` keeps the smoked-brick kiln theme, `StudioTemplate::unbranded()` starts with generic icons and a neutral graphite backdrop, and `StudioTemplate::from_directory(...)` loads your own colors (`theme.json`), replacement PNGs (`Icons/`), imported `.fpart` catalog (`Parts/`), and tool and swatch limits (`studio.json`). Your game owns the player entity, controls, save files and rules. File dialogs are off by default. A game with unrestricted editing can [enable editable PNG cards](docs/embedding.md#exchange-editable-cards) while keeping the player’s personal library separate.

## Just render and animate creatures (runtime only)

If players don't sculpt inside your game — you just want to load cards, render furred/skinned creatures, and drive procedural IK animations — skip the `editor` feature:

```sh
cargo add bevy_ferracotta@0.2.0
```

Add `FerracottaRuntimePlugin` after `DefaultPlugins`. Your game brings the 3D camera, lights, movement, and physics:

```rust
use bevy::prelude::*;
use bevy_ferracotta::prelude::*;

fn add_creatures(app: &mut App) {
    app.add_plugins(FerracottaRuntimePlugin::default())
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(CreatureBlueprintComponent::default());
        });
}
```

That spawns Kilnivore. Swap `default()` for `CreatureBlueprintComponent::from_file("assets/my_creature.png")?` (or `from_bytes` for embedded assets) to load your own cards or JSON blueprints, or insert the component directly onto an existing player entity.

### Workspace crates

| Crate | What it does |
| --- | --- |
| [`ferracotta`](crates/ferracotta/README.md) | Standalone **Ferracotta Studio** desktop app + `ferracotta` CLI |
| [`bevy_ferracotta`](crates/bevy_ferracotta/README.md) | Bevy 0.20.1 runtime plugin (PBR coats, fur shells, GPU skinning, IK) and optional `editor` feature |
| [`ferracotta_core`](crates/ferracotta_core/README.md) | Engine-agnostic pure-Rust SDF/Surface Nets mesher, IK solver, genetics, and rigged glTF/GLB exporter |

There's also a minimal [host scene example](crates/bevy_ferracotta/examples/host.rs) with camera, lights, and animation driver.

## Import your own parts & models (Blender, glTF, OBJ, FBX)

Drag a `.blend`, `.glb`, `.gltf`, `.obj`, or `.fbx` onto Studio.

- **One part** saves the mesh as a self-contained `.fpart` in your parts tray with your chosen category, label, and mirroring. Drop that `.fpart` into a host game's `Parts/` folder to give players your own custom art — players never need Blender at runtime.
- **Whole creature** opens **Identify parts** so you can inspect and repaint the suggested body cuts. If an ear grabs a chunk of forehead, paint those triangles back onto the head before confirming.

Games using `bevy_ferracotta` can also register rigid `.glb` scenes straight from their own `assets/` folder through `CreaturePartRegistry` without converting them first.

![Reviewing the right ear of an imported Blender model](import.png)

Model import and native `.blend` export shell out to a local Blender install with auto-run scripts disabled. Ferracotta fits a new editable spine and rig — your source armature, custom animation clips, and node-graph shaders do not carry over. Exporting a skinned `.glb` with Walk and Greet clips needs no Blender at all. Limits and formats: [Blender and glTF](docs/studio.md#blender-and-gltf).

## Script edits from the command line

Every Studio edit also speaks plain JSON. From this repo, try giving Kilnivore a blue ceramic glaze and bigger horns:

```sh
ferracotta kilnivore.png --apply cinders.fedit --dry-run
ferracotta kilnivore.png --apply cinders.fedit --bundle Cinders
```

Open `Cinders/card.png` in Studio or drop `Cinders/rig.glb` into your favorite 3D viewer. Take a look at [cinders.fedit](cinders.fedit) and the [CLI reference](CLI.md) for part search, batch conversion, headless 4-view sheets, and custom theme/icon export.

## Contributing & license

Build instructions and test commands live in [CONTRIBUTING.md](CONTRIBUTING.md). File bugs in [Issues](https://github.com/BobertNeek/Ferracotta/issues) — if a specific creature triggers a crash or bad mesh, attach the raw PNG card and steps to reproduce; screenshots rarely reproduce geometry bugs. Share PNG cards or ask Bevy integration questions in [Discussions](https://github.com/BobertNeek/Ferracotta/discussions).

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option (standard for Rust and Bevy crates). [Fira Sans](crates/bevy_ferracotta/src/editor/fonts/FiraSans-License.txt) uses the SIL Open Font License. Anything you sculpt or import stays yours.

## Agent-friendly CLI and bundled skill

An agent with shell access can work directly on a Ferracotta creature. It can inspect the editable family, try a change, render a close-up, pick a point on the image and use that point to place the next part. Everything runs locally through the CLI, with no MCP server to configure.

The bundled [`ferracotta-use` skill](crates/ferracotta/skills/ferracotta-use/SKILL.md) walks an agent through that process, including how to check a pose, interpret geometry warnings and verify that the final card reopens. Desktop archives include `skills/ferracotta-use/`. Give your agent that folder and the path to the CLI, or export the skill into a project that uses `.agents/skills`.

```sh
ferracotta --export-skill .agents/skills
```

In a Windows ZIP, use `.\Tools\ferracotta.exe` in place of `ferracotta`. This creates `.agents/skills/ferracotta-use/` and leaves an existing copy untouched. If you're using an older release, check `--help` for `--export-skill` or build from this checkout.

Try asking your agent to **“Use $ferracotta-use to give Kilnivore turquoise eyes. Show me a front view and a waving pose, then save a new editable card and verify it reopens.”**

For your own tools, `ferracotta --schema` lists the available edits and camera controls. [Persistent sessions](CLI.md#keep-a-creature-open) accept one JSON request per line and keep the creature open between edits, previews, diagnostics and undo operations.
