//! Imported eyes retain their own outline, iris and highlights. Fit lids in
//! the source frame, then divide only the triangles a moving crease crosses.
use super::*;

pub(crate) fn inward_socket(att: &ferracotta_core::ModularAttachment) -> bool {
    // The visible side of an imported socket can face local -Z.
    att.design.source.is_some()
        && matches!(
            att.anchor,
            ferracotta_core::AttachmentAnchor::PartSurface { local_offset, local_normal, .. }
                if ferracotta_core::math::dot(local_offset, local_normal) < 0.
        )
}

pub(crate) fn bake_lid(att: &ferracotta_core::ModularAttachment, coat: CoatAppearance, step: u8) -> Option<BakedMesh> {
    let Some(src) = &att.design.source else {
        return ferracotta_core::mesher::bake_lidded_eye(&att.part_id, &coat, f32::from(step) / 10.);
    };
    // The cover replaces the eye. Keep its bind surface and bounds intact so
    // both meshes undergo exactly the same deformation and reflection.
    let mut lid = src.bake(&[], &coat);
    if lid.is_empty() {
        return None;
    }
    let [r, g, b] = ferracotta_core::math::rgb_u8_to_srgb_f32(coat.primary_rgb);
    lid.colors.fill([r, g, b, 1.]);

    // Fit the crease to the eye's slant in the local XY plane. Measure height
    // after removing that slope so a thin diagonal eye stays thin.
    let lo = Vec3::from_array(lid.bounds_min);
    let span = Vec3::from_array(lid.bounds_max) - lo;
    let center = lo + 0.5 * span;
    let moments: Vec2 = lid
        .positions
        .iter()
        .map(|&p| {
            let d = Vec3::from_array(p) - center;
            d.xy() * d.x
        })
        .sum();
    let slope = moments.y / moments.x.max(1e-12);
    let height = |p: [f32; 3]| p[1] - slope * (p[0] - center.x);
    let (bottom, top) = lid
        .positions
        .iter()
        .copied()
        .map(height)
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), y| (min.min(y), max.max(y)));

    // Interpolate coordinates across triangles so even coarse sculpts get a
    // continuous line. Flat imports have no back half to mask out.
    let inward = inward_socket(att);
    for (&p, uv) in lid.positions.iter().zip(&mut lid.uvs) {
        let front = if span.z < 1e-6 {
            1.
        } else if inward {
            (lid.bounds_max[2] - p[2]) / span.z
        } else {
            (p[2] - lo.z) / span.z
        };
        let x = 2. * (p[0] - center.x) / span.x.max(1e-6);
        let y = (height(p) - bottom) / (top - bottom).max(1e-6);
        *uv = [front, y + 0.09 * (1. - x * x)];
    }
    hide_catchlights(&mut lid, src);
    Some(lid)
}

// Some sculpts use separate white shells for reflections. Painting those
// shells skin-colored leaves bumps on a shut lid. Keep the vertex order
// for morphs, and omit only detached highlights over the eyeball.
fn hide_catchlights(lid: &mut BakedMesh, src: &SourceMesh) {
    let span = Vec3::from_array(lid.bounds_max) - Vec3::from_array(lid.bounds_min);
    if src.colors.is_empty() || span.z < 1e-6 {
        return;
    }
    let reflection = |i: usize| lid.uvs[i][0] >= 0.9 && src.colors[i].iter().all(|&v| v >= 225);
    if !(0..src.colors.len()).any(reflection) {
        return;
    }
    let seeds: Vec<_> = (0..src.colors.len()).filter(|&i| !reflection(i)).collect();
    let Ok(surface) = ferracotta_core::rig::piece_mask(src, &seeds) else { return };
    let mut lo = Vec2::splat(f32::INFINITY);
    let mut hi = Vec2::splat(f32::NEG_INFINITY);
    for (&p, &on_eye) in lid.positions.iter().zip(&surface) {
        if on_eye {
            continue;
        }
        let p = Vec3::from_array(p).xy();
        lo = lo.min(p);
        hi = hi.max(p);
    }
    // A large white shell could be the sclera itself.
    if !lo.is_finite() || (hi - lo).cmpgt(0.5 * span.xy()).any() {
        return;
    }
    // Be conservative with detached artwork. Require the front of the
    // underlying sculpt to cover all four corners of the highlight area.
    let backed = |p: Vec2| {
        lid.indices.as_chunks::<3>().0.iter().any(|tri| {
            let ids = tri.map(|i| i as usize);
            if !surface[ids[0]] || ids.iter().any(|&i| lid.uvs[i][0] < 0.5) {
                return false;
            }
            let [a, b, c] = ids.map(|i| Vec3::from_array(lid.positions[i]).xy() - p);
            let edges = [a.perp_dot(b), b.perp_dot(c), c.perp_dot(a)];
            let crosses = edges.iter().any(|&d| d > 0.) && edges.iter().any(|&d| d < 0.);
            !crosses && edges.iter().sum::<f32>().abs() > 1e-14
        })
    };
    if [lo, hi, Vec2::new(lo.x, hi.y), Vec2::new(hi.x, lo.y)].into_iter().all(backed) {
        lid.indices.retain(|&i| surface[i as usize]);
    }
}

