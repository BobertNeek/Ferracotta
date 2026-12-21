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
- Check the silhouette from front and side, then inspect edited joints or seams with `focus`, `mirrored` and `zoom`. For motion, compare the same view at different times in `moving` or `signaling`. Use `--capture --clean` on a graphics host when the actual Studio materials or fur matter.
- Review diagnostic IDs against visible geometry. Intended contact, stylized asymmetry and open meshes can trigger findings. Check the opposite side and the assigned parent before moving a part. Undo poor changes, rerender into fresh filenames and compare.

## Deliver a reopenable result

Use an unused destination. A render or sheet is a plain preview. An exported PNG card contains the editable family and must retain its original bytes. A bundle includes the card, family JSON, selected form's rigged GLB, four views and manifest. Blender is needed for model import and native .blend output.

Export before quitting. Reopen the card or family JSON with `--inspect` and compare its digest to the accepted edit. Report the output paths, forms checked and any unresolved visual issues.
