# Ferracotta

[![CI](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml/badge.svg)](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/ferracotta)](https://crates.io/crates/ferracotta)
[![Release](https://img.shields.io/github/v/release/BobertNeek/Ferracotta)](https://github.com/BobertNeek/Ferracotta/releases/latest)
[![Bevy 0.18](https://img.shields.io/badge/Bevy-0.18-232326?logo=rust)](crates/bevy_ferracotta/README.md)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-c85a32)](LICENSE-MIT)

**A free, open-source Spore-style 3D creature creator and Bevy plugin written in Rust.**

Pull out a spine, snap on built-in parts or import your own 3D models (`.blend`, `.glb`, `.obj`, `.fbx`), brush on volumetric fur shells, and hit Test Drive. The IK solver figures out how to walk on whatever anatomy you just built.

Run **Ferracotta Studio** as a standalone desktop app, export rigged glTF/GLB and Blender files, or drop **`bevy_ferracotta`** into a **Bevy 0.18** game as a runtime renderer or a completely reskinned, white-label character creator.

[Website](https://bobertneek.github.io/Ferracotta/) · [Download Studio](https://github.com/BobertNeek/Ferracotta/releases/latest) · [Embed in a Bevy game](docs/embedding.md) · [Controls & Blender](docs/studio.md) · [CLI & Scripting](CLI.md) · [Share creatures](https://github.com/BobertNeek/Ferracotta/discussions)

![Ferracotta Studio animated demo: sculpting Kilnivore, ceramic glaze makeover, baby life-stage form, volumetric fur shells, live procedural IK walk, and the white-label Tidepool Bevy game menu](docs/demo.gif)

## What it does

Spore's creature creator shipped in 2008, stays locked in a proprietary binary, and never did fur. Ferracotta keeps the same spine-and-parts loop and builds it as an open Rust / Bevy toolset:

- **Smooth-min SDF spines & Surface Nets meshing** — Drag vertebrae to bend, thicken, or elongate a body; the torso meshes cleanly on the fly in pure Rust (`ferracotta_core`) with no external engine lock-in.
- **Import your own 3D parts (+ 74 built-in)** — Drop a `.blend`, `.glb`, `.gltf`, `.obj`, or `.fbx` onto Studio to save it as a reusable, bilaterally mirrored `.fpart` in your parts tray, or register external Bevy `.glb` scenes in code. Turn off the built-in catalog (`"builtin_parts": false`) to ship a game with 100% your own art — or start with 74 built-in procedural parts across 11 categories.
- **Coats, patterns & volumetric shell fur** — 11 surface materials (including multi-layer fur shells, woolly, feathery, scales, slime, chitin, bark, crystal, and terracotta), 8 coat patterns, wetness/trim/growth/comb brushes, and per-part finishes.
- **Procedural IK & GPU-skinned animation** — Drag on two legs, four legs, or a coiled tail and the solver rigs the joints and walks over ramps and uneven ground with terrain-aware foot placement.
- **5 linked life-stage forms & the Sculptiary** — Auto-generate and hand-edit *baby, adult female, adult male, pregnant,* and *elder* variants from one blueprint, then cross-breed any two creatures in the Sculptiary (your sculpt + bestiary gallery).
- **Editable PNG creature cards** — Save a whole 5-form family (including imported meshes) inside an ordinary PNG portrait. Drop the PNG back into Studio or a Bevy game and it opens live.
- **Blender & rigged glTF/GLB exchange** — Slice whole imported models into editable body parts in **Identify parts**, export `.blend` files, or export rigged `.glb` meshes with Walk and Greet clips without installing Blender.
- **Embeddable, brand-free Bevy 0.18 character creator** — Keep the default smoked-brick kiln look, flip to neutral in one line, or lock players into your game's own palette, icons, starter creature, and approved parts.

## Try Studio right now

No Rust, Bevy, or Blender needed for the desktop downloads. Each package includes Studio, the `ferracotta` CLI, an editable Kilnivore card, a sample edit script, and the Tidepool in-game menu template.

| Your computer | Download |
| --- | --- |
| Windows · Intel or AMD | [Studio for Windows](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Windows-x86_64.zip) |
| Mac · Apple silicon | [Studio for Apple silicon](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-macOS-aarch64.zip) |
| Mac · Intel | [Studio for Intel Macs](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-macOS-x86_64.zip) |
| Linux · Intel or AMD | [Debian / Ubuntu (.deb)](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-x86_64.deb) · [tar.gz](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-x86_64.tar.gz) |
| Linux · ARM64 | [Debian / Ubuntu (.deb)](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-aarch64.deb) · [tar.gz](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-aarch64.tar.gz) |

Platform notes and checksums live in [Install Studio](docs/studio.md#install-studio).

With Rust and [Bevy's system dependencies](https://github.com/bevyengine/bevy/blob/v0.18.1/docs/linux_dependencies.md) installed, pull both Studio and the CLI from crates.io:

```sh
cargo install --locked ferracotta
ferracotta-studio
```

**Kilnivore** is the default starter. Every part on him — horns, claws, tail, belly kiln — is a regular catalog piece you can resize, recolor, or transplant onto another body. Grab a horn and scroll to scale it, press **B** to bend the spine, **2** to paint, or **3** to test-drive the walk. **F1** shows controls for the active mode; **G** opens the **Sculptiary** to swap starters or cross-breed creatures.

**Ctrl + Shift + S** (Command on Mac) writes an editable PNG creature card. Drag [kilnivore.png](kilnivore.png) straight back onto Studio to verify the round-trip. Send the raw file when sharing — Discord, chat apps, and anything that resizes or re-encodes PNGs will silently strip the embedded blueprint.

## Put a character creator inside your Bevy game

Test it inside a standalone **Bevy 0.18** project before touching your own code. [Download the Tidepool starter](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Bevy-starter.zip), unzip it, and run `cargo run --locked --release`. Press **E** to open the editor, tweak Ripple, and accept or cancel — your camera, lighting, and world state stay untouched. Build with `--features fixed` to compile the starter creature, one custom fin, and three locked paint swatches straight into the game binary.

To add the in-game creator to an existing Bevy 0.18 project:

```sh
cargo add bevy_ferracotta --features editor
```

Install your template once after `DefaultPlugins`, then open a session whenever your game enters character creation:

```rust
use bevy::prelude::*;
use bevy_ferracotta::prelude::*;

fn install_creator(app: &mut App) -> Result<(), String> {
    StudioTemplate::from_directory("assets/tidepool")?.install(app)?;
    app.add_systems(Startup, |mut session: ResMut<StudioSession>| {
        session.open().expect("open character creator");
    });
    Ok(())
}
```

See [examples/game.rs](crates/bevy_ferracotta/examples/game.rs) for the full accept/cancel loop, or copy [templates/tidepool](templates/tidepool) into your `assets/` folder as a starting point.

![A host game with its own four-part tray, teal backdrop and Ripple, a winged creature](docs/tidepool.png)

You can also preview a game template from any desktop download without compiling anything:

```sh
./ferracotta --template tidepool
```

Tidepool swaps out all Ferracotta branding for a deep-sea palette, Ripple as the starter, and a four-part tray including a custom fin imported from an `.obj`. Edit `theme.json` for colors, drop replacement PNGs into `Icons/`, add `.fpart` files to `Parts/`, or turn off modes and lock paint swatches in `studio.json`.

In code, `StudioTemplate::default()` keeps the smoked-brick kiln theme, `StudioTemplate::unbranded()` starts clean with generic icons and a bare body, and `StudioTemplate::from_directory(...)` loads your own folder. Your game owns the player entity, controls, save files, and rules — players never see file dialogs, personal libraries, or branding you turned off. Full walkthrough: [Character creation in a Bevy game](docs/embedding.md).

## Just render and animate creatures (runtime only)

If players don't sculpt inside your game — you just want to load cards, render furred/skinned creatures, and drive procedural IK animations — skip the `editor` feature:

```sh
cargo add bevy_ferracotta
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
| [`bevy_ferracotta`](crates/bevy_ferracotta/README.md) | Bevy 0.18 runtime plugin (PBR coats, fur shells, GPU skinning, IK) and optional `editor` feature |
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
