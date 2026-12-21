//! Shared Studio coat presets and seeded variations.
use crate::*;
type Rgb = [u8; 3];
type Colors = [Rgb; 4];

pub struct CoatTheme {
    pub label: &'static str,
    pub coat: CoatAppearance,
}

pub const COAT_THEMES: [CoatTheme; 10] = [
    CoatTheme {
        label: "Amber Fox",
        coat: CoatAppearance {
            primary_rgb: [212, 118, 48],
            secondary_rgb: [64, 34, 24],
            accent_rgb: [250, 246, 238],
            iris_rgb: [44, 194, 196],
            surface: SurfaceTexture::Fur,
            pattern: CoatPattern::BellyFade,
            marking_density: 0.48,
            fur_fluff: 0.76,
            belly_patch: 0.88,
        },
    },
    CoatTheme {
        label: "Panda Kin",
        coat: CoatAppearance {
            primary_rgb: [240, 236, 228],
            secondary_rgb: [34, 32, 38],
            accent_rgb: [252, 250, 246],
            iris_rgb: [228, 168, 42],
            surface: SurfaceTexture::Fur,
            pattern: CoatPattern::Mask,
            marking_density: 0.78,
            fur_fluff: 0.86,
            belly_patch: 0.90,
        },
    },
    CoatTheme {
        label: "Woolly Cloud",
        coat: CoatAppearance {
            primary_rgb: [232, 236, 242],
            secondary_rgb: [96, 112, 138],
            accent_rgb: [252, 252, 255],
            iris_rgb: [64, 196, 248],
            surface: SurfaceTexture::Woolly,
            pattern: CoatPattern::Saddle,
            marking_density: 0.45,
            fur_fluff: 0.92,
            belly_patch: 0.85,
        },
    },
    CoatTheme {
        label: "Jungle Viper",
        coat: CoatAppearance {
            primary_rgb: [52, 164, 96],
            secondary_rgb: [20, 56, 46],
            accent_rgb: [244, 242, 214],
            iris_rgb: [244, 152, 32],
            surface: SurfaceTexture::Scales,
            pattern: CoatPattern::Spotted,
            marking_density: 0.65,
            fur_fluff: 0.0,
            belly_patch: 0.78,
        },
    },
    CoatTheme {
        label: "Slime Ooze",
        coat: CoatAppearance {
            primary_rgb: [64, 214, 168],
            secondary_rgb: [26, 112, 128],
            accent_rgb: [228, 252, 238],
            iris_rgb: [252, 216, 62],
            surface: SurfaceTexture::Slime,
            pattern: CoatPattern::Dappled,
            marking_density: 0.55,
            fur_fluff: 0.0,
            belly_patch: 0.55,
        },
    },
    CoatTheme {
        label: "Ember Beetle",
        coat: CoatAppearance {
            primary_rgb: [192, 48, 44],
            secondary_rgb: [34, 22, 48],
            accent_rgb: [248, 226, 182],
            iris_rgb: [74, 232, 196],
            surface: SurfaceTexture::Chitin,
            pattern: CoatPattern::Banded,
            marking_density: 0.58,
            fur_fluff: 0.0,
            belly_patch: 0.45,
        },
    },
    CoatTheme {
        label: "Reef Frog",
        coat: CoatAppearance {
            primary_rgb: [46, 148, 216],
            secondary_rgb: [22, 42, 92],
            accent_rgb: [248, 244, 228],
            iris_rgb: [244, 92, 68],
            surface: SurfaceTexture::SmoothSkin,
            pattern: CoatPattern::Dappled,
            marking_density: 0.66,
            fur_fluff: 0.0,
            belly_patch: 0.82,
        },
    },
    CoatTheme {
        label: "Orchid Owl",
        coat: CoatAppearance {
            primary_rgb: [152, 94, 188],
            secondary_rgb: [46, 28, 72],
            accent_rgb: [248, 242, 250],
            iris_rgb: [246, 206, 56],
            surface: SurfaceTexture::Feathery,
            pattern: CoatPattern::Striped,
            marking_density: 0.56,
            fur_fluff: 0.72,
            belly_patch: 0.86,
        },
    },
    CoatTheme {
        label: "Forest Bark",
        coat: CoatAppearance {
            primary_rgb: [118, 92, 64],
            secondary_rgb: [56, 78, 44],
            accent_rgb: [218, 226, 178],
            iris_rgb: [238, 186, 48],
            surface: SurfaceTexture::Bark,
            pattern: CoatPattern::Striped,
            marking_density: 0.62,
            fur_fluff: 0.0,
            belly_patch: 0.40,
        },
    },
    CoatTheme {
        label: "Crystal Golem",
        coat: CoatAppearance {
            primary_rgb: [104, 176, 238],
            secondary_rgb: [68, 54, 152],
            accent_rgb: [238, 248, 255],
            iris_rgb: [248, 114, 186],
            surface: SurfaceTexture::Crystal,
            pattern: CoatPattern::Saddle,
            marking_density: 0.55,
            fur_fluff: 0.0,
            belly_patch: 0.50,
        },
    },
];

