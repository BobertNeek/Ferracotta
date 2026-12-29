use super::*;
use bevy::{
    asset::AssetPlugin,
    mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
};

pub(crate) fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<SkinnedMeshInverseBindposes>()
        .init_asset::<Shader>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .add_plugins(FerracottaRuntimePlugin { mesh_config: MeshConfig::INTERACTIVE });
    app
}

#[test]
fn ornaments_follow_both_flapping_wings_in_parent_space() {
    use ferracotta_core::{topology, AttachmentAnchor, SymmetryMode};
    let catalog = PartCatalog::starter_library();
    let mut bp = CreatureBlueprint::preset_blank();
    let wing = topology::place(
        &mut bp,
        catalog.get("wing-bat").unwrap(),
        None,
        AttachmentAnchor::SdfSurface { spine_segment: 0, t: 0.6, radial_dir: [1., 0.2, 0.], embed_depth: 0.02 },
        SymmetryMode::BilateralX,
    )
    .unwrap();
    let mut parent = wing;
    for _ in 0..2 {
        parent = topology::place(
            &mut bp,
            catalog.get("horn-curved").unwrap(),
            None,
            AttachmentAnchor::PartSurface {
                parent_attachment_id: parent,
                local_offset: [0.19, 0.1, 0.04],
                local_normal: [0., 0., 1.],
                embed_depth: 0.01,
                parent_mirrored: false,
            },
            SymmetryMode::BilateralX,
        )
        .unwrap();
    }
    bp.attachments.reverse();
    let mut app = app();
    let actor = app
        .world_mut()
        .spawn((
            CreatureBlueprintComponent::new(bp),
            RenderTier::Near,
            CreatureAnimationDriver { paused: true, ..default() },
        ))
        .id();
    let sample = |app: &App, side| {
        let w = app.world();
        let rig = w.get::<CreatureVisualRig>(actor).unwrap();
        let get = |id| *w.get::<Transform>(rig.parts[&PartKey::Part(id, side)].entity).unwrap();
        let (a, b) = (get(wing), get(parent));
        (a.rotation, a.rotation.inverse() * (b.translation - a.translation), a.rotation.inverse() * b.rotation)
    };
    app.update();
    let before = [false, true].map(|side| sample(&app, side));
    app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap().time_sec = 0.45;
    app.update();
    for (side, (rot, offset, orientation)) in [false, true].into_iter().zip(before) {
        let (next, p, q) = sample(&app, side);
        assert!(rot.angle_between(next) > 0.07);
        assert!(p.distance(offset) < 1e-5);
        assert!(q.dot(orientation).abs() > 0.99999);
    }
}

#[test]
fn shared_limb_handles_survive_motion_and_pause_without_owning_host_children() {
    let mut app = app();
    let actor = app
        .world_mut()
        .spawn((CreatureBlueprintComponent::new(CreatureBlueprint::preset_biped()), RenderTier::Near))
        .id();
    let guest = app.world_mut().spawn((Transform::default(), ChildOf(actor))).id();
    app.update();
    let world = app.world();
    let rig = world.get::<CreatureVisualRig>(actor).unwrap();
    let root = rig.root;
    let arm = rig.parts[&PartKey::Part(4, false)].entity;
    let bone = world.get::<SkinnedMesh>(arm).unwrap().joints[1];
    let handle = world.get::<Mesh3d>(arm).unwrap().clone();
    let rest = *world.get::<Transform>(bone).unwrap();
    let mut driver = app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap();
    driver.paused = true;
    driver.activity = AnimationActivity::Signaling;
    driver.time_sec = 0.4;
    app.update();
    assert_ne!(rest, *app.world().get::<Transform>(bone).unwrap());
    app.world_mut().clear_trackers();
    app.update();
    assert!(!app.world().entity(bone).get_ref::<Transform>().unwrap().is_changed());
    assert_eq!(app.world().get::<Mesh3d>(arm).unwrap().0, handle.0);
    let bakes = app.world().resource::<CreatureMeshCache>().limb_bakes;
    let mut data = app.world_mut().get_mut::<CreatureBlueprintComponent>(actor).unwrap();
    data.blueprint.name.push('!');
    data.blueprint.coat.iris_rgb = [12, 32, 180];
    app.update();
    assert_eq!(app.world().resource::<CreatureMeshCache>().limb_bakes, bakes);
    assert_eq!(app.world().resource::<CreatureMeshCache>().field_bakes, 1);
    assert_eq!(app.world().get::<Mesh3d>(arm).unwrap().0, handle.0);
    assert_eq!(app.world().get::<CreatureVisualRig>(actor).unwrap().root, root);
    app.world_mut().entity_mut(actor).remove::<CreatureBlueprintComponent>();
    app.update();
    assert!(app.world().get_entity(root).is_err());
    assert!(app.world().get_entity(guest).is_ok());
    assert!(app.world().get::<CreatureVisualRig>(actor).is_none());
}

