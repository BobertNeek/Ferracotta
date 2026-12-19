//! Sculpted procedural full heads in local attachment space.
//!
//! `+Z` points forward out of the neck/front socket, `+Y` is up, and `[0, 0, 0]`
//! sits inside the rear base of the skull so heads seat cleanly on any spine tip.

use super::*;

type V3 = [f32; 3];

fn smooth(a: f32, b: f32, value: f32) -> f32 {
    let t = ((value - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Build a closed, smoothly deformed ovoid shell using analytic finite-difference normals
/// so every triangle is guaranteed outward-wound and non-degenerate.
fn sculpted_shell(rings: usize, sectors: usize, shape: impl Fn(f32, f32, f32) -> (V3, V3)) -> BakedMesh {
    let mut m = BakedMesh::empty();
    let sample = |u: f32, v: f32| -> (V3, V3) {
        let phi = v * PI; // 0 (north +Y) .. PI (south -Y)
        let theta = u * TAU;
        let sp = phi.sin();
        let cp = phi.cos();
        let sx = sp * theta.sin();
        let sy = cp;
        let sz = sp * theta.cos();
        shape(sx, sy, sz)
    };

    // Keep polar caps slightly inset so tangents never collapse to zero.
    let v_at = |r: usize| -> f32 {
        let t = r as f32 / rings as f32;
        0.025 + t * 0.95
    };

    let cols = sectors + 1;
    for r in 0..=rings {
        let v = v_at(r);
        let dv = 0.002;
        let v_lo = (v - dv).max(0.002);
        let v_hi = (v + dv).min(0.998);
        for c in 0..=sectors {
            let u = c as f32 / sectors as f32;
            let du = 0.002;
            let (p, col) = sample(u, v);
            let (pu1, _) = sample(u + du, v);
            let (pu0, _) = sample(u - du, v);
            let (pv1, _) = sample(u, v_hi);
            let (pv0, _) = sample(u, v_lo);
            let tu = sub(pu1, pu0);
            let tv = sub(pv1, pv0);
            // phi goes from +Y to -Y and theta goes +Z -> +X, so tv x tu points outward.
            let n = normalize_or(cross(tv, tu), normalize_or(p, [0.0, 0.0, 1.0]));
            m.positions.push(p);
            m.normals.push(n);
            m.colors.push([col[0], col[1], col[2], 1.0]);
            m.uvs.push([u, v]);
            m.joint_indices.push([0; 4]);
            m.joint_weights.push([1.0, 0.0, 0.0, 0.0]);
        }
    }

    for r in 0..rings {
        for c in 0..sectors {
            let a = (r * cols + c) as u32;
            let b = a + 1;
            let d = ((r + 1) * cols + c) as u32;
            let e = d + 1;
            m.indices.extend([a, d, b, b, d, e]);
        }
    }

    // Close top (+Y) and bottom (-Y) pole fans cleanly with consistent outward winding.
    let (top_p, top_c) = shape(0.0, 1.0, 0.0);
    let top_idx = m.positions.len() as u32;
    m.positions.push(top_p);
    m.normals.push([0.0, 1.0, 0.0]);
    m.colors.push([top_c[0], top_c[1], top_c[2], 1.0]);
    m.uvs.push([0.5, 0.0]);
    m.joint_indices.push([0; 4]);
    m.joint_weights.push([1.0, 0.0, 0.0, 0.0]);
    for c in 0..sectors {
        let a = c as u32;
        let b = a + 1;
        m.indices.extend([top_idx, a, b]);
    }

    let (bot_p, bot_c) = shape(0.0, -1.0, 0.0);
    let bot_idx = m.positions.len() as u32;
    m.positions.push(bot_p);
    m.normals.push([0.0, -1.0, 0.0]);
    m.colors.push([bot_c[0], bot_c[1], bot_c[2], 1.0]);
    m.uvs.push([0.5, 1.0]);
    m.joint_indices.push([0; 4]);
    m.joint_weights.push([1.0, 0.0, 0.0, 0.0]);
    let last_row = (rings * cols) as u32;
    for c in 0..sectors {
        let a = last_row + c as u32;
        let b = a + 1;
        m.indices.extend([bot_idx, b, a]);
    }

    // Recompute smooth vertex normals directly from face normals so every triangle
    // agrees strictly with its vertex normals (including after mirroring).
    let mut accum = vec![[0.0f32; 3]; m.positions.len()];
    for tri in m.indices.as_chunks::<3>().0 {
        let [ia, ib, ic] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let fnrm = cross(sub(m.positions[ib], m.positions[ia]), sub(m.positions[ic], m.positions[ia]));
        for &idx in &[ia, ib, ic] {
            accum[idx] = add(accum[idx], fnrm);
        }
    }
    for (n, acc) in m.normals.iter_mut().zip(accum) {
        *n = normalize_or(acc, *n);
    }
    m.recompute_bounds();
    m
}

pub(super) fn bake_head(id: &str, coat: &CoatAppearance) -> Option<BakedMesh> {
    let primary = rgb_u8_to_srgb_f32(coat.primary_rgb);
    let secondary = rgb_u8_to_srgb_f32(coat.secondary_rgb);
    let accent = rgb_u8_to_srgb_f32(coat.accent_rgb);
    let dark = lerp3(secondary, [0.08, 0.06, 0.06], 0.65);

    let mesh = match id {
        "head-fox" => {
            // Tapered vulpine head: full cranium, flared cheek ruffs, sleek forward snout.
            let mut m = sculpted_shell(24, 32, |nx, ny, nz| {
                let front = smooth(0.05, 0.92, nz);
                let cheek = smooth(-0.25, 0.30, nz)
                    * (1.0 - smooth(0.32, 0.78, nz))
                    * smooth(-0.55, 0.05, ny)
                    * (1.0 - smooth(0.15, 0.65, ny))
                    * smooth(0.25, 0.85, nx.abs());
                let brow = smooth(0.25, 0.72, ny) * smooth(0.15, 0.65, nz);

                let sx = lerp(0.185, 0.082, front) + 0.048 * cheek;
                let sy = lerp(0.168, 0.072, front) + 0.014 * brow;
                let sz = if nz >= 0.0 { 0.255 + 0.055 * front } else { 0.145 };

                let x = nx * sx;
                let y = ny * sy - 0.032 * front + 0.018;
                let z = nz * sz + 0.135;

                let cream_mask = smooth(-0.08, -0.58, ny) * smooth(-0.15, 0.55, nz) + 0.65 * cheek;
                let nose_mask = smooth(0.84, 0.97, nz) * smooth(-0.25, 0.35, ny);
                let col = lerp3(primary, accent, cream_mask.clamp(0.0, 0.9));
                let col = lerp3(col, dark, nose_mask * 0.85);
                ([x, y, z], col)
            });
            // Subtle nose button at snout tip.
            m.append(&bake_ellipsoid([0.0, -0.008, 0.438], [0.036, 0.024, 0.022], dark, 14, 10));
            m
        }
        "head-feline" => {
            // Rounded feline cranium with plush cheek/whisker pads and short sloped muzzle.
            let mut m = sculpted_shell(24, 32, |nx, ny, nz| {
                let front = smooth(0.20, 0.95, nz);
                let pad = smooth(0.42, 0.88, nz)
                    * smooth(-0.58, -0.04, ny)
                    * (1.0 - smooth(0.05, 0.45, ny))
                    * smooth(0.08, 0.55, nx.abs());
                let cheek = (1.0 - front) * smooth(-0.45, 0.10, ny) * smooth(0.35, 0.90, nx.abs());

                let sx = lerp(0.205, 0.118, front) + 0.026 * cheek + 0.020 * pad;
                let sy = lerp(0.185, 0.115, front) + 0.012 * pad;
                let sz = if nz >= 0.0 { 0.210 + 0.028 * pad } else { 0.155 };

                let x = nx * sx;
                let y = ny * sy - 0.018 * front + 0.016;
                let z = nz * sz + 0.145;

                let muzzle_col = smooth(0.30, 0.82, nz) * smooth(0.15, -0.55, ny);
                let col = lerp3(primary, accent, (muzzle_col * 0.85 + cheek * 0.35).clamp(0.0, 0.9));
                ([x, y, z], col)
            });
            m.append(&bake_ellipsoid(
                [0.0, 0.006, 0.365],
                [0.028, 0.019, 0.017],
                lerp3(dark, [0.72, 0.34, 0.36], 0.45),
                14,
                10,
            ));
            m
        }
        "head-dragon" => {
            // Angular dragon head with swept brow crests, elongated snout, and jaw plates.
            let mut m = sculpted_shell(24, 32, |nx, ny, nz| {
                let front = smooth(0.0, 0.92, nz);
                let brow_ridge = smooth(0.28, 0.65, ny)
                    * (1.0 - smooth(0.68, 0.92, ny))
                    * smooth(-0.20, 0.55, nz)
                    * smooth(0.22, 0.72, nx.abs());
                let jaw_flare =
                    smooth(-0.65, -0.15, ny) * (1.0 - smooth(0.15, 0.65, nz)) * smooth(0.45, 0.92, nx.abs());
                let nostril = smooth(0.70, 0.90, nz) * smooth(0.05, 0.42, ny) * smooth(0.15, 0.55, nx.abs());

                let sx = lerp(0.175, 0.095, front) + 0.042 * jaw_flare + 0.018 * brow_ridge;
                let sy = lerp(0.155, 0.088, front) + 0.032 * brow_ridge + 0.016 * nostril;
                let sz = if nz >= 0.0 { 0.310 + 0.050 * front } else { 0.155 };

                let x = nx * sx;
                let y = ny * sy - 0.020 * front + 0.015;
                let z = nz * sz + 0.135;

                let underjaw = smooth(-0.12, -0.65, ny);
                let ridge_tint = (brow_ridge + 0.7 * jaw_flare).clamp(0.0, 1.0);
                let col = lerp3(primary, secondary, ridge_tint * 0.55);
                let col = lerp3(col, accent, underjaw * 0.65);
                ([x, y, z], col)
            });
            // Swept cheek horns / jaw spurs.
            for side in [-1.0f32, 1.0] {
                m.append(&bake_tapered_tube(
                    [side * 0.145, -0.015, 0.175],
                    [side * 0.235, 0.025, 0.045],
                    [0.038, 0.030],
                    [0.008, 0.008],
                    secondary,
                    dark,
                    10,
                ));
            }
            m
        }
        "head-owl" => {
            // Domed avian head with subtle facial ruff disc and integrated beak ridge.
            sculpted_shell(24, 32, |nx, ny, nz| {
                let disc = smooth(0.35, 0.82, nz) * (1.0 - smooth(0.75, 0.98, nx.abs().hypot(ny)));
                let ruff = smooth(0.15, 0.55, nz) * (1.0 - smooth(0.55, 0.85, nz)) * smooth(0.40, 0.95, nx.abs());
                let beak_zone = smooth(0.80, 0.98, nz) * smooth(-0.35, 0.20, ny) * (1.0 - smooth(0.15, 0.50, nx.abs()));

                let sx = 0.205 + 0.030 * ruff - 0.045 * beak_zone;
                let sy = 0.195 - 0.015 * disc;
                let sz = if nz >= 0.0 { 0.185 + 0.075 * beak_zone } else { 0.165 };

                let x = nx * sx;
                let y = ny * sy - 0.028 * beak_zone + 0.020;
                let z = nz * sz + 0.155;

                let col = lerp3(primary, accent, (disc * 0.72 + ruff * 0.25).clamp(0.0, 0.85));
                let col = lerp3(col, [0.90, 0.70, 0.24], smooth(0.35, 0.80, beak_zone));
                ([x, y, z], col)
            })
        }
        "head-axolotl" => {
            // Broad, friendly amphibian head: wide flat-domed skull and soft rounded cheeks.
            sculpted_shell(24, 32, |nx, ny, nz| {
                let front = smooth(0.15, 0.95, nz);
                let cheek = smooth(-0.15, 0.45, nz) * smooth(-0.45, 0.20, ny) * smooth(0.30, 0.92, nx.abs());
                let sx = lerp(0.245, 0.175, front) + 0.025 * cheek;
                let sy = lerp(0.148, 0.118, front);
                let sz = if nz >= 0.0 { 0.220 } else { 0.150 };

                let x = nx * sx;
                let y = ny * sy - 0.008 * front + 0.010;
                let z = nz * sz + 0.140;

                let under = smooth(-0.05, -0.58, ny);
                let col = lerp3(primary, accent, under * 0.85);
                ([x, y, z], col)
            })
        }
        "head-beast" => {
            // Heavy horned-beast head: broad squared muzzle, prominent brow shelf, sturdy jaw.
            let mut m = sculpted_shell(24, 32, |nx, ny, nz| {
                let front = smooth(0.05, 0.90, nz);
                let brow = smooth(0.25, 0.75, ny) * smooth(0.0, 0.65, nz);
                let jowl = smooth(-0.65, -0.10, ny) * smooth(0.15, 0.80, nz);
                // Square off the muzzle cross-section subtly.
                let sq = 1.0 + 0.14 * front * (nx * nx * ny * ny * 16.0).min(1.0);

                let sx = (lerp(0.205, 0.148, front) + 0.020 * jowl) * sq;
                let sy = (lerp(0.185, 0.132, front) + 0.028 * brow) * sq;
                let sz = if nz >= 0.0 { 0.265 + 0.030 * front } else { 0.160 };

                let x = nx * sx;
                let y = ny * sy - 0.028 * front + 0.016;
                let z = nz * sz + 0.140;

                let muzzle_tint = smooth(0.45, 0.90, nz);
                let col = lerp3(primary, secondary, brow * 0.45);
                let col = lerp3(col, accent, muzzle_tint * 0.35 + smooth(-0.20, -0.75, ny) * 0.35);
                ([x, y, z], col)
            });
            // Nostril pads on the squared snout.
            for side in [-1.0f32, 1.0] {
                m.append(&bake_ellipsoid([side * 0.052, -0.004, 0.422], [0.022, 0.018, 0.014], dark, 10, 8));
            }
            m
        }
        _ => return None,
    };
    Some(mesh)
}
