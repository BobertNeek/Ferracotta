# Character creation in a Bevy game

Give your players a full 3D creature creator without handing over your camera, save files, or art direction. Your game owns the player entity, persistence, and rules; Ferracotta edits an isolated draft on its own render layer. When the player hits Accept, swap `CreatureBlueprintComponent` on the same entity — transform, inventory, physics, and gameplay controls stay untouched.

## Try the example

Follow the [Tidepool starter guide](../templates/README.md) to build a standalone game with Bevy 0.20.1. It shows how to switch between an editable theme folder and a fixed menu.

If you already have the Ferracotta source tree, you can run the in-repository example from the root.

```sh
cargo run --locked --release -p bevy_ferracotta --features editor --example game -- templates/tidepool
```

The checkmark or Enter accepts the creature. The cross discards the draft. Back in the scene, **E** reopens the editor. Leave off `-- templates/tidepool` to see Kilnivore and the default kiln theme.

The [complete game example](../crates/bevy_ferracotta/examples/game.rs) includes a camera, lights and a player entity. To try a new look without building a game, download [Studio](https://github.com/BobertNeek/Ferracotta/releases), open a terminal in the extracted folder and run `./ferracotta --template tidepool`. The preview exits on accept or cancel and leaves your files alone.

## Add the editor to a game

Add the editor to a Bevy 0.20.1 project with Cargo. See [Migrating to 0.2](migrating-to-0.2.md).

```sh
cargo add bevy_ferracotta@0.2.0 --features editor
```

The editor supports both X11 and Wayland. If your game disables Bevy's default features, enable any extras it uses on its own `bevy` dependency. For example, add `bevy_state` for game states, `smaa_luts` for SMAA textures, or `system_clipboard` and `wayland` for native Wayland clipboard access.

Use your own folder or copy the [matching Tidepool template](../templates/tidepool) to `assets/character_creator`. Keep the plugin and template on the same revision.

```rust
use bevy::prelude::*;
use bevy_ferracotta::prelude::*;

fn install_creator(app: &mut App) -> Result<(), String> {
    // Call once, after DefaultPlugins.
    let template = StudioTemplate::from_directory("assets/character_creator")?;
    template.install(app)?;
    app.add_systems(Update, apply_choice);
    Ok(())
}

#[derive(Component)]
struct Player;

fn apply_choice(
    mut session: ResMut<StudioSession>,
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
) {
    if let Some(StudioOutcome::Accepted(appearance)) = session.take_result() {
        commands.entity(*player).insert(CreatureBlueprintComponent::new(*appearance));
    }
}
```

- For a new player, call `session.open()?` from a menu action or a state transition.
- To change an existing character, call `session.edit(skin.blueprint.clone())?` with its current `CreatureBlueprintComponent`.
- Suspend your gameplay input while `session.is_open()` returns true. For instance, add `.run_if(|s: Res<StudioSession>| !s.is_open())` to a movement system. The plugin never pauses your world clock.
- Call `session.accept()` or `session.cancel()` to close from your own UI. Read `take_result()` once after each session, including a cancellation. The editor refuses to overwrite an unread result.
- The result is an ordinary `CreatureBlueprint`. Save it with your own save system. To support editable PNGs, see [card encoding and custom themes](../crates/bevy_ferracotta/README.md#customize-the-studio).

Use the default template by calling `StudioTemplate::default().install(app)?`. For an unbranded menu without files, use `StudioTemplate::unbranded().install(app)?`. Both install the runtime if needed. If you already configure `FerracottaRuntimePlugin`, add it first. Use one template per app. Games that only display creatures can [leave the editor feature off](../crates/bevy_ferracotta/README.md).

## Pick exactly what players can change

Every file is optional. An empty folder gives you the kiln theme. With `template.install(app)?`, the game supplies the starter and decides where results go. Players have no file dialogs, drops, library access, model conversion or breeding controls.

### Exchange editable cards

Call `template.install_with_cards(app)?` to let players open, drop and save Ferracotta PNG cards. This requires the full catalog, building, painting and life stages. A template with a part list or a restricted palette cannot enable it. The host chooses this in Rust. A template folder cannot switch it on.

The folder icon opens a card. The upward arrow writes the five forms to a file. An imported card takes the place of the draft at the current age. Undo brings back the previous family. A load that finishes after another edit leaves that edit intact. Cancelling the session discards the draft. A file the player already exported remains on disk.

### Template files

| File | What it changes |
| --- | --- |
| `studio.json` | Enabled tools, catalog and camera settings |
| `theme.json` | Menu and stage colors, brickwork, highlight glow and default icon set |
| `Icons/hand.mask.png` | One tinted icon. Use `hand.png` for full color. |
| `starter.png` **or** `starter.json` | Editable creature to use on `open()` |
| `Parts/*.fpart` | Additional mesh or procedural part recipes, with their own category and pairing |

For a recoloring screen with three approved swatches, ship your own starter and this `studio.json`.

```json
{
  "branding": false,
  "build": false,
  "palette": [[36, 94, 138], [38, 180, 136], [241, 180, 83]],
  "test_drive": false,
  "forms": false,
  "lighting": false
}
```

![A game that allows only three swatches. The upper row selects the pigment to edit.](fixed-palette.png)

The four colors above the divider are the current pigments. Select one, then choose a swatch below. The game keeps its original colors until the player makes a choice.

For a game about collecting horns, keep Build enabled and set `"part_ids": ["horn-curved"]`. Run `ferracotta --list-parts` to look up IDs. For a catalog made entirely from your art, set `"builtin_parts": false` and put your recipes in `Parts/`. An unknown ID, typo in a setting, duplicate recipe or missing folder passed to the loader returns an error.

| Setting | Default | Behavior |
| --- | --- | --- |
| `branding` | true | False starts with a plain body, neutral palette and generic icons, and removes the mascot's signature parts from the built-in catalog. Your starter, colors and supplied art still take precedence. |
| `builtin_parts` | true | Include the game's registered catalog. Disable it to offer just your recipes. |
| `part_ids` | all | Allow only these catalog IDs. Use with `builtin_parts` enabled. Supplied recipes remain available. |
| `build`, `paint`, `test_drive` | true | Enable each mode independently. Leave at least one enabled. |
| `palette` | unrestricted | Offer 1 to 32 RGB swatches for the four pigment channels. This replaces free color picking, brushes and material changes. It leaves existing colors alone until the player chooses a replacement. |
| `forms` | true | Allow changing life stages. When off, a single-form input stays single-form and an existing family's other forms are preserved. |
| `lighting` | true | Allow cycling the studio lights. |
| `initial_view_degrees` | Studio default | Opening camera angle measured from the front. Set it to `0` for a portrait or `90` for a side view. Players can still orbit the model. Added in 0.2. |
| `layer`, `camera_order` | 31, 100 | Reserve a nonzero render layer from 1 to 31 for this scene, with a camera above the game view. |

The toolbar and shortcuts share the same restrictions. A part list controls additions. The game can still supply an existing character with other parts, and Build lets the player change or duplicate what's already attached. Disable Build for a fixed silhouette. A template governs the local editing UI. For multiplayer or unlocks, validate incoming saves on the server against your game rules.

## Ship a fixed menu

A folder is useful while artists iterate. To ship a game with no user-editable menu settings, keep the template in the binary. This example gives players one new fin and three paint colors. The starter keeps its original parts.

Run `cargo add serde_json@1.0.157`, put your matching `tidepool` folder in `assets/`, and place this function in `src/main.rs` or `src/creator.rs`. Call it once after `DefaultPlugins` in place of the directory loader. Use the same `StudioSession` controls as above.

```rust
use bevy::prelude::*;
use bevy_ferracotta::prelude::*;

pub fn install_locked_creator(app: &mut App) -> Result<(), String> {
    let mut menu = StudioTemplate::unbranded();
    menu.rules.builtin_parts = false;
    menu.rules.forms = false;
    menu.rules.lighting = false;
    menu.rules.palette = Some(vec![[36, 94, 138], [38, 180, 136], [241, 180, 83]]);
    menu.theme.accent = [85, 238, 193];
    menu.starter = Some(CreatureBlueprintComponent::from_bytes(
        include_bytes!("../assets/tidepool/starter.png"),
    )?.blueprint);
    menu.parts.push(serde_json::from_slice(
        include_bytes!("../assets/tidepool/Parts/sail.fpart"),
    ).map_err(|error| error.to_string())?);
    menu.install(app)
}
```

The desktop Studio combines its own catalog, examples and personal library. A game using `StudioTemplate` only sees the parts its rules allow, plus any recipes you explicitly include. Changing a local `studio.json` or personal library has no effect on this setup. Rebuild the game to change the included assets. For a game with unlocks or shared saves, check the accepted blueprint against the player's permissions before applying it.

## Add a mesh

Open the model in Studio, choose **One part**, assign its category, type, name and pairing, and confirm. Copy the saved `.fpart` from your library into the template's `Parts` folder. For a reproducible example, use the [source sail](../templates/tidepool/sail.obj) from this checkout and a local Blender installation.

```sh
ferracotta --open templates/tidepool/sail.obj --as part --category wings --type Fin --label Sail --pair --export sail.fpart
```

The example already includes that fin. You can also copy any [sample part](../examples/creatures/Parts/) into the template's `Parts/` folder and restart to see it in the tray. To make another recipe, edit a creature, run `ferracotta my-card.png --inspect` to find an attachment ID, then run `ferracotta my-card.png --part-id 3 --export plume.fpart`. The saved recipe carries the mesh or procedural settings. Players don't need Blender.

## Reskin the menu

Start with `"branding": false` for a neutral base. This example `theme.json` changes just three colors. Each is an sRGB triple from 0 to 255.

```json
{
  "accent": [85, 238, 193],
  "active": [16, 107, 114],
  "backdrop": [7, 27, 43]
}
```

Run `ferracotta --theme neutral --print-theme` for all the fields. `brickwork` and `glow` range from 0 to 255. List icon slots with `ferracotta --list-icons` or generate a starting directory with `ferracotta --icons neutral --export-icons MyIcons`. Use static square PNGs up to 512 pixels per side and 2 MiB per file. Copy only your replacements into `Icons/`. The unbranded fallback uses generic shapes for every missing key.

A game that bundles assets can set `template.starter`, `template.parts`, `template.theme`, `template.rules` and `template.icons` directly in Rust before installation. `StudioIcons::set` takes a Bevy image handle. Use `CreatureBlueprintComponent::from_bytes` to read an embedded card. Directory loading is synchronous and uses ordinary filesystem paths. Resolve the folder relative to your game's install location before calling it.

## Scene boundaries

The editor targets the primary desktop window. It creates a camera, lights, stage, controls and an editable actor when the game opens a session. Those entities are removed when the session ends. Give your game's own UI an explicit camera target or mark its camera with `IsDefaultUiCamera`. Hide gameplay HUD elements that would compete with the full-screen editor. The example uses one window.

For an authoring tool with a personal library, general file dialogs and Blender conversion, use `FerracottaEditorPlugin` directly in a dedicated app.