#[test]
fn invalid_updates_hold_the_last_good_pose_and_recover_on_repair() {
    let mut app = app();
    let good = CreatureBlueprint::preset_biped();
    let mut bad = good.clone();
    bad.attachments.iter_mut().find_map(|a| a.limb_chain.as_mut()).unwrap().segments.clear();
    let actor = app.world_mut().spawn(CreatureBlueprintComponent::new(bad.clone())).id();
    app.update();
    assert!(app.world().get::<CreatureBuildError>(actor).is_some());
    assert!(app.world().get::<CreatureVisualRig>(actor).is_none());

    app.world_mut().get_mut::<CreatureBlueprintComponent>(actor).unwrap().blueprint = good.clone();
    app.update();
    assert!(app.world().get::<CreatureBuildError>(actor).is_none());
    let root = app.world().get::<CreatureVisualRig>(actor).unwrap().root;
    let clock = app.world().get::<CreatureAnimationDriver>(actor).unwrap().time_sec;
    app.world_mut().get_mut::<CreatureBlueprintComponent>(actor).unwrap().blueprint = bad;
    app.update();
    app.update();
    assert!(app.world().get::<CreatureBuildError>(actor).is_some());
    assert_eq!(app.world().get::<CreatureAnimationDriver>(actor).unwrap().time_sec, clock);
    app.world_mut().get_mut::<CreatureBlueprintComponent>(actor).unwrap().blueprint = good;
    app.update();
    assert!(app.world().get::<CreatureBuildError>(actor).is_none());
    assert_eq!(app.world().get::<CreatureVisualRig>(actor).unwrap().root, root);
}

#[test]
fn tier_changes_preserve_host_and_rig_and_remove_distant_fur() {
    let mut app = app();
    let actor = app
        .world_mut()
        .spawn((CreatureBlueprintComponent::new(CreatureBlueprint::preset_biped()), RenderTier::Near))
        .id();
    app.world_mut().spawn((Camera3d::default(), bevy::render::view::NoIndirectDrawing));
    // A disabled secondary view should not force ordinary shell entities.
    app.world_mut().spawn((Camera3d::default(), Camera { is_active: false, ..default() }));
    app.update();
    let rig = app.world().get::<CreatureVisualRig>(actor).unwrap();
    let root = rig.root;
    assert_eq!(rig.parts[&PartKey::Body].shells.len(), 1);
    app.world_mut().entity_mut(actor).insert(RenderTier::Far);
    app.update();
    let rig = app.world().get::<CreatureVisualRig>(actor).unwrap();
    assert_eq!(rig.root, root);
    assert!(rig.parts.values().all(|p| p.shells.is_empty()));
}

#[test]
#[cfg(feature = "editor")]
fn fitted_sections_share_one_spine_and_do_not_take_the_bones_on_removal() {
    use ferracotta_core::{bake_body_mesh, ImportMode, SourceMesh};
    let field = bake_body_mesh(&CreatureBlueprint::preset_blank(), MeshConfig::INTERACTIVE);
    let source = SourceMesh {
        vertices: field.positions,
        triangles: field.indices.as_chunks::<3>().0.to_vec(),
        colors: vec![],
        rest: vec![],
        contacts: vec![],
    };
    let draft = crate::ImportDraft::from_mesh("Skinned", source, ImportMode::Creature).unwrap();
    let crate::Imported::Creature(bp) = draft.resolve(draft.plan()).unwrap() else { unreachable!() };
    let id = bp.attachments.iter().find(|a| bp.design.region(a).is_some()).unwrap().id;
    let mut app = app();
    let actor = app.world_mut().spawn((CreatureBlueprintComponent::new(*bp), RenderTier::Near)).id();
    app.update();
    let w = app.world();
    let rig = w.get::<CreatureVisualRig>(actor).unwrap();
    let e = rig.parts[&PartKey::Region(id)].entity;
    let torso = rig.parts[&PartKey::Body].entity;
    let bones = w.get::<SkinnedMesh>(torso).unwrap().joints.clone();
    assert_eq!(w.get::<SkinnedMesh>(e).unwrap().joints, bones);
    assert_eq!(w.get::<CreatureAttachmentMesh>(e).unwrap().attachment_id, id);
    let handle = w.get::<Mesh3d>(e).unwrap().clone();
    let bakes = w.resource::<CreatureMeshCache>().field_bakes;
    app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap().time_sec = 0.75;
    app.update();
    assert_eq!(app.world().get::<Mesh3d>(e).unwrap().0, handle.0);
    assert_eq!(app.world().resource::<CreatureMeshCache>().field_bakes, bakes);
    let mut data = app.world_mut().get_mut::<CreatureBlueprintComponent>(actor).unwrap();
    ferracotta_core::topology::delete(&mut data.blueprint, id);
    data.mark_dirty();
    app.update();
    assert!(app.world().get_entity(e).is_err());
    assert_eq!(app.world().get::<SkinnedMesh>(torso).unwrap().joints, bones);
    assert!(bones.iter().all(|j| app.world().get_entity(*j).is_ok()));
}

