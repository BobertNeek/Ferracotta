# Ferracotta

[![CI](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml/badge.svg)](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/ferracotta)](https://crates.io/crates/ferracotta)
[![Release](https://img.shields.io/github/v/release/BobertNeek/Ferracotta)](https://github.com/BobertNeek/Ferracotta/releases/latest)
[![Bevy 0.18](https://img.shields.io/badge/Bevy-0.18-232326?logo=rust)](crates/bevy_ferracotta/README.md)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-c85a32)](LICENSE-MIT)

**A free, open-source Spore-style 3D creature creator and Bevy game dev plugin written in Rust.**

*Ferrum* (iron, Rust, Ferris) + *terracotta* (fired clay). One letter swaps, and you get a creature sculptor built for games. Grab a spine, drag on limbs, horns, wings, or eyes, paint a coat with real volumetric fur shells, and hit Test Drive to watch procedural inverse kinematics figure out how your weird little guy walks.

Run **Ferracotta Studio** as a standalone desktop creature creator, export rigged glTF/GLB and Blender files, or drop **`bevy_ferracotta`** straight into your own **Bevy 0.18** game as a runtime renderer or a fully reskinned, white-label character creator.

[Website](https://bobertneek.github.io/Ferracotta/) · [Download Studio](https://github.com/BobertNeek/Ferracotta/releases/latest) · [Embed in a Bevy game](docs/embedding.md) · [Controls & Blender](docs/studio.md) · [CLI & Scripting](CLI.md) · [Share creatures](https://github.com/BobertNeek/Ferracotta/discussions)

![Ferracotta Studio animated demo: sculpting Kilnivore, ceramic glaze makeover, baby life-stage form, volumetric fur shells, live procedural IK walk, and the white-label Tidepool Bevy game menu](docs/demo.gif)

## What's inside the kiln

Spore's creature creator came out in 2008, stays locked in a proprietary binary, and never did fur. Ferracotta starts from the same tactile spine-and-parts loop and builds it as an open Rust / Bevy toolset:

- **Smooth-min SDF spines & Surface Nets meshing** — Drag vertebrae to bend, thicken, or elongate a body; the torso meshes cleanly on the fly in pure Rust (`ferracotta_core`) with no external engine lock-in.
- **74 built-in procedural parts across 11 categories** — Mouths, noses, eyes, ears, hands, legs, feet, horns, shells, tails & wings, and slime/extras, with automatic bilateral symmetry, surface-normal snapping, and per-part morphs.
- **Coats, patterns & volumetric shell fur** — 11 surface materials (including multi-layer fur shells, woolly, feathery, scales, slime, chitin, bark, crystal, and terracotta), 8 coat patterns, wetness/trim/growth/comb brushes, and per-part finishes.
- **Procedural IK & GPU-skinned animation** — Drag on two legs, four legs, or a coiled tail and the solver rigs the joints and walks over ramps and uneven ground with terrain-aware foot placement.
- **5 linked life-stage forms & the Sculptiary** — Auto-generate and hand-edit *baby, adult female, adult male, pregnant,* and *elder* variants from one blueprint, then cross-breed any two creatures in the Sculptiary (your sculpt + bestiary gallery).
- **Editable PNG creature cards** — Save a whole 5-form family (including imported meshes) inside an ordinary PNG portrait. Drop the PNG back into Studio or a Bevy game and it opens live.
- **Blender & rigged glTF/GLB exchange** — Export skinned GLBs with Walk and Greet clips without Blender, or drop `.blend`, `.glb`, `.gltf`, `.obj`, and `.fbx` models onto Studio to slice them into reusable parts or editable creatures.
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

Already have Rust and [Bevy's system dependencies](https://github.com/bevyengine/bevy/blob/v0.18.1/docs/linux_dependencies.md)? Install both Studio and the CLI straight from crates.io with Cargo:

```sh
cargo install --locked ferracotta
ferracotta-studio
```

That clay-eating gremlin on the turntable is **Kilnivore** — yes, that is a tiny wood-fired kiln in his belly, and yes, you can rip it off and stick it on a winged serpent. Grab a horn and scroll to resize it, press **B** to bend his spine, **2** to paint, or **3** to take him for a walk. **F1** pulls up controls for whichever mode you're in, and **G** opens the **Sculptiary** to swap starters or breed two creatures together.

Press **Ctrl + Shift + S** (Command on Mac) to save an editable PNG creature card. Try dragging [Kilnivore's original card](kilnivore.png) straight back onto Studio. Send the original file when you share cards — chat apps that recompress or resize PNGs will strip out the hidden blueprint.

## Put a character creator inside your Bevy game

Want to see it running inside a real game before touching your own codebase? [Download the Bevy 0.18 starter](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Bevy-starter.zip), unzip it, and run `cargo run --locked --release` in the Tidepool folder. Press **E** to jump into the editor, tweak Ripple, accept or cancel, and watch the live entity update without touching your camera or world state. Run with `--features fixed` to compile the starter creature, one custom fin, and three locked paint swatches directly into the game binary.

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

## Round-trip with Blender (or export GLBs without it)

Drop a `.blend`, `.glb`, `.gltf`, `.obj`, or `.fbx` file onto Studio. Pick **One part** to turn it into a reusable accessory in your parts tray, or **Whole creature** to paint and clean up the suggested body cuts in **Identify parts**. If an ear grabs a chunk of forehead, paint those triangles back onto the head before confirming.

![Reviewing the right ear of an imported Blender model](import.png)

Importing models or exporting native `.blend` files runs a local Blender install in the background (with auto-run scripts disabled). Ferracotta fits a fresh editable spine and rig — it won't preserve your source armature, custom animation clips, or 40-node Blender shader graphs. Exporting a skinned `.glb` with Walk and Greet clips needs no Blender at all. Details and limits: [Blender and glTF](docs/studio.md#blender-and-gltf).

## Script edits from the command line

Every Studio edit also speaks plain JSON. From this repo, try giving Kilnivore a blue ceramic glaze and bigger horns:

```sh
ferracotta kilnivore.png --apply cinders.fedit --dry-run
ferracotta kilnivore.png --apply cinders.fedit --bundle Cinders
```

Open `Cinders/card.png` in Studio or drop `Cinders/rig.glb` into your favorite 3D viewer. Take a look at [cinders.fedit](cinders.fedit) and the [CLI reference](CLI.md) for part search, batch conversion, headless 4-view sheets, and custom theme/icon export.

## Contributing & license

Want to build from source, run the test suite, or hack on the mesher? Start with [CONTRIBUTING.md](CONTRIBUTING.md). Found a bug? [Open an issue](https://github.com/BobertNeek/Ferracotta/issues) — if a specific creature breaks something, attach the original PNG card and steps to reproduce; that beats a screenshot every time. Got a creature you're proud of or a Bevy integration question? Drop it in [Discussions](https://github.com/BobertNeek/Ferracotta/discussions).

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option (standard for Rust and Bevy crates). [Fira Sans](crates/bevy_ferracotta/src/editor/fonts/FiraSans-License.txt) uses the SIL Open Font License. Anything you sculpt or import stays yours.
