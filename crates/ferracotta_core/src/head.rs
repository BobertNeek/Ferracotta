//! A head has one neck contact in the world and two possible sockets in
//! its local mesh. Keep the contact fixed as the artist turns or scales it.
use crate::{math::*, AttachmentAnchor, ModularAttachment, PartCategory, SourceMesh, SymmetryMode};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::sync::{Arc, Weak};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeadMount {
    /// Follow the placement direction, including when dragged to another surface.
    Auto,
    /// The neck enters under the cranium. The resting gaze is level.
    Upright,
    /// The neck enters the back of the head along local +Z.
    Horizontal,
}

// Inverse of quat_from_euler_xyz. When yaw is a quarter turn, pitch and
// roll coincide. Use a single pitch in that case.
fn euler_xyz(rotation: [f32; 4]) -> [f32; 3] {
    let right = quat_rotate(rotation, [1., 0., 0.]);
    let up = quat_rotate(rotation, [0., 1., 0.]);
    let forward = quat_rotate(rotation, [0., 0., 1.]);
    let cos_yaw = right[0].hypot(up[0]);
    let yaw = forward[0].atan2(cos_yaw);
    if cos_yaw < 1e-6 {
        [up[2].atan2(up[1]), yaw, 0.]
    } else {
        [(-forward[1]).atan2(forward[2]), yaw, (-up[0]).atan2(right[0])]
    }
}

type Socket = ([f32; 3], f32, f32);

// Floor landmarks alone include low muzzles, beaks and dangling tufts.
// Fit the underside at the neck's X/Z instead of at the mesh's lowest Y.
fn fit_skull(src: &SourceMesh) -> Socket {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for &p in &src.vertices {
        lo = min3(lo, p);
        hi = max3(hi, p);
    }
    let x = (lo[0] + hi[0]) * 0.5;
    let z = lerp(lo[2], hi[2], 0.42);
    let mut bottom = f32::INFINITY;
    for face in &src.triangles {
        let [Some(&a), Some(&b), Some(&c)] = face.map(|i| src.vertices.get(i as usize)) else { continue };
        let ab = sub(b, a);
        let ac = sub(c, a);
        let det = ab[0] * ac[2] - ab[2] * ac[0];
        if det.abs() < 1e-12 {
            continue;
        }
        let u = ((x - a[0]) * ac[2] - (z - a[2]) * ac[0]) / det;
        let v = ((z - a[2]) * ab[0] - (x - a[0]) * ab[2]) / det;
        if u >= 0. && v >= 0. && u + v <= 1. {
            bottom = bottom.min(a[1] + u * ab[1] + v * ac[1]);
        }
    }
    // A hollow or open-backed sculpt may have no centerline intersection.
    if !bottom.is_finite() {
        bottom = lo[1];
    }
    let y = (bottom + 0.08 * (hi[1] - lo[1])).min(hi[1]);
    ([x, y, z], lo[2], hi[2])
}

fn imported_socket(src: &Arc<SourceMesh>) -> Socket {
    // Physics, preview and surface children ask for the same socket. Cache
    // per immutable mesh without retaining the sculpt or serializing a fit.
    thread_local! {
        static FITS: RefCell<Vec<(Weak<SourceMesh>, Socket)>> = const { RefCell::new(Vec::new()) };
    }
    FITS.with_borrow_mut(|fits| {
        if let Some((_, socket)) = fits.iter().find(|(mesh, _)| mesh.as_ptr() == Arc::as_ptr(src)) {
            return *socket;
        }
        fits.retain(|(mesh, _)| mesh.strong_count() > 0);
        if fits.len() == crate::blueprint::MAX_ATTACHMENTS {
            fits.remove(0);
        }
        let socket = fit_skull(src);
        fits.push((Arc::downgrade(src), socket));
        socket
    })
}

impl ModularAttachment {
    /// An artist may already have aimed an older, rear-mounted head forward.
    /// Keep that gaze on a socket swap instead of applying the same turn twice.
    pub(crate) fn change_mount(&mut self, choice: HeadMount, normal: Option<[f32; 3]>) {
        let previous = normal.map(|n| self.frame_quat(n));
        self.design.head_mount = Some(choice);
        if let (Some(old), Some(n)) = (previous, normal) {
            let new = self.frame_quat(n);
            if old != new {
                let [x, y, z, w] = new;
                let change = quat_mul([-x, -y, -z, w], old);
                self.rotation_xyz = euler_xyz(quat_mul(change, quat_from_euler_xyz(self.rotation_xyz)));
            }
        }
    }

    pub fn is_head(&self) -> bool {
        self.part_id.starts_with("head-")
            || (self.design.source.is_some()
                && self.design.tag.as_ref().is_some_and(|tag| {
                    tag.category == PartCategory::Head
                        && ["Head", "Skull", "Face"].iter().any(|kind| tag.kind.eq_ignore_ascii_case(kind))
                }))
    }