#[test]
fn both_hands_rest_palm_down_and_present_the_thumb_on_the_outside() {
    let mut app = app();
    let bp = CreatureBlueprint::preset_kilnivore();
    let bind = solve_creature_pose(&bp, AnimationActivity::Idle, 0., 0., 0.);
    let actor = app.world_mut().spawn((CreatureBlueprintComponent::new(bp), RenderTier::Near)).id();
    app.update();
    for (activity, up) in
        [(AnimationActivity::Idle, false), (AnimationActivity::Inspecting, true), (AnimationActivity::Idle, false)]
    {
        let mut driver = app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap();
        driver.activity = activity;
        driver.paused = true;
        driver.time_sec = 0.2;
        app.update();
        let w = app.world();
        let rig = w.get::<CreatureVisualRig>(actor).unwrap();
        for hand in bind.limbs.iter().filter(|x| x.attachment_id == 4) {
            let piece = &rig.parts[&PartKey::Part(4, hand.mirrored)];
            let wrist = w.get::<SkinnedMesh>(piece.entity).unwrap().joints[2];
            let rot = w.get::<Transform>(wrist).unwrap().rotation;
            let side = hand.joints[2][0].signum();
            let fingers = Vec3::from_array(hand.joints[2]) - Vec3::from_array(hand.joints[1]);
            let (thumb, palm) = ferracotta_core::mesher::hand_axes(fingers.to_array(), side);
            let lateral = side * (rot * Vec3::from_array(thumb)).x;
            let vertical = (rot * Vec3::from_array(palm)).y;
            assert_eq!(lateral > 0., up, "{activity:?} thumb {lateral}");
            assert_eq!(vertical > 0., up, "{activity:?} palm {vertical}");
            assert!(vertical.abs() > 0.16 && lateral.abs() > 0.42, "{activity:?} thumb {lateral} palm {vertical}");
            if !up {
                assert!((rot * Vec3::from_array(palm)).x * side < -0.30);
            }
        }
    }
}

#[test]
fn a_nearby_studio_camera_does_not_raise_the_games_detail_level() {
    let mut app = app();
    let actor = app.world_mut().spawn(CreatureBlueprintComponent::new(CreatureBlueprint::preset_biped())).id();
    app.world_mut().spawn((
        Camera3d::default(),
        Transform::from_xyz(150., 0., 0.),
        GlobalTransform::from_xyz(150., 0., 0.),
    ));
    app.world_mut().spawn((Camera3d::default(), StudioCamera));
    app.update();
    assert_eq!(app.world().get::<CreatureVisualRig>(actor).unwrap().tier, RenderTier::Far);
}

