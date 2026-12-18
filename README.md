# Ferracotta

[![CI](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml/badge.svg)](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/ferracotta)](https://crates.io/crates/ferracotta)
[![Release](https://img.shields.io/github/v/release/BobertNeek/Ferracotta)](https://github.com/BobertNeek/Ferracotta/releases/latest)
[![Bevy 0.18](https://img.shields.io/badge/Bevy-0.18-232326?logo=rust)](crates/bevy_ferracotta/README.md)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-c85a32)](LICENSE-MIT)

**An open-source Spore-style 3D creature creator and Bevy 0.18 plugin written in Rust.**

Drop `bevy_ferracotta` into a Bevy game as a runtime creature renderer or a white-label in-game character creator — with your own menus, icons, palette, and custom 3D parts (`.blend`, `.glb`, `.obj`, `.fbx`). The pure-Rust core (`ferracotta_core`) handles smooth-min SDF spine meshing, volumetric fur shells, procedural IK over uneven terrain, and rigged glTF/GLB export.

A standalone desktop build (**Ferracotta Studio**) is included if you want to test the editor or author starter assets before wiring it into your game.

[Website](https://bobertneek.github.io/Ferracotta/) · [Embed in a Bevy game](docs/embedding.md) · [Controls & Blender](docs/studio.md) · [CLI & Scripting](CLI.md) · [Test build (Studio)](https://github.com/BobertNeek/Ferracotta/releases/latest) · [Discussions](https://github.com/BobertNeek/Ferracotta/discussions)

![Ferracotta Studio animated demo: sculpting Kilnivore, ceramic glaze makeover, baby life-stage form, volumetric shell fur, live procedural IK walk, and the unbranded neutral theme](docs/demo.gif)

## What it does

Spore's creature creator shipped in 2008, stays locked in a proprietary binary, and never handled fur. Ferracotta keeps the spine-and-parts architecture and exposes it as an open Rust / Bevy crate stack:

- **Smooth-min SDF spines & Surface Nets meshing (`ferracotta_core`)** — Drag vertebrae to bend, thicken, or stretch a torso; meshes rebuild on the fly in pure Rust with no engine lock-in.
- **Custom 3D part import (+ 144 bundled on `main`)** — Drop a `.blend`, `.glb`, `.gltf`, `.obj`, or `.fbx` onto Studio to save a reusable, bilaterally mirrored `.fpart`, or register external Bevy `.glb` scenes directly via `CreaturePartRegistry`. Set `"builtin_parts": false` to ship a game with 100% your own art, or start from 90 procedural catalog parts and 54 bundled sample pieces (74 in v0.1.0).
- **Volumetric shell fur & 11 coat materials** — Multi-layer fur shells, woolly, feathery, scales, smooth skin, slime, chitin, pebbled, bark, crystal, and terracotta, plus 8 coat patterns, grooming brushes, and per-part finishes.
- **Procedural IK & GPU-skinned animation** — Two legs, four legs, or a coiled tail; the solver rigs the joints, keeps limbs grounded above the floor, and adapts foot placement to slopes and uneven terrain.
- **5 linked life-stage forms & breeding** — Generate and hand-edit *baby, adult female, adult male, pregnant,* and *elder* variants from one blueprint, then cross-breed any two creatures in the Sculptiary.
- **Editable PNG creature cards** — Pack all five forms (including imported meshes) inside a standard PNG portrait. Drop the PNG into a Bevy asset folder or Studio and it loads live.
- **Blender & rigged glTF/GLB exchange** — Slice whole imported models into editable parts in **Identify parts**, export `.blend` files, or write rigged `.glb` meshes with Walk and Greet clips without Blender installed.
- **White-label Bevy 0.18 embedding** — Switch from the default kiln look to unbranded neutral in one line, or lock players into your game's own theme, icons, starter creature, swatches, and approved parts.

## Embed the character creator in a Bevy 0.18 game

Add the `editor` feature to an existing Bevy 0.18 project:

```sh
cargo add bevy_ferracotta --features editor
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

See [examples/game.rs](crates/bevy_ferracotta/examples/game.rs) for the full accept/cancel loop, or try the standalone [Bevy 0.18 starter](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Bevy-starter.zip) (`cargo run --locked --release`; press **E** to edit the player, or build with `--features fixed` to compile a custom part and three locked swatches directly into the binary).

![Unbranded neutral Studio theme with generic icons and volumetric shell fur](docs/neutral-studio.png)

In code, `StudioTemplate::default()` keeps the smoked-brick kiln theme, `StudioTemplate::unbranded()` starts clean with generic icons and a neutral graphite backdrop, and `StudioTemplate::from_directory("assets/creator")?` loads your own colors (`theme.json`), replacement PNGs (`Icons/`), imported `.fpart` catalog (`Parts/`), and tool/swatch locks (`studio.json`) — see [templates/tidepool](templates/tidepool) for the folder layout.

Your game keeps ownership of the player entity, camera, physics, save files, and rules — players never see file dialogs, personal libraries, or branding you turned off. Full walkthrough: [Character creation in a Bevy game](docs/embedding.md).

## Render and animate creatures (runtime only)

If players don't sculpt inside your game — you only need to load creature cards, render furred/skinned meshes, and drive procedural IK — skip the `editor` feature:

```sh
cargo add bevy_ferracotta
```

Add `FerracottaRuntimePlugin` after `DefaultPlugins`. Your game provides the 3D camera, lights, movement, and physics:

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
| [`bevy_ferracotta`](crates/bevy_ferracotta/README.md) | Bevy 0.18 runtime plugin (PBR coats, fur shells, GPU skinning, IK) and optional `editor` feature |
| [`ferracotta_core`](crates/ferracotta_core/README.md) | Engine-agnostic pure-Rust SDF/Surface Nets mesher, IK solver, genetics, and rigged glTF/GLB exporter |
| [`ferracotta`](crates/ferracotta/README.md) | Standalone **Ferracotta Studio** test/authoring app + `ferracotta` CLI |

There's also a minimal [host scene example](crates/bevy_ferracotta/examples/host.rs) with camera, lights, and animation driver.

## Import custom parts & models (Blender, glTF, OBJ, FBX)

Drag a `.blend`, `.glb`, `.gltf`, `.obj`, or `.fbx` onto Studio:

- **One part** saves the mesh as a self-contained `.fpart` with your chosen category, label, and mirroring. Drop that `.fpart` into a host game's `Parts/` folder to give players your own art — players never need Blender at runtime.
- **Whole creature** opens **Identify parts** so you can inspect and repaint the suggested body cuts. If an ear grabs a chunk of forehead, paint those triangles back onto the head before confirming.

Games using `bevy_ferracotta` can also register rigid `.glb` scenes straight from `assets/` through `CreaturePartRegistry` without converting them first.

![Reviewing the right ear of an imported Blender model](import.png)

Model import and native `.blend` export shell out to a local Blender install with auto-run scripts disabled. Source armatures, custom animation clips, and Blender shader node graphs do not carry over — Ferracotta fits a fresh editable spine and rig. Exporting a rigged `.glb` with Walk and Greet clips needs no Blender. Limits and formats: [Blender and glTF](docs/studio.md#blender-and-gltf).

## Script edits from the CLI

Every Studio edit also speaks plain JSON. From this repo, apply an edit script and export a card + rigged GLB headlessly:

```sh
ferracotta kilnivore.png --apply cinders.fedit --dry-run
ferracotta kilnivore.png --apply cinders.fedit --bundle Cinders
```

See [cinders.fedit](cinders.fedit) and the [CLI reference](CLI.md) for part search, batch conversion, headless 4-view sheets, and custom theme/icon export.

## Test-drive the editor (standalone Studio)

To test the editor or author starter cards and `.fpart` assets without wiring up a Bevy project first, install from Cargo (requires Rust and [Bevy's system dependencies](https://github.com/bevyengine/bevy/blob/v0.18.1/docs/linux_dependencies.md)):

```sh
# Released v0.1.0 (crates.io)
cargo install --locked ferracotta
ferracotta-studio

# Latest main branch (live 3D part previews, floor grounding, 144 bundled parts)
cargo install --locked --git https://github.com/BobertNeek/Ferracotta ferracotta
ferracotta
```

Prebuilt v0.1.0 test binaries (Studio, `ferracotta` CLI, sample card, edit script, and menu template):

| Platform | Download (v0.1.0) |
| --- | --- |
| Windows · x86_64 | [Studio for Windows](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Windows-x86_64.zip) |
| macOS · Apple silicon | [Studio for Apple silicon](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-macOS-aarch64.zip) |
| macOS · Intel | [Studio for Intel Macs](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-macOS-x86_64.zip) |
| Linux · x86_64 | [.deb](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-x86_64.deb) · [.tar.gz](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-x86_64.tar.gz) |
| Linux · ARM64 | [.deb](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-aarch64.deb) · [.tar.gz](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-aarch64.tar.gz) |

Platform notes, controls, and SHA-256 checksums live in [docs/studio.md](docs/studio.md); bundled example cards and parts live in [examples/creatures](examples/creatures/).

Exporting a card (`Ctrl + Shift + S` / `Cmd + Shift + S`) embeds all five forms and any imported meshes inside the PNG. Drag [kilnivore.png](kilnivore.png) onto Studio to verify the round-trip. Send the raw file when sharing — Discord, chat apps, and anything that resizes or re-encodes PNGs strip the embedded blueprint.

## Contributing & license

Build instructions and test commands live in [CONTRIBUTING.md](CONTRIBUTING.md). For bug reports in [Issues](https://github.com/BobertNeek/Ferracotta/issues), attach the raw PNG card and steps to reproduce — screenshots rarely reproduce geometry bugs. Integration questions and shared cards go in [Discussions](https://github.com/BobertNeek/Ferracotta/discussions).

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. [Fira Sans](crates/bevy_ferracotta/src/editor/fonts/FiraSans-License.txt) uses the SIL Open Font License. Anything you sculpt or import stays yours.
