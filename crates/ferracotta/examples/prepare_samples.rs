//! Rebuild the bundled display cards and curated reusable part pack from the public examples.
//! Run from the checkout with:
//!   cargo run --locked --release -p ferracotta --example prepare_samples -- --write
use bevy_ferracotta::editor::{creature_parts, decode_card, encode_card, open_blueprint, open_part};
use ferracotta_core::{PartBlueprint, PartCategory, PartTag, SocketAlignment, SymmetryMode};
use std::{
    collections::{BTreeMap, BTreeSet},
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
    let sail = open_part(&repo.join("templates/tidepool/Parts/sail.fpart"))?;
    pack.insert("tidepool-sail".to_owned(), sail);

    let bytes = serde_json::to_vec(&pack).map_err(|e| e.to_string())?;
    publish(&repo.join("crates/ferracotta/assets/parts.json"), &bytes, write)?;
    println!("Verified {} curated sample parts in crates/ferracotta/assets/parts.json.", pack.len());
    Ok(())
}
