# Ferracotta Studio controls

Every button in Studio is an icon on purpose — press **F1** or click **?** any time to see the controls for your current mode, or hover an icon for its name. On macOS, use **Command** wherever you see **Ctrl**.

## Install Studio

Choose the [download for your computer](https://github.com/BobertNeek/Ferracotta/releases/latest). You can try Studio without Rust, Bevy or Blender installed.

- **Windows** — Extract the whole ZIP and open **Ferracotta Studio.exe**. In PowerShell, run `.\Tools\ferracotta.exe --help` from that folder for the command-line tools. In the original 0.1.0 ZIP, the command is `.\ferracotta.exe --help`.
- **Mac** — In **About This Mac**, look for an Apple chip or Intel processor. Unzip the matching download, drag **Ferracotta Studio.app** to Applications, then open it. Keep the separate `ferracotta` command and examples if you use the CLI.
- **Ubuntu and Debian** — Open the matching `.deb` in your software installer and launch **Ferracotta Studio** from the applications menu. The CLI is on your path. Example files are in `/usr/share/doc/ferracotta`.
- **Other Linux systems** — Extract the `.tar.gz` and run `./ferracotta-studio` from its folder. The x64 build uses Ubuntu 22.04. ARM64 uses Ubuntu 24.04. Use a desktop session with compatible system libraries and a Vulkan driver.

The Windows build is unsigned. The Mac app uses an ad hoc signature and has no Apple notarization. If your computer blocks it, you can [build from source](../CONTRIBUTING.md#run-from-source). For verification, compare the archive with `SHA256SUMS` on the release page.

This guide follows the current source. The original 0.1.0 download has a fixed category grid and lacks the direct joint handles described below.

## First creature

1. Meet **Kilnivore** on the turntable, or press **G** to open the **Sculptiary** and pick another starter (or a bare spine).
2. Hover or click the highlighted icon above the parts tray to choose a category. Drag an ear or horn onto the head. Scroll over it to resize, and right-drag the viewport to inspect both sides.
3. Press **2** to paint. Pick a coat surface (try **Fur** or **Terracotta**), grab a swatch, and brush right onto the mesh. **Ctrl + Z** undoes anything you regret.
4. Press **3** for **Test Drive** to walk, sprint, and jump around with live IK, then **1** to jump back to sculpting. **F** reframes the camera.
5. Save an editable PNG creature card with **Ctrl + Shift + S** and reopen it with **Ctrl + O**. Send the original PNG file when sharing — apps that resize or recompress images strip out the embedded creature.

## Build, paint and try a creature

| Task | Controls |
| --- | --- |
| Orbit, pan, zoom | Right drag, middle drag, wheel over empty space. Ctrl + wheel always zooms. F frames the creature. |
| Switch modes | 1 builds, 2 paints and 3 opens the movement preview. Esc returns to the previous editing context. |
| Add a part | Hover or click the current category. Pick a group in the bubble, then drag a thumbnail onto the body. You can also click a thumbnail and then a socket. Right-click cancels placement. |
| Reshape the body | Drag the torso in Move mode. B exposes individual vertebrae and two growth arrows. Drag between the nodes to lift the body and extend its legs. Hold Shift to sculpt off the center plane. Insert adds a node. |
| Reuse parts | The stack icon opens My Parts. Choose a category in the bubble to filter. Pick it again to clear the filter. The back arrow returns to the catalog. Ctrl + P saves the selection, or the sculpted body if nothing is selected. |
| Resize | Wheel over a part or vertebra. Press S for Size. Drag the center grip for uniform scale or a colored grip for one axis. On a limb, the blue grips adjust thickness at the shoulder, elbow, hand, hip, knee or foot. |
| Rotate and reshape | Tab or R shows rotation rings. Hold Shift for 15° steps. M shows part-specific shape handles. Select a vertebra for twist or blend. |
| Symmetry | A during placement creates one side. A-drag a mirrored part to separate the two sides. X cycles the selected part through single, centered and paired modes. Ctrl + F flips handedness or bend. |
| Pose a limb | In Move mode, drag a hand or foot directly, or grab its mint cross. Drag the gold elbow or knee to bend the limb while keeping its tip in place. Orbit and drag again to adjust depth. Scroll over a joint to change its thickness. |
| Move a limb | Drag the shoulder or hip, or hold Shift and drag the whole limb. Ctrl-drag a joint to split or reattach a section. Shift-drag a body accessory to offset it from the surface. |
| Swap hands or feet | Pick an arm or foot in the tray. Aim for the wrist or ankle rings. A green check previews the swap. Hold A to replace only one side. |
| Copy or remove | Alt-drag or Ctrl + D copies a part with its attached ornaments. Drag it clear of the model or back to the palette to remove it. Delete removes the selection. |
| Paint | Select a coat, pattern, material and pigment channel. Use the palette, color field or eyedropper. Paint the body with color, wetness, drying, trimming, growth and directional comb tools. Brackets resize the brush. Select a part for its own finish and pigment. |
| Preview | Select an activity or expression. Walk with WASD or the arrow keys, Shift to run, Space to jump. Click a destination in the arena. Try the ramp or enable the juvenile companion. P pauses. |
| History | Ctrl + Z undoes. Ctrl + Y or Ctrl + Shift + Z redoes. History stays in memory. |
| Save | Ctrl + S writes a JSON blueprint. Ctrl + Shift + S writes a PNG card with embedded data. Ctrl + O opens either. F12 saves a photo without editing controls. |
| Exchange | Ctrl + I converts a model. Ctrl + E exports the selected form to Blender. Ctrl + Shift + E writes a rigged GLB without Blender. |

### Sculptiary and families

The five bottom icons switch between baby, adult female, adult male, pregnant and elder. Each form has its own editable geometry and coat. The DNA tool regenerates the four alternatives from the adult female. Undo recovers overrides replaced by regeneration.

Open **Sculptiary** with **G**. Its disk saves an editable PNG card in `Sculptiary/`. Existing cards in the older `creature_gallery/` directory remain readable. Choose two parents from starters, saved cards or files and click the heart to create an editable offspring. The host game controls health, intelligence, movement speed, perception and action outcomes.

A JSON blueprint or **original PNG card** preserves all five forms and embedded converted meshes. Resizing or recompressing a card in an image editor can remove the embedded data. A photo is a picture only. Keep the original JSON for further work.

## Blender and glTF

### Import a part or a creature

Drop a trusted `.blend`, `.glb`, `.gltf`, `.obj` or `.fbx` on Studio, or press **Ctrl + I**. Studio runs local Blender in the background with automatic script execution disabled. Set `BLENDER_BIN` to the Blender executable if discovery fails. Use one visible character, facing Blender −Y with Z up. Hide other objects. Names, vertex groups and materials help the importer suggest useful selections.

* **One part** (P) combines the visible pieces into one reusable object. Set a label, category and type, or type your own. Choose whether future placements should be mirrored. Confirm, then click the creature to place it. Right-click cancels placement while keeping the part.
* **Whole creature** (Enter) opens **Identify parts**. Select a suggested region in the list or on the model. **N** adds a new selection. Assign triangles with **B**, erase back to the body with **E**, and return to picking with **V**. The brush affects visible faces by default. **T** toggles painting through the mesh. Use brackets or Shift + wheel for brush size. Right drag rotates, middle drag pans, the wheel zooms and **F** resets the view.
* Use **Ctrl + Z** and **Ctrl + Y** to revise the selections. Leave some triangles on the body. Each new selection needs faces and enough interior vertices to move. Escape dismisses a text field or menu first, then cancels the review. Confirming saves a creature card, adds reusable shapes to My Parts and replaces the current subject in one undo step. Cancelling review leaves the library alone.

![An evaluated Blender model with its right ear selected for review.](../import.png)

Studio fits an editable seven-node spine to an imported body. Separate pieces get their own sockets. Regions cut from one connected surface share positions, normals and bone weights along their boundaries. Moving or reshaping a region pulls its interior while the boundary stays joined. Duplicate a region to place a free copy elsewhere. Edits do not reconstruct the original animation rig. A tagged leg on a sculpture is a region of skin. For a walking limb with a knee, use a procedural leg.

The converter reads evaluated geometry, vertex colors, simple material colors and simple image textures. It simplifies heavy models to a budget of 120,000 vertices. A body supports up to 32 selections beyond the torso. Geometry beyond that limit stays on the body. Animated glTF armatures use their rest pose. Native Blender files use the evaluated visible pose.

On `main` after 0.1.0, Studio narrows simple hair ribbons using the opacity in their texture. The result is solid geometry. Complex shading networks, strand hair and Blender's lighting still need a new finish in Studio. A fitted body keeps its face in proportion when you generate a baby. You can then resize eyes or ears by hand.

Compare [Ochre and Forest](../examples/hearthlings/) with Pip and Bramble. The first pair keeps the original mesh and the pose at import. The second pair uses parts from those sculpts on procedural bodies with working knees and animated hands.

### Keep and exchange meshes

My Parts keeps each new shape as a self-contained `.fpart` recipe. Removing or undoing a placement leaves the library intact. Identical recipes share one shelf entry. An explicit classification on reimport updates the matching entry. Use **Ctrl + P** to keep a reshaped version. A game can also [send indexed triangles directly to review](../crates/bevy_ferracotta/README.md#review-meshes-from-a-host).

The active form exports as a new skeleton with weighted meshes, vertex colors and sampled Walk and Greet clips. Blender opens the project in bind pose. To play a clip, select the armature and choose the action in Blender's Action Editor. GLB export also works from the engine-independent crate.

```sh
cargo run --locked -p ferracotta_core --example export -- creature.glb creature.json
```

Exchange is visual and approximate. Complex Blender node graphs, an input rig, original clips, Studio fur layers and live wetness shaders are outside the exchange format. Custom Bevy scenes registered by another game must be provided separately. Keep the original Blender file and use different output names.

## Library and appearance

Studio stores your library in `Ferracotta` under your home folder. On Windows, enter `%USERPROFILE%\Ferracotta` in File Explorer. On Linux or macOS, open `~/Ferracotta`. Set `FERRACOTTA_HOME` or pass `--library ROOT` to choose another location. The same root works for command-line edits. Back up both `Parts/` and `Sculptiary/`.

The kiln theme and Kilnivore icons are independent. Try `ferracotta --theme neutral` for a graphite palette and generic icons, or `ferracotta --theme neutral --icons kilnivore` to keep the mascot. You can supply as few as one custom icon. Use `ferracotta --print-theme` for the editable colors and `ferracotta --list-icons` for the slots. See [theme files and icon packs](../CLI.md#change-the-studio-design) or [live customization from Bevy](../crates/bevy_ferracotta/README.md#customize-the-studio).
