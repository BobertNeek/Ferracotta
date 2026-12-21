//! A silent, repeatable rendering workload. Run with --release for performance comparisons.
//! Set FERRACOTTA_FRAMES to adjust the sample count and FERRACOTTA_COUNT to isolate one population.
//! FERRACOTTA_TIER=auto|studio|interactive|near|mid|far selects mesh density and fur. Auto uses camera distance.
//! FERRACOTTA_LAYERS=entities uses Bevy's standard draw path as an instancing control.
use bevy::{
    app::AppExit,
    asset::AssetEvent,
    diagnostic::DiagnosticsStore,
    mesh::MeshTag,
    prelude::*,
    render::{
        diagnostic::{MeshAllocatorDiagnosticPlugin, RenderDiagnosticsPlugin},
        view::NoIndirectDrawing,
    },
    window::PresentMode,
    winit::WinitSettings,
};
use bevy_ferracotta::{
    ferracotta_core::{AnimationActivity, CreatureBlueprint},
    *,
};
use std::time::Instant;

#[derive(Resource)]
struct Run {
    counts: Vec<usize>,
    frames: usize,
    index: usize,
    frame: usize,
    previous: Instant,
    elapsed: Vec<f64>,
    modifications: usize,
    gpu: [Vec<f64>; 4],
    starter: CreatureBlueprint,
    tier: RenderTier,
    layers: &'static str,
}

fn positive(name: &str, value: &str) -> Result<usize, String> {
    value
        .parse::<std::num::NonZeroUsize>()
        .map(|v| v.get())
        .map_err(|_| format!("{name} must be a positive integer, got {value:?}"))
}

fn arg(name: &str) -> Result<Option<usize>, String> {
    match std::env::var(name) {
        Ok(value) => positive(name, &value).map(Some),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(_) => Err(format!("{name} must be a positive integer")),
    }
}

fn main() -> Result<(), String> {
    let counts = arg("FERRACOTTA_COUNT")?.map_or_else(|| vec![1, 10, 25, 50], |n| vec![n]);
    let frames = arg("FERRACOTTA_FRAMES")?.unwrap_or(90);
    if counts.iter().any(|&count| count > u32::MAX as usize) {
        return Err("FERRACOTTA_COUNT exceeds Bevy's 32-bit entity range".into());
    }
    frames.checked_add(WARMUP).ok_or("FERRACOTTA_FRAMES overflows the frame counter with warmup")?;
    let tier = match std::env::var("FERRACOTTA_TIER").as_deref() {
        Ok("studio") => RenderTier::Studio,
        Ok("interactive") => RenderTier::Interactive,
        Ok("near") => RenderTier::Near,
        Ok("mid") => RenderTier::Mid,
        Ok("far") => RenderTier::Far,
        Ok("auto") | Err(std::env::VarError::NotPresent) => RenderTier::Auto,
        _ => return Err("FERRACOTTA_TIER must be auto, studio, interactive, near, mid or far".into()),
    };
    let layers = match std::env::var("FERRACOTTA_LAYERS").as_deref() {
        Ok("entities") => "entities",
        Ok("instanced") | Err(std::env::VarError::NotPresent) => "instanced",
        _ => return Err("FERRACOTTA_LAYERS must be instanced or entities".into()),
    };
    let id = match std::env::var("FERRACOTTA_STARTER") {
        Ok(id) => id,
        Err(std::env::VarError::NotPresent) => "kilnivore".into(),
        Err(_) => return Err("FERRACOTTA_STARTER must be a valid starter name".into()),
    };
    let starter = CreatureBlueprint::starter(&id).ok_or_else(|| format!("Unknown starter {id}"))?;
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Ferracotta herd".into(),
                    resolution: (1280, 720).into(),
                    visible: false,
                    present_mode: PresentMode::AutoNoVsync,
                    ..default()
                }),
                ..default()
            })
            .set(bevy::render::RenderPlugin { synchronous_pipeline_compilation: true, ..default() }),
    )
    .insert_resource(WinitSettings::continuous())
    .add_plugins((RenderDiagnosticsPlugin, MeshAllocatorDiagnosticPlugin, FerracottaRuntimePlugin::default()))
    .insert_resource(Run {
        counts,
        frames,
        index: 0,
        frame: 0,
        previous: Instant::now(),
        elapsed: Vec::new(),
        modifications: 0,
        gpu: default(),
        starter,
        tier,
        layers,
    })
    .add_systems(Startup, setup)
    .add_systems(Last, sample);
    match app.run() {
        AppExit::Success => Ok(()),
        AppExit::Error(code) => Err(format!("herd exited with code {code}")),
    }
}

const WARMUP: usize = 24;

