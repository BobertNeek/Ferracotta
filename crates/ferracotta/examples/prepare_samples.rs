//! Rebuild the bundled display cards and curated reusable part pack from the public examples.
//! Run from the checkout with:
//!   cargo run --locked --release -p ferracotta --example prepare_samples -- --write
use bevy_ferracotta::editor::{creature_parts, decode_card, encode_card, open_blueprint, open_part};
use ferracotta_core::{PartBlueprint, PartCategory, PartTag, SocketAlignment, SourceMesh, SymmetryMode};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::Path,
};

fn publish(path: &Path, bytes: &[u8], write: bool) -> Result<(), String> {
    if fs::read(path).is_ok_and(|b| b == bytes) {
        return Ok(());
    }
    if !write {
        return Err(format!("Refresh {}", path.display()));
    }
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let tmp = path.with_file_name(format!(
        ".prepare-samples-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos()
    ));
    if let Err(e) = fs::write(&tmp, bytes) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{}: {e}", path.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{}: {e}", path.display()));
    }
    Ok(())
}

struct Spec {
    id: &'static str,
    stem: &'static str,
    label: &'static str,
    category: PartCategory,
    kind: Option<&'static str>,
    paired: bool,
    symmetry: SymmetryMode,
    align: SocketAlignment,
    extent: f32,
    embed: f32,
}

fn curate(source: &BTreeMap<String, PartBlueprint>, spec: &Spec) -> Result<PartBlueprint, String> {
    let mut item = source.get(spec.stem).cloned().ok_or_else(|| format!("Missing source recipe '{}'", spec.stem))?;
    if spec.id == "forest-ear" {
        // The Forest ear grows diagonally out of the skull. Rotate the
        // front-facing right ear into the side socket's frame before finding
        // the base, keeping the hollow facing forward on the +X side.
        let mesh = item.part.design.source.as_mut().ok_or("Missing Forest ear")?;
        for [x, y, _] in &mut std::sync::Arc::make_mut(mesh).vertices {
            let k = std::f32::consts::FRAC_1_SQRT_2;
            (*x, *y) = ((*x - *y) * k, (*x + *y) * k);
        }
    }
    if spec.category == PartCategory::Ears {
        item.part.design.pigment = None;
    }
    item.align_from_front_mesh(spec.align, spec.extent, spec.embed).map_err(|e| format!("{}: {e}", spec.stem))?;
    let mut tag = PartTag::new(spec.label, spec.category);
    if let Some(kind) = spec.kind {
        tag.kind = kind.into();
    }
    tag.paired = spec.paired;
    item.set_tag(tag).map_err(|e| format!("{}: {e}", spec.stem))?;
    item.part.symmetry = spec.symmetry;
    Ok(item)
}

// Material seams duplicate vertices. Check geometry, not vertex indices, and
// require every oriented edge to have exactly one opposite winding.
fn check_closed(name: &str, mesh: &SourceMesh) -> Result<(), String> {
    let mut edges = HashMap::new();
    for tri in &mesh.triangles {
        let [a, b, c] = tri.map(|i| mesh.vertices[i as usize].map(|v| (v + 0.).to_bits()));
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if u == v || edges.insert((u, v), ()).is_some() {
                return Err(format!("{name}: degenerate or duplicate edge"));
            }
        }
    }
    let missing = edges.keys().filter(|&&(u, v)| !edges.contains_key(&(v, u))).count();
    if missing != 0 {
        return Err(format!("{name}: {missing} open edges"));
    }
    Ok(())
}

