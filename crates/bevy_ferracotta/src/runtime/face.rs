//! The realtime renderer and fixed-time previews use the same facial pose.
//! All offsets are relative to the original socket, including on imported parts.
use super::*;
use ferracotta_core::{AttachmentAnchor, ModularAttachment};

/// Soft lips can also bend across the face. The two pads use the same
/// falloff, including where their inner edges meet the mouth lining.
#[derive(Clone, Copy)]
pub(crate) struct LipCurve {
    span: f32,
    sculpt: bool,
}

impl LipCurve {
    pub(crate) fn for_part(part: &ModularAttachment) -> Option<Self> {
        if part.role != PartRole::Mouth {
            return None;
        }
        let span = if let Some(src) = &part.design.source {
            // Only a separately tagged soft muzzle, never an entire head.
            if !part.design.tag.as_ref().is_some_and(|tag| tag.kind.eq_ignore_ascii_case("muzzle")) {
                return None;
            }
            src.vertices.iter().map(|p| p[0].abs()).fold(0., f32::max) * 0.56
        } else {
            match part.part_id.as_str() {
                "mouth-underbite" => 0.235,
                "mouth-whisker" | "mouth-kit" | "mouth-skipper" => 0.145,
                "mouth-lips" => 0.092,
                _ => return None,
            }
        };
        (span > 1e-5).then_some(Self { span, sculpt: part.design.source.is_some() })
    }

    pub(crate) fn weight(self, p: [f32; 3]) -> f32 {
        let smooth = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let corner = smooth((p[0].abs() / self.span - 0.12) / 0.88);
        // Keep the nose bridge, outer cheek and the root of a sculpt seated.
        if self.sculpt {
            corner * (1. - smooth(p[1] / self.span * 1.6)) * (1. - smooth(p[0].abs() / self.span - 1.))
        } else {
            corner
        }
    }

    pub(crate) fn lift(self, driver: &CreatureAnimationDriver) -> f32 {
        use CreatureExpression::*;
        if driver.activity == AnimationActivity::Sleeping {
            return 0.;
        }
        self.span
            * match driver.expression {
                Neutral => 0.,
                Happy => 0.103,
                Tired => -0.17,
                Afraid => -0.38,
                Pained => -0.425,
                Curious => -0.04,
                Hungry => -0.12,
                Energized => 0.065,
            }
    }

    // Each existing influence gets a second joint translated by the same
    // local amount. Bending never changes the original share of jaw motion.
    pub(crate) fn bind(self, mesh: &mut ferracotta_core::BakedMesh, lower: bool) {
        for (i, &p) in mesh.positions.iter().enumerate() {
            let w = self.weight(p);
            if lower {
                let [jaw, pad, _, _] = mesh.joint_weights[i];
                mesh.joint_indices[i] = [0, 1, 2, 3];
                mesh.joint_weights[i] = [jaw * (1. - w), pad * (1. - w), jaw * w, pad * w];
            } else {
                mesh.joint_indices[i] = [0, 1, 0, 0];
                mesh.joint_weights[i] = [1. - w, w, 0., 0.];
            }
        }
    }
}

// Ease only the expression. Both endpoints use this frame's IK, gaze and
// activity so a running creature's face never trails behind its body.
#[derive(Clone, Copy)]
pub(super) struct Transition {
    from: CreatureExpression,
    progress: f32,
}

impl CreatureVisualRig {
    pub(super) fn advance_expression(&mut self, driver: &CreatureAnimationDriver) {
        let Some(last) =
            self.last_driver.as_ref().filter(|_| !driver.paused && driver.activity != AnimationActivity::Sleeping)
        else {
            self.expression_change = None;
            return;
        };
        if last.expression != driver.expression {
            self.expression_change = Some(Transition { from: last.expression, progress: 0. });
        }
        if let Some(change) = &mut self.expression_change {
            change.progress += self.since_pose / 0.18;
            if change.progress >= 1. {
                self.expression_change = None;
            }
        }
    }

    pub(super) fn prior_expression(&self, driver: &CreatureAnimationDriver) -> Option<(CreatureAnimationDriver, f32)> {
        let Transition { from, progress: t } = self.expression_change?;
        Some((CreatureAnimationDriver { expression: from, ..driver.clone() }, t * t * (3. - 2. * t)))
    }

    pub(super) fn lid_position(&self, driver: &CreatureAnimationDriver) -> u8 {
        let step = eye_step(driver, self.tier);
        let Some((old, t)) = self.prior_expression(driver) else { return step };
        let prior = eye_step(&old, self.tier);
        (prior as f32 + (step as f32 - prior as f32) * t).round() as u8
    }
}