#[test]
fn provisional_limbs_are_posed_and_removed_without_rebaking_the_body() {
    use ferracotta_core::{AttachmentAnchor, PartCatalog, SymmetryMode};
    let mut app = app();
    let original = CreatureBlueprint::preset_serpent();
    let actor = app.world_mut().spawn((CreatureBlueprintComponent::new(original.clone()), RenderTier::Near)).id();
    app.update();
    let rig = app.world().get::<CreatureVisualRig>(actor).unwrap();
    let root = rig.root;
    let body = rig.body_entity;
    let original_body = app.world().get::<Mesh3d>(body).unwrap().clone();
    let saved_digest = rig.last_digest;
    let bakes = app.world().resource::<CreatureMeshCache>().field_bakes;
    let mut draft = original.clone();
    let catalog = PartCatalog::starter_library();
    let leg = catalog.get("leg-stout").unwrap();
    let id = ferracotta_core::topology::place(
        &mut draft,
        leg,
        None,
        AttachmentAnchor::SdfSurface {
            spine_segment: 3,
            t: 0.68,
            radial_dir: [1., 0., 0.],
            embed_depth: leg.default_embed_depth,
        },
        SymmetryMode::BilateralX,
    )
    .unwrap();
    let preview = std::sync::Arc::new(draft.clone());
    app.world_mut().entity_mut(actor).insert(PlacementPreview(preview.clone()));
    app.update();
    let rig = app.world().get::<CreatureVisualRig>(actor).unwrap();
    let left = rig.parts[&PartKey::Part(id, true)].entity;
    let right = rig.parts[&PartKey::Part(id, false)].entity;
    assert_ne!(left, right);
    assert_eq!(rig.last_pose.as_ref().unwrap().limbs.iter().filter(|l| l.attachment_id == id).count(), 2);
    assert_eq!(app.world().get::<CreatureBlueprintComponent>(actor).unwrap().blueprint, original);
    assert_eq!(app.world().get::<Mesh3d>(body).unwrap().0, original_body.0);
    assert_eq!(app.world().resource::<CreatureMeshCache>().field_bakes, bakes);
    app.world_mut().entity_mut(actor).remove::<PlacementPreview>();
    app.update();
    let rig = app.world().get::<CreatureVisualRig>(actor).unwrap();
    assert_eq!(rig.root, root);
    assert_eq!(rig.last_digest, saved_digest);
    assert!(app.world().get_entity(left).is_err() && app.world().get_entity(right).is_err());
    app.world_mut().entity_mut(actor).insert(PlacementPreview(preview));
    app.update();
    app.world_mut().entity_mut(actor).remove::<PlacementPreview>();
    let mut comp = app.world_mut().get_mut::<CreatureBlueprintComponent>(actor).unwrap();
    comp.blueprint = draft.clone();
    comp.mark_dirty();
    app.update();
    let rig = app.world().get::<CreatureVisualRig>(actor).unwrap();
    assert!(!rig.previewing);
    assert_eq!(rig.last_digest, draft.visual_digest());
    assert!(rig.parts.contains_key(&PartKey::Part(id, false)));
    assert!(app.world().resource::<CreatureMeshCache>().field_bakes > bakes);
}

#[test]
fn flat_foot_keeps_locomotion_feet_level_and_tail_fin_follows_bone() {
    use ferracotta_core::SymmetryMode;
    let mut app = app();
    let catalog = ferracotta_core::PartCatalog::starter_library();
    let mut bp = CreatureBlueprint::preset_blank();
    let add_part = |bp: &mut CreatureBlueprint, id: &str, seg: u8, dir: [f32; 3], sym: SymmetryMode| {
        let desc = catalog.get(id).expect("catalog part");
        ferracotta_core::topology::place(
            bp,
            desc,
            None,
            ferracotta_core::AttachmentAnchor::SdfSurface {
                spine_segment: seg,
                t: 0.5,
                radial_dir: dir,
                embed_depth: desc.default_embed_depth,
            },
            sym,
        )
        .unwrap()
    };
    let talon_id = add_part(&mut bp, "leg-digitigrade", 0, [1., -0.3, 0.], SymmetryMode::BilateralX);
    let web_id = add_part(&mut bp, "leg-stout", 0, [1., -0.3, 0.], SymmetryMode::BilateralX);
    bp.attachments.iter_mut().find(|a| a.id == web_id).unwrap().limb_chain.as_mut().unwrap().end_effector =
        ferracotta_core::EndEffectorKind::Webbed;
    let pad_id = add_part(&mut bp, "leg-stout", 1, [1., -0.3, 0.], SymmetryMode::BilateralX);
    bp.attachments.iter_mut().find(|a| a.id == pad_id).unwrap().limb_chain.as_mut().unwrap().end_effector =
        ferracotta_core::EndEffectorKind::Pad;
    let flipper_leg_id = add_part(&mut bp, "leg-stout", 1, [1., -0.3, 0.], SymmetryMode::BilateralX);
    bp.attachments.iter_mut().find(|a| a.id == flipper_leg_id).unwrap().limb_chain.as_mut().unwrap().end_effector =
        ferracotta_core::EndEffectorKind::Flipper;
    let tail_fin_id = add_part(&mut bp, "tail-fin", 0, [0., 0.1, 1.], SymmetryMode::Centerline);

    let actor = app.world_mut().spawn(CreatureBlueprintComponent::new(bp)).id();
    app.update();
    let rig = app.world().get::<CreatureVisualRig>(actor).unwrap();
    for (name, id) in [
        ("leg-digitigrade", talon_id),
        ("leg-frog", web_id),
        ("leg-gecko", pad_id),
        ("leg-stout flipper", flipper_leg_id),
    ] {
        let skin = rig.parts[&PartKey::Part(id, false)].skin.as_ref().expect("leg skin");
        assert!(skin.flat_foot, "{name} should enable flat_foot");
    }
    let tail_skin = rig.parts[&PartKey::Part(tail_fin_id, false)].skin.as_ref().expect("tail skin");
    assert!(!tail_skin.flat_foot, "tail-fin must follow its tail bone (flat_foot == false)");
}