    /// Default drop at the end of the spine when there is no pointer hit.
    /// A raised neck can belong to a creature with any number of legs.
    pub(crate) fn neck_direction(&self, nodes: &[crate::SpineNode], choice: Option<HeadMount>) -> [f32; 3] {
        let tip = match nodes {
            [.., base, end] => sub(end.position, base.position),
            _ => [0., 0., -1.],
        };
        match choice.or(self.design.head_mount).unwrap_or(HeadMount::Auto) {
            HeadMount::Upright => [0., 1., 0.],
            HeadMount::Horizontal => [0., 0., -1.],
            HeadMount::Auto if tip[1] > tip[2].abs() => [0., 1., 0.],
            HeadMount::Auto => [0., 0., -1.],
        }
    }

    /// Use the saved direction of the drop, so the pivot is stable as the
    /// surface deforms or the creature breathes. Older cards used the rear
    /// origin for every pose, including heads already turned by hand.
    pub fn resolved_head_mount(&self) -> HeadMount {
        match self.design.head_mount {
            None => HeadMount::Horizontal,
            Some(HeadMount::Auto) => {
                let dir = match self.anchor {
                    AttachmentAnchor::SdfSurface { radial_dir, .. } => {
                        crate::sdf::surface_direction(radial_dir, self.symmetry)
                    }
                    AttachmentAnchor::Cage { normal: [_, y, z], .. } if self.symmetry == SymmetryMode::Centerline => {
                        [0., y, z]
                    }
                    AttachmentAnchor::Cage { normal, .. } => normal,
                    _ => return HeadMount::Horizontal,
                };
                if dir[1] > dir[0].hypot(dir[2]) {
                    HeadMount::Upright
                } else {
                    HeadMount::Horizontal
                }
            }
            Some(choice) => choice,
        }
    }