/// Split a triangle at a lid edge into one triangle and a quad. Each side
/// owns its color at the cut so a broad triangle can't wash skin across
/// the pupil. The two copies have identical positions and normals.
fn split_at_crease(eye: &mut BakedMesh, axis: usize, glint: &mut Vec<bool>) {
    let original = std::mem::take(&mut eye.indices);
    eye.indices.reserve(original.len());
    for tri in original.as_chunks::<3>().0 {
        let ids = tri.map(|i| i as usize);
        let covered = ids.map(|i| eye.uvs[i][axis] >= 0.);
        if covered[0] == covered[1] && covered[0] == covered[2] {
            eye.indices.extend(tri);
            continue;
        }
        let solo = if covered[1] == covered[2] {
            0
        } else if covered[2] == covered[0] {
            1
        } else {
            2
        };
        let [a, b, c] = [0, 1, 2].map(|k| ids[(solo + k) % 3]);
        let mut cut = |b: usize| {
            let da = eye.uvs[a][axis];
            let db = eye.uvs[b][axis];
            let t = da / (da - db);
            let pos = Vec3::from_array(eye.positions[a]).lerp(Vec3::from_array(eye.positions[b]), t);
            let normal =
                Vec3::from_array(eye.normals[a]).lerp(Vec3::from_array(eye.normals[b]), t).normalize_or(Vec3::Z);
            let color = Vec4::from_array(eye.colors[a]).lerp(Vec4::from_array(eye.colors[b]), t);
            let mut uv = Vec2::from_array(eye.uvs[a]).lerp(Vec2::from_array(eye.uvs[b]), t);
            let start = eye.positions.len() as u32;
            for inside in [da >= 0., db >= 0.] {
                uv[axis] = if inside { f32::EPSILON } else { -f32::EPSILON };
                eye.positions.push(pos.to_array());
                eye.normals.push(normal.to_array());
                eye.colors.push(color.to_array());
                eye.uvs.push(uv.to_array());
                if !glint.is_empty() {
                    glint.push(glint[a]);
                }
                eye.joint_indices.push(eye.joint_indices[a]);
                eye.joint_weights.push(eye.joint_weights[a]);
            }
            start
        };
        let ab = cut(b);
        let ac = cut(c);
        eye.indices.extend([a as u32, ab, ac, b as u32, c as u32, ac + 1, b as u32, ac + 1, ab + 1]);
    }
}

/// Both render paths pass the finished, painted eye in the original vertex
/// order. Its gloss material leaves the UVs free for the two signed distances.
pub(crate) fn shade_lid(lid: &BakedMesh, eye: &mut BakedMesh, pose: LidPose) {
    let gap = (1. - f32::from(pose.step) * 0.1).powf(1.35);
    let width = (lid.bounds_max[0] - lid.bounds_min[0]).max(1e-6);
    for (i, uv) in eye.uvs.iter_mut().enumerate() {
        let y = lid.uvs[i][1];
        // A smile raises the cheek from below. Ease that arc back into
        // the common crease as the eye blinks shut.
        let cheek = if pose.smiling {
            let x = 2. * (lid.positions[i][0] - lid.bounds_min[0]) / width - 1.;
            (1. - x * x) * (1.2 * (1. - gap)).min(0.42 * gap)
        } else {
            0.
        };
        *uv = [y - 0.5 - 0.58 * gap, 0.5 - 0.45 * gap + cheek - y];
    }
    // The open eye can be mirrored. Use its own winding and carry the
    // disconnected shells through both cuts, clipping only the covered side.
    let mut glint = Vec::new();
    if lid.indices.len() < eye.indices.len() {
        glint = vec![true; eye.positions.len()];
        for &i in &lid.indices {
            glint[i as usize] = false;
        }
    }
    split_at_crease(eye, 0, &mut glint);
    split_at_crease(eye, 1, &mut glint);
    if !glint.is_empty() {
        // Both cuts give each triangle a single visibility and each
        // detached shell has a single flag, so indices leave in triples.
        eye.indices.retain(|&i| {
            let i = i as usize;
            !glint[i] || eye.uvs[i].iter().all(|&d| d < 0.)
        });
    }
    for (color, &[above, below]) in eye.colors.iter_mut().zip(&eye.uvs) {
        let d = above.max(below);
        if d >= 0. {
            *color = lid.colors[0];
        }
        let shadow = 1. - (1. - d.abs() / 0.038).max(0.) * if d >= 0. { 0.22 } else { 0.36 };
        color[..3].iter_mut().for_each(|v| *v *= shadow);
    }
}

