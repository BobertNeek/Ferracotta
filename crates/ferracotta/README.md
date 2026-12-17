# Ferracotta Studio

Sculpt a creature, paint its coat and take it for a walk. Ferracotta builds a rig from the shape you give it. You can save the whole creature in an editable PNG card or export a skinned GLB with walk and greeting animations.

```sh
cargo install --locked --git https://github.com/BobertNeek/Ferracotta --tag v0.1.0 ferracotta
ferracotta-studio
```

Prefer a download? The [releases page](https://github.com/BobertNeek/Ferracotta/releases/latest) has desktop builds and example files.

The same install includes a command-line tool. Try these from a folder where you want to keep the results.

```sh
ferracotta --starter glider --export glider.png
ferracotta glider.png --inspect
ferracotta glider.png --export glider.glb
```

The editor runs locally. Install Blender to import 3D models or export native `.blend` files. Sculpting, painting, animation and GLB export work without it.

[Controls](https://github.com/BobertNeek/Ferracotta/blob/main/docs/studio.md) · [CLI reference](https://github.com/BobertNeek/Ferracotta/blob/main/CLI.md) · [Bevy plugin](https://github.com/BobertNeek/Ferracotta/tree/main/crates/bevy_ferracotta)
