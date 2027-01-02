//! Paint controls and portable edits. Brush preferences stay with the editor.
use super::*;
pub(super) type Rgb = [u8; 3];
type Colors = [Rgb; 4];

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub(super) enum Page {
    #[default]
    Colors,
    Materials,
    Patterns,
    Brushes,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Knob {
    Size,
    Depth,
    Gloss,
    Roughness,
    Weather,
    Spacing,
    Width,
    Direction,
    Hardness,
    Flow,
    Opacity,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Action {
    Page(Page),
    Book(isize),
    Hex,
    Lock(usize),
    Save,
    Recall(usize),
    Harmony,
    Anatomy,
    Daylight,
    Layer(usize),
    Visible(usize),
    Move(isize),
    Adjust(Knob, i8),
    Reset,
    Material(SurfaceTexture),
    Gradient,
    Swap,
    Erase,
    Airbrush,
}
pub(super) struct Kit {
    pub page: Page,
    pub layer: usize,
    pub offset: usize,
    pub hardness: u8,
    pub opacity: u8,
    pub flow: u8,
    pub gradient: bool,
    pub end: Rgb,
    pub recent: Vec<Rgb>,
    pub saved: Vec<Colors>,
    pub hex: Option<entry::TextEntry>,
}
impl Default for Kit {
    fn default() -> Self {
        Self {
            page: default(),
            layer: 0,
            offset: 0,
            hardness: 35,
            opacity: 100,
            flow: 35,
            gradient: false,
            end: [59, 37, 82],
            recent: vec![],
            saved: vec![],
            hex: None,
        }
    }
}
impl Kit {
    pub fn remember(&mut self, rgb: Rgb) {
        self.recent.retain(|v| *v != rgb);
        self.recent.insert(0, rgb);
        self.recent.truncate(5);
    }
    pub fn load(&mut self, path: &std::path::Path) {
        self.saved = read_book(path).unwrap_or_default();
    }
}
const MAX_PALETTE_BYTES: u64 = 1024 * 1024;
const MAX_SAVED_PALETTES: usize = 256;

pub(super) fn read_book(path: &std::path::Path) -> Result<Vec<Colors>, String> {
    use std::io::Read;
    let file = path.with_file_name("paint-palettes.json");
    let opened = match std::fs::File::open(&file) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e.to_string()),
    };
    if !opened.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Palette book is not a regular file".into());
    }
    let mut bytes = Vec::new();
    opened.take(MAX_PALETTE_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_PALETTE_BYTES {
        return Err("Palette book exceeds 1 MiB".into());
    }
    let mut book: Vec<Colors> = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    book.truncate(MAX_SAVED_PALETTES);
    Ok(book)
}
pub(super) fn save(path: &std::path::Path, colors: Colors) -> Result<Vec<Colors>, String> {
    let mut book = read_book(path)?;
    book.retain(|item| *item != colors);
    book.insert(0, colors);
    book.truncate(MAX_SAVED_PALETTES);
    let file = path.with_file_name("paint-palettes.json");
    if let Some(dir) = file.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    files::persist(&file, &serde_json::to_vec(&book).map_err(|e| e.to_string())?)?;
    Ok(book)
}
pub(super) use ferracotta_core::variation::{colors, set_colors};
pub(super) fn parse(text: &str) -> Option<Rgb> {
    let value = text.trim().trim_start_matches('#');
    if value.len() != 6 || !value.bytes().all(|v| v.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(value, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}
fn step(value: &mut u8, dir: i8) {
    *value = (*value as i16 + dir as i16 * 5).clamp(0, 100) as u8;
}

pub(super) fn apply(
    action: Action,
    state: &mut StudioState,
    history: &mut StudioHistory,
    bp: &mut CreatureBlueprintComponent,
) {
    use Action::*;
    use Knob::*;
    let target = paint_target(state, &bp.blueprint);
    let t = &mut state.tools;
    let kit = &mut t.kit;
    kit.hex = None;
    match action {
        Page(page) => {
            kit.page = page;
            t.picker = false;
            if page == self::Page::Patterns || page == self::Page::Materials {
                t.brush = None;
                kit.gradient = false;
                if page == self::Page::Patterns {
                    t.part_paint = false;
                }
            } else if page == self::Page::Brushes {
                t.part_paint = false;
                t.brush.get_or_insert(BrushKind::Color);
            }
            return;
        }
        Daylight => {
            t.light = if t.light == 3 { 0 } else { 3 };
            return;
        }
        Hex => {
            if let Some([r, g, b]) = target {
                kit.hex = Some(entry::TextEntry::selected((), format!("{r:02X}{g:02X}{b:02X}")));
            } else {
                t.notice = Some("Choose a part first".into());
            }
            return;
        }
        Save => {
            if t.shelf.game.is_some() {
                return;
            }
            match save(&state.save_path, colors(&bp.blueprint.coat)) {
                Ok(book) => {
                    kit.saved = book;
                    kit.offset = 0;
                    t.notice = Some("Saved four coat colors".into());
                }
                Err(e) => t.notice = Some(format!("Could not save palette • {e}")),
            }
            return;
        }
        Book(d) => {
            kit.offset = kit.offset.saturating_add_signed(d).min(kit.saved.len().saturating_sub(1) / 3);
            return;
        }
        Layer(i) => {
            kit.layer = i;
            return;
        }
        Adjust(Hardness, d) => {
            step(&mut kit.hardness, d);
            return;
        }
        Adjust(Flow, d) => {
            step(&mut kit.flow, d);
            return;
        }
        Adjust(Opacity, d) => {
            step(&mut kit.opacity, d);
            return;
        }
        Swap => {
            std::mem::swap(&mut t.paint, &mut kit.end);
            return;
        }
        Gradient | Airbrush | Material(_) | Erase => {
            t.part_paint = false;
            t.dropper = false;
            kit.gradient = action == Gradient;
            kit.page = self::Page::Brushes;
            t.brush = Some(match action {
                Gradient | Airbrush => BrushKind::Airbrush(kit.hardness),
                Material(m) => BrushKind::Material(m, kit.hardness),
                _ => BrushKind::Erase(kit.hardness),
            });
            return;
        }
        _ => {}
    }
    let before = bp.blueprint.clone();
    let doc = &mut bp.blueprint;
    let style = &mut doc.design.style;
    let coat = &mut doc.coat;
    let surface = if t.part_paint {
        doc.attachments
            .iter()
            .find(|a| Some(a.id) == state.selected_attachment)
            .and_then(|a| a.design.surface)
            .unwrap_or(coat.surface)
    } else {
        coat.surface
    };
    let f = &mut style.finishes[surface as usize];
    match action {
        Lock(i) => style.locks[i] = !style.locks[i],
        Visible(i) => style.hidden[i] = !style.hidden[i],
        Move(d) => {
            if let Some(i) = style.order.iter().position(|&v| v as usize == kit.layer) {
                style.order.swap(i, i.saturating_add_signed(d).min(3));
            }
        }
        Reset => *f = default(),
        Adjust(k, d) => {
            let value = match k {
                Size => &mut f.size,
                Depth => &mut f.depth,
                Gloss => &mut f.gloss,
                Roughness => &mut f.roughness,
                Weather => &mut f.weathering,
                Spacing => &mut style.spacing,
                Width => &mut style.width,
                Direction => &mut style.direction,
                _ => return,
            };
            let limit = if k == Direction { 12 } else { 8 };
            *value = (*value + d).clamp(-limit, limit);
        }
        Anatomy => {
            anatomy(coat);
        }
        Harmony | Recall(_) => {
            let picked = if let Recall(i) = action {
                let Some(&rgb) = kit.saved.get(i) else {
                    return;
                };
                rgb
            } else {
                harmonized(coat)
            };
            set_colors(coat, picked, style.locks);
        }
        _ => return,
    }
    if *doc != before {
        history.push(before);
        bp.mark_dirty();
    }
}

/// Studio's four complementary colors, before applying channel locks.
pub fn harmonized(coat: &CoatAppearance) -> [[u8; 3]; 4] {
    let [r, g, b] = coat.primary_rgb;
    let hsv = Hsva::from(Color::srgb_u8(r, g, b));
    let color = |angle: f32, s: f32, v: f32| {
        let c = Srgba::from(Color::hsv((hsv.hue + angle).rem_euclid(360.), s, v));
        [c.red, c.green, c.blue].map(|v| (v * 255.).round() as u8)
    };
    [coat.primary_rgb, color(-22., 0.62, hsv.value * 0.48), color(32., 0.26, 0.99), color(180., 0.82, 0.94)]
}

/// Apply the Anatomy pattern preset.
pub fn anatomy(coat: &mut CoatAppearance) {
    coat.pattern = CoatPattern::Mask;
    coat.marking_density = 0.8;
    coat.belly_patch = 0.74;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_book_bounds_file_size_type_and_entry_count() {
        let dir = blender::Temp::new().unwrap();
        let base = dir.0.join("creature.json");
        let book = dir.0.join("paint-palettes.json");

        // Reject oversized palette books instead of allocating unbounded RAM.
        std::fs::write(&book, vec![b' '; MAX_PALETTE_BYTES as usize + 16]).unwrap();
        assert!(read_book(&base).is_err());
        std::fs::remove_file(&book).unwrap();

        // Reject directories masquerading as paint-palettes.json.
        std::fs::create_dir(&book).unwrap();
        assert!(read_book(&base).is_err());
        std::fs::remove_dir(&book).unwrap();

        // Cap saved palette count to MAX_SAVED_PALETTES.
        let oversized: Vec<Colors> = (0..MAX_SAVED_PALETTES + 20)
            .map(|i| [[(i & 255) as u8, ((i >> 8) & 255) as u8, 1], [0; 3], [0; 3], [0; 3]])
            .collect();
        std::fs::write(&book, serde_json::to_vec(&oversized).unwrap()).unwrap();
        let saved = save(&base, [[255, 1, 2], [3, 4, 5], [6, 7, 8], [9, 10, 11]]).unwrap();
        assert_eq!(saved.len(), MAX_SAVED_PALETTES);
        assert_eq!(saved[0][0], [255, 1, 2]);
    }
}