fn build_forest_parts(bp: &ferracotta_core::CreatureBlueprint) -> Result<(PartBlueprint, PartBlueprint), String> {
    // Use the authored, complete shells. Cutting by face colour or region size
    // used to lose triangles assigned to the torso, cheeks and beard.
    let mut head_mesh = bp
        .attachments
        .iter()
        .find(|a| a.part_id == "model-foresthead")
        .and_then(|a| a.design.source.as_deref())
        .ok_or("Missing Forest head")?
        .clone();
    // Undo the forward-facing socket rotation before fitting the tray mesh.
    for [x, _, z] in &mut head_mesh.vertices {
        *x = -*x;
        *z = -*z;
    }
    let mane_mesh = bp
        .attachments
        .iter()
        .find(|a| a.part_id == "model-1-forestmane")
        .and_then(|a| a.design.source.as_deref())
        .ok_or("Missing Forest mane")?
        .clone();
    let extent = |m: &SourceMesh| {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for p in &m.vertices {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        (0..3).map(|i| hi[i] - lo[i]).fold(0.0f32, f32::max)
    };
    let head_ext = extent(&head_mesh);
    let mane_ext = extent(&mane_mesh);
    let head_target = 0.38f32;
    let mane_target = (head_target * mane_ext / head_ext.max(1e-4)).clamp(0.20, 0.70);

    let mut head = PartBlueprint::from_mesh("Forest head", head_mesh).map_err(|e| e.to_string())?;
    head.align_from_front_mesh(SocketAlignment::Front, head_target, 0.045).map_err(|e| e.to_string())?;
    let mut head_tag = PartTag::new("Forest head", PartCategory::Head);
    head_tag.kind = "Head".into();
    head_tag.paired = false;
    head.set_tag(head_tag).map_err(|e| e.to_string())?;
    head.part.symmetry = SymmetryMode::Centerline;

    let mut mane = PartBlueprint::from_mesh("Forest hair & beard", mane_mesh).map_err(|e| e.to_string())?;
    mane.align_from_front_mesh(SocketAlignment::FrontDrape, mane_target, 0.055).map_err(|e| e.to_string())?;
    let mut mane_tag = PartTag::new("Forest hair & beard", PartCategory::Head);
    mane_tag.kind = "Hair".into();
    mane_tag.paired = false;
    mane.set_tag(mane_tag).map_err(|e| e.to_string())?;
    mane.part.symmetry = SymmetryMode::Centerline;

    for item in [&mut head, &mut mane] {
        item.part.design.pigment = None;
        check_closed(&item.name, item.part.design.source.as_deref().ok_or("Missing sculpt")?)?;
    }
    Ok((head, mane))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let write = match args.as_slice() {
        [] => false,
        [flag] if flag == "--write" => true,
        _ => return Err("Usage: prepare_samples [--write]".into()),
    };
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = repo.join("examples/creatures");
    let target = repo.join("crates/ferracotta/assets/creatures");

    let mut pack = BTreeMap::new();
    let mut extracted = BTreeMap::new();
    let mut forest_bp = None;
    for name in ["Pip", "Bramble", "Ochre", "Forest", "Nova", "Riptide", "Caldera"] {
        let file = format!("{name}.png");
        let mut bp = open_blueprint(&root.join(&file))?;
        if write && bp.variants.is_none() {
            bp.auto_generate_variants();
            let refreshed = encode_card(&bp)?;
            publish(&root.join(&file), &refreshed, true)?;
        }
        let digest = bp.digest();
        // The portable download retains all five forms. Keep only one
        // form in the executable if developing the others is lossless.
        bp.variants = None;
        let mut bytes = encode_card(&bp)?;
        let mut roundtrip = decode_card(&bytes)?;
        roundtrip.auto_generate_variants();
        if roundtrip.digest() != digest {
            // Preserve hand-edited forms (e.g. Nova's pilot) in the bundled starter.
            bytes = fs::read(root.join(&file)).map_err(|e| e.to_string())?;
            if decode_card(&bytes)?.digest() != digest {
                return Err(format!("{name} did not round-trip with its authored forms"));
            }
        }
        println!("{name}: {} attachments, {} bytes", bp.attachments.len(), bytes.len());
        publish(&target.join(file), &bytes, write)?;
        // These sculpts are authored in socket space. Extract them directly,
        // leaving repeated catalog parts (e.g. the two pairs of legs) alone.
        let sculpts = match name {
            "Nova" => [("nova-face", "Courier face"), ("nova-hair", "Sky pilot hair"), ("nova-scarf", "Compass scarf")],
            "Riptide" => [
                ("riptide-head", "Whitecap horse head"),
                ("riptide-mane", "Breaker mane"),
                ("riptide-tail", "Seafoam tail"),
            ],
            "Caldera" => [
                ("caldera-wing", "Furnace wing"),
                ("caldera-head", "Basalt dragon head"),
                ("caldera-horn", "Rift horn"),
            ],
            _ => {
                for item in creature_parts(&bp)? {
                    let stem = item.name.to_lowercase().replace(' ', "-");
                    if extracted.insert(stem.clone(), item).is_some() {
                        return Err(format!("Expected a unique part name for {stem}"));
                    }
                }
                if name == "Forest" {
                    forest_bp = Some(bp);
                }
                continue;
            }
        };
        for (id, label) in sculpts {
            let a = bp
                .attachments
                .iter()
                .find(|a| a.design.tag.as_ref().is_some_and(|tag| tag.label == label))
                .ok_or_else(|| format!("Missing {label} on {name}"))?;
            let mut item = PartBlueprint::selected(label, &bp, a).map_err(|e| e.to_string())?;
            item.part.symmetry = a.symmetry;
            check_closed(label, item.part.design.source.as_deref().ok_or("Missing sculpt")?)?;
            pack.insert(id.to_owned(), item);
        }
    }

    // Build the curated, socket-aligned reusable part pack bundled into Studio.
    // Excludes procedural catalog duplicates, L/R mirror duplicates, rigid un-rigged
    // limb slices, raw torsos and partial face masks.
    let specs = [
        Spec {
            id: "forest-ear",
            stem: "forest-ear-r",
            label: "Tufted Forest ear",
            category: PartCategory::Ears,
            kind: Some("Tufted"),
            paired: true,
            symmetry: SymmetryMode::BilateralX,
            align: SocketAlignment::SideEar,
            extent: 0.21,
            embed: 0.042,
        },
        Spec {
            id: "pip-ear",
            stem: "ochre-ear-l",
            label: "Broad kit ear",
            category: PartCategory::Ears,
            kind: Some("Pointed"),
            paired: true,
            symmetry: SymmetryMode::BilateralX,
            align: SocketAlignment::SideEar,
            extent: 0.27,
            embed: 0.028,
        },
        Spec {
            id: "bramble-crown",
            stem: "bramble-crown",
            label: "Shaggy crown",
            category: PartCategory::Head,
            kind: Some("Hair"),
            paired: false,
            symmetry: SymmetryMode::Centerline,
            align: SocketAlignment::TopCrown,
            extent: 0.27,
            embed: 0.022,
        },
        Spec {
            id: "pip-tuft",
            stem: "pip-tuft",
            label: "Spiked head crest",
            category: PartCategory::Head,
            kind: Some("Crest"),
            paired: false,
            symmetry: SymmetryMode::Centerline,
            align: SocketAlignment::TopCrown,
            extent: 0.22,
            embed: 0.022,
        },
        Spec {
            id: "bramble-plume",
            stem: "bramble-plume",
            label: "Ringed plume tail",
            category: PartCategory::Tails,
            kind: Some("Tail"),
            paired: false,
            symmetry: SymmetryMode::Centerline,
            align: SocketAlignment::RearTail,
            extent: 0.42,
            embed: 0.030,
        },
        Spec {
            id: "pip-tail",
            stem: "pip-tail",
            label: "Curled kit tail",
            category: PartCategory::Tails,
            kind: Some("Tail"),
            paired: false,
            symmetry: SymmetryMode::Centerline,
            align: SocketAlignment::RearTail,
            extent: 0.36,
            embed: 0.028,
        },
        Spec {
            id: "bramble-mantle",
            stem: "bramble-mantle",
            label: "Fluffy chest ruff",
            category: PartCategory::Slime,
            kind: Some("Ruff"),
            paired: false,
            symmetry: SymmetryMode::Centerline,
            align: SocketAlignment::FrontDrape,
            extent: 0.30,
            embed: 0.012,
        },
        Spec {
            id: "ochre-nose",
            stem: "ochre-nose",
            label: "Sculpted kit nose",
            category: PartCategory::Noses,
            kind: Some("Nose"),
            paired: false,
            symmetry: SymmetryMode::Centerline,
            align: SocketAlignment::Front,
            extent: 0.095,
            embed: 0.015,
        },
    ];
    for spec in &specs {
        let item = curate(&extracted, spec)?;
        pack.insert(spec.id.to_owned(), item);
    }
    let (forest_head, forest_mane) = build_forest_parts(forest_bp.as_ref().ok_or("Missing Forest blueprint")?)?;
    pack.insert("forest-head".to_owned(), forest_head);
    pack.insert("forest-mane".to_owned(), forest_mane);
    let dir = root.join("Parts");
    // Standalone accessories have no parent card. Preserve the socket and
    // pairing authored in the downloadable recipe.
    for (id, category, symmetry) in [
        ("pegasus-wing", PartCategory::Wings, SymmetryMode::BilateralX),
        ("unicorn-horn", PartCategory::Horns, SymmetryMode::Centerline),
    ] {
        let item = open_part(&dir.join(format!("{id}.fpart")))?;
        if item.category() != category || item.part.symmetry != symmetry {
            return Err(format!("Expected {category:?} with {symmetry:?} symmetry for {id}"));
        }
        check_closed(id, item.part.design.source.as_deref().ok_or("Missing accessory mesh")?)?;
        pack.insert(id.to_owned(), item);
    }
    for (id, item) in &pack {
        let bytes = serde_json::to_vec(item).map_err(|e| e.to_string())?;
        publish(&dir.join(format!("{id}.fpart")), &bytes, write)?;
    }
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|s| s == "fpart")
            && !path.file_stem().and_then(|s| s.to_str()).is_some_and(|id| pack.contains_key(id))
        {
            return Err(format!("Unexpected uncurated part {}", path.display()));
        }
    }
    let sail = open_part(&repo.join("templates/tidepool/Parts/sail.fpart"))?;
    pack.insert("tidepool-sail".to_owned(), sail);

    let bytes = serde_json::to_vec(&pack).map_err(|e| e.to_string())?;
    publish(&repo.join("crates/ferracotta/assets/parts.json"), &bytes, write)?;
    println!("Verified {} curated sample parts in crates/ferracotta/assets/parts.json.", pack.len());
    Ok(())
}