fn express(tf: &mut Transform, part: &ModularAttachment, mirrored: bool, driver: &CreatureAnimationDriver, sleep: f32) {
    use CreatureExpression::*;
    let t = driver.time_sec;
    // Imported pairs can be two separately authored parts (both unmirrored).
    let mirror_sign = if mirrored { -1. } else { 1. };
    let side = if tf.translation.x.abs() > 0.001 { tf.translation.x.signum() } else { mirror_sign };
    if sleep > 0. {
        let socket = Vec3::from_array(part.local_socket(mirrored)) * tf.scale;
        let turn = Quat::from_array(ferracotta_core::ik::sleep_rotation(part, tf.translation.x, sleep));
        let offset = tf.rotation * socket;
        tf.translation += offset - turn * offset;
        tf.rotation = turn * tf.rotation;
    }
    let mood = if driver.activity == AnimationActivity::Sleeping { Neutral } else { driver.expression };
    match part.role {
        PartRole::HearingOrgan => {
            let tilt = match mood {
                Afraid => 0.72,
                Pained => 0.52 + side * 0.14,
                Tired => 0.40,
                Curious => -0.20 + side * 0.24,
                Happy => -0.14,
                Hungry => 0.14,
                Energized => -0.32 + 0.08 * (t * 7.).sin(),
                Neutral => 0.,
            };
            let flick = (t * 2.15 + side * 0.73).sin().max(0.).powi(34);
            let relax = if driver.activity == AnimationActivity::Sleeping { 0.6 } else { 0. };
            tf.rotate_local_x(tilt + relax + 0.04 * (t * 3.1).sin() + 0.16 * flick);
            tf.rotate_local_z(side * (0.04 * (t * 2.1 + side).sin() + 0.12 * flick + tilt * 0.6));
        }
        // A single imported brow piece can span both eyes. Lift the arch as
        // a unit, with a small tilt when one eye leads.
        PartRole::ArmorOrOrnament if part.design.tag.as_ref().is_some_and(|t| t.kind.eq_ignore_ascii_case("brows")) => {
            let (lift, roll) = match mood {
                Neutral => (0., 0.),
                Happy => (0.008, 0.),
                Tired => (-0.022, 0.),
                Afraid => (0.027, 0.),
                Pained => (-0.025, -0.06),
                Curious => (0.007, 0.118),
                Hungry => (-0.011, 0.),
                Energized => (0.024, 0.),
            };
            tf.translation.y += tf.scale.y * lift;
            tf.rotate_z(roll);
        }
        PartRole::VisionOrgan | PartRole::ArmorOrOrnament
            if part.role == PartRole::VisionOrgan || matches!(part.part_id.as_str(), "brow-arch" | "lash-fan") =>
        {
            // Measured in the eye's frame: height, lift, outer-corner slope
            // and downward gaze. Imported eyes may sit in an open socket,
            // so their outline has less room to move than a catalog eye.
            let sculpt = part.design.source.is_some();
            let (height, lift, slope, look_down): (f32, f32, f32, f32) = match mood {
                Neutral => (1., 0., 0., 0.),
                Happy => (0.88, 0.008, -0.07, -0.035),
                Tired => (0.88, -0.009, -0.17, 0.14),
                Afraid => (1.19, 0.009, -0.30, -0.085),
                Pained => (0.74 + 0.08 * side, -0.005, -0.24, 0.09),
                Curious => (1.04 + side * 0.13, 0.003 + 0.012 * side, 0.16 * side, -0.055),
                Hungry => (0.93, -0.004, 0.13, 0.15 + 0.035 * (5.3 * t).sin()),
                Energized => (1.16, 0.009 + 0.002 * (7. * t).sin(), 0.095, -0.05),
            };
            let outward = side * (tf.rotation * Vec3::X).x.signum();
            let travel = if sculpt {
                0.14
            } else if part.part_id == "brow-arch" {
                1.8
            } else {
                1.
            };
            tf.translation += tf.rotation * Vec3::Y * (tf.scale.y * lift * travel);
            tf.rotate_local_z(slope * outward * if sculpt { 0.26 } else { 1. });
            if part.role == PartRole::VisionOrgan {
                let pitch = if sculpt {
                    // The surrounding rim is part of the same sculpt. Move
                    // the gaze gently and let the cover do the squinting.
                    tf.scale.y *= 1. + 0.24 * (height - 1.).max(0.);
                    let sign = if crate::mesh_convert::inward_socket(part) { -1. } else { 1. };
                    look_down * sign * 0.22
                } else {
                    tf.scale.y *= height;
                    // When looking up the upper rim recedes into the head.
                    tf.translation += tf.rotation * Vec3::Z * (tf.scale.y * 0.09 * (-look_down).max(0.));
                    look_down
                };
                tf.rotate_local_y(driver.gaze.x.clamp(-1., 1.) * 0.12);
                tf.rotate_local_x(driver.gaze.y.clamp(-1., 1.) * 0.08 + pitch);
            }
        }
        PartRole::ChemicalSensor | PartRole::Mouth => {
            // The nose is part of the upper lip on several catalog muzzles.
            // Move that bridge too. A separate nose gets an extra sniff.
            let sniff = (t * 8.2).sin();
            let (width, lift, pitch, roll) = match mood {
                Neutral => (1., 0., 0., 0.),
                Happy => (1.09, 0.006, -0.045, 0.),
                Tired => (0.97, -0.007, 0.08, 0.),
                Afraid => (0.86, -0.008, -0.06, 0.),
                Pained => (1.04, 0.003, 0.05, 0.075),
                Curious => (0.98, 0.006, -0.09, -0.04),
                Hungry => (0.95, 0.003 * sniff, -0.04 + 0.045 * sniff, 0.),
                Energized => (1.07, 0.008 + 0.002 * (t * 7.).sin(), -0.085, 0.),
            };
            tf.translation.y += tf.scale.y * lift;
            tf.scale.x *= width;
            if part.role == PartRole::Mouth && part.design.source.is_some() {
                // A sculpted muzzle has no hinge. Squash or stretch the
                // whole pad without pulling apart its painted mouth.
                tf.scale.y *= match mood {
                    Tired | Pained => 0.83,
                    Afraid => 1.13,
                    Energized => 1.08,
                    Happy => 0.95,
                    _ => 1.,
                };
            }
            tf.rotate_local_x(pitch);
            tf.rotate_local_z(roll);
            if part.role == PartRole::ChemicalSensor {
                let amplitude = if matches!(mood, Curious | Hungry) { 0.005 } else { 0.0018 };
                tf.translation.y += tf.scale.y * amplitude * sniff;
            }
        }
        PartRole::WingOrFin => tf.rotate_local_z(mirror_sign * (t * 3.5).sin() * 0.084 * (1. - sleep)),
        _ => {}
    }
}

