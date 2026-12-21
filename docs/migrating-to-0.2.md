# Migrating from Ferracotta 0.1 to 0.2

Ferracotta 0.2 targets **Bevy 0.20.1**. The 0.1.0 crates on crates.io
use Bevy 0.18. Update any host that exchanges Bevy types with the plugin
before switching dependencies. The repository tests with Rust 1.100.1,
edition 2021.

## Choose a source

Use crates.io for the 0.2.0 release or [build from a checkout](../CONTRIBUTING.md#run-from-source).
Keep both Ferracotta libraries on the same source. If an existing manifest
specifies `git` or `path`, remove those keys when moving to the registry.

Install Studio and the CLI with `cargo install --locked --version '=0.2.0' ferracotta`.
Run `cargo uninstall ferracotta` to remove them. For a host project, select the dependencies you use.

```toml
[dependencies]
bevy = "=0.20.1"
bevy_ferracotta = { version = "0.2.0", features = ["editor"] }
ferracotta_core = "0.2.0"
```

Omit `editor` for runtime rendering. Use just `ferracotta_core` for headless
generation and export. Use `cargo tree -d` to check for duplicate engines
and review the host lockfile after changing dependencies. All three crates
require serde_json 1.0.157 or later within 1.x.

## Update Rust struct literals

Use defaults for fields your code does not customize. In particular, the
new `PartDesign` fields describe joint directions, the attachment frame,
a tip profile, a separate hand or foot transform and an optional palette.
Use `palette: None` to keep the original colors. Set `BodyDesign::style` to
`Default::default()` for the standard paint layers. For body-space brush
strokes, set `Stamp::target` to `None`. Rust callers that
enumerated every field in 0.1.0 must update their literals.

```rust
use ferracotta_core::PartDesign;

let design = PartDesign {
    flipped: true,
    ..Default::default()
};
```

With the editor enabled, `StudioRules::initial_view_degrees` sets the
starting camera angle. Leave it at `None` to use the default.

```rust
use bevy_ferracotta::StudioRules;

let rules = StudioRules {
    initial_view_degrees: Some(90.0),
    ..Default::default()
};
```

The new fields have deserialization defaults. Keep an original copy of
your cards and custom parts when converting a library. Test a representative
card and check its limb poses, mirrored tips and camera settings before
saving edits. Older editors may not preserve the new fields.

## Review rendering features

The editor enables X11 and Wayland through its window integration.
Hosts with Bevy defaults disabled should enable any other Bevy features
they use directly, such as `smaa_luts`, `bevy_state` or `system_clipboard`.
The built-in materials now use WESL. See Bevy's
[0.18 to 0.19](https://bevy.org/learn/migration-guides/0-18-to-0-19/) and
[0.19 to 0.20](https://bevy.org/learn/migration-guides/0-19-to-0-20/)
guides when updating custom rendering code.