pub fn colors(c: &CoatAppearance) -> Colors {
    [c.primary_rgb, c.secondary_rgb, c.accent_rgb, c.iris_rgb]
}
pub fn set_colors(coat: &mut CoatAppearance, picked: Colors, locks: [bool; 4]) {
    let targets = [&mut coat.primary_rgb, &mut coat.secondary_rgb, &mut coat.accent_rgb, &mut coat.iris_rgb];
    for ((target, color), locked) in targets.into_iter().zip(picked).zip(locks) {
        if !locked {
            *target = color;
        }
    }
}
/// Apply a coat preset, preserving locked colors.
pub fn apply_theme(bp: &mut CreatureBlueprint, theme: &CoatTheme) {
    let mut coat = theme.coat;
    set_colors(&mut coat, colors(&bp.coat), bp.design.style.locks.map(|v| !v));
    bp.coat = coat;
}

/// Roll a sibling from the original anatomy and current color locks.
pub fn vary(original: &CreatureBlueprint, current: &CreatureBlueprint, seed: u64) -> CreatureBlueprint {
    let mut rng = math::SplitMix64::new(seed);
    let mut next = reshape(original, &mut rng);
    recolor(&mut next.coat, current.coat.primary_rgb, &mut rng);
    let picked = colors(&next.coat);
    next.coat = current.coat;
    set_colors(&mut next.coat, picked, current.design.style.locks);
    next
}

fn recolor(coat: &mut CoatAppearance, previous: [u8; 3], rng: &mut math::SplitMix64) {
    // Borrow coordinated pigments, retaining the author's material, markings and part overrides.
    let start = rng.next_u64() as usize % COAT_THEMES.len();
    let weight = 0.72 + 0.26 * rng.next_f32();
    let tint =
        |a: [u8; 3], b: [u8; 3]| std::array::from_fn(|i| math::lerp(a[i] as f32, b[i] as f32, weight).round() as u8);
    for i in 0..COAT_THEMES.len() {
        let palette = COAT_THEMES[(start + i) % COAT_THEMES.len()].coat;
        let primary = tint(coat.primary_rgb, palette.primary_rgb);
        if math::distance(primary.map(f32::from), previous.map(f32::from)) < 55.0 {
            continue;
        }
        coat.primary_rgb = primary;
        coat.secondary_rgb = tint(coat.secondary_rgb, palette.secondary_rgb);
        coat.accent_rgb = tint(coat.accent_rgb, palette.accent_rgb);
        coat.iris_rgb = tint(coat.iris_rgb, palette.iris_rgb);
        break;
    }
}