#[test]
fn removing_creature_ground_while_paused_restores_authored_pose() {
    let mut app = app();
    let ramp =
        CreatureGround::triangles(vec![[Vec3::new(-2., -0.4, -2.), Vec3::new(2., 0.4, -2.), Vec3::new(0., 0., 2.)]]);
    let actor = app
        .world_mut()
        .spawn((
            CreatureBlueprintComponent::new(CreatureBlueprint::preset_biped()),
            CreatureAnimationDriver { paused: true, ..default() },
            RenderTier::Near,
            ramp,
        ))
        .id();
    app.update();
    let grounded_pose = app.world().get::<CreatureVisualRig>(actor).unwrap().last_pose.clone().unwrap();

    // Remove CreatureGround while paused — feet must revert to the level authored pose on next update.
    app.world_mut().entity_mut(actor).remove::<CreatureGround>();
    app.update();
    let ungrounded_pose = app.world().get::<CreatureVisualRig>(actor).unwrap().last_pose.clone().unwrap();
    let foot_y = |pose: &ferracotta_core::SolvedCreaturePose| -> Vec<f32> {
        pose.limbs
            .iter()
            .filter(|l| l.role == ferracotta_core::PartRole::LocomotionLimb)
            .map(|l| l.joints.last().unwrap()[1])
            .collect()
    };
    let g = foot_y(&grounded_pose);
    let u = foot_y(&ungrounded_pose);
    assert!((g[0] - g[1]).abs() > 0.04, "ramp should offset left/right feet vertically: {g:?}");
    assert!((u[0] - u[1]).abs() < 0.01, "removing CreatureGround while paused failed to restore level pose: {u:?}");
}

#[test]
fn multi_creature_isolation_and_lod_auto_distance_switching() {
    let mut app = app();
    let cam = app.world_mut().spawn((Camera3d::default(), Transform::from_xyz(0., 1., 2.))).id();
    let a = app
        .world_mut()
        .spawn((CreatureBlueprintComponent::new(CreatureBlueprint::preset_biped()), RenderTier::Auto))
        .id();
    let b = app
        .world_mut()
        .spawn((
            CreatureBlueprintComponent::new(CreatureBlueprint::preset_biped()),
            Transform::from_xyz(1.2, 0., 0.),
            RenderTier::Auto,
        ))
        .id();
    app.update();
    assert_eq!(app.world().get::<CreatureVisualRig>(a).unwrap().tier, RenderTier::Near);
    assert_eq!(app.world().get::<CreatureVisualRig>(b).unwrap().tier, RenderTier::Near);

    // Move camera past Mid threshold (> 4.8 * 1.10) then Far threshold (> 10.5 * 1.10).
    *app.world_mut().get_mut::<Transform>(cam).unwrap() = Transform::from_xyz(0., 1., 7.5);
    app.update();
    app.update();
    assert_eq!(app.world().get::<CreatureVisualRig>(a).unwrap().tier, RenderTier::Mid);
    *app.world_mut().get_mut::<Transform>(cam).unwrap() = Transform::from_xyz(0., 1., 14.0);
    app.update();
    app.update();
    assert_eq!(app.world().get::<CreatureVisualRig>(a).unwrap().tier, RenderTier::Far);

    // Despawning creature A leaves creature B's rig & body handle completely intact.
    let b_body = app.world().get::<CreatureVisualRig>(b).unwrap().body_entity;
    app.world_mut().entity_mut(a).despawn();
    app.update();
    assert!(app.world().get_entity(b_body).is_ok());
    assert_eq!(app.world().get::<CreatureVisualRig>(b).unwrap().body_entity, b_body);
}

fn imported_eye_pair() -> (CreatureBlueprint, u32) {
    let mut bp = CreatureBlueprint::preset_biped();
    let eye = bp.attachments.iter_mut().find(|a| a.role == PartRole::VisionOrgan).unwrap();
    eye.part_id = "mesh".into();
    eye.symmetry = ferracotta_core::SymmetryMode::BilateralX;
    eye.scale = [0.8, 1.15, 0.65];
    eye.design.morph = [0.25, -0.2, 0.4];
    eye.design.flipped = true;
    eye.design.pigment = Some([255; 3]);
    eye.design.source = Some(std::sync::Arc::new(ferracotta_core::SourceMesh {
        // An asymmetric, oblique sculpt. An AABB-fitted round template
        // cannot preserve its four faces or its asymmetric silhouette.
        vertices: vec![[-0.08, 0., 0.], [0.08, 0.012, 0.], [-0.01, 0.06, 0.], [0.02, 0.015, 0.04]],
        triangles: vec![[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]],
        colors: vec![[15, 65, 145]; 4],
        rest: vec![],
        contacts: vec![],
    }));
    let eye_id = eye.id;
    (bp, eye_id)
}

