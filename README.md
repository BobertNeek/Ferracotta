# Ferracotta

[![CI](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml/badge.svg)](https://github.com/BobertNeek/Ferracotta/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/ferracotta)](https://crates.io/crates/ferracotta)
[![Release](https://img.shields.io/github/v/release/BobertNeek/Ferracotta)](https://github.com/BobertNeek/Ferracotta/releases/latest)
[![Bevy 0.18](https://img.shields.io/badge/Bevy-0.18-232326?logo=rust)](crates/bevy_ferracotta/README.md)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-c85a32)](LICENSE-MIT)

**Ferracotta is a 3D creature editor for Rust and Bevy.** Drag a spine into shape, fit a pair of ears and try the creature out on a slope. Save it as a PNG that opens back up in the editor, parts and all.

Studio runs on its own or inside a Bevy 0.18 game. Use the kiln theme as it comes, or give players your menus, your parts and a palette that matches your game.

[Website](https://bobertneek.github.io/Ferracotta/) · [Download Studio](https://github.com/BobertNeek/Ferracotta/releases/latest) · [Embed in a Bevy game](docs/embedding.md) · [Controls & Blender](docs/studio.md) · [CLI & Scripting](CLI.md) · [Share creatures](https://github.com/BobertNeek/Ferracotta/discussions)

![Ferracotta Studio in use, from Kilnivore to the Tidepool game menu](docs/demo.gif)

## Try a creature

Click the framed face to open the **Sculptiary**. Drag an ear onto the head, then click the curved arrows to turn it. The spine tool moves the body and limbs. Click the brush to paint or the runner to try a walk. Hover any button to see its shortcut.

| [Ripple in the Tidepool menu](templates/) | [Bramble in a neutral theme](docs/embedding.md) |
| --- | --- |
| ![A spotted blue dragon with webbed feet and orange fins](docs/tidepool.png) | ![Bramble in a neutral studio with generic icons](docs/neutral-studio.png) |

The **main branch** build features Kilnivore, Pip, Bramble, Ripple, Ochre or Forest. The spine at the far left starts a new body. The cube underneath shows the older body plans.

The tray includes 90 catalog parts, 48 pieces from the example creatures and six Tidepool recipes. Try Pip’s whisker smile or Bramble’s ears. Drag a part over the creature to preview it, then release to place it. Your saved shapes appear in the same categories. Scroll over the tray to see more. You can also [download all four editable cards and 48 parts](https://bobertneek.github.io/Ferracotta/Ferracotta-Examples.zip) or [browse the files](examples/creatures/).

With [Rust](https://rustup.rs/) and [Bevy’s build dependencies](https://github.com/bevyengine/bevy/blob/v0.18.1/docs/linux_dependencies.md) installed, you can try the latest editor directly from GitHub.

```sh
cargo install --locked --git https://github.com/BobertNeek/Ferracotta ferracotta
ferracotta --starter ripple
```

The cards and parts are bundled with Studio on `main`. The separate ZIP is handy for a game’s own asset folder.

## Download Studio 0.1.0

The desktop packages include Studio, the CLI, a Kilnivore card, an edit script and the original Tidepool template. You only need Blender to convert external models or export a `.blend` file.

| Your computer | Download |
| --- | --- |
| Windows · Intel or AMD | [Studio for Windows](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Windows-x86_64.zip) |
| Mac · Apple silicon | [Studio for Apple silicon](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-macOS-aarch64.zip) |
| Mac · Intel | [Studio for Intel Macs](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-macOS-x86_64.zip) |
| Linux · Intel or AMD | [Debian / Ubuntu (.deb)](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-x86_64.deb) · [tar.gz](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-x86_64.tar.gz) |
| Linux · ARM64 | [Debian / Ubuntu (.deb)](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-aarch64.deb) · [tar.gz](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Linux-aarch64.tar.gz) |

Platform notes and checksums live in [Install Studio](docs/studio.md#install-studio).

Or install the published version from crates.io with Rust and the build dependencies above.

```sh
cargo install --locked ferracotta
ferracotta-studio
```

### Keep an editable copy

The export arrow in the Sculptiary (**Ctrl + Shift + S**, Command on Mac) saves a PNG with all five forms, including any imported meshes. Try dropping [kilnivore.png](kilnivore.png) into Studio. When you share a creature, send the original file. Resizing the portrait or sending it as a compressed photo can remove the blueprint.

The Sculptiary lets you cross two creatures. You can edit the baby, adult female, adult male, pregnant and elder forms separately. A host game decides how the creature behaves.

## Put a character creator inside your Bevy game

[Download the Bevy starter for 0.1.0](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Bevy-starter.zip), unzip it and run `cargo run --locked --release`. Press **E** to edit the player. Accept a change and the same player returns to the scene with its new appearance. Build with `--features fixed` to embed a fin and three allowed paint swatches.

To use the released editor in an existing Bevy 0.18 project, run

```sh
cargo add bevy_ferracotta --features editor
```

Install the template once after `DefaultPlugins`. The snippet opens a session on startup.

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

[game.rs](crates/bevy_ferracotta/examples/game.rs) shows the accept and cancel loop. Use `StudioTemplate::default()` for the kiln or `StudioTemplate::unbranded()` for neutral colors and icons. Load a folder with `StudioTemplate::from_directory("assets/creator")?` to supply your own art.

The [embedding guide](docs/embedding.md) covers starter cards, PNG icons, part libraries and tool restrictions. Match the game template to your version of the plugin.

## Render and animate creatures without the editor

To load cards and animate creatures without shipping the editor, use the runtime feature set.

```sh
cargo add bevy_ferracotta
```

Add `FerracottaRuntimePlugin` after `DefaultPlugins`. Your game provides the camera, lights, movement and physics.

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

Use a JSON edit script to give Kilnivore a blue glaze and bigger horns. From the repository root, try the edit and then export the result.

```sh
ferracotta kilnivore.png --apply cinders.fedit --dry-run
ferracotta kilnivore.png --apply cinders.fedit --bundle Cinders
```

Open `Cinders/card.png` in Studio or drop `Cinders/rig.glb` into your favorite 3D viewer. Take a look at [cinders.fedit](cinders.fedit) and the [CLI reference](CLI.md) for part search, batch conversion, headless 4-view sheets, and custom theme/icon export.

## Contributing & license

[Contributing](CONTRIBUTING.md) covers builds and tests. For a [bug report](https://github.com/BobertNeek/Ferracotta/issues), include the steps to reproduce it and a card you can share. Use [Discussions](https://github.com/BobertNeek/Ferracotta/discussions) for creations and integration questions.

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. [Fira Sans](crates/bevy_ferracotta/src/editor/fonts/FiraSans-License.txt) uses the SIL Open Font License. Anything you sculpt or import stays yours.
