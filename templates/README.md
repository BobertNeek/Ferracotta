# Tidepool

This **Bevy 0.20.1** sample opens a character creator inside a game. Give Ripple a new fin and accept the change. The player keeps the same entity and position. Press **E** to reopen the editor, or cancel to keep the previous look. Edits last until you quit.

## Run it

Install Rust 1.100.1 and [Bevy's build dependencies](https://github.com/bevyengine/bevy/blob/v0.20.1/docs/linux_dependencies.md).

If you have a packaged starter with a lockfile, extract it and open a terminal beside `Cargo.toml`.

From GitHub, copy this folder and rename `Cargo.toml.in` to `Cargo.toml`. Leave off `--locked` for the first run. The source template pins the editor to a tested Git revision. To use the 0.2.0 registry release, replace its `git` and `rev` keys with `version = "=0.2.0"` and keep `features = ["editor"]`. A starter built with `python scripts/starter.py --registry` already uses the exact published version.

```sh
cargo run --locked --release
```

The first build fetches Bevy and Ferracotta. To use the default kiln style and Kilnivore, replace the directory loader in `src/creator.rs` with `Ok(StudioTemplate::default())`. To start from a blank body, use `Ok(StudioTemplate::unbranded())`.

With the Tidepool loader in place, change the accent in `tidepool/theme.json`, drop a new `.fpart` into `tidepool/Parts/` or replace `tidepool/starter.png` with an editable card from Studio. Restart from the same directory to see the changes. The sail in the tray came from `tidepool/sail.obj`. Set `initial_view_degrees` in `studio.json` to choose the first view of your character. Use `0` for the front or `90` for a profile.

## Ship a fixed menu

```sh
cargo run --locked --release --features fixed
```

This version embeds Ripple, a single fin and three paint colors. It uses a neutral menu with a green accent and ignores nearby template files. Edit `src/creator.rs` and rebuild to change what's available. For a fixed silhouette, set `menu.rules.build = false` and leave out the fin.

## Use it in a game

- Copy the `bevy_ferracotta` dependency into your Bevy 0.20.1 project. Keep your own Bevy features.
- In `src/main.rs`, look for `menu.install`. Call that once after `DefaultPlugins`. The example adds a camera and light for its own scene. Your game can keep its existing ones.
- In `src/creator.rs`, replace the sample player marker with yours. Put a `CreatureBlueprintComponent` on the player. Call `session.edit` from your menu or keep the **E** shortcut.
- Take the outcome once. On acceptance, the example replaces the appearance on the same player. Save the accepted blueprint alongside your game data. Validate player-supplied saves separately.

The [integration guide](https://github.com/BobertNeek/Ferracotta/blob/main/docs/embedding.md) covers part lists, replacement icons, paint restrictions and the game camera.
