---
name: ferracotta-use
description: Create, edit, pose, diagnose and export creatures with the local Ferracotta CLI. Use for Ferracotta cards, family blueprints, .fedit programs, .fpart assets and rigged creature exports.
---

# Ferracotta creature workflow

## Establish the starting state

Find `ferracotta` on PATH, `Tools/ferracotta.exe` in a Windows download, or `./ferracotta` in a Linux or macOS archive. In a source checkout use `cargo run -q --locked --bin ferracotta --` before the flags. Use the console executable. Running it without arguments opens Studio.

Read `--schema` for this build's commands, edit fields, poses and defaults. Use `--search horn` or `--list-parts` for actual IDs. If a feature is missing, check which executable ran. Use a separate `--library DIR` when experiments should stay out of the user's Parts and Sculptiary.

Start with the requested card or JSON via `--open FILE --inspect`, or pick a suitable `--starter NAME`. Record the family digest, form and stable attachment IDs. A creature faces −Z with +Y up. Coordinates are metres. Edit rotations use radians and camera angles use degrees.

## Edit with visual feedback

For a single change, preview with `--apply FILE.fedit --dry-run --diagnose`. For repeated work, keep `--session` open with the same source and library. Write one JSON object per line, flush, then read one reply. Check `ok` even when the process is still running. The session starts without a greeting.

This example runs in a fresh output directory with `ferracotta --starter kilnivore --session`. Pause after rendering to inspect the file before deciding whether to keep the edit.

```jsonl
{"cmd":"inspect"}
{"cmd":"apply","program":{"version":1,"operations":[{"op":"coat","iris":[45,203,189]},{"op":"rename","name":"Juniper"}]}}
{"cmd":"render","path":"juniper.png","view":{"yaw":30,"elevation":12,"size":[640,480]}}
{"cmd":"diagnose"}
{"cmd":"bundle","path":"Juniper"}
{"cmd":"quit"}
```

- Use `expected_digest` in an edit program when the source might change. A failed program leaves the family intact. Session dry runs return `proposed`. Reuse numeric IDs from `aliases` across requests. An alias only works within its own program.
- Edit the requested form. Session programs default to the selected form. Standalone programs default to `adult_female`. Regenerating variants replaces overrides in all four other forms. Preserve authored variants unless regeneration is intended.
- For placement, pass the render reply's `view` and a zero-based `pixel` from the top left to `pick` before changing the document. Use `hit.at` in an attach or move operation. A null hit is background. Use `hit.rgb` for unlit color. For a brush on an imported accessory, use `hit.center` and `hit.paint_target` as the stamp's center and target.
- Check the silhouette from front and side, then inspect edited joints or seams with `focus`, `mirrored` and `zoom`. For motion, compare the same view at different times in `moving` or `signaling`. For faces, hold the pose and time fixed and change `expression` in the view. Use `--capture --clean` on a graphics host when the actual Studio materials or fur matter.
- Review diagnostic IDs against visible geometry. Intended contact, stylized asymmetry and open meshes can trigger findings. Check the opposite side and the assigned parent before moving a part. Undo poor changes, rerender into fresh filenames and compare.

When the schema lists `head_mount`, a whole head accepts `auto`, `upright` (underneath) or `horizontal` (at the back) on `attach` and `part`. Match the neck angle and check `resolved_head_mount` in `inspect`. A head on a raised neck should face forward. Check the profile after turning it. Studio exposes the same choices under **Build → Neck socket**.

## Edit a bound creature

When the schema lists `rig`, wrap each change as `{"op":"rig","edit":{...}}`. Keep an unbound copy before binding. Whole-form binding captures the visible attachments and replaces their separate controls. Inspect the resulting joint names. In Studio, use **Build → Rig → Pick joint** to identify the joint pulling a patch of clay.

Use `reshape` on a connected piece. Use `fuse` on overlapping closed pieces that should share one surface. Leave thin details out of the selection. Recheck vertex and face indices after a weld, fusion or reduction. Bend the result before and after each change and look for pulling on neighboring joints. Use `soften` with a radius to blend weights at a crease. Omitting the radius affects the entire connected piece. Check fingertip or paw contact after smoothing. A saved pose and a key in a named clip are separate edits.

Use `reshape` with `fit:true` to drape a thin piece on nearby clay and inherit the surface weights. Inspect the edges in both rest and flex. Bind captures the visible eyes. For custom moving lids, give them joints and assign a saved open-to-closed clip using `eyelids` with its name. Keep the rest of the pose constant between keys. Clear the assignment with a null name.

Use `walk` with the name of a saved clip to replace the original stride. Match the first and last pose for a smooth loop. Assign a different clip to `eyelids`. Each clip can drive one role at a time. A null walk name restores the original stride.

## Deliver a reopenable result

Use an unused destination. A render or sheet is a plain preview. An exported PNG card contains the editable family and must retain its original bytes. A bundle includes the card, family JSON, selected form's rigged GLB, four views and manifest. Blender is needed for model import and native .blend output.

Export before quitting. Reopen the card or family JSON with `--inspect` and compare its digest to the accepted edit. Report the output paths, forms checked and any unresolved visual issues.
