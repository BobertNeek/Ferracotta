//! Rebuild the bundled display cards and curated reusable part pack from the public examples.
//! Run from the checkout with:
//!   cargo run --locked --release -p ferracotta --example prepare_samples -- --write
use bevy_ferracotta::editor::{creature_parts, decode_card, encode_card, open_blueprint, open_part};
use ferracotta_core::{PartBlueprint, PartCategory, PartTag, SocketAlignment, SourceMesh, SymmetryMode};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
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

fn build_forest_parts(bp: &ferracotta_core::CreatureBlueprint) -> Result<(PartBlueprint, PartBlueprint), String> {
    let src = bp.design.source.as_ref().ok_or("Forest card is missing its source mesh")?;
    // Gather the head, crown, mantle and muzzle regions from Forest.png (read-only).
    let mut all_tris = Vec::new();
    for name in ["region-0-forestmask", "region-1-forestcrown", "region-2-forestmantle", "region-4-forestmuzzle"] {
        let r = bp.design.regions.iter().find(|r| r.part_id == name).ok_or_else(|| format!("Missing {name}"))?;
        let start = r.first as usize;
        let end = start.checked_add(r.count as usize).ok_or("Region range overflow")?;
        let slice = src.triangles.get(start..end).ok_or("Region range out of bounds")?;
        all_tris.extend_from_slice(slice);
    }

    // Weld vertices rounded to 1e-4 solely to detect connected components across region seams.
    let mut pos_map: HashMap<[i32; 3], usize> = HashMap::new();
    let mut vert_to_weld: HashMap<u32, usize> = HashMap::new();
    for &[a, b, c] in &all_tris {
        for v in [a, b, c] {
            if let std::collections::hash_map::Entry::Vacant(e) = vert_to_weld.entry(v) {
                let p = src.vertices[v as usize];
                let key = [
                    (p[0] * 10_000.0).round() as i32,
                    (p[1] * 10_000.0).round() as i32,
                    (p[2] * 10_000.0).round() as i32,
                ];
                let next = pos_map.len();
                let w = *pos_map.entry(key).or_insert(next);
                e.insert(w);
            }
        }
    }
    let mut parent: Vec<usize> = (0..pos_map.len()).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for &[a, b, c] in &all_tris {
        let ra = find(&mut parent, vert_to_weld[&a]);
        let rb = find(&mut parent, vert_to_weld[&b]);
        let rc = find(&mut parent, vert_to_weld[&c]);
        if ra != rb {
            parent[rb] = ra;
        }
        if ra != rc {
            parent[rc] = ra;
        }
    }
    let mut comps: BTreeMap<usize, Vec<[u32; 3]>> = BTreeMap::new();
    for &t in &all_tris {
        let r = find(&mut parent, vert_to_weld[&t[0]]);
        comps.entry(r).or_default().push(t);
    }

    let extract = |tris: &[[u32; 3]]| -> SourceMesh {
        let mut map: HashMap<u32, u32> = HashMap::new();
        let mut vertices = Vec::new();
        let mut colors = Vec::new();
        let mut triangles = Vec::with_capacity(tris.len());
        for &[a, b, c] in tris {
            let tri = [a, b, c].map(|v| {
                if let Some(&idx) = map.get(&v) {
                    idx
                } else {
                    let idx = vertices.len() as u32;
                    map.insert(v, idx);
                    vertices.push(src.vertices[v as usize]);
                    colors.push(src.colors[v as usize]);
                    idx
                }
            });
            triangles.push(tri);
        }
        let mut m = SourceMesh { vertices, triangles, colors, rest: Vec::new(), contacts: Vec::new() };
        m.fit_contacts();
        m
    };

    let mut head_tris = Vec::new();
    let mut mane_tris = Vec::new();
    for list in comps.into_values() {
        let n = list.len();
        if n >= 400 {
            head_tris.extend(list);
        } else if (60..=400).contains(&n) {
            let mut sum_rg = 0.0f32;
            let mut sum_rb = 0.0f32;
            for &[a, b, c] in &list {
                let col = src.colors[a as usize];
                let _ = (b, c);
                sum_rg += f32::from(col[0]) - f32::from(col[1]);
                sum_rb += f32::from(col[0]) - f32::from(col[2]);
            }
            let avg_rg = sum_rg / n as f32;
            let avg_rb = sum_rb / n as f32;
            if avg_rb > 12.0 && avg_rg <= 25.0 {
                mane_tris.extend(list);
            }
        }
    }
    if head_tris.is_empty() || mane_tris.is_empty() {
        return Err("Failed to separate Forest head and hair/beard locks".into());
    }

    let head_mesh = extract(&head_tris);
    let mane_mesh = extract(&mane_tris);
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
    let mut files = BTreeSet::new();
    let mut extracted = BTreeMap::new();
    let mut forest_bp = None;
    for name in ["Pip", "Bramble", "Ochre", "Forest"] {
        let file = format!("{name}.png");
        let mut bp = open_blueprint(&root.join(&file))?;
        if write && matches!(name, "Pip" | "Bramble") {
            bp.variants = None;
            bp.auto_generate_variants();
            let refreshed = encode_card(&bp)?;
            publish(&root.join(&file), &refreshed, true)?;
        }
        let digest = bp.digest();
        // The portable download retains all five forms. Keep only one
        // form in the executable if developing the others is lossless.
        bp.variants = None;
        let bytes = encode_card(&bp)?;
        let mut roundtrip = decode_card(&bytes)?;
        roundtrip.auto_generate_variants();
        if roundtrip.digest() != digest {
            return Err(format!("{name} needs its authored forms"));
        }
        let parts = creature_parts(&bp)?;
        println!("{name}: {} raw recipes, {} bytes", parts.len(), bytes.len());
        publish(&target.join(file), &bytes, write)?;
        if name == "Forest" {
            forest_bp = Some(bp);
        }
        for item in parts {
            let stem = item.name.to_lowercase().replace(' ', "-");
            if !stem.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') || !files.insert(stem.clone()) {
                return Err(format!("Expected a unique part name for {stem}"));
            }
            extracted.insert(stem, item);
        }
    }

    // Build the curated, socket-aligned reusable part pack bundled into Studio.
    // Excludes procedural catalog duplicates, L/R mirror duplicates, rigid un-rigged
    // limb slices, raw torsos and partial face masks.
    let mut pack = BTreeMap::new();
    let specs = [
        Spec {
            id: "forest-ear",
            stem: "forest-ear-l",
            label: "Tufted Forest ear",
            category: PartCategory::Ears,
            kind: Some("Tufted"),
            paired: true,
            symmetry: SymmetryMode::BilateralX,
            align: SocketAlignment::UprightEar,
            extent: 0.21,
            embed: 0.044,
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
    let sail = open_part(&repo.join("templates/tidepool/Parts/sail.fpart"))?;
    pack.insert("tidepool-sail".to_owned(), sail);

    let bytes = serde_json::to_vec(&pack).map_err(|e| e.to_string())?;
    publish(&repo.join("crates/ferracotta/assets/parts.json"), &bytes, write)?;
    println!("Verified {} curated sample parts in crates/ferracotta/assets/parts.json.", pack.len());
    Ok(())
}
