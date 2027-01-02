# Migrating from Ferracotta 0.2 to 0.3

Ferracotta 0.3 continues to target **Bevy 0.20.1** and Rust 1.100.1 (edition 2021).
If you are upgrading from 0.1 (Bevy 0.18), read [Migrating to 0.2](migrating-to-0.2.md)
first.

## Update dependencies

Use crates.io for the 0.3.0 release or [build from a checkout](../CONTRIBUTING.md#run-from-source).
Keep `bevy_ferracotta` and `ferracotta_core` on the same version and source.

Install Studio and the CLI with `cargo install --locked --version '=0.3.0' ferracotta`.
Run `cargo uninstall ferracotta` to remove them. For a host project:

```toml
[dependencies]
bevy = "=0.20.1"
bevy_ferracotta = { version = "0.3.0", features = ["editor"] }
ferracotta_core = "0.3.0"
```

Omit `editor` for runtime rendering, or use just `ferracotta_core` for headless
generation, scripting and GLB export.

## Update Rust struct literals

Two public design structs gained optional fields in 0.3.0. Rust callers that
enumerated every field in 0.2.0 must add the new field or use `..Default::default()`.

- `ferracotta_core::BodyDesign::rig` (`Option<Arc<rig::Rig>>`) stores optional
  artist-authored bones, skin weights and clips. Set it to `None` for standard
  procedural or imported bodies.
- `ferracotta_core::PartDesign::head_mount` (`Option<HeadMount>`) selects the
  neck socket (`Auto`, `Upright` or `Horizontal`) for whole heads. Leave it at
  `None` to preserve the legacy rear pivot.

```rust
use ferracotta_core::{BodyDesign, HeadMount, PartDesign};

let body = BodyDesign {
    rig: None,
    ..Default::default()
};

let head = PartDesign {
    head_mount: Some(HeadMount::Upright),
    ..Default::default()
};
```

`CoatTheme` and `COAT_THEMES` moved into `ferracotta_core::variation` and remain
re-exported from `bevy_ferracotta` with the `editor` feature enabled.

## Existing cards and parts

Both new fields use deserialization defaults, so existing 0.2.0 PNG cards, JSON
families and `.fpart` files open without conversion. Legacy heads without an
explicit `head_mount` keep their original rear pivot until switched in Studio or
the CLI. Older Forest parts automatically adopt the coat color while keeping
their saved library IDs.

## New in 0.3.0

- **Precision rigging and animation** (`ferracotta_core::rig`, `Build → Rig` in
  Studio, `bevy_ferracotta::runtime::RigPlayback`): bind a body or whole form,
  branch/grow/orient joints, paint and soften weights, fuse or simplify meshes,
  author named clips, and assign custom Walk, Greet and Blink clips.
- **Head sockets, jaws and expressions**: heads support **Auto**, **Upright**
  and **Horizontal** neck sockets; hinged mouths seat naturally along the chin
  with a dark recessed throat lining; eyes, eyelids, noses and mouths animate
  together across all eight expressions (`--expression` in the CLI).
- **Agent-friendly CLI**: persistent JSON-lines sessions (`--session`),
  headless `--render`, `--diagnose` geometry checks, surface picking and the
  bundled `ferracotta-use` skill (`--export-skill`).
- **Studio performance and host APIs**: zero-idle sleep when minimized, unfocused
  or paused, lighter active rendering, `StudioTemplate::install_with_cards`,
  `StudioState::{has_background_work, has_pending_timer, open_rig}` and
  `CreatureMeshCache::has_pending_jobs`.