#[test]
fn sleeping_closes_imported_eyes_without_changing_their_surface() {
    let mut app = app();
    let (bp, eye_id) = imported_eye_pair();
    let original = bp.clone();
    let actor = app
        .world_mut()
        .spawn((
            CreatureBlueprintComponent::new(bp),
            CreatureAnimationDriver { paused: true, ..default() },
            RenderTier::Near,
        ))
        .id();
    app.update();
    app.update();
    let world = app.world_mut();
    let eyes: Vec<_> = world
        .query::<(Entity, &CreatureAttachmentMesh, &Eyelids)>()
        .iter(world)
        .filter(|(_, p, l)| p.attachment_id == eye_id && l.imported)
        .map(|(e, p, l)| (e, p.mirrored, l.open.clone()))
        .collect();
    assert_eq!(eyes.len(), 2);
    assert_ne!(eyes[0].1, eyes[1].1);
    let other_meshes: Vec<_> = world
        .query::<(Entity, &CreatureAttachmentMesh, &Mesh3d)>()
        .iter(world)
        .filter(|(_, p, _)| p.attachment_id != eye_id)
        .map(|(e, _, m)| (e, m.0.clone()))
        .collect();
    assert!(!other_meshes.is_empty());

    let gloss = world.resource::<CreatureTextureLibrary>().eye_gloss_material.clone();
    let lid = world.resource::<crate::textures::ImportedLidMaterial>().0.clone();
    assert_ne!(gloss, lid);
    for activity in [AnimationActivity::Sleeping, AnimationActivity::Idle] {
        app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap().activity = activity;
        app.update();
        let world = app.world();
        let meshes = world.resource::<Assets<Mesh>>();
        for (entity, _, open) in &eyes {
            let current = &world.get::<Mesh3d>(*entity).unwrap().0;
            assert_eq!(current == open, activity == AnimationActivity::Idle);
            let finish = &world.get::<MeshMaterial3d<StandardMaterial>>(*entity).unwrap().0;
            assert_eq!(finish, if activity == AnimationActivity::Sleeping { &lid } else { &gloss });
            assert_eq!(world.get::<Transform>(*entity).unwrap().scale, Vec3::new(0.8, 1.15, 0.65));
            let open_mesh = meshes.get(open).unwrap();
            let current_mesh = meshes.get(current).unwrap();
            // The cover and open eye have identical local triangles even
            // after the nonlinear morph and independent mirrored bake.
            assert_eq!(current_mesh.count_vertices(), 4);
            for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
                assert_eq!(current_mesh.attribute(attribute).unwrap(), open_mesh.attribute(attribute).unwrap());
            }
            assert_eq!(current_mesh.indices().unwrap(), open_mesh.indices().unwrap());
            if activity == AnimationActivity::Sleeping {
                assert_ne!(current_mesh.attribute(Mesh::ATTRIBUTE_COLOR), open_mesh.attribute(Mesh::ATTRIBUTE_COLOR));
            }
        }
        // Sleep changes neither the other attachments nor the saved design.
        for (entity, handle) in &other_meshes {
            assert_eq!(&world.get::<Mesh3d>(*entity).unwrap().0, handle);
        }
        assert_eq!(world.get::<CreatureBlueprintComponent>(actor).unwrap().blueprint, original);
    }
}

