# Ferracotta Studio

A free, open-source Spore-style 3D creature creator and CLI built with Rust and Bevy. Sculpt a smooth-min SDF spine, snap on limbs and parts, paint coats with volumetric shell fur, and let procedural IK walk your creation around. Save the whole five-stage family inside an editable PNG creature card or export a rigged glTF/GLB with Walk and Greet animations.

Build this revision from the repository with `cargo install --locked --path crates/ferracotta`.
Once [version 0.2.0](https://crates.io/crates/ferracotta) is available on crates.io, install both launchers with the following command.

```sh
cargo install --locked --version '=0.2.0' ferracotta
ferracotta-studio
```

To skip compiling Bevy, grab a ready-to-run Windows, macOS, or Linux build from the [releases page](https://github.com/BobertNeek/Ferracotta/releases/latest).

The same install ships the `ferracotta` command-line tool for scripting edits, inspecting blueprints, and batch exports:

```sh
ferracotta --starter glider --export glider.png
ferracotta glider.png --inspect
ferracotta glider.png --export glider.glb
```

Everything runs locally. Sculpting, painting, procedural animation, and rigged GLB export work out of the box with no Blender installed. Install Blender only if you want to import 3D models (`.blend`, `.glb`, `.gltf`, `.obj`, `.fbx`) or export native `.blend` files.

[Controls & Blender](https://github.com/BobertNeek/Ferracotta/blob/main/docs/studio.md) · [CLI reference](https://github.com/BobertNeek/Ferracotta/blob/main/CLI.md) · [Embed in a Bevy game](https://github.com/BobertNeek/Ferracotta/blob/main/docs/embedding.md) · [Bevy plugin](https://github.com/BobertNeek/Ferracotta/tree/main/crates/bevy_ferracotta)
