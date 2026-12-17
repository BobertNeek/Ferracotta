# Ferracotta

Ferracotta is a 3D creature editor you can put in a Bevy game or run on its own. Sculpt a spine, drag on limbs, paint the coat and take the result for a walk. Ferracotta builds a skeleton as you edit. Save an editable PNG, export a rigged glTF model, or put the creature straight into a Bevy game.

![Kilnivore on the turntable in Ferracotta Studio, with the ear tray open](studio.png)

## Try it

[Desktop downloads](https://github.com/BobertNeek/Ferracotta/releases) · [Controls](docs/studio.md) · [Bevy integration](crates/bevy_ferracotta/README.md) · [CLI](CLI.md)

With Rust and [Bevy's system dependencies](https://github.com/bevyengine/bevy/blob/v0.18.1/docs/linux_dependencies.md) installed, you can build both the editor and the CLI from GitHub.

```sh
cargo install --locked --git https://github.com/BobertNeek/Ferracotta ferracotta
ferracotta-studio
```

The little kiln with teeth is **Kilnivore**. Grab a horn and scroll to resize it. Press **B** to bend the spine, **2** to paint, or **3** to try the walk. **F1** shows the controls for the current mode. **G** opens the Sculptiary, where you can start from a blank body or pick another creature.

**Ctrl + Shift + S** saves a creature card. The PNG contains the editable model, including the other four life stages. Try reopening [Kilnivore’s original card](kilnivore.png). Keep the original file when you share it. Resizing the image can strip out the creature.

## Give players a character creator

![A host game with its own four-part tray, teal backdrop and Ripple, a winged creature](docs/tidepool.png)

Copy the [Tidepool template](templates/tidepool) and try it in the desktop build.

```sh
./ferracotta --template tidepool
```

The same editor now opens on Ripple, with a sea-green menu and a tray of four parts. Drop a model into Studio, save it as a part and copy the `.fpart` into `tidepool/Parts/` to add it to the tray. Change colors in `theme.json`, replace individual PNG icons, or turn off entire tools in `studio.json`.

In a game, install `StudioTemplate::default()` for the kiln theme, `StudioTemplate::unbranded()` for a neutral start, or load your own folder. Your game decides when the editor opens, what players can change and where accepted characters are saved. [Add character creation to a Bevy game](docs/embedding.md).

## Display and animate a creature

In an existing **Bevy 0.18** project, add the runtime.

```sh
cargo add bevy_ferracotta --git https://github.com/BobertNeek/Ferracotta --tag v0.1.0
```

Add the plugin after `DefaultPlugins`. Your game supplies a 3D camera and lights.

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

That spawns Kilnivore. Replace `CreatureBlueprintComponent::default()` with `CreatureBlueprintComponent::from_file("assets/my_creature.png")?` in a fallible startup system to load your own. You can also insert the component on an existing entity. Your game still handles movement and collisions.

- [Runnable scene](crates/bevy_ferracotta/examples/host.rs) with camera, light and animation
- [Bevy plugin](crates/bevy_ferracotta/README.md) for loading cards, driving animation and embedding the editor with the `editor` feature
- [Rust core](crates/ferracotta_core/README.md) for generating meshes and exporting GLBs without Bevy

## Work with Blender

Drop a model on Studio. Choose **One part** to keep it in the parts tray, or **Whole creature** to review the proposed cuts. If an ear includes a patch of forehead, paint those faces back onto the head before confirming.

![Reviewing the right ear of an imported Blender model](import.png)

Importing a model or exporting a `.blend` requires a local copy of Blender. [See supported formats and limits](docs/studio.md#blender-and-gltf). Ferracotta fits a new rig. It does not preserve the source armature, animation clips or shader graphs. You can export a skinned GLB with walk and greeting clips without installing Blender.

## Script an edit

From this checkout, try changing Kilnivore’s glaze and proportions.

```sh
ferracotta kilnivore.png --apply cinders.fedit --dry-run
ferracotta kilnivore.png --apply cinders.fedit --bundle Cinders
```

Open `Cinders/card.png` in Studio or inspect `Cinders/rig.glb` in a 3D viewer. The [edit file](cinders.fedit) is plain JSON. [CLI examples](CLI.md) cover part searches, model conversion, batch exports and custom themes.

## Contributing

[Build and test locally](CONTRIBUTING.md) or [report a bug](https://github.com/BobertNeek/Ferracotta/issues). If a particular creature triggers it, an original card and the steps to reproduce it help more than a screenshot alone.

Ferracotta is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). [Fira Sans](crates/bevy_ferracotta/src/editor/fonts/FiraSans-License.txt) uses the SIL Open Font License. You retain the rights to your own imported assets.