#[test]
fn squinting_an_imported_eye_preserves_the_painted_pupil_and_socket() {
    use bevy::mesh::VertexAttributeValues;
    let mut app = app();
    let (mut bp, id) = imported_eye_pair();
    let eye = bp.attachments.iter_mut().find(|a| a.id == id).unwrap();
    let src = std::sync::Arc::make_mut(eye.design.source.as_mut().unwrap());
    src.vertices[3][1] = 0.027;
    src.colors[3] = [8, 14, 27];
    let actor = app
        .world_mut()
        .spawn((
            CreatureBlueprintComponent::new(bp),
            CreatureAnimationDriver { paused: true, expression: CreatureExpression::Tired, ..default() },
            RenderTier::Studio,
        ))
        .id();
    app.update();
    let world = app.world_mut();
    let eyes: Vec<_> = world
        .query::<(Entity, &Eyelids, &Mesh3d)>()
        .iter(world)
        .filter(|(_, lids, _)| lids.imported)
        .map(|(e, lids, m)| (e, lids.open.clone(), m.0.clone()))
        .collect();
    assert_eq!(eyes.len(), 2);
    let assets = world.resource::<Assets<Mesh>>();
    for (_, open, squint) in &eyes {
        let eye = assets.get(open).unwrap();
        let lid = assets.get(squint).unwrap();
        let [base, divided] = [eye, lid].map(|m| match m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap() {
            VertexAttributeValues::Float32x3(p) => p,
            _ => panic!("expected vertex positions"),
        });
        assert!(divided.len() > base.len());
        assert_eq!(&divided[..base.len()], base);
        let (seams, remainder) = divided[base.len()..].as_chunks::<2>();
        assert!(remainder.is_empty());
        for [inner, outer] in seams {
            assert_eq!(inner, outer, "the two sides of a crease must meet");
        }
        let [before, after] = [eye, lid].map(|m| match m.attribute(Mesh::ATTRIBUTE_COLOR).unwrap() {
            VertexAttributeValues::Float32x4(c) => c,
            _ => panic!("expected vertex colors"),
        });
        assert_eq!(before[3], after[3], "pupil");
        assert_ne!(before[2], after[2], "upper lid");
    }
    for (expr, closed) in [(CreatureExpression::Neutral, false), (CreatureExpression::Tired, true)] {
        app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap().expression = expr;
        app.update();
        for (e, open, squint) in &eyes {
            assert_eq!(&app.world().get::<Mesh3d>(*e).unwrap().0, if closed { squint } else { open });
        }
    }
}

#[test]
fn sleeping_imported_eye_updates_when_only_the_coat_changes() {
    let mut app = app();
    let (bp, _) = imported_eye_pair();
    let actor = app
        .world_mut()
        .spawn((
            CreatureBlueprintComponent::new(bp),
            CreatureAnimationDriver { activity: AnimationActivity::Sleeping, paused: true, ..default() },
            RenderTier::Near,
        ))
        .id();
    app.update();
    app.update();
    let world = app.world_mut();
    let (eye, lids, mesh) =
        world.query::<(Entity, &Eyelids, &Mesh3d)>().iter(world).find(|(_, l, _)| l.imported).unwrap();
    let (open, closed) = (lids.open.clone(), mesh.0.clone());
    assert_ne!(open, closed);
    let mut component = world.get_mut::<CreatureBlueprintComponent>(actor).unwrap();
    component.blueprint.coat.primary_rgb = [42, 150, 175];
    component.mark_dirty();
    app.update();
    let world = app.world();
    assert_eq!(world.get::<Eyelids>(eye).unwrap().open, open);
    let updated = &world.get::<Mesh3d>(eye).unwrap().0;
    assert_ne!(*updated, open);
    assert_ne!(*updated, closed);
    let assets = world.resource::<Assets<Mesh>>();
    assert_ne!(
        assets.get(updated).unwrap().attribute(Mesh::ATTRIBUTE_COLOR),
        assets.get(&closed).unwrap().attribute(Mesh::ATTRIBUTE_COLOR)
    );
}

#[test]
fn face_poses_move_both_sides_and_keep_the_jaw_bound_without_rebaking() {
    use CreatureExpression::*;
    let mut app = app();
    let bp = CreatureBlueprint::preset_kilnivore();
    let mouth = bp.attachments.iter().find(|p| p.role == PartRole::Mouth).unwrap().id;
    let eye = bp.attachments.iter().find(|p| p.role == PartRole::VisionOrgan).unwrap().id;
    let actor = app
        .world_mut()
        .spawn((
            CreatureBlueprintComponent::new(bp.clone()),
            CreatureAnimationDriver { paused: true, time_sec: 0.24, ..default() },
            RenderTier::Studio,
        ))
        .id();
    app.update();
    let world = app.world();
    let pieces = &world.get::<CreatureVisualRig>(actor).unwrap().parts;
    let upper = pieces[&PartKey::Part(mouth, false)].entity;
    let jaw = pieces[&PartKey::Jaw(mouth, false)].entity;
    let eyes = [false, true].map(|side| pieces[&PartKey::Part(eye, side)].entity);
    let bend = pieces[&PartKey::Part(mouth, false)].lip.unwrap().0;
    let chin = pieces[&PartKey::Jaw(mouth, false)].lip.unwrap().0;
    assert_eq!(world.get::<SkinnedMesh>(upper).unwrap().joints, [upper, bend]);
    assert_eq!(world.get::<SkinnedMesh>(jaw).unwrap().joints, [jaw, upper, chin, bend]);
    let handle = world.get::<Mesh3d>(jaw).unwrap().0.clone();
    let asset = world.resource::<Assets<Mesh>>().get(&handle).unwrap();
    assert!(asset.contains_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT));
    let mut results: Vec<[Transform; 4]> = vec![];
    for expression in [Neutral, Happy, Tired, Afraid, Pained, Curious, Hungry, Energized, Neutral] {
        app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap().expression = expression;
        app.update();
        let w = app.world();
        let pose = [eyes[0], eyes[1], upper, jaw].map(|e| *w.get::<Transform>(e).unwrap());
        let corner = w.get::<Transform>(bend).unwrap().translation.y;
        assert_eq!(w.get::<Transform>(chin).unwrap().translation.y, corner);
        match expression {
            Pained | Afraid => assert!(corner < -0.05),
            Happy | Energized => assert!(corner > 0.01),
            Neutral => assert_eq!(corner, 0.),
            _ => {}
        }
        assert_eq!(w.get::<Mesh3d>(jaw).unwrap().0, handle);
        assert_eq!(w.get::<CreatureBlueprintComponent>(actor).unwrap().blueprint, bp);
        if expression == Curious {
            assert!((pose[0].translation.y - pose[1].translation.y).abs() > 0.01);
        }
        if results.len() == 8 {
            assert_eq!(pose, results[0], "returning to calm must restore the bind pose");
        } else {
            for previous in &results {
                assert_ne!(pose[..2], previous[..2], "{expression:?} eyes");
                assert_ne!(pose[2..], previous[2..], "{expression:?} muzzle");
            }
            results.push(pose);
        }
    }
}

