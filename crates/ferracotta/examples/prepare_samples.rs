//! Rebuild the bundled display cards and standalone recipes from the public examples.
//! Run from the checkout with cargo run -p ferracotta --example prepare_samples -- --write
use bevy_ferracotta::editor::{creature_parts, decode_card, encode_card, open_blueprint};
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
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let write = std::env::args().nth(1).as_deref() == Some("--write");
    let root = Path::new("examples/creatures");
    let target = Path::new("crates/ferracotta/assets/creatures");
    let mut files = BTreeSet::new();
    for name in ["Pip", "Bramble", "Ochre", "Forest"] {
        let file = format!("{name}.png");
        let mut bp = open_blueprint(&root.join(&file))?;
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
        println!("{name}: {} recipes, {} bytes", parts.len(), bytes.len());
        publish(&target.join(file), &bytes, write)?;
        for item in parts {
            let stem = item.name.to_lowercase().replace(' ', "-");
            if !stem.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') || !files.insert(stem.clone()) {
                return Err(format!("Expected a unique part name for {stem}"));
            }
            let bytes = serde_json::to_vec(&item).map_err(|e| e.to_string())?;
            publish(&root.join("Parts").join(format!("{stem}.fpart")), &bytes, write)?;
        }
    }
    // Cargo packages cannot include files outside the crate. Collect the
    // template's standalone parts into one deterministic, portable pack.
    let mut extra = BTreeMap::new();
    for entry in fs::read_dir("templates/tidepool/Parts").map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_none_or(|e| e != "fpart") {
            continue;
        }
        let stem = path.file_stem().unwrap().to_str().ok_or("Expected UTF-8 part name")?;
        let item = bevy_ferracotta::editor::open_part(&path)?;
        extra.insert(format!("tidepool-{stem}"), item);
    }
    let bytes = serde_json::to_vec(&extra).map_err(|e| e.to_string())?;
    publish(Path::new("crates/ferracotta/assets/parts.json"), &bytes, write)?;
    println!("Verified {} reusable parts and {} template parts.", files.len(), extra.len());
    Ok(())
}
