//! Posed CPU previews and geometric checks use the same transformed mesh instances.
use super::*;
use ferracotta_core::PartRole;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
mod proximity;
use proximity::Surface;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ViewOptions {
    /// Degrees from the front toward +X.
    pub yaw: f32,
    pub elevation: f32,
    pub roll: f32,
    pub zoom: f32,
    pub center: Option<[f32; 3]>,
    pub focus: Option<u32>,
    pub mirrored: bool,
    pub pose: AnimationActivity,
    pub expression: crate::CreatureExpression,
    pub time: f32,
    pub speed: f32,
    pub size: [usize; 2],
}
impl Default for ViewOptions {
    fn default() -> Self {
        Self {
            yaw: 26.,
            elevation: 8.,
            roll: 0.,
            zoom: 1.,
            center: None,
            focus: None,
            mirrored: false,
            pose: AnimationActivity::Idle,
            expression: default(),
            time: 0.24,
            speed: 1.,
            size: [960, 760],
        }
    }
}

impl ViewOptions {
    fn driver(&self) -> CreatureAnimationDriver {
        CreatureAnimationDriver {
            activity: self.pose,
            expression: self.expression,
            time_sec: self.time,
            speed: self.speed,
            paused: true,
            ..default()
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(0.0..=86400.).contains(&self.time) || !(0.0..=1.5).contains(&self.speed) {
            return Err("Use time 0..86400 and speed 0..1.5".into());
        }
        if !self.yaw.is_finite()
            || !self.roll.is_finite()
            || !(-90.0..=90.).contains(&self.elevation)
            || !(0.05..=100.).contains(&self.zoom)
            || self.size.iter().any(|n| !(64..=4096).contains(n))
        {
            return Err("Use finite angles, elevation -90..90, zoom 0.05..100 and dimensions 64..4096".into());
        }
        if self.center.is_some_and(|p| p.iter().any(|x| !x.is_finite() || x.abs() > 1000.))
            || self.center.is_some() && self.focus.is_some()
            || self.mirrored && self.focus.is_none()
        {
            return Err("Choose center [x,y,z] or focus ID with optional mirrored side".into());
        }
        Ok(())
    }
}

/// Plain RGBA PNG. Center coordinates are in posed creature space, before root rotation.
pub fn render_view(bp: &CreatureBlueprint, options: &ViewOptions, style: &StudioTheme) -> Result<Vec<u8>, String> {
    let (preview, focus) = compose(bp, options, |_, _, _, _| {})?;
    let [w, h] = options.size;
    encode_png(&preview.framed([w, h], Some(style), focus, options.zoom), w, h)
}

fn compose(
    bp: &CreatureBlueprint,
    options: &ViewOptions,
    mut visit: impl FnMut(Option<u32>, bool, &BakedMesh, &[[f32; 3]]),
) -> Result<(Preview, Option<Vec3>), String> {
    bp.validate().map_err(|e| e.to_string())?;
    options.validate()?;
    let pose = solve_creature_pose(bp, options.pose, options.time, options.speed, 0.);
    let [x, y, z] = pose.root_rotation_xyz;
    let view = Quat::from_rotation_z(options.roll.rem_euclid(360.).to_radians())
        * Quat::from_rotation_x(options.elevation.to_radians())
        * Quat::from_rotation_y(std::f32::consts::PI + options.yaw.rem_euclid(360.).to_radians())
        * Quat::from_euler(EulerRot::XYZ, x, y, z);
    let mut preview = Preview::default();
    let mut focus = options.center.map(|v| view * Vec3::from_array(v));
    visit_meshes(bp, &pose, Some(&options.driver()), |id, side, m, tf, rest, imported_lid| {
        visit(id, side, m, rest);
        let start = preview.points.len();
        if imported_lid {
            preview.lids.push((start, m.uvs.clone()));
        }
        preview.add(m, tf, view);
        if id.is_some() && options.focus == id && side == options.mirrored && preview.points.len() > start {
            let points = &preview.points[start..];
            let lo = points.iter().copied().fold(Vec3::INFINITY, Vec3::min);
            let hi = points.iter().copied().fold(Vec3::NEG_INFINITY, Vec3::max);
            focus = Some((lo + hi) * 0.5);
        }
    });
    if options.focus.is_some() && focus.is_none() {
        return Err("Missing attachment or side for focus".into());
    }
    if preview.triangles.is_empty() {
        return Err("No renderable geometry".into());
    }
    Ok((preview, focus))
}

/// Sample the nearest visible triangle at a zero-based pixel of a CPU preview.
/// Returns the unlit pigment and an edit socket. Background pixels return null.
pub fn pick_view(bp: &CreatureBlueprint, options: &ViewOptions, pixel: [usize; 2]) -> Result<Value, String> {
    if pixel[0] >= options.size[0] || pixel[1] >= options.size[1] {
        return Err("Pixel outside the image".into());
    }
    let mut vertices = vec![];
    let (mut preview, focus) = compose(bp, options, |id, side, m, rest| {
        for ((&p, &n), &c) in rest.iter().zip(&m.normals).zip(&m.colors) {
            vertices.push((id, side, Vec3::from_array(p), Vec3::from_array(n), Vec3::new(c[0], c[1], c[2])));
        }
    })?;
    preview.project(options.size, focus, options.zoom, true);
    let cursor = Vec2::new(pixel[0] as f32 + 0.5, pixel[1] as f32 + 0.5);
    let mut front = f32::NEG_INFINITY;
    let mut hit = None;
    for &indices in &preview.triangles {
        let [a, b, c] = indices.map(|i| preview.points[i]);
        let (u, v) = ((b - a).xy(), (c - a).xy());
        let det = u.perp_dot(v);
        if det.abs() < 1e-6 {
            continue;
        }
        let d = cursor - a.xy();
        let (l, m) = (d.perp_dot(v) / det, u.perp_dot(d) / det);
        if l < 0. || m < 0. || l + m > 1. {
            continue;
        }
        let z = a.z + (b.z - a.z) * l + (c.z - a.z) * m;
        if z <= front {
            continue;
        }
        front = z;
        let [a, b, c] = indices.map(|i| vertices[i]);
        let mix = |p: Vec3, q: Vec3, r: Vec3| p + (q - p) * l + (r - p) * m;
        let mut color = mix(a.4, b.4, c.4);
        if let Some([a, b, c]) = preview.lid_uvs(indices) {
            color *= crate::textures::lid_shade(a + (b - a) * l + (c - a) * m);
        }
        hit = Some((a.0, a.1, mix(a.2, b.2, c.2), mix(a.3, b.3, c.3).normalize_or(Vec3::Y), color));
    }
    let Some((id, side, p, n, color)) = hit else { return Ok(Value::Null) };
    let rgb = color.to_array().map(|v| (255. * v).round() as u8);
    let part = bp.attachments.iter().find(|a| Some(a.id) == id);
    let mut result = json!({"id":id,"mirrored":side,"rgb":rgb,"center":p.to_array(),"normal":n.to_array()});
    result["at"] = if let Some(a) = part.filter(|a| bp.design.region(a).is_none()) {
        if a.limb_chain.is_some() {
            let pose = solve_creature_pose(bp, options.pose, options.time, options.speed, 0.);
            let limb =
                pose.limbs.iter().find(|l| l.attachment_id == a.id && l.mirrored == side).ok_or("Missing limb")?;
            let (_, i, t, radial) = limb
                .joints
                .windows(2)
                .enumerate()
                .map(|(i, w)| {
                    let start = Vec3::from_array(w[0]);
                    let axis = Vec3::from_array(w[1]) - start;
                    let t = ((p - start).dot(axis) / axis.length_squared().max(1e-8)).clamp(0., 1.);
                    let delta = p - start - axis * t;
                    (delta.length_squared(), i, t, delta.normalize_or(n))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .ok_or("Missing segment")?;
            let direction = if side { math::mirror_x(radial.to_array()) } else { radial.to_array() };
            json!({"limb":id,"mirrored":side,"segment":i,"t":t,"direction":direction})
        } else {
            let unmirror = |v: Vec3| if side { math::mirror_x(v.to_array()) } else { v.to_array() };
            if a.design.source.is_some() {
                result["paint_target"] = json!([id, side]);
            }
            json!({"parent":id,"mirrored":side,"offset":unmirror(p),"normal":unmirror(n)})
        }
    } else {
        let sdf = SpineSdf::from_blueprint(bp);
        let AttachmentAnchor::Cage { u, offset, normal } = sdf.cage_anchor(p.to_array(), n.to_array()) else {
            unreachable!()
        };
        json!({"u":u,"offset":offset,"normal":normal})
    };
    Ok(result)
}

/// Inspect the selected pose, reporting advisory findings in metres with stable IDs.
pub fn diagnose(bp: &CreatureBlueprint, activity: AnimationActivity, time: f32, speed: f32) -> Result<Value, String> {
    diagnose_view(bp, &ViewOptions { pose: activity, time, speed, ..default() })
}

/// Inspect the posed geometry used by rendering and picking, including facial animation.
pub fn diagnose_view(bp: &CreatureBlueprint, view: &ViewOptions) -> Result<Value, String> {
    bp.validate().map_err(|e| e.to_string())?;
    view.validate()?;
    let (activity, time, speed) = (view.pose, view.time, view.speed);
    let pose = solve_creature_pose(bp, activity, time, speed, 0.);
    let mut meshes = vec![];
    visit_meshes(bp, &pose, Some(&view.driver()), |id, side, m, tf, _, _| {
        if !m.is_empty() {
            meshes.push(Surface::new(id, side, m, tf));
        }
    });
    let mut issues = vec![];
    if let BodyCore::SdfSpine { nodes, .. } = &bp.core {
        for (i, node) in nodes.iter().enumerate() {
            if node.position[0].abs() > 0.04 {
                issues.push(json!({"code":"off_center_spine","node":i,"offset_x":node.position[0]}));
            }
        }
        for (i, w) in nodes.windows(3).enumerate() {
            let a = Vec3::from_array(w[0].position);
            let b = Vec3::from_array(w[1].position);
            let c = Vec3::from_array(w[2].position);
            if (b - a).normalize_or_zero().dot((c - b).normalize_or_zero()) < -0.97 {
                issues.push(json!({"code":"folded_spine","node":i+1,"position":b.to_array()}));
            }
        }
    }
    let mut instances = vec![];
    let [x, y, z] = pose.root_rotation_xyz;
    let root = Quat::from_euler(EulerRot::XYZ, x, y, z);
    let floor = |s: &Surface| s.points.iter().map(|&p| (root * p).y + pose.root_y_offset).fold(f32::INFINITY, f32::min);
    let mut feet = vec![];
    let mut parent_ids = vec![];
    for s in &meshes {
        let (lo, hi) = s.bounds();
        let center = (lo + hi) * 0.5;
        instances.push(json!({"id":s.id,"mirrored":s.side,"min":lo.to_array(),"max":hi.to_array(),"center":center.to_array(),"lowest_y":floor(s)}));
        let Some(a) = bp.attachments.iter().find(|a| Some(a.id) == s.id) else {
            parent_ids.push(None);
            continue;
        };
        let parent = match a.anchor {
            AttachmentAnchor::PartSurface { parent_attachment_id, .. }
            | AttachmentAnchor::LimbJoint { parent_attachment_id, .. } => Some(parent_attachment_id),
            _ => None,
        };
        parent_ids.push(parent);
        if bp.design.region(a).is_some() {
            continue;
        }
        let limb = pose.limbs.iter().find(|l| l.attachment_id == a.id && l.mirrored == s.side);
        if let Some(l) = limb {
            instances.last_mut().unwrap()["joints"] = json!(l.joints);
            for (i, w) in l.joints.windows(3).enumerate() {
                let [a, b, c] = [w[0], w[1], w[2]].map(Vec3::from_array);
                if (b - a).normalize_or_zero().dot((c - b).normalize_or_zero()) < -0.97 {
                    issues.push(
                        json!({"code":"folded_joint","id":s.id,"mirrored":s.side,"joint":i+1,"position":b.to_array()}),
                    );
                }
            }
            if a.role == PartRole::LocomotionLimb {
                feet.push((s, floor(s)));
            }
        }
        // Imported left and right meshes often have different part IDs.
        // An offset counterpart is asymmetry, not a missing second part.
        if activity == AnimationActivity::Idle {
            let reflected = center * Vec3::new(-1., 1., 1.);
            let pair = if a.symmetry == SymmetryMode::BilateralX && !s.side {
                meshes.iter().find(|m| m.id == s.id && m.side)
            } else if a.symmetry == SymmetryMode::Single && center.x.abs() > 0.04 && (lo.x > 0. || hi.x < 0.) {
                let candidate = meshes
                    .iter()
                    .filter(|m| {
                        m.center().x * center.x < 0.
                            && bp.attachments.iter().any(|b| {
                                Some(b.id) == m.id
                                    && b.symmetry == SymmetryMode::Single
                                    && (a.part_id == b.part_id
                                        || a.role == b.role && a.design.source.is_some() && b.design.source.is_some())
                            })
                    })
                    .min_by(|a, b| {
                        a.center().distance_squared(reflected).total_cmp(&b.center().distance_squared(reflected))
                    })
                    .filter(|m| m.center().distance(reflected) < 0.15);
                if candidate.is_none() {
                    issues.push(json!({"code":"unpaired","id":s.id,"offset_x":center.x}));
                }
                candidate.filter(|m| s.id < m.id)
            } else {
                None
            };
            if let Some(other) = pair {
                let error = other.center().distance(reflected);
                if error > 0.055 {
                    issues.push(json!({"code":"asymmetry","id":s.id,"other":other.id,"error":error}));
                }
            }
        }
        // A child can be mounted on either instance. Welded regions form part of the body.
        let mut gap = f32::INFINITY;
        let mut buried = 0_f32;
        for other in meshes.iter().filter(|m| {
            m.id == parent
                || (parent.is_none()
                    && bp.attachments.iter().any(|b| Some(b.id) == m.id && bp.design.region(b).is_some()))
        }) {
            let r = s.probe(other);
            gap = gap.min(r.gap);
            buried = buried.max(r.inside);
        }
        if !gap.is_finite() {
            issues.push(json!({"code":"missing_parent","id":s.id,"parent":parent}));
        } else if gap > 0.018 {
            issues.push(json!({"code":"floating","id":s.id,"mirrored":s.side,"parent":parent,"gap":gap}));
        } else if buried > 0.85 {
            issues.push(json!({"code":"buried","id":s.id,"mirrored":s.side,"parent":parent,"fraction":buried}));
        }
    }
    for a in &bp.attachments {
        let count = meshes.iter().filter(|s| s.id == Some(a.id)).count();
        if count < a.instance_count() {
            issues.push(json!({"code":"missing_geometry","id":a.id,"instances":count}));
        }
    }
    for (i, s) in meshes.iter().enumerate() {
        if s.id.is_none() {
            continue;
        }
        for (j, o) in meshes[..i].iter().enumerate() {
            if o.id.is_none() || parent_ids[i] == o.id || parent_ids[j] == s.id || !s.overlaps(o) {
                continue;
            }
            let r = s.probe(o);
            let q = o.probe(s);
            let fraction = r.inside.max(q.inside);
            let depth = r.depth.max(q.depth);
            if (fraction >= 0.10 && depth > 0.005) || s.coincident(o) {
                issues.push(json!({"code":"clipping","id":s.id,"mirrored":s.side,"other":o.id,"other_mirrored":o.side,"fraction":fraction,"depth":depth}));
            }
        }
    }
    if activity == AnimationActivity::Idle {
        let lowest = feet.iter().map(|(_, y)| *y).fold(f32::INFINITY, f32::min);
        for (s, y) in feet {
            if y - lowest > 0.06 {
                issues.push(json!({"code":"uneven_feet","id":s.id,"mirrored":s.side,"height_difference":y-lowest}));
            }
        }
    }
    Ok(
        json!({"pose":activity,"expression":view.expression,"time":time,"speed":speed,"units":"metres","instances":instances,"findings":issues,"count":issues.len()}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posed_previews_are_reproducible_and_respect_camera_and_side() {
        let bp = CreatureBlueprint::default();
        let style = StudioTheme::default();
        let mut view = ViewOptions { size: [164, 116], ..default() };
        let render = |v: &ViewOptions| render_view(&bp, v, &style).unwrap();
        let original = render(&view);
        assert_eq!(original, render(&view));
        assert_eq!(&original[16..24], &[0, 0, 0, 164, 0, 0, 0, 116]);
        view.pose = AnimationActivity::Signaling;
        let posed = render(&view);
        assert_ne!(posed, original);
        view.time = 1.6;
        assert_ne!(posed, render(&view));
        view.focus = Some(bp.attachments.iter().find(|a| a.symmetry == SymmetryMode::BilateralX).unwrap().id);
        view.zoom = 2.;
        view.elevation = 26.;
        view.roll = 15.;
        let close = render(&view);
        view.mirrored = true;
        assert_ne!(close, render(&view));
        view.focus = Some(u32::MAX);
        assert!(render_view(&bp, &view, &style).is_err());
    }

    #[test]
    fn diagnostics_find_floating_overlapping_and_unpaired_meshes() {
        let mut bp = CreatureBlueprint::preset_blank();
        let check = |bp: &CreatureBlueprint| diagnose(bp, AnimationActivity::Idle, 0., 0.).unwrap()["findings"].clone();
        assert_eq!(check(&bp), json!([]));
        let mut bent = bp.clone();
        let BodyCore::SdfSpine { nodes, .. } = &mut bent.core else { unreachable!() };
        nodes[0].position[0] = 0.08;
        nodes[2].position = nodes[0].position;
        let report = check(&bent);
        for code in ["off_center_spine", "folded_spine"] {
            assert!(report.as_array().unwrap().iter().any(|v| v["code"] == code));
        }
        let view = ViewOptions { size: [128, 128], ..default() };
        let pick = pick_view(&bp, &view, [64, 64]).unwrap();
        assert!(pick["at"]["u"].is_number());
        assert_eq!(pick_view(&bp, &view, [0, 0]).unwrap(), Value::Null);
        let attach = json!({"version":1,"operations":[{"op":"attach","part":"eye-round","at":pick["at"]}]});
        ferracotta_core::edit::apply(&bp, attach.to_string().as_bytes(), |_| unreachable!()).unwrap();
        let part = json!({"op":"attach","part":"eye-round","symmetry":"single",
            "at":{"segment":1,"direction":[1,0,0],"t":0.5,"embed":-0.24}});
        let program = json!({"version":1,"operations":[part,part]});
        bp = ferracotta_core::edit::apply(&bp, program.to_string().as_bytes(), |_| unreachable!()).unwrap().blueprint;
        let findings = check(&bp);
        for code in ["floating", "unpaired", "clipping"] {
            assert!(findings.as_array().unwrap().iter().any(|v| v["code"] == code), "{code}: {findings}");
        }
    }
}