    /// The unscaled, deformed socket in mesh coordinates. Surface children,
    /// brush marks and exports all retain their original local coordinates.
    pub fn local_socket(&self, mirrored: bool) -> [f32; 3] {
        if self.resolved_head_mount() != HeadMount::Upright {
            return [0.; 3];
        }
        let (socket, lo, hi) = if let Some(src) = &self.design.source {
            imported_socket(src)
        } else {
            crate::mesher::upright_socket(&self.part_id)
        };
        let p = self.design.contact(socket, lo, hi);
        if mirrored {
            mirror_x(p)
        } else {
            p
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesher, topology, CreatureBlueprint, PartBlueprint, PartCatalog, SpineSdf};

    fn neck(radial_dir: [f32; 3]) -> AttachmentAnchor {
        AttachmentAnchor::SdfSurface { spine_segment: 0, t: 1., radial_dir, embed_depth: 0.05 }
    }

    #[test]
    fn both_sockets_stay_on_the_neck_through_pitch_yaw_roll_and_scale() {
        let catalog = PartCatalog::starter_library();
        let mut count = 0;
        for desc in catalog.iter().filter(|d| d.id.starts_with("head-")) {
            let mut bp = CreatureBlueprint::preset_blank();
            let id = topology::place(&mut bp, desc, None, neck([0., 1., 0.]), SymmetryMode::Centerline).unwrap();
            let sdf = SpineSdf::from_blueprint(&bp);
            let head = bp.attachments.last_mut().unwrap();
            assert_eq!(head.design.head_mount, Some(HeadMount::Auto));
            assert_eq!(head.resolved_head_mount(), HeadMount::Upright);
            let up = head.local_socket(false);
            let mesh = mesher::bake_fixed_part(&desc.id, desc.default_role, &bp.coat);
            let (_, lo, hi) = mesher::upright_socket(&desc.id);
            assert!((lo - mesh.bounds_min[2]).abs() < 0.001, "{}", desc.id);
            assert!((hi - mesh.bounds_max[2]).abs() < 0.001, "{}", desc.id);
            assert!(up[1] < 0. && up[1] > mesh.bounds_min[1], "{}", desc.id);
            assert!(up[2] > 0.1 && up[2] < mesh.bounds_max[2], "{}", desc.id);
            let front = quat_rotate(head.mounted_rotation([0., 1., 0.], false), [0., 0., 1.]);
            assert!(distance(front, [0., 0., -1.]) < 1e-5);
            for mount in [HeadMount::Upright, HeadMount::Horizontal] {
                topology::set_head_mount(&mut bp, id, mount).unwrap();
                let head = bp.attachments.last_mut().unwrap();
                head.scale = [1.3, 0.8, 1.6];
                head.design.morph = [0.13, -0.07, 0.2];
                let contact = sdf.resolve_anchor_scaled(&head.anchor, head.symmetry, head.scale)[0];
                for euler in [[0.; 3], [-1.5, 0.25, -0.2], [0.6, -0.7, 0.3]] {
                    head.rotation_xyz = euler;
                    for mirrored in [false, true] {
                        let rotation = head.mounted_rotation(contact.normal, mirrored);
                        let origin = head.mesh_origin(contact.position, rotation, mirrored);
                        let socket = head.local_socket(mirrored);
                        let world = add(origin, quat_rotate(rotation, mul_elem(socket, head.scale)));
                        assert!(distance(world, contact.position) < 1e-6, "{} {mount:?}", desc.id);
                        assert_eq!(origin == contact.position, mount == HeadMount::Horizontal);
                    }
                }
            }
            count += 1;
        }
        assert_eq!(count, 8);
    }

    #[test]
    fn swapping_an_already_turned_head_keeps_the_gaze() {
        let catalog = PartCatalog::starter_library();
        let mut bp = CreatureBlueprint::preset_blank();
        let id = topology::place(
            &mut bp,
            catalog.get("head-fox").unwrap(),
            None,
            AttachmentAnchor::Cage { u: 1., offset: [0., 0.5, 0.], normal: [0., 1., -0.4] },
            SymmetryMode::Centerline,
        )
        .unwrap();
        let n = normalize_or([0., 1., -0.4], [0., 1., 0.]);
        for yaw in [0., 0.3, std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2] {
            let head = bp.attachments.last_mut().unwrap();
            head.design.head_mount = None;
            head.rotation_xyz = [1f32.atan2(0.4), yaw, -0.12];
            let before = head.mounted_rotation(n, false);
            topology::set_head_mount(&mut bp, id, HeadMount::Upright).unwrap();
            let after = bp.attachments.last().unwrap().mounted_rotation(n, false);
            for axis in [[0., 0., 1.], [0., 1., 0.]] {
                assert!(distance(quat_rotate(before, axis), quat_rotate(after, axis)) < 1e-5, "yaw {yaw}");
            }
        }
    }

    #[test]
    fn a_legacy_turned_tile_is_aimed_once_on_an_upright_drop() {
        let catalog = PartCatalog::starter_library();
        let desc = catalog.get("head-fox").unwrap();
        let mut tile = PartBlueprint::from_descriptor(desc).unwrap();
        tile.part.rotation_xyz = [1f32.atan2(0.4), 0., 0.];
        let mut bp = CreatureBlueprint::preset_blank();
        let anchor = AttachmentAnchor::Cage { u: 1., offset: [0., 0.5, 0.], normal: [0., 1., -0.4] };
        let drop = |bp: &mut CreatureBlueprint, tile: &PartBlueprint| {
            topology::place(bp, desc, Some(&tile.part), anchor.clone(), SymmetryMode::Centerline).unwrap();
            let head = bp.attachments.last().unwrap();
            assert_eq!(head.resolved_head_mount(), HeadMount::Upright);
            let n = normalize_or([0., 1., -0.4], [0., 1., 0.]);
            quat_rotate(head.mounted_rotation(n, false), [0., 0., 1.])
        };
        assert!(distance(drop(&mut bp, &tile), [0., 0., -1.]) < 1e-5);
        let legacy_key = tile.key();
        tile.part.design.head_mount = Some(HeadMount::Auto);
        assert_ne!(legacy_key, tile.key());
        // New tiles already store a user turn relative to the chosen frame.
        assert!(distance(drop(&mut bp, &tile), [0., 0., -1.]) > 0.5);
    }

    #[test]
    fn automatic_mount_follows_a_new_drop_and_legacy_cards_keep_their_pose() {
        let catalog = PartCatalog::starter_library();
        let mut bp = CreatureBlueprint::preset_blank();
        let id = topology::place(
            &mut bp,
            catalog.get("head-fox").unwrap(),
            None,
            neck([0., 0.2, -1.]),
            SymmetryMode::Centerline,
        )
        .unwrap();
        assert_eq!(bp.attachments.last().unwrap().resolved_head_mount(), HeadMount::Horizontal);
        let key = |bp: &CreatureBlueprint| {
            PartBlueprint::from_attachment("Fox", bp.attachments.last().unwrap()).unwrap().key()
        };
        let stock = PartBlueprint::from_descriptor(catalog.get("head-fox").unwrap()).unwrap();
        assert_eq!(key(&bp), stock.key());
        topology::reanchor(&mut bp, id, neck([1., 0., 0.])).unwrap();
        assert_eq!(bp.attachments.last().unwrap().resolved_head_mount(), HeadMount::Upright);
        topology::reanchor(&mut bp, id, neck([0., 1., -0.05])).unwrap();
        assert_eq!(bp.attachments.last().unwrap().resolved_head_mount(), HeadMount::Upright);
        topology::set_head_mount(&mut bp, id, HeadMount::Upright).unwrap();
        assert_ne!(key(&bp), stock.key());
        topology::reanchor(&mut bp, id, neck([0., 0., -1.])).unwrap();
        assert_eq!(bp.attachments.last().unwrap().resolved_head_mount(), HeadMount::Upright);
        let mut legacy = PartBlueprint::from_descriptor(catalog.get("head-fox").unwrap()).unwrap().part;
        legacy.anchor = neck([0., 1., 0.]);
        legacy.rotation_xyz[0] = std::f32::consts::FRAC_PI_2;
        let data = serde_json::to_string(&legacy).unwrap();
        assert!(!data.contains("head_mount"));
        let old: ModularAttachment = serde_json::from_str(&data).unwrap();
        assert_eq!(old, legacy);
        assert_eq!(old.local_socket(false), [0.; 3]);
        let up = [0., 1., 0.];
        assert_eq!(old.frame_quat(up), attachment_frame_quat(up));
    }
}