#[test]
fn a_two_triangle_eye_can_squint_without_losing_its_iris_or_silhouette() {
    let mut square = BakedMesh::empty();
    square.positions = vec![[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]];
    square.indices = vec![0, 1, 2, 0, 2, 3];
    square.normals = vec![[0., 0., 1.]; 4];
    square.uvs = square.positions.iter().map(|p| [1., p[1]]).collect();
    square.colors = vec![[0., 0., 1., 1.]; 4];
    square.joint_weights = vec![[1., 0., 0., 0.]; 4];
    square.joint_indices = vec![[0; 4]; 4];
    square.bounds_max = [1., 1., 0.];
    let mut cover = square.clone();
    cover.colors.fill([1., 0., 0., 1.]);
    for step in 1..10 {
        let mut eye = square.clone();
        shade_lid(&cover, &mut eye, LidPose { step, smiling: false });
        let mut total = 0.;
        let mut visible = 0.;
        for tri in eye.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from_array(eye.positions[i as usize]));
            let area = (b - a).cross(c - a).z * 0.5;
            assert!(area >= 0.);
            total += area;
            let iris = tri.map(|i| eye.colors[i as usize][2] > 0.);
            assert_eq!(iris, [iris[0]; 3], "no triangle blends across the lid");
            if iris[0] {
                visible += area;
            }
        }
        assert!((total - 1.).abs() < 1e-5);
        let gap = (1. - f32::from(step) * 0.1).powf(1.35);
        // At the first step the top edge is still above the unit square.
        let opening = (0.5 + 0.58 * gap).min(1.) - (0.5 - 0.45 * gap);
        assert!((visible - opening).abs() < 1e-5, "step {step}: expected {opening}, saw {visible}");
    }
}

#[test]
fn lids_hide_only_the_covered_side_of_a_raised_reflection() {
    let mut src = SourceMesh {
        vertices: vec![
            [-1., -1., 0.],
            [1., -1., 0.],
            [0., 1., 0.],
            [-0.1, -0.1, 0.1],
            [0.1, -0.1, 0.1],
            [0., 0.6, 0.1],
        ],
        colors: vec![[6; 3]; 3],
        triangles: vec![[0, 1, 2], [3, 4, 5]],
        rest: vec![],
        contacts: vec![],
    };
    src.colors.extend([[250; 3]; 3]);
    let mut open = src.bake(&[], &CoatAppearance::default());
    for (&[_, y, z], uv) in open.positions.iter().zip(&mut open.uvs) {
        *uv = [if z > 0. { 1. } else { 0.8 }, 0.5 + y * 0.5];
    }
    let mut lid = open.clone();
    hide_catchlights(&mut lid, &src);
    assert_eq!(lid.indices, [0, 1, 2]);
    let mut eye = mirror_baked_mesh_x(&open);
    shade_lid(&lid, &mut eye, LidPose { step: 6, smiling: false });
    let (faces, rest) = eye.indices.as_chunks::<3>();
    assert!(rest.is_empty());
    assert!(eye.indices.contains(&3));
    assert!(!eye.indices.contains(&5));
    for face in faces {
        if eye.positions[face[0] as usize][2] > 0. {
            assert!(face.iter().all(|&i| eye.uvs[i as usize].iter().all(|&v| v < 0.)));
        }
    }
    // A separate white sculpture outside the eye has no backing.
    let mut outside = open.clone();
    for p in &mut outside.positions[3..] {
        p[0] += 0.75;
    }
    hide_catchlights(&mut outside, &src);
    assert_eq!(outside.indices, open.indices);
    // A white patch sharing a border with the iris is part of its surface.
    src.triangles.push([0, 1, 3]);
    let mut connected = open.clone();
    hide_catchlights(&mut connected, &src);
    assert_eq!(connected.indices, open.indices);
}