#[test]
fn live_expression_eases_the_lids_and_muzzle_but_pausing_shows_the_target() {
    use bevy::time::TimeUpdateStrategy;
    let mut app = app();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(45)));
    let bp = CreatureBlueprint::preset_kilnivore();
    let id = bp.attachments.iter().find(|a| a.role == PartRole::Mouth).unwrap().id;
    let actor = app
        .world_mut()
        .spawn((CreatureBlueprintComponent::new(bp), CreatureAnimationDriver::default(), RenderTier::Near))
        .id();
    app.update();
    let upper = app.world().get::<CreatureVisualRig>(actor).unwrap().parts[&PartKey::Part(id, false)].entity;
    let width = |app: &App| app.world().get::<Transform>(upper).unwrap().scale.x;
    let lids = |w: &mut World| w.query::<&Eyelids>().iter(w).next().unwrap().pose.step;
    let calm = width(&app);
    app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap().expression = CreatureExpression::Tired;
    app.update();
    app.update();
    assert!((calm * 0.97..calm).contains(&width(&app)));
    assert!((1..6).contains(&lids(app.world_mut())));
    app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap().paused = true;
    app.update();
    assert_eq!(width(&app), calm * 0.97);
    assert_eq!(lids(app.world_mut()), 6);
}

#[test]
fn eye_blink_and_expression_lid_step_respect_far_tier_and_sleep() {
    assert!(lid_step(AnimationActivity::Idle, 2.39) >= 8);
    assert!(lid_step(AnimationActivity::Idle, 6.99) >= 8);
    assert_eq!(lid_step(AnimationActivity::Sleeping, 0.0), 10);

    let mut app = app();
    let actor = app
        .world_mut()
        .spawn((
            CreatureBlueprintComponent::new(CreatureBlueprint::preset_biped()),
            CreatureAnimationDriver {
                paused: true,
                time_sec: 2.39,
                expression: CreatureExpression::Pained,
                ..default()
            },
            RenderTier::Far,
        ))
        .id();
    app.update();
    app.update();
    let eye_step = |w: &mut World| -> u8 { w.query::<&Eyelids>().iter(w).next().unwrap().pose.step };
    // Non-sleeping Far tier forces lids open (step == 0).
    assert_eq!(eye_step(app.world_mut()), 0);

    // Sleeping at Far tier closes eyes fully (step == 10).
    app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap().activity = AnimationActivity::Sleeping;
    app.update();
    assert_eq!(eye_step(app.world_mut()), 10);

    // Near tier keeps a distinct lid pose between blinks.
    *app.world_mut().get_mut::<RenderTier>(actor).unwrap() = RenderTier::Near;
    app.update();
    for (expr, floor) in [
        (CreatureExpression::Pained, 5),
        (CreatureExpression::Tired, 6),
        (CreatureExpression::Happy, 2),
        (CreatureExpression::Hungry, 1),
    ] {
        let mut d = app.world_mut().get_mut::<CreatureAnimationDriver>(actor).unwrap();
        d.activity = AnimationActivity::Idle;
        d.time_sec = 0.0;
        d.expression = expr;
        app.update();
        assert_eq!(eye_step(app.world_mut()), floor, "expression {expr:?} floor mismatch");
    }
}
