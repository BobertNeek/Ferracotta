//! Shape the mouth in the same local coordinates as the two sculpted lips.
//! A thin, recessed lining spans the gap as it opens. It shares the jaw
//! draw and its weights work unchanged in Studio, a bound rig and glTF.
use super::{companions, cross, imp, lerp3, normalize_or, smoothstep, sub, BakedMesh};

#[derive(Clone, Copy, Debug)]
pub struct JawHinge {
    pub pivot: [f32; 3],
    pub angle_scale: f32,
}

/// The pad on a short, wide muzzle wraps much farther back than a beak.
pub fn jaw_hinge(id: &str) -> Option<JawHinge> {
    let (z, angle_scale) = match id {
        "mouth-underbite" | "mouth-snout" | "mouth-fangs" | "mouth-grazer" | "mouth-beak" => (0.012, 1.),
        "mouth-lips" => (-0.033, 1.),
        _ if companions::Smile::for_part(id).is_some() => (-0.075, 0.55),
        _ => return None,
    };
    Some(JawHinge { pivot: [0., -0.028, z], angle_scale })
}

// Return a point just inside the crease, plus the overlap into each lip.
// u runs from cheek to cheek. Follow the actual double bow on the soft
// muzzles, where a flat backing either cuts the nose or exposes skin.
fn crease(id: &str, u: f32) -> ([f32; 3], f32) {
    if let Some(shape) = companions::Smile::for_part(id) {
        let [x, y, z] = companions::lips(shape, u * 0.62);
        return ([x, y, z - 0.015], 0.011);
    }
    let edge = u * u;
    match id {
        "mouth-underbite" => ([0.245 * u, imp::line(0.69 * u) - 0.002, 0.132 - 0.079 * edge], 0.017),
        "mouth-lips" => ([0.089 * u, 0.010 * edge, 0.025 - 0.015 * edge], 0.012 - 0.009 * edge),
        "mouth-beak" => ([0.038 * u, -0.019, 0.095 - 0.061 * edge], 0.014),
        "mouth-snout" => ([0.050 * u, -0.027, 0.084 - 0.036 * edge], 0.014),
        "mouth-fangs" => ([0.054 * u, -0.048, 0.106 - 0.054 * edge], 0.018),
        "mouth-grazer" => ([0.058 * u, -0.057, 0.113 - 0.052 * edge], 0.018),
        _ => unreachable!("only hinged mouths have a lining"),
    }
}

pub(super) fn line_jaw(mesh: &mut BakedMesh, id: &str) {
    // Fade jaw motion into the cheeks. The lips stay joined at the corners
    // even at the widest phase of a call. Keep teeth and tongue rigid.
    let corner = match id {
        "mouth-lips" => Some((0.044, 0.089)),
        "mouth-underbite" => Some((0.185, 0.25)),
        _ if companions::Smile::for_part(id).is_some() => Some((0.076, 0.154)),
        _ => None,
    };
    let fixed = |x: f32| corner.map_or(0., |(inner, outer)| smoothstep(inner, outer, x.abs()));
    if corner.is_some() {
        for (i, p) in mesh.positions.iter().enumerate() {
            let w = fixed(p[0]);
            mesh.joint_indices[i] = [0, 1, 0, 0];
            mesh.joint_weights[i] = [1. - w, w, 0., 0.];
        }
    }

    // Where the soft pads meet, tint the floor of the recess like the tip
    // of the tongue. Its arch disappears behind the lower lip as it shuts.
    let soft = id == "mouth-underbite" || companions::Smile::for_part(id).is_some();
    const ROWS: usize = 11;
    const COLS: usize = 33;
    let start = mesh.positions.len();
    for row in 0..ROWS {
        let t = row as f32 / (ROWS - 1) as f32;
        for col in 0..COLS {
            let u = 2. * col as f32 / (COLS - 1) as f32 - 1.;
            let ([x, y, z], overlap) = crease(id, u);
            let arch = 4. * t * (1. - t);
            let hollow = arch * (1. - u * u);
            // Round the exposed side of a long snout back into the gap.
            // The upper and lower edges still end inside their own pads.
            let tuck = if corner.is_none() { arch * u * u } else { 0. };
            let jaw = t * (1. - fixed(x));
            let throat = lerp3([0.22, 0.054, 0.065], [0.043, 0.009, 0.021], hollow.sqrt());
            let tongue =
                if soft { smoothstep(0.62, 0.78, t - 1.65 * u * u) * (1. - smoothstep(0.9, 1., t)) } else { 0. };
            let [r, g, b] = lerp3(throat, [0.64, 0.17, 0.21], tongue);
            mesh.positions.push([
                x * (1. - 0.14 * tuck),
                y + (1. - 2. * t) * overlap,
                z + overlap * (tongue * 0.3 - 0.65 * hollow + 0.82 * tuck),
            ]);
            mesh.colors.push([r, g, b, 1.]);
            mesh.uvs.push([(u + 1.) * 0.5, -1.]);
            mesh.joint_indices.push([0, 1, 0, 0]);
            mesh.joint_weights.push([jaw, 1. - jaw, 0., 0.]);
        }
    }
    for row in 0..ROWS {
        for col in 0..COLS {
            let at = |r: usize, c: usize| mesh.positions[start + r * COLS + c];
            let dx = sub(at(row, (col + 1).min(COLS - 1)), at(row, col.saturating_sub(1)));
            let down = sub(at((row + 1).min(ROWS - 1), col), at(row.saturating_sub(1), col));
            mesh.normals.push(normalize_or(cross(down, dx), [0., 0., 1.]));
            if row + 1 < ROWS && col + 1 < COLS {
                let a = (start + row * COLS + col) as u32;
                let b = a + COLS as u32;
                mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }
    mesh.recompute_bounds();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesher::bake_jaw, CoatAppearance, PartCatalog, PartRole};

    #[test]
    fn every_hinged_mouth_has_a_dark_lining_anchored_at_both_lips() {
        let coat = CoatAppearance {
            primary_rgb: [255; 3],
            secondary_rgb: [255; 3],
            accent_rgb: [255; 3],
            ..Default::default()
        };
        let mut count = 0;
        for desc in PartCatalog::starter_library().iter().filter(|d| d.default_role == PartRole::Mouth) {
            let id = &desc.id;
            let mesh = bake_jaw(id, &coat);
            assert_eq!(mesh.is_some(), jaw_hinge(id).is_some(), "{id}");
            let Some(m) = mesh else { continue };
            count += 1;
            let mut rows = [false; 3];
            for (i, joints) in m.joint_indices.iter().enumerate() {
                if joints[1] != 1 || m.uvs[i][1] != -1. || m.positions[i][0].abs() > 1e-5 {
                    continue;
                }
                let [lower, upper, _, _] = m.joint_weights[i];
                assert!((lower + upper - 1.).abs() < 1e-5);
                if m.colors[i][0] > 0.24 {
                    continue;
                }
                if upper == 1. {
                    rows[0] = true;
                } else if lower == 1. {
                    rows[2] = true;
                } else if (lower - 0.5).abs() < 1e-5 && m.colors[i][0] < 0.05 && m.normals[i][2] > 0. {
                    rows[1] = true;
                }
            }
            assert_eq!(rows, [true; 3], "{id}");
        }
        assert_eq!(count, 9);
    }
}