/// Compose each ancestor around its own posed socket, inside out. Lookup
/// provides the unanimated transform, so the result never depends on order.
pub(crate) fn pose_part(
    mut tf: Transform,
    part: &ModularAttachment,
    mirrored: bool,
    driver: &CreatureAnimationDriver,
    sleep: f32,
    bp: &CreatureBlueprint,
    mut lookup: impl FnMut(&ModularAttachment, bool) -> Option<(Transform, bool)>,
) -> Transform {
    express(&mut tf, part, mirrored, driver, sleep);
    let mut child = part;
    let mut side = mirrored;
    while let AttachmentAnchor::PartSurface { parent_attachment_id, .. } = child.anchor {
        let Some(parent) = bp.attachments.iter().find(|a| a.id == parent_attachment_id) else { break };
        let Some((base, resolved_side)) = lookup(parent, side) else { break };
        side = resolved_side;
        let mut animated = base;
        express(&mut animated, parent, side, driver, sleep);
        if animated != base {
            let offset = base.rotation.inverse() * (tf.translation - base.translation);
            tf.translation = animated.translation + animated.rotation * (offset * (animated.scale / base.scale));
            tf.rotation = animated.rotation * base.rotation.inverse() * tf.rotation;
        }
        child = parent;
    }
    tf
}

pub(crate) fn jaw_angle(driver: &CreatureAnimationDriver) -> f32 {
    use CreatureExpression::*;
    let t = driver.time_sec;
    let activity = match driver.activity {
        AnimationActivity::Signaling => 0.30 + 0.19 * (t * 13.).sin(),
        AnimationActivity::Interacting => 0.21 + 0.20 * (t * 9.6).sin(),
        AnimationActivity::Afraid | AnimationActivity::Hurt => 0.33,
        AnimationActivity::Moving => 0.08 + 0.16 * driver.speed.clamp(0., 1.) + 0.07 * (t * 8.5).cos(),
        AnimationActivity::Sleeping => return 0.06 + 0.05 * (t * 2.2).cos(),
        _ => 0.017 * (1. + (t * 2.4).sin()),
    };
    // Let an expression read during a walk or a call without cancelling the
    // action's rhythm. Sleeping always wins over a previous mood.
    let opening = match driver.expression {
        Neutral => return activity,
        Happy => 0.26 + 0.035 * (t * 3.6).sin(),
        Tired => 0.08 + 0.16 * (t * 1.7).sin().max(0.).powi(4),
        Afraid => 0.42 + 0.025 * (t * 8.5).sin(),
        Pained => 0.10 + 0.035 * (t * 6.5).sin(),
        Curious => 0.12 + 0.04 * (t * 2.7).sin(),
        Hungry => 0.21 + 0.16 * (t * 5.3).sin(),
        Energized => 0.38 + 0.085 * (t * 7.).sin(),
    };
    (opening + activity * (1. - opening / 0.49)).min(0.49)
}

pub(crate) fn apply_jaw_hinge(tf: &mut Transform, part_id: &str, jaw: f32) {
    let Some(hinge) = ferracotta_core::mesher::jaw_hinge(part_id) else { return };
    let pivot = Vec3::from_array(hinge.pivot) * tf.scale;
    let r = Quat::from_rotation_x(jaw * hinge.angle_scale);
    tf.translation += tf.rotation * (pivot - r * pivot);
    tf.rotation *= r;
}
