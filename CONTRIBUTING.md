# Working on Ferracotta

Pull requests, weird edge-case creatures, and crisp bug reports are all welcome. For bugs, tell us which starter you used, what you changed, and what broke — plus your OS, GPU (for rendering issues), and `ferracotta --version`. Only attach models or original PNG creature cards you have permission to share, since cards carry embedded meshes.

Report security issues through [private reporting](SECURITY.md). Review the
[release checks](docs/releasing.md) before changing manifests or publishing.

## Run from source

Install [rustup](https://rustup.rs/) and the [platform packages for Bevy](https://github.com/bevyengine/bevy/blob/v0.20.1/docs/linux_dependencies.md). The repository selects Rust 1.100.1 with rustfmt and Clippy through `rust-toolchain.toml`. The first build compiles Bevy 0.20.1. The repository includes the art, fonts, shaders and example card.

```sh
cargo run --locked --release --bin ferracotta
cargo run --locked --release -p bevy_ferracotta --features window --example host -- kilnivore.png
```

For a local install, run `cargo install --locked --path crates/ferracotta`. To remove both launchers, run `cargo uninstall ferracotta`. Pass `--library PATH` when testing imports so you can keep test meshes out of your personal collection.

| Directory | What belongs there |
| --- | --- |
| [ferracotta](crates/ferracotta) | CLI, desktop launchers and scripted capture |
| [bevy_ferracotta](crates/bevy_ferracotta) | Bevy components, rendering, optional Studio UI and Blender bridge |
| [ferracotta_core](crates/ferracotta_core) | File model, meshing, poses and GLB export, independent of Bevy |

The desktop icons live in [art](art). Normal builds use the checked-in PNG and ICO files directly. If you replace [art/studio.png](art/studio.png), run `python scripts/pack_studio_icon.py` to regenerate `crates/ferracotta/icons/studio.ico`. If you change the terminal icon SVGs (`art/terminal.svg` and `art/terminal-small.svg`), follow the two commands at the top of [scripts/icons.cjs](scripts/icons.cjs).

## Before a pull request

Run the relevant checks. Include a small regression test for changes to cards, mesh imports or undo. For UI changes, show a screenshot. For lighting-sensitive changes, try both the kiln and neutral presets.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo check --locked -p bevy_ferracotta --no-default-features
```

To check the example cards, their reusable parts and the compact copies built into Studio, run the following from the repository root. After changing a source card or a Tidepool part, append `-- --write` to rebuild the copies. Review the diff and run the check again.

```sh
cargo run --locked --release -p ferracotta --example prepare_samples
```

For a quick mouse test, launch `cargo run --locked --release --bin ferracotta -- --library target/studio-test --size 960x600`. Open a starter, drag a pair of ears onto its head, then cancel a second pair. Switch to Body and pull a foot below the stand. Check the view from the side. Change the finish on one part and reset it. Rename the creature in Sculptiary, save a card and reopen it. Check all five forms.

For reported interaction problems, use a narrated recording if available. Reproduce the exact gesture, including the camera angle and selection. After the fix, replay the gesture. Include posing, undo, save and reopen or a lighting comparison when they affect the reported problem. Compare the same moment and preserve the original input.

The Blender tests are opt-in. With Blender installed, set `BLENDER_BIN` if it is outside the usual locations. Use disposable test inputs.

```sh
cargo test --locked -p bevy_ferracotta --features editor --lib -- --ignored --test-threads=1
```

Graphics checks use a hidden desktop window. They require a display and graphics adapter. Pick a new directory for each capture.

```sh
cargo run --locked --release --bin ferracotta -- --smoke
cargo run --locked --release --bin ferracotta -- --capture-showcase captures
cargo run --locked --release -p bevy_ferracotta --features window --example herd
```

The herd example records the layer path (`instanced` by default or `entities`) and requested tier in every CSV row. It measures 1, 10, 25 and 50 distinct moving and paused creatures. Set `FERRACOTTA_FRAMES`, `FERRACOTTA_COUNT` or `FERRACOTTA_TIER` (`auto`, `studio`, `interactive`, `near`, `mid`, `far`) to control the workload. Counts and measured frames must be positive integers. Explicit values run as requested or produce an error. Each moving or paused run has 24 additional warmup frames. Compare the observed creature count and sampled frames with the requested columns in the CSV. `FERRACOTTA_LAYERS=entities` enables the ordinary shell path for comparison. Timing is hardware and build dependent. Mesh allocator bytes cover Bevy's mesh buffers only. Missing GPU diagnostics are reported as unavailable. Entity counts do not measure GPU draw calls.

## Releases

Build with `cargo build --locked --release -p ferracotta --bins` and run `python scripts/package.py` with Python 3.10 or later. The script tests both launchers and writes a native archive to the Cargo target directory under `packages`. The Desktop packages workflow builds the same archives on hosted runners. It has read-only access and cannot publish a release. The Linux runners also use Bash, dpkg-dev and desktop-file-utils to build a .deb from the tested tarball. Select a single platform in the workflow to repeat just those builds.

The [Bevy starter](templates/README.md) uses the public revision in `templates/Cargo.toml.in`. Update that revision with the download links each release. Once it exists on GitHub, run `python scripts/starter.py` from a clean checkout. It builds the folder-based and fixed menus against that revision, then bundles the source, lockfile and sample assets in `Ferracotta-Bevy-starter.zip`.