fn setup(mut commands: Commands, run: Res<Run>) {
    let mut camera = commands.spawn((Camera3d::default(), Transform::default()));
    if run.layers == "instanced" {
        camera.insert(NoIndirectDrawing);
    }
    commands.spawn((
        DirectionalLight { illuminance: 10500., ..default() },
        Transform::from_xyz(-2., 4., -3.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    println!(
        "creatures,mode,frame_median_ms,frame_p95_ms,meshes,shell_entities,mesh_changes_per_frame,mesh_allocator_bytes,opaque_gpu_ms,transparent_gpu_ms,opaque_fragments,transparent_fragments,requested_creatures,requested_frames,sampled_frames,layers,requested_tier"
    );
}

fn percentile(samples: &mut [f64], q: f64) -> f64 {
    samples.sort_unstable_by(f64::total_cmp);
    samples.get(((samples.len().saturating_sub(1)) as f64 * q).round() as usize).copied().unwrap_or(f64::NAN)
}

#[allow(clippy::too_many_arguments)]
fn sample(
    mut commands: Commands,
    mut run: ResMut<Run>,
    diagnostics: Res<DiagnosticsStore>,
    meshes: Query<Option<&MeshTag>, With<Mesh3d>>,
    mut updates: MessageReader<AssetEvent<Mesh>>,
    mut actors: Query<(Entity, &mut CreatureAnimationDriver)>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    let run = &mut *run;
    let count = run.counts[run.index / 2];
    let paused = run.index % 2 == 1;
    let now = Instant::now();
    let ms = (now - run.previous).as_secs_f64() * 1000.;
    run.previous = now;
    let changes = updates.read().filter(|e| matches!(e, AssetEvent::Modified { .. })).count();
    if run.frame == 0 {
        if paused {
            for (_, mut driver) in &mut actors {
                driver.paused = true;
            }
        } else {
            for (entity, _) in &mut actors {
                commands.entity(entity).despawn();
            }
            let width = (count as f32).sqrt().ceil() as usize;
            let rows = count.div_ceil(width);
            let d = width as f32;
            **camera = Transform::from_xyz(0., 0.7 + 0.87 * d, -2.6 * d).looking_at(Vec3::Y * 0.7, Vec3::Y);
            let tier = run.tier;
            for i in 0..count {
                let x = (i % width) as f32 - (width - 1) as f32 / 2.;
                let z = (i / width) as f32 - (rows - 1) as f32 / 2.;
                let mut bp = run.starter.clone();
                if i > 0 {
                    bp.coat.primary_rgb =
                        [(110 + 17 * i % 130) as u8, (78 + 7 * i % 96) as u8, (50 + 11 * i % 140) as u8];
                    if let Some(ear) =
                        bp.attachments.iter_mut().find(|a| a.role == ferracotta_core::PartRole::HearingOrgan)
                    {
                        ear.scale[1] *= 0.75 + (i % 12) as f32 * 0.05;
                    }
                }
                commands.spawn((
                    tier,
                    Transform::from_xyz(x * 1.7, 0., z * 1.75),
                    Visibility::default(),
                    CreatureBlueprintComponent::new(bp),
                    CreatureAnimationDriver {
                        activity: AnimationActivity::Moving,
                        time_sec: i as f32 * 0.17,
                        ..default()
                    },
                ));
            }
        }
        run.modifications = 0;
        run.elapsed.clear();
        run.gpu.iter_mut().for_each(Vec::clear);
    }
    run.frame += 1;
    // Let pipeline compilation, scene changes and delayed GPU queries settle.
    if run.frame <= WARMUP {
        return;
    }
    let actual = actors.iter().count();
    if actual != count {
        eprintln!("Requested {count} creatures but observed {actual} during sampling");
        exit.write(AppExit::error());
        return;
    }
    run.elapsed.push(ms);
    run.modifications += changes;
    for diag in diagnostics.iter() {
        let key = diag.path().as_str();
        let pass = if key.contains("main_opaque_pass_3d") {
            0
        } else if key.contains("main_transparent_pass_3d") {
            1
        } else {
            continue;
        };
        let field = if key.ends_with("elapsed_gpu") {
            0
        } else if key.ends_with("fragment_shader_invocations") {
            2
        } else {
            continue;
        };
        // DiagnosticsStore retains the last pass when it disappears at distance.
        if pass == 1 && meshes.iter().flatten().next().is_none() {
            continue;
        }
        if let Some(v) = diag.value() {
            run.gpu[field + pass].push(v);
        }
    }
    if run.elapsed.len() < run.frames {
        return;
    }
    let [opaque, transparent, opaque_fs, transparent_fs] = run.gpu.each_mut().map(|m| percentile(m, 0.5));
    let bytes = diagnostics
        .get(MeshAllocatorDiagnosticPlugin::slabs_size_diagnostic_path())
        .and_then(|d| d.value())
        .unwrap_or(f64::NAN);
    println!(
        "{},{},{:.3},{:.3},{},{},{:.2},{:.0},{opaque:.3},{transparent:.3},{opaque_fs:.0},{transparent_fs:.0},{},{},{},{},{:?}",
        actual,
        if paused { "paused" } else { "moving" },
        percentile(&mut run.elapsed, 0.5),
        percentile(&mut run.elapsed, 0.95),
        meshes.iter().count(),
        meshes.iter().flatten().count(),
        run.modifications as f64 / run.frames as f64,
        bytes,
        count,
        run.frames,
        run.elapsed.len(),
        run.layers,
        run.tier
    );
    run.frame = 0;
    run.index += 1;
    if run.index == run.counts.len() * 2 {
        exit.write(AppExit::Success);
    }
}

#[test]
fn workload_inputs_are_exact_or_rejected() {
    for value in [1, 4, 100, 200, 5001] {
        assert_eq!(positive("COUNT", &value.to_string()), Ok(value));
    }
    for bad in ["", "0", "-1", "2.5", "lots"] {
        assert!(positive("COUNT", bad).unwrap_err().contains("COUNT"));
    }
}
