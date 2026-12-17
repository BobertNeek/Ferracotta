# Tidepool

A small **Bevy 0.18** starter showing Ferracotta running as an unbranded, in-game character creator. The player is already standing in the scene when the menu opens. Accept an edit to watch Ripple update in place; press **E** any time to reopen the editor; hit Cancel to keep the previous look untouched. This starter keeps edits in memory until you quit.

## Run it

Install Rust and [the build dependencies for Bevy](https://github.com/bevyengine/bevy/blob/v0.18.1/docs/linux_dependencies.md). Unzip the [Bevy starter](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/Ferracotta-Bevy-starter.zip) and open a terminal beside `Cargo.toml`. If you copied this directory from GitHub, make a copy of `Cargo.toml.in` named `Cargo.toml` first and omit `--locked` on your first build.

```sh
cargo run --locked --release
```

The first build fetches Bevy and Ferracotta. To use the default kiln style and Kilnivore, replace the directory loader in `src/creator.rs` with `Ok(StudioTemplate::default())`. To start from a blank body, use `Ok(StudioTemplate::unbranded())`.

With the Tidepool loader in place, change the accent in `tidepool/theme.json`, drop a new `.fpart` into `tidepool/Parts/` or replace `tidepool/starter.png` with an editable card from Studio. Restart from the same directory to see the changes. The sail in the tray came from `tidepool/sail.obj`.

## Ship a fixed menu

```sh
cargo run --locked --release --features fixed
```

This version embeds Ripple, a single fin and three paint colors. It uses a neutral menu with a green accent and ignores nearby template files. Edit `src/creator.rs` and rebuild to change what's available. For a fixed silhouette, set `menu.rules.build = false` and leave out the fin.

## Use it in a game

- Copy the `bevy_ferracotta` dependency into your Bevy 0.18 project. Keep your own Bevy features.
- In `src/main.rs`, look for `menu.install`. Call that once after `DefaultPlugins`. The example adds a camera and light for its own scene. Your game can keep its existing ones.
- In `src/creator.rs`, replace the sample player marker with yours. Put a `CreatureBlueprintComponent` on the player. Call `session.edit` from your menu or keep the **E** shortcut.
- Take the outcome once. On acceptance, the example replaces the appearance on the same player. Save the accepted blueprint alongside your game data. Validate player-supplied saves separately.

The [integration guide](https://github.com/BobertNeek/Ferracotta/blob/v0.1.0/docs/embedding.md) covers part lists, replacement icons, paint restrictions and the game camera.