fn reshape(base: &CreatureBlueprint, rng: &mut math::SplitMix64) -> CreatureBlueprint {
    // Fitted meshes, welded selections and body-space brush strokes depend on exact geometry.
    if !matches!(base.core, BodyCore::SdfSpine { .. })
        || base.design.source.is_some()
        || !base.design.regions.is_empty()
        || base.design.stamp_count() > 0
        || base.attachments.iter().any(|a| a.design.source.is_some())
    {
        return base.clone();
    }
    let reference = landmarks(base);
    let build = rng.next_signed();
    let taper = rng.next_signed();
    let reach = rng.next_signed();
    let ears = rng.next_signed();
    let tail = rng.next_signed();
    for strength in [1.0, 0.5, 0.25] {
        let mut next = base.clone();
        let BodyCore::SdfSpine { nodes, .. } = &mut next.core else { unreachable!() };
        // One smooth profile from base to tip. Keep every segment, stretch ratio and roll.
        let intervals = (nodes.len() - 1) as f32;
        let origin = nodes[0].position;
        for (i, node) in nodes.iter_mut().enumerate() {
            let u = i as f32 / intervals;
            node.radius *= 1.0 + strength * (0.09 * build + 0.06 * taper * (2.0 * u - 1.0));
            node.position = math::lerp3(origin, node.position, 1.0 - strength * 0.085 * build);
        }
        for part in &mut next.attachments {
            // A shared isotropic factor keeps paired limbs and their joint chains in proportion.
            let change = match part.role {
                PartRole::LocomotionLimb | PartRole::ManipulatorLimb => 0.09 * reach - 0.05 * build,
                PartRole::HearingOrgan | PartRole::WingOrFin => 0.19 * ears,
                PartRole::Tail => 0.18 * tail,
                _ => continue,
            };
            part.scale = math::scale(part.scale, 1.0 + strength * change);
        }
        if next.validate().is_ok() && fits(&reference, &landmarks(&next)) {
            return next;
        }
    }
    base.clone()
}

struct Landmark {
    position: [f32; 3],
    normal: [f32; 3],
    clearance: f32,
}

// A valid anchor can still jump to another surface when two spine volumes blend.
// Check the actual sockets and solved tips, including both sides of mirrored parts.
fn landmarks(bp: &CreatureBlueprint) -> Vec<Landmark> {
    let pose = solve_creature_pose(bp, AnimationActivity::Idle, 0., 0., 0.);
    let sdf = SpineSdf::from_blueprint(bp);
    let body = SpineSdf::from_blueprint_spine_only(bp);
    let mut points = Vec::new();
    for part in &bp.attachments {
        for p in resolve_attachment_points(bp, &sdf, &pose, part) {
            points.push(Landmark { position: p.position, normal: p.normal, clearance: body.eval(p.position) });
        }
    }
    for limb in &pose.limbs {
        if let Some(&position) = limb.joints.last() {
            points.push(Landmark { position, normal: [0., 1., 0.], clearance: body.eval(position) });
        }
    }
    points
}

fn fits(before: &[Landmark], after: &[Landmark]) -> bool {
    before.len() == after.len()
        && before.iter().zip(after).enumerate().all(|(i, (a, b))| {
            math::dot(a.normal, b.normal) >= 0.94
                && b.clearance >= a.clearance.min(0.) - 0.015
                && math::distance(a.position, b.position) <= 0.16
                && (0..i).all(|j| {
                    let old = math::sub(a.position, before[j].position);
                    let new = math::sub(b.position, after[j].position);
                    // Preserve separation along the original axis, so pairs cannot swap sides.
                    math::dot(old, new) >= 0.8 * math::dot(old, old)
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_crowded_reversed_and_buried_landmarks() {
        let point = |x| Landmark { position: [x, 0., 0.], normal: [0., 0., 1.], clearance: 0.01 };
        let original = [point(-0.05), point(0.05)];
        assert!(fits(&original, &[point(-0.06), point(0.06)]));
        assert!(!fits(&original, &[point(-0.01), point(0.01)]));
        assert!(!fits(&original, &[point(0.05), point(-0.05)]));
        assert!(!fits(&original, &[point(-0.05), Landmark { clearance: -0.05, ..point(0.05) }]));
        assert!(!fits(&original, &[point(-0.05), Landmark { normal: [0., 0., -1.], ..point(0.05) }]));
    }
}
