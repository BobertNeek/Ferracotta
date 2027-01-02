//! Window, command-line and capture entry points shared by the installed app and example.
use std::path::PathBuf;
#[path = "desktop/appearance.rs"]
mod appearance;
#[path = "desktop/import.rs"]
mod import;
#[path = "desktop/pacing.rs"]
mod pacing;
#[path = "desktop/parts.rs"]
mod parts;
#[path = "desktop/session.rs"]
mod session;
use bevy_ferracotta::editor::ViewOptions;

use bevy::{
    app::AppExit,
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured},
};
use bevy_ferracotta::{
    CreatureAnimationDriver, CreatureBlueprintComponent, CreatureExpression, FerracottaEditorPlugin,
    StudioCreatureRoot, StudioFormBank, StudioOrbitCamera, StudioState, StudioTab, COAT_THEMES,
};
use ferracotta_core::{
    AnimationActivity, AttachmentAnchor, CreatureBlueprint, CreatureFormId, ModularAttachment, PartRole, SymmetryMode,
};

fn samples() -> bevy_ferracotta::editor::StudioSamples {
    bevy_ferracotta::editor::StudioSamples::new(&[
        ("pip", include_bytes!("../assets/creatures/Pip.png")),
        ("bramble", include_bytes!("../assets/creatures/Bramble.png")),
        ("ochre", include_bytes!("../assets/creatures/Ochre.png")),
        ("forest", include_bytes!("../assets/creatures/Forest.png")),
        ("nova", include_bytes!("../assets/creatures/Nova.png")),
        ("riptide", include_bytes!("../assets/creatures/Riptide.png")),
        ("caldera", include_bytes!("../assets/creatures/Caldera.png")),
    ])
    .with_curated_part_pack(include_bytes!("../assets/parts.json"))
}

fn starter_ids() -> Vec<&'static str> {
    ferracotta_core::STARTERS.iter().map(|s| s.id).chain(samples().ids()).collect()
}

#[derive(Resource)]
struct SmokeGuard {
    frames_remaining: u32,
}

#[derive(Resource)]
struct CaptureGuard {
    path: PathBuf,
    warmup_frames: u32,
    timeout_frames: u32,
    requested: bool,
    captured: bool,
    post_frames: u32,
}

#[derive(Resource)]
struct ShowcaseRunner {
    out_dir: PathBuf,
    step: usize,
    wait_frames: u32,
    ready_wait: u32,
}

const SHOWCASE_FILES: [&str; 21] = [
    "01_sculpt_sdf_fur.png",
    "02_paint_panda_fur.png",
    "03_paint_viper_scales.png",
    "04_form_pregnant_fur.png",
    "05_form_baby_fur.png",
    "06_form_elder_fur.png",
    "07_wave_detail.png",
    "08_half_blink.png",
    "09_closed_lids.png",
    "10_portrait.png",
    "11_rotate.png",
    "12_morph.png",
    "13_spine.png",
    "14_sculptiary.png",
    "15_drive.png",
    "16_kilnivore.png",
    "17_palms_up.png",
    "18_controls.png",
    "19_preview.png",
    "20_legs.png",
    "21_cancel.png",
];

fn is_valid_png(path: &std::path::Path) -> bool {
    let Ok(bytes) = std::fs::read(path) else { return false };
    bytes.len() >= 33
        && bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        && bytes[bytes.len() - 12..].windows(4).any(|w| w == b"IEND")
}

const HELP: &str = "\
Ferracotta Studio
  ferracotta [FILE] [OPTIONS]

Open a creature card (.png), a family (.json) or a trusted model (.blend, .glb, .gltf, .obj or .fbx).
Model import and .blend export require Blender.

  --open FILE             Open this file instead of a starter
  --starter PLAN          kilnivore (default), pip, bramble, ripple, ochre, forest,
                          nova, riptide, caldera, blank, biped, quadruped, serpent or glider
  --export FILE           Write .json, .png, .fpart, .glb or .blend, then exit
  --bundle DIR            New folder with JSON, editable card, rigged GLB and CPU views
  --export-skill ROOT     Write the bundled ferracotta-use skill under ROOT
  --session               Keep a family open for JSON lines on stdin (see --schema)
  --diagnose              Inspect posed geometry, contacts, symmetry and joint issues
  --render FILE.png       Single CPU view, default 960x760, no window
  --elevation DEGREES     Camera height angle for --render (-90..90)
  --roll DEGREES          Rotate the rendered image
  --zoom FACTOR           Scale the fitted view (0.05..100)
  --focus ID              Center on an attachment, add --mirrored for its other side
  --center X,Y,Z          Center on a posed creature-local point instead
  --speed NUMBER          Speed for --render and --diagnose (0..1.5)
  --sheet FILE.png        Four-view CPU preview without a graphics device
  --list-parts            Print catalog, example and saved parts as JSON
  --search WORD           Filter the part list by name, category or ID
  --schema                Describe the JSON editing protocol and give an example
  --inspect               Validate and print JSON details, digest and attachment IDs
  --form FORM             Form for --inspect, --attach or output. Use form inside edits
  --apply FILE|-          Apply a versioned edit program from a file or stdin
                          See --schema operations.rig for bones, meshes and weights
  --dry-run               Check and preview edits in JSON without writing anything
  --attach ID             Place a catalog ID, saved key, or .fpart file (repeatable)
  --at SEG,T,X,Y,Z        Spine segment, fraction and direction for the last part
  --head-mount MODE       Neck socket for the last head (auto, upright, horizontal)
  --single                Place the last part without a mirror
  --part-id ID            Extract a selected attachment with --export NAME.fpart
  --as part|creature      Import mode for a model (interactive default asks)
  --review                Open import review, optionally with --capture
  --plan-out FILE.json    Write suggested part labels and face groups without importing
  --plan-in FILE.json     Reuse edited labels and face assignments for this exact model
  --label NAME            Name for --as part
  --category GROUP        Category for --as part (see --schema)
  --type KIND             Suggested or custom type for --as part
  --pair | --no-pair      Default mirror behavior for a reusable part
  --library ROOT          Directory containing Parts and Sculptiary
  --template DIR          Preview a game menu and its part limits, without saving
  --theme SET|FILE        kiln (default), neutral or custom theme JSON
  --print-theme           Print editable theme JSON without starting a window
  --icons SET|DIR         kilnivore, neutral or a directory of PNG replacements
  --list-icons            List built-in sets and valid icon keys as JSON
  --export-icons DIR      Extract the built-in set as editable PNG masks
  --view VIEW             front, three-quarter, side, back or degrees from front
  --pose ACTIVITY         Activity for capture, render or diagnosis, e.g. signaling
  --expression MOOD       calm, happy, tired, afraid, hurt, curious, hungry or excited
  --time SECONDS          Fixed pose clock in seconds
  --capture FILE.png      Save a hidden-window screenshot, then exit
  --capture-showcase DIR  Capture the example poses in a new or empty directory
  --size WIDTHxHEIGHT     Window (1280x760) or CPU render dimensions
  --clean                 Hide the editor controls
  --rig-view PANEL        Open the Rig workspace at joints, mesh, weights, pose, finish, reduce or clips
  --smoke                 Render six hidden frames, then exit
  -h, --help              Print this help and exit
  --version               Print the application version and exit";

#[derive(Default, Debug)]
struct Options {
    input: Option<PathBuf>,
    library: Option<PathBuf>,
    template: Option<PathBuf>,
    theme: Option<PathBuf>,
    icons: Option<PathBuf>,
    print_theme: bool,
    list_icons: bool,
    export_icons: Option<PathBuf>,
    mode: Option<String>,
    review: bool,
    plan_out: Option<PathBuf>,
    plan_in: Option<PathBuf>,
    label: Option<String>,
    category: Option<String>,
    kind: Option<String>,
    paired: Option<bool>,
    part_id: Option<u32>,
    apply: Option<PathBuf>,
    add: Vec<parts::Placement>,
    inspect: bool,
    rig_view: Option<bevy_ferracotta::editor::RigView>,
    form: Option<CreatureFormId>,
    list: bool,
    query: Option<String>,
    dry: bool,
    schema: bool,
    export_skill: Option<PathBuf>,
    session: bool,
    diagnose: bool,
    render: Option<PathBuf>,
    elevation: Option<f32>,
    roll: Option<f32>,
    zoom: Option<f32>,
    speed: Option<f32>,
    focus: Option<u32>,
    center: Option<[f32; 3]>,
    mirrored: bool,
    sheet: Option<PathBuf>,
    bundle: Option<PathBuf>,
    pose: Option<AnimationActivity>,
    expression: Option<CreatureExpression>,
    phase: Option<f32>,
    view: Option<f32>,
    starter: Option<String>,
    export: Option<PathBuf>,
    capture: Option<PathBuf>,
    showcase: Option<PathBuf>,
    size: Option<(u32, u32)>,
    clean: bool,
    smoke: bool,
}

impl Options {
    fn outputs(&self) -> impl Iterator<Item = &PathBuf> {
        [&self.export, &self.sheet, &self.capture, &self.bundle, &self.showcase, &self.render].into_iter().flatten()
    }

    fn exports_part(&self) -> bool {
        self.export.as_deref().is_some_and(|p| parts::suffix(p) == "fpart")
    }

    fn camera(&self) -> ViewOptions {
        let defaults = ViewOptions::default();
        ViewOptions {
            yaw: self.view.map_or(defaults.yaw, |v| (std::f32::consts::PI - v).to_degrees()),
            elevation: self.elevation.unwrap_or(defaults.elevation),
            roll: self.roll.unwrap_or(defaults.roll),
            zoom: self.zoom.unwrap_or(defaults.zoom),
            focus: self.focus,
            center: self.center,
            mirrored: self.mirrored,
            pose: self.pose.unwrap_or_default(),
            expression: self.expression.unwrap_or_default(),
            time: self.phase.unwrap_or(defaults.time),
            speed: self.speed.unwrap_or(defaults.speed),
            size: self.size.map_or(defaults.size, |(w, h)| [w as usize, h as usize]),
        }
    }
}

fn parse(args: impl IntoIterator<Item = std::ffi::OsString>) -> Result<Options, String> {
    let mut args = args.into_iter();
    let mut options = Options::default();
    let mut preview_options = true;
    let mut skill_only = true;
    while let Some(arg) = args.next() {
        let flag = arg.to_string_lossy();
        let mut value = || {
            args.next()
                .filter(|v| !v.is_empty() && !v.to_string_lossy().starts_with("--"))
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        skill_only &= flag == "--export-skill";
        preview_options &= matches!(flag.as_ref(), "--template" | "--size" | "--capture" | "--smoke" | "--view");
        match flag.as_ref() {
            "--template" if options.template.is_none() => options.template = Some(value()?.into()),
            "--theme" if options.theme.is_none() => options.theme = Some(value()?.into()),
            "--icons" if options.icons.is_none() => options.icons = Some(value()?.into()),
            "--print-theme" => options.print_theme = true,
            "--list-icons" => options.list_icons = true,
            "--export-icons" if options.export_icons.is_none() => options.export_icons = Some(value()?.into()),
            "--open" if options.input.is_none() => options.input = Some(value()?.into()),
            "--starter" if options.starter.is_none() => options.starter = Some(value()?.to_string_lossy().into_owned()),
            "--export" if options.export.is_none() => options.export = Some(value()?.into()),
            "--capture" if options.capture.is_none() => options.capture = Some(value()?.into()),
            "--capture-showcase" if options.showcase.is_none() => options.showcase = Some(value()?.into()),
            "--review" => options.review = true,
            "--plan-in" if options.plan_in.is_none() => options.plan_in = Some(value()?.into()),
            "--plan-out" if options.plan_out.is_none() => options.plan_out = Some(value()?.into()),
            "--label" if options.label.is_none() => options.label = Some(value()?.to_string_lossy().into_owned()),
            "--category" if options.category.is_none() => {
                options.category = Some(value()?.to_string_lossy().into_owned())
            }
            "--type" if options.kind.is_none() => options.kind = Some(value()?.to_string_lossy().into_owned()),
            "--pair" | "--no-pair" if options.paired.is_none() => options.paired = Some(flag == "--pair"),
            "--export-skill" if options.export_skill.is_none() => options.export_skill = Some(value()?.into()),
            "--session" if !options.session => options.session = true,
            "--diagnose" if !options.diagnose => options.diagnose = true,
            "--render" if options.render.is_none() => options.render = Some(value()?.into()),
            "--mirrored" if !options.mirrored => options.mirrored = true,
            "--focus" if options.focus.is_none() => {
                options.focus = Some(value()?.to_string_lossy().parse().map_err(|_| "Expected numeric attachment ID")?)
            }
            "--center" if options.center.is_none() => {
                let raw = value()?;
                let coords = raw
                    .to_string_lossy()
                    .split(',')
                    .map(str::parse::<f32>)
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| "Expected X,Y,Z")?;
                options.center = Some(coords.try_into().map_err(|_| "Expected X,Y,Z")?);
            }
            "--elevation" | "--roll" | "--zoom" | "--speed" => {
                let field = match flag.as_ref() {
                    "--elevation" => &mut options.elevation,
                    "--roll" => &mut options.roll,
                    "--zoom" => &mut options.zoom,
                    _ => &mut options.speed,
                };
                if field.is_some() {
                    return Err(format!("Repeated {flag}"));
                }
                *field = Some(value()?.to_string_lossy().parse().map_err(|_| format!("Expected number for {flag}"))?);
            }
            "--inspect" => options.inspect = true,
            "--form" if options.form.is_none() => {
                options.form = Some(
                    serde_json::from_value(serde_json::Value::String(value()?.to_string_lossy().into_owned()))
                        .map_err(|e| e.to_string())?,
                )
            }
            "--schema" => options.schema = true,
            "--list-parts" => options.list = true,
            "--search" if options.query.is_none() => {
                options.list = true;
                options.query = Some(value()?.to_string_lossy().into_owned());
            }
            "--apply" if options.apply.is_none() => options.apply = Some(value()?.into()),
            "--dry-run" => {
                options.inspect = true;
                options.dry = true;
            }
            "--library" if options.library.is_none() => options.library = Some(value()?.into()),
            "--bundle" if options.bundle.is_none() => options.bundle = Some(value()?.into()),
            "--sheet" if options.sheet.is_none() => options.sheet = Some(value()?.into()),
            "--as" if options.mode.is_none() => {
                let mode = value()?.to_string_lossy().into_owned();
                if !matches!(mode.as_str(), "part" | "creature") {
                    return Err("--as expects part or creature".into());
                }
                options.mode = Some(mode);
            }
            "--part-id" if options.part_id.is_none() => {
                options.part_id =
                    Some(value()?.to_string_lossy().parse().map_err(|_| "Expected a numeric attachment ID")?)
            }
            "--attach" => options.add.push(parts::Placement::new(value()?.to_string_lossy().into_owned())),
            "--at" => options.add.last_mut().ok_or("Use --attach before --at")?.at(&value()?.to_string_lossy())?,
            "--head-mount" => {
                let placement = options.add.last_mut().ok_or("Use --attach before --head-mount")?;
                if placement.head_mount.is_some() {
                    return Err("Use --head-mount once per --attach".into());
                }
                placement.head_mount = Some(
                    serde_json::from_value(serde_json::Value::String(value()?.to_string_lossy().into_owned()))
                        .map_err(|_| "Use --head-mount auto, upright or horizontal")?,
                );
            }
            "--single" => {
                options.add.last_mut().ok_or("Use --attach before --single")?.symmetry = Some(SymmetryMode::Single)
            }
            "--pose" if options.pose.is_none() => {
                options.pose = Some(
                    serde_json::from_value(serde_json::Value::String(value()?.to_string_lossy().into_owned()))
                        .map_err(|e| e.to_string())?,
                )
            }
            "--expression" if options.expression.is_none() => {
                options.expression = Some(
                    serde_json::from_value(serde_json::Value::String(value()?.to_string_lossy().into_owned()))
                        .map_err(|e| e.to_string())?,
                )
            }
            "--time" if options.phase.is_none() => {
                let seconds: f32 = value()?.to_string_lossy().parse().map_err(|_| "Expected seconds")?;
                if !(0.0..=86400.).contains(&seconds) {
                    return Err("Time must be between 0 and 86400 seconds".into());
                }
                options.phase = Some(seconds);
            }
            "--view" if options.view.is_none() => {
                use std::f32::consts::{FRAC_PI_2, PI};
                options.view = Some(match value()?.to_string_lossy().as_ref() {
                    "front" => PI,
                    "three-quarter" => PI - 0.448,
                    "side" => FRAC_PI_2,
                    "back" => 0.,
                    text => {
                        let angle = text
                            .parse::<f32>()
                            .ok()
                            .filter(|v| v.is_finite())
                            .ok_or("Choose front, three-quarter, side, back or a numeric angle in degrees")?;
                        PI - angle.rem_euclid(360.).to_radians()
                    }
                });
            }
            "--size" if options.size.is_none() => {
                let raw = value()?;
                let raw = raw.to_string_lossy();
                let pair = raw.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
                options.size = Some(
                    pair.filter(|(w, h)| (64..=4096).contains(w) && (64..=4096).contains(h))
                        .ok_or("--size expects WIDTHxHEIGHT from 64x64 to 4096x4096")?,
                );
            }
            "--rig-view" if options.rig_view.is_none() => {
                use bevy_ferracotta::editor::RigView;
                options.rig_view = Some(match value()?.to_string_lossy().as_ref() {
                    "joints" => RigView::Bones,
                    "mesh" => RigView::Mesh,
                    "weights" => RigView::Weights,
                    "pose" => RigView::Pose,
                    "finish" => RigView::Finish,
                    "clips" => RigView::Clips,
                    "reduce" => RigView::Reduce,
                    _ => return Err("Use --rig-view joints, mesh, weights, pose, finish, reduce or clips".into()),
                });
            }
            "--clean" => options.clean = true,
            "--smoke" => options.smoke = true,
            path if !path.starts_with('-') && options.input.is_none() => options.input = Some(arg.into()),
            _ => return Err(format!("Unexpected argument {flag}")),
        }
    }
    if options.export_skill.is_some() && !skill_only {
        return Err("Use --export-skill ROOT by itself".into());
    }
    if options.template.is_some() && !preview_options {
        return Err("Use --template on its own or with --capture, --view, --smoke or --size".into());
    }
    if options.input.is_some() && options.starter.is_some() {
        return Err("Choose a file or a starter, not both".into());
    }
    if options.apply.is_some() && !options.add.is_empty() {
        return Err("Use attach operations inside the edit program".into());
    }
    if options.render.is_none() {
        if options.size.is_some_and(|(w, h)| w < 480 || h < 320) {
            return Err("Window size must be at least 480x320".into());
        }
        if options.elevation.is_some()
            || options.roll.is_some()
            || options.zoom.is_some()
            || options.focus.is_some()
            || options.mirrored
            || options.center.is_some()
        {
            return Err("Use --render for camera framing".into());
        }
        if options.capture.is_none() && options.view.is_some() {
            return Err("Use --capture or --render with --view".into());
        }
        if !options.diagnose
            && (options.speed.is_some()
                || options.capture.is_none()
                    && (options.pose.is_some() || options.expression.is_some() || options.phase.is_some()))
        {
            return Err(
                "Use --render or --diagnose for speed, or --capture, --render or --diagnose for pose, expression and time".into()
            );
        }
    }
    if options.render.is_some() || options.diagnose {
        options.camera().validate()?;
    }
    if options.diagnose || options.session {
        if options.plan_out.is_some()
            || options.review
            || options.capture.is_some()
            || options.showcase.is_some()
            || options.input.as_deref().is_some_and(|p| parts::suffix(p) == "fpart")
        {
            return Err("Sessions and diagnostics require a creature and no interactive review or capture".into());
        }
        if options.session
            && (options.inspect
                || options.diagnose
                || options.apply.is_some()
                || !options.add.is_empty()
                || options.export.is_some()
                || options.sheet.is_some()
                || options.bundle.is_some()
                || options.render.is_some())
        {
            return Err("Send edits and outputs as session commands".into());
        }
        options.inspect = true;
    }
    let outputs = options.outputs().count();
    if options.dry && outputs != 0 {
        return Err("A dry run does not write output files".into());
    }
    let design =
        [options.list_icons, options.print_theme, options.export_icons.is_some()].into_iter().filter(|x| *x).count();
    if design > 1
        || (design == 1
            && (options.list
                || options.schema
                || options.dry
                || options.starter.is_some()
                || options.smoke
                || options.clean
                || options.size.is_some()))
        || (options.list_icons && (options.theme.is_some() || options.icons.is_some()))
    {
        return Err("Run theme and icon discovery separately".into());
    }
    if (options.list || options.schema || design != 0)
        && (outputs != 0
            || options.apply.is_some()
            || !options.add.is_empty()
            || options.input.is_some()
            || options.inspect
            || options.starter.is_some()
            || options.smoke
            || options.clean
            || options.size.is_some()
            || options.list && options.schema)
        || ((options.list || options.schema) && (options.theme.is_some() || options.icons.is_some()))
    {
        return Err("Run discovery commands separately from creature edits".into());
    }
    if options.smoke && (outputs != 0 || options.inspect || options.dry || options.plan_out.is_some()) {
        return Err("Run --smoke without file exports, captures, or dry-run inspection".into());
    }
    import::validate(&options, outputs)?;
    let no_window = options.list
        || options.schema
        || design != 0
        || options.plan_out.is_some()
        || options.export.is_some()
        || options.sheet.is_some()
        || options.bundle.is_some()
        || ((options.inspect || options.dry) && options.capture.is_none() && options.showcase.is_none());
    if options.rig_view.is_some()
        && (no_window
            || options.render.is_some()
            || options.clean
            || options.review
            || options.showcase.is_some()
            || options.pose.is_some()
            || options.expression.is_some()
            || options.phase.is_some())
    {
        return Err("--rig-view requires Studio controls or a Studio capture".into());
    }
    if (no_window || options.render.is_some()) && (options.clean || options.size.is_some() && options.render.is_none())
    {
        return Err("--clean needs a window and --size needs a window or --render".into());
    }
    if options.form.is_some()
        && (options.apply.is_some()
            || options.review
            || options.plan_out.is_some()
            || options.list
            || options.schema
            || options.showcase.is_some()
            || (outputs == 0 && !options.inspect && options.add.is_empty()))
    {
        return Err("Use --form for inspection, attachment or output. Put form inside an edit program.".into());
    }
    if let Some(p) = options.export.as_deref() {
        parts::validate_output_name(p, false)?;
        if !matches!(parts::suffix(p).as_str(), "json" | "png" | "fpart" | "glb" | "blend") {
            return Err("Choose .json, .png, .fpart, .glb or .blend for export".into());
        }
    }
    if let Some(p) = options.bundle.as_deref() {
        parts::validate_output_name(p, true)?;
    }
    if let Some(p) = options.showcase.as_deref() {
        parts::validate_output_name(p, true)?;
    }
    if let Some(p) = options.export_icons.as_deref() {
        parts::validate_output_name(p, true)?;
    }
    if let Some(path) = options.capture.as_ref() {
        parts::validate_output_name(path, false)?;
        if path.parent().is_some_and(|p| !p.as_os_str().is_empty() && !p.is_dir()) {
            return Err("Choose an existing screenshot directory".into());
        }
    }
    if let Some(path) = options.sheet.as_ref() {
        parts::validate_output_name(path, false)?;
    }
    if options.part_id.is_some() && !options.exports_part() {
        return Err("Use --part-id with --export NAME.fpart".into());
    }
    if options.mode.as_deref() == Some("part") {
        import::validate_part(&options)?;
    }
    if outputs > 1 {
        return Err("Choose one output per run".into());
    }
    if let Some(path) = options.capture.as_ref().or(options.sheet.as_ref()).or(options.render.as_ref()) {
        if !path.extension().is_some_and(|s| s.eq_ignore_ascii_case("png")) {
            return Err("Use .png for a screenshot".into());
        }
    }
    Ok(options)
}

fn help_or_version_arg(args: &[std::ffi::OsString]) -> Option<&'static str> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let s = arg.to_string_lossy();
        match s.as_ref() {
            "--help" | "-h" => return Some(HELP),
            "--version" => return Some(env!("CARGO_PKG_VERSION")),
            "--export-skill" | "--template" | "--theme" | "--icons" | "--export-icons" | "--open" | "--starter"
            | "--export" | "--capture" | "--capture-showcase" | "--plan-in" | "--plan-out" | "--label"
            | "--category" | "--type" | "--form" | "--search" | "--apply" | "--library" | "--bundle" | "--sheet"
            | "--rig-view" | "--as" | "--part-id" | "--render" | "--focus" | "--center" | "--zoom" | "--speed"
            | "--roll" | "--elevation" | "--attach" | "--at" | "--head-mount" | "--pose" | "--expression"
            | "--time" | "--view" | "--size" => {
                let _ = iter.next();
            }
            "--print-theme" | "--list-icons" | "--review" | "--pair" | "--no-pair" | "--inspect" | "--schema"
            | "--session" | "--diagnose" | "--mirrored" | "--list-parts" | "--dry-run" | "--single" | "--clean"
            | "--smoke" => {}
            other if !other.starts_with('-') => {}
            _ => return None,
        }
    }
    None
}

pub fn run(desktop: bool, dialogs: bool) -> AppExit {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let interactive = dialogs && !args.iter().any(|s| s.to_string_lossy().starts_with('-'));
    let show = |message: &str, level| {
        if interactive {
            rfd::MessageDialog::new().set_title("Ferracotta Studio").set_level(level).set_description(message).show();
        }
    };
    if let Some(message) = help_or_version_arg(&args) {
        println!("{message}");
        show(message, rfd::MessageLevel::Info);
        return AppExit::Success;
    }
    match parse(args).and_then(|opts| launch(opts, desktop)) {
        Ok(exit) => exit,
        Err(err) => {
            eprintln!("{}", serde_json::json!({"ok":false,"error":err}));
            show(&err, rfd::MessageLevel::Error);
            AppExit::error()
        }
    }
}

fn launch(options: Options, desktop: bool) -> Result<AppExit, String> {
    if let Some(root) = &options.export_skill {
        let path = session::export_skill(root)?;
        println!("{}", serde_json::json!({"ok":true,"skill":"ferracotta-use","directory":path}));
        return Ok(AppExit::Success);
    }
    if let Some(folder) = &options.template {
        use bevy_ferracotta::{StudioSession, StudioTemplate};
        let mut template = StudioTemplate::from_directory(folder)?;
        if let Some(yaw) = options.view {
            template.rules.initial_view_degrees = Some((std::f32::consts::PI - yaw).to_degrees());
        }
        let mut app = window(&options, "Creature editor", desktop);
        template.install(&mut app)?;
        app.world_mut().resource_mut::<StudioSession>().open()?;
        app.add_systems(Update, |mut session: ResMut<StudioSession>, mut exit: MessageWriter<AppExit>| {
            if session.take_result().is_some() {
                exit.write(AppExit::Success);
            }
        });
        return run_window(app, options);
    }
    if appearance::discover(&options, desktop)? {
        return Ok(AppExit::Success);
    }
    let style = if options.list || options.schema {
        bevy_ferracotta::StudioTheme::default()
    } else {
        appearance::theme(&options, &parts::validated_root(options.library.clone(), desktop)?)?
    };
    let (initial_blueprint, save_path, queued, proposal, form, receipt) =
        match parts::prepare(&options, desktop, &style)? {
            parts::Launch::Start { family, save, queued, form, receipt } => {
                (*family, save, queued, None, form, receipt)
            }
            parts::Launch::Review(save, draft) => {
                (CreatureBlueprint::default(), save, None, Some(draft), CreatureFormId::AdultFemale, None)
            }
            parts::Launch::Done => return Ok(AppExit::Success),
        };
    if let Some(dir) = &options.showcase {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        if std::fs::read_dir(dir).map_err(|e| e.to_string())?.next().is_some() {
            return Err("Choose an empty showcase folder".into());
        }
    }
    let mut app = window(&options, "Ferracotta Studio", desktop);
    app.insert_resource(samples());
    app.add_plugins(FerracottaEditorPlugin { initial_blueprint, save_path });
    if interactive(&options) {
        app.add_plugins(bevy_ferracotta::editor::StudioCloseGuard);
    }
    appearance::install(&mut app, &options, desktop, style)?;
    // Keep the standalone window icon out of embedded/white-label sessions.
    #[cfg(windows)]
    if style.icons == bevy_ferracotta::IconSet::Kilnivore && options.icons.is_none() {
        app.add_systems(Startup, studio_window_icon);
    }
    app.world_mut().resource_mut::<StudioFormBank>().active_form = form;

    {
        let mut state = app.world_mut().resource_mut::<StudioState>();
        if let Some(path) = queued {
            state.queue_open(path);
        }
        if options.starter.as_deref() == Some("blank") {
            state.select_tool(bevy_ferracotta::StudioTool::Body);
        }
        if options.input.is_some() || options.starter.is_some() {
            state.frame_subject();
        }
        if options.clean {
            state.show_controls(false);
        }
        if let Some(view) = options.rig_view {
            state.open_rig(view);
        }
    }
    if let Some(proposal) = proposal {
        let (draft, plan) = *proposal;
        app.world_mut().resource_mut::<bevy_ferracotta::editor::ImportReview>().open(draft, Some(plan))?;
    }
    let exit = run_window(app, options)?;
    if exit.is_success() {
        if let Some(report) = receipt {
            println!("{report}");
        }
    }
    Ok(exit)
}

#[cfg(windows)]
fn studio_window_icon(
    _main_thread: bevy::ecs::system::NonSendMarker,
    window: Query<Entity, With<bevy::window::PrimaryWindow>>,
) {
    use winit::{
        dpi::PhysicalSize,
        platform::windows::{IconExtWindows, WindowExtWindows},
        window::Icon,
    };
    let Ok(entity) = window.single() else { return };
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        let Some(window) = windows.get_window(entity) else { return };
        let icon = |px: f64| {
            let size = (px * window.scale_factor()).round() as u32;
            let dims = Some(PhysicalSize::new(size, size));
            Icon::from_resource(2, dims).or_else(|_| Icon::from_resource(1, dims)).ok()
        };
        window.set_window_icon(icon(16.));
        window.set_taskbar_icon(icon(32.));
    });
}

fn interactive(options: &Options) -> bool {
    options.template.is_none() && !options.smoke && options.capture.is_none() && options.showcase.is_none()
}

struct SingleThreadedSchedulesPlugin;

impl Plugin for SingleThreadedSchedulesPlugin {
    fn build(&self, _app: &mut App) {}

    fn finish(&self, app: &mut App) {
        use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
        let apply = |world: &mut World| {
            if let Some(mut schedules) = world.get_resource_mut::<Schedules>() {
                for (_, schedule) in schedules.iter_mut() {
                    schedule.set_executor(SingleThreadedExecutor::new());
                }
            }
        };
        apply(app.world_mut());
        if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
            apply(render.world_mut());
        }
    }
}

fn window(options: &Options, title: &str, desktop: bool) -> App {
    use bevy::{
        app::{TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy},
        light::DirectionalLightShadowMap,
        picking::{input::PointerInputPlugin, InteractionPlugin, PickingPlugin},
        render::settings::{PowerPreference, RenderCreation, WgpuSettings},
    };
    let smoke = options.smoke || options.capture.is_some();
    let mut app = App::new();
    let visible = !smoke && options.showcase.is_none();
    if visible {
        pacing::install(&mut app);
    }
    // Keep Studio's task pools modest: a single-creature editor has ~600
    // entities, so spawning a compute worker per core causes spin-yield lock
    // contention without adding parallelism. AsyncCompute and IO stay separate
    // so SDF bakes and native file dialogs never stall the viewport.
    let task_pools = TaskPoolPlugin {
        task_pool_options: TaskPoolOptions {
            min_total_threads: 1,
            max_total_threads: 4,
            io: TaskPoolThreadAssignmentPolicy {
                min_threads: 1,
                max_threads: 1,
                percent: 0.25,
                on_thread_spawn: None,
                on_thread_destroy: None,
            },
            async_compute: TaskPoolThreadAssignmentPolicy {
                min_threads: 1,
                max_threads: 2,
                percent: 0.5,
                on_thread_spawn: None,
                on_thread_destroy: None,
            },
            compute: TaskPoolThreadAssignmentPolicy {
                min_threads: 1,
                max_threads: 1,
                percent: 0.25,
                on_thread_spawn: None,
                on_thread_destroy: None,
            },
        },
    };
    // Respect OS / user GPU selection instead of forcing discrete GPUs on
    // hybrid laptops, while still honoring WGPU_POWER_PREFERENCE.
    let wgpu_settings = WgpuSettings {
        power_preference: PowerPreference::from_env().unwrap_or(PowerPreference::None),
        ..default()
    };
    // Automated runs can reach the first screenshot (or exit) before async
    // mesh pipelines are ready, especially with a cold driver cache.
    let mut plugins = DefaultPlugins
        .set(task_pools)
        .set(bevy::render::RenderPlugin {
            render_creation: RenderCreation::Automatic(wgpu_settings.into()),
            synchronous_pipeline_compilation: smoke || options.showcase.is_some(),
            ..default()
        })
        .set(WindowPlugin {
            close_when_requested: !interactive(options),
            primary_window: Some(Window {
                title: title.into(),
                resolution: options.size.unwrap_or((1280, 760)).into(),
                visible,
                focused: visible,
                resize_constraints: if visible {
                    bevy::window::WindowResizeConstraints { min_width: 480., min_height: 320., ..default() }
                } else {
                    default()
                },
                ..default()
            }),
            ..default()
        })
        // Studio handles viewport raycasting and HUD hit-testing directly;
        // disabling automatic picking removes redundant per-frame pointer systems.
        .disable::<PointerInputPlugin>()
        .disable::<PickingPlugin>()
        .disable::<InteractionPlugin>();
    // The standalone Windows GUI executable has no console for Ctrl+C.
    #[cfg(windows)]
    if desktop {
        plugins = plugins.disable::<bevy::app::TerminalCtrlCHandlerPlugin>();
    }
    #[cfg(not(windows))]
    let _ = desktop;

    app.add_plugins(plugins);
    // Tight Studio shadow cascades (7 m plinth / 22 m arena) stay crisp at
    // 1024 px while quartering shadow-map memory and fill bandwidth.
    app.insert_resource(DirectionalLightShadowMap { size: 1024 });
    // Main and render schedules (including ExtractSchedule, Render, RenderGraph
    // and Core3d) are small (~600 entities, ~30 meshes); running them
    // single-threaded removes multi-threaded executor spin-yield overhead
    // while pipelined rendering, AsyncCompute and IO remain concurrent.
    app.add_plugins(SingleThreadedSchedulesPlugin);
    app
}

fn run_window(mut app: App, options: Options) -> Result<AppExit, String> {
    let Options { smoke, view, pose, expression, phase, .. } = options;
    let output = options.capture.clone();
    let showcase_out = options.showcase.clone();
    // A window can exit successfully even when a material failed to compile.
    // Carry permanent errors back from the render thread for automated runs.
    let shader_error = std::sync::Arc::new(std::sync::OnceLock::new());
    if smoke || output.is_some() || showcase_out.is_some() {
        use bevy::render::{
            render_resource::{CachedPipelineState, PipelineCache},
            Render, RenderApp, RenderSystems,
        };
        use bevy::shader::ShaderCacheError;

        let failure = shader_error.clone();
        let check = move |cache: Res<PipelineCache>| {
            for pipeline in cache.pipelines() {
                if let CachedPipelineState::Err(
                    err @ (ShaderCacheError::ProcessShaderError(_) | ShaderCacheError::CreateShaderModule(_)),
                ) = &pipeline.state
                {
                    failure.get_or_init(|| err.to_string());
                    break;
                }
            }
        };
        app.sub_app_mut(RenderApp).add_systems(Render, check.in_set(RenderSystems::Cleanup));
    }
    if let Some(path) = options.capture {
        if let Some(yaw) = view {
            app.world_mut().resource_mut::<StudioOrbitCamera>().yaw = yaw;
        }
        // Use an exact pose for reproducible captures regardless of GPU startup time.
        app.add_systems(PreUpdate, move |mut driver: Query<&mut CreatureAnimationDriver, With<StudioCreatureRoot>>| {
            if let Ok(mut d) = driver.single_mut() {
                d.paused = true;
                d.time_sec = phase.unwrap_or(0.24);
                d.activity = pose.unwrap_or_default();
                d.expression = expression.unwrap_or_default();
            }
        });
        app.insert_resource(CaptureGuard {
            path,
            warmup_frames: 16,
            timeout_frames: 240,
            requested: false,
            captured: false,
            post_frames: 4,
        })
        .add_systems(
            Update,
            |mut commands: Commands,
             mut guard: ResMut<CaptureGuard>,
             subject: Query<&CreatureBlueprintComponent, With<StudioCreatureRoot>>,
             mut exit: MessageWriter<AppExit>| {
                if guard.timeout_frames == 0 {
                    exit.write(AppExit::error());
                    return;
                }
                guard.timeout_frames -= 1;
                if guard.captured {
                    if guard.post_frames == 0 || is_valid_png(&guard.path) {
                        exit.write(AppExit::Success);
                    } else {
                        guard.post_frames -= 1;
                    }
                    return;
                }
                if guard.requested {
                    return;
                }
                if subject.single().is_ok_and(|bp| bp.dirty) {
                    return;
                }
                if guard.warmup_frames > 0 {
                    guard.warmup_frames -= 1;
                    return;
                }
                guard.requested = true;
                let dest = guard.path.clone();
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(dest)).observe(
                    |_: On<ScreenshotCaptured>, mut g: ResMut<CaptureGuard>| {
                        g.captured = true;
                    },
                );
            },
        );
    } else if let Some(dir) = options.showcase {
        app.insert_resource(ShowcaseRunner { out_dir: dir, step: 0, wait_frames: 8, ready_wait: 300 })
            .add_systems(Update, run_showcase_capture);
    } else if smoke {
        app.insert_resource(SmokeGuard { frames_remaining: 6 }).add_systems(Update, smoke_exit);
    }

    let exit = app.run();
    if let Some(err) = shader_error.get() {
        return Err(err.clone());
    }
    if exit.is_success() {
        if let Some(path) = output {
            if !is_valid_png(&path) {
                return Err(format!("Could not save screenshot to {}", path.display()));
            }
        }
        if let Some(dir) = showcase_out {
            for name in SHOWCASE_FILES {
                let file = dir.join(name);
                if !is_valid_png(&file) {
                    return Err(format!("Missing or incomplete showcase screenshot {}", file.display()));
                }
            }
        }
    }
    Ok(exit)
}

fn smoke_exit(mut guard: ResMut<SmokeGuard>, mut exit: MessageWriter<AppExit>) {
    if guard.frames_remaining == 0 {
        exit.write(AppExit::Success);
    } else {
        guard.frames_remaining -= 1;
    }
}

#[allow(clippy::too_many_arguments)]
fn run_showcase_capture(
    mut commands: Commands,
    mut runner: ResMut<ShowcaseRunner>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut state: ResMut<StudioState>,
    mut bank: ResMut<StudioFormBank>,
    mut orbit: ResMut<StudioOrbitCamera>,
    mut creature_q: Query<(&mut CreatureBlueprintComponent, &mut CreatureAnimationDriver), With<StudioCreatureRoot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok((mut bp_comp, mut driver)) = creature_q.single_mut() else {
        return;
    };

    if bp_comp.dirty {
        return;
    }
    if runner.step == 27 && !state.sculptiary_ready() {
        if runner.ready_wait == 0 {
            exit.write(AppExit::error());
            return;
        }
        runner.ready_wait -= 1;
        return;
    }
    if runner.wait_frames > 0 {
        runner.wait_frames -= 1;
        return;
    }

    match runner.step {
        // Use the same cards and gestures that ship in the Sculptiary.
        0 => {
            let bp = samples().open("pip").expect("bundled Pip card");
            bank.load_from_blueprint(bp);
            bp_comp.blueprint = bank.get_form(CreatureFormId::AdultFemale);
            bp_comp.mark_dirty();
            state.select_tool(bevy_ferracotta::StudioTool::Body);
            state.selected_attachment = Some(4);
            state.frame_subject();
            driver.activity = AnimationActivity::Idle;
            driver.time_sec = 0.0;
            driver.paused = true;
            orbit.yaw = std::f32::consts::PI - 0.52;
            orbit.pitch = 0.055;
            orbit.distance = 2.94;
            orbit.target = Vec3::new(0.04, 0.64, 0.07);
            runner.wait_frames = 10;
            runner.step = 1;
        }
        1 => {
            let path = runner.out_dir.join("01_sculpt_sdf_fur.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            runner.wait_frames = 8;
            runner.step = 2;
        }
        // Stage 2: Setup Shot 2 — Paint Mode (Panda Kin with thick 12-layer 3D volumetric fur!)
        2 => {
            let mut bp = samples().open("pip").expect("bundled Pip card");
            bp.name = "Panda Kin".into();
            bp.coat = COAT_THEMES[1].coat; // Panda Kin Fur + Mask + 85% fluff
            bank.load_from_blueprint(bp);
            bp_comp.blueprint = bank.get_form(CreatureFormId::AdultFemale);
            bp_comp.mark_dirty();
            state.active_tab = StudioTab::Paint;
            state.status_message = "Paint Mode: 20-layer combed 3D fur shells + White Belly + 10 skin textures".into();
            driver.activity = AnimationActivity::Curious;
            driver.time_sec = 0.4;
            driver.paused = true;
            orbit.yaw = std::f32::consts::PI - 0.38;
            orbit.pitch = 0.055;
            orbit.distance = 2.98;
            orbit.target = Vec3::new(0.0, 0.65, 0.0);
            runner.wait_frames = 10;
            runner.step = 3;
        }
        3 => {
            let path = runner.out_dir.join("02_paint_panda_fur.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            runner.wait_frames = 8;
            runner.step = 4;
        }
        // Stage 4: Setup Shot 3 — Paint Mode (Jungle Viper quadruped with glossy triplanar scales & dorsal crest!)
        4 => {
            let mut bp = CreatureBlueprint::preset_quadruped();
            bp.name = "Jungle Viper".into();
            bp.coat = COAT_THEMES[3].coat; // Jungle Viper glossy scales + spotted
            let crest_id = bp.next_attachment_id();
            bp.attachments.push(ModularAttachment {
                design: Default::default(),
                id: crest_id,
                part_id: "crest-dorsal".into(),
                role: PartRole::ArmorOrOrnament,
                anchor: AttachmentAnchor::SdfSurface {
                    spine_segment: 1,
                    t: 0.55,
                    radial_dir: [0.0, 1.0, 0.0],
                    embed_depth: 0.03,
                },
                symmetry: SymmetryMode::Centerline,
                scale: [1.1, 1.25, 1.35],
                rotation_xyz: [0.0; 3],
                limb_chain: None,
            });
            bank.load_from_blueprint(bp);
            bp_comp.blueprint = bank.get_form(CreatureFormId::AdultFemale);
            bp_comp.mark_dirty();
            state.active_tab = StudioTab::Paint;
            state.status_message = "Paint Mode: Triplanar hexagonal Scales + Spotted coat + dorsal crest".into();
            driver.activity = AnimationActivity::Moving;
            driver.time_sec = 0.35;
            driver.paused = true;
            orbit.yaw = std::f32::consts::PI - 0.92;
            orbit.pitch = 0.22;
            orbit.distance = 2.85;
            orbit.target = Vec3::new(0.0, 0.48, -0.06);
            runner.wait_frames = 10;
            runner.step = 5;
        }
        5 => {
            let path = runner.out_dir.join("03_paint_viper_scales.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            runner.wait_frames = 8;
            runner.step = 6;
        }
        // Stage 6: Setup Shot 4 — Auto-Generated Pregnant Form (side-3/4 view showing rounded gravid belly!)
        6 => {
            let bp = samples().open("pip").expect("bundled Pip card");
            bank.load_from_blueprint(bp);
            bank.active_form = CreatureFormId::Pregnant;
            bp_comp.blueprint = bank.get_form(CreatureFormId::Pregnant);
            bp_comp.mark_dirty();
            state.active_tab = StudioTab::TestDrive;
            state.status_message = "Auto-Generated Pregnant Form (editable in Sculpt & Paint!)".into();
            driver.activity = AnimationActivity::Idle;
            driver.time_sec = 0.2;
            driver.paused = true;
            orbit.yaw = std::f32::consts::PI - 1.08;
            orbit.pitch = 0.12;
            orbit.distance = 2.95;
            orbit.target = Vec3::new(0.0, 0.64, 0.0);
            runner.wait_frames = 10;
            runner.step = 7;
        }
        7 => {
            let path = runner.out_dir.join("04_form_pregnant_fur.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            runner.wait_frames = 8;
            runner.step = 8;
        }
        // Stage 8: Setup Shot 5 — Auto-Generated Baby Form (big head & eyes, fluffy down!)
        8 => {
            bank.active_form = CreatureFormId::Baby;
            bp_comp.blueprint = bank.get_form(CreatureFormId::Baby);
            bp_comp.mark_dirty();
            state.active_tab = StudioTab::TestDrive;
            state.status_message =
                "Auto-Generated Baby Form: neotenic big head & eyes, shorter limbs, extra-fluffy down".into();
            driver.activity = AnimationActivity::Signaling;
            driver.time_sec = 0.25;
            driver.paused = true;
            orbit.yaw = std::f32::consts::PI - 0.42;
            orbit.pitch = 0.14;
            orbit.distance = 2.30;
            orbit.target = Vec3::new(0.0, 0.44, 0.0);
            runner.wait_frames = 10;
            runner.step = 9;
        }
        9 => {
            let path = runner.out_dir.join("05_form_baby_fur.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            runner.wait_frames = 8;
            runner.step = 10;
        }
        // Stage 10: Setup Shot 6 — Auto-Generated Elder Male / Elder Form (silvered coat, mature horns, Test Drive Walk!)
        10 => {
            let mut bp = samples().open("pip").expect("bundled Pip card");
            let horn_id = bp.next_attachment_id();
            bp.attachments.push(ModularAttachment {
                design: Default::default(),
                id: horn_id,
                part_id: "horn-curved".into(),
                role: PartRole::ArmorOrOrnament,
                anchor: AttachmentAnchor::SdfSurface {
                    spine_segment: 3,
                    t: 0.92,
                    radial_dir: [0.42, 0.85, -0.30],
                    embed_depth: 0.03,
                },
                symmetry: SymmetryMode::BilateralX,
                scale: [0.95, 0.95, 0.95],
                rotation_xyz: [0.0; 3],
                limb_chain: None,
            });
            bank.load_from_blueprint(bp);
            bank.active_form = CreatureFormId::Elder;
            bp_comp.blueprint = bank.get_form(CreatureFormId::Elder);
            bp_comp.mark_dirty();
            state.active_tab = StudioTab::TestDrive;
            state.status_message =
                "Auto-Generated Elder Form: dignified silvering, larger mature horns & gentle stoop".into();
            driver.activity = AnimationActivity::Moving;
            driver.speed = 0.85;
            driver.time_sec = 0.35;
            driver.paused = true;
            orbit.yaw = std::f32::consts::PI - 0.58;
            orbit.pitch = 0.14;
            orbit.distance = 2.95;
            orbit.target = Vec3::new(0.0, 0.64, 0.0);
            runner.wait_frames = 10;
            runner.step = 11;
        }
        11 => {
            let path = runner.out_dir.join("06_form_elder_fur.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            runner.wait_frames = 14;
            runner.step = 12;
        }
        // Same lens and pose across the blink sequence, without UI selection rings.
        12 | 14 | 16 | 18 => {
            if runner.step == 12 {
                let bp = samples().open("pip").expect("bundled Pip card");
                bank.load_from_blueprint(bp);
                bank.active_form = CreatureFormId::Baby;
                bp_comp.blueprint = bank.get_form(bank.active_form);
                bp_comp.mark_dirty();
                driver.activity = AnimationActivity::Signaling;
                orbit.yaw = std::f32::consts::PI - 0.17;
                orbit.pitch = 0.045;
                orbit.distance = 1.31;
                orbit.target = Vec3::new(0.064, 0.702, -0.065);
                state.status_message = "Face and hand detail".into();
            } else if runner.step == 14 {
                bank.active_form = CreatureFormId::AdultFemale;
                bp_comp.blueprint = bank.get_form(bank.active_form);
                bp_comp.mark_dirty();
                driver.activity = AnimationActivity::Idle;
                orbit.yaw = std::f32::consts::PI - 0.27;
                orbit.distance = 1.32;
                orbit.target = Vec3::new(0.0, 1.10, -0.10);
                state.status_message = "Eyelid detail".into();
            }
            driver.time_sec = match runner.step {
                12 => 0.25,
                14 => 2.34,
                16 => 2.39,
                _ => 2.57,
            };
            runner.wait_frames = 6;
            runner.step += 1;
        }
        13 | 15 | 17 | 19 => {
            let names = ["07_wave_detail.png", "08_half_blink.png", "09_closed_lids.png", "10_portrait.png"];
            let path = runner.out_dir.join(names[(runner.step - 13) / 2]);
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            runner.wait_frames = 9;
            runner.step += 1;
        }
        20 | 22 | 24 | 26 | 28 => {
            use bevy_ferracotta::StudioTool;
            if runner.step == 20 {
                *orbit = StudioOrbitCamera::default();
                state.selected_attachment = Some(9);
                state.select_tool(StudioTool::Rotate);
                state.frame_subject();
                driver.time_sec = 0.25;
            } else if runner.step == 22 {
                state.select_tool(StudioTool::Morph);
            } else if runner.step == 24 {
                state.select_tool(StudioTool::Body);
            } else if runner.step == 26 {
                bank.load_from_blueprint(CreatureBlueprint::preset_kilnivore());
                bp_comp.blueprint = bank.female.clone();
                bp_comp.mark_dirty();
                state.select_tool(StudioTool::Move);
                state.frame_subject();
                state.open_sculptiary(true);
            } else {
                state.test_drive(true, true);
                orbit.yaw = std::f32::consts::PI - 0.25;
                driver.activity = AnimationActivity::Signaling;
            }
            runner.wait_frames = 12;
            runner.step += 1;
        }
        21 | 23 | 25 | 27 | 29 => {
            let names = ["11_rotate.png", "12_morph.png", "13_spine.png", "14_sculptiary.png", "15_drive.png"];
            let path = runner.out_dir.join(names[(runner.step - 21) / 2]);
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            runner.wait_frames = 9;
            runner.step += 1;
        }
        30 | 32 => {
            if runner.step == 30 {
                bank.load_from_blueprint(CreatureBlueprint::preset_kilnivore());
                bank.active_form = CreatureFormId::AdultFemale;
                bp_comp.blueprint = bank.female.clone();
                bp_comp.mark_dirty();
                state.test_drive(false, false);
                state.select_tool(bevy_ferracotta::StudioTool::Move);
                state.selected_attachment = None;
                state.active_part_category = "Hands".into();
                *orbit = StudioOrbitCamera::default();
                orbit.yaw = std::f32::consts::PI - 0.448;
                *driver = CreatureAnimationDriver::default();
                driver.activity = AnimationActivity::Idle;
            } else {
                state.show_controls(false);
                orbit.yaw = std::f32::consts::PI;
                driver.activity = AnimationActivity::Inspecting;
            }
            state.frame_subject();
            driver.paused = true;
            driver.time_sec = 0.24;
            runner.wait_frames = 20;
            runner.step += 1;
        }
        34 => {
            state.show_controls(true);
            state.show_shortcuts(true);
            driver.activity = AnimationActivity::Idle;
            runner.wait_frames = 10;
            runner.step += 1;
        }
        31 | 33 | 35 => {
            let name = match runner.step {
                31 => "16_kilnivore.png",
                33 => "17_palms_up.png",
                _ => "18_controls.png",
            };
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(runner.out_dir.join(name)));
            runner.wait_frames = 10;
            runner.step += 1;
        }
        36 => {
            state.show_shortcuts(false);
            state.select_tool(bevy_ferracotta::StudioTool::Move);
            bank.load_from_blueprint(CreatureBlueprint::preset_serpent());
            bp_comp.blueprint = bank.female.clone();
            bp_comp.mark_dirty();
            state.active_part_category = "Ears".into();
            orbit.yaw = std::f32::consts::PI - 0.64;
            orbit.pitch = 0.23;
            orbit.distance = 2.65;
            orbit.target = Vec3::new(0., 0.23, -0.11);
            driver.time_sec = 0.;
            runner.step += 1;
            runner.wait_frames = 12;
        }
        37 | 39 => {
            // Exercise the real placement path without sending desktop
            // input or committing a specimen to the user's library.
            let Ok((camera, view)) = camera.single() else { return };
            let (category, part, p) = if runner.step == 37 {
                ("Ears", "ear-fennec", Vec3::new(0.06, 0.52, -0.77))
            } else {
                ("Legs", "leg-stout", Vec3::new(0.05, 0.19, -0.29))
            };
            state.active_part_category = category.into();
            state.placing_part_id = Some(part.into());
            state.virtual_pointer = camera.world_to_viewport(view, p).ok();
            runner.wait_frames = 12;
            runner.step += 1;
        }
        38 | 40 => {
            let name = if runner.step == 38 { "19_preview.png" } else { "20_legs.png" };
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(runner.out_dir.join(name)));
            runner.wait_frames = 10;
            runner.step += 1;
        }
        41 => {
            state.virtual_pointer = None;
            state.placing_part_id = None;
            state.select_tool(bevy_ferracotta::StudioTool::Move);
            runner.wait_frames = 10;
            runner.step += 1;
        }
        42 => {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(runner.out_dir.join("21_cancel.png")));
            runner.wait_frames = 10;
            runner.step += 1;
        }
        _ => {
            exit.write(AppExit::Success);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expression_names_match_studio_and_require_a_pose_output() {
        let args = |s: &[&str]| parse(s.iter().map(|s| std::ffi::OsString::from(*s)));
        for mood in ["calm", "happy", "tired", "afraid", "hurt", "curious", "hungry", "excited"] {
            let capture = args(&["--capture", "face.png", "--expression", mood]).unwrap();
            let render = args(&["--render", "face.png", "--expression", mood]).unwrap();
            assert_eq!(capture.expression, Some(render.camera().expression));
            assert_eq!(serde_json::json!(render.camera().expression), mood);
        }
        assert!(args(&["--expression", "excited"]).is_err());
        assert!(args(&["--diagnose", "--expression", "invisible"]).is_err());
        assert!(args(&["--diagnose", "--expression", "happy", "--expression", "afraid"]).is_err());
    }

    #[test]
    fn desktop_accepts_a_dropped_path_and_requires_unambiguous_actions() {
        let args = |s: &[&str]| parse(s.iter().map(|s| std::ffi::OsString::from(*s)));
        assert!(
            args(&["--render", "detail.png", "--size", "128x128", "--focus", "2", "--mirrored", "--diagnose"]).is_ok()
        );
        assert!(args(&["--session", "--form", "baby"]).is_ok());
        assert!(args(&["--export-skill", ".agents/skills"]).is_ok());
        assert!(args(&["--export-skill", "skills", "--session"]).is_err());
        for bad in [
            &["--session", "--apply", "-"][..],
            &["--session", "--diagnose"],
            &["--session", "--export", "a.png"],
            &["--diagnose", "--speed", "NaN"],
            &["--render", "a.png", "--zoom", "0"],
            &["--render", "a.png", "--center", "1,2,3", "--focus", "3"],
            &["--render", "a.png", "--mirrored"],
            &["--render", "a.png", "--elevation", "91"],
            &["--render", "a.png", "--sheet", "b.png"],
            &["--open", "ear.blend", "--as", "part", "--render", "preview.png"],
        ] {
            assert!(args(bad).is_err(), "{bad:?}");
        }
        assert!(args(&["ear.blend", "--as", "part", "--review", "--capture", "preview.png"]).is_ok());
        assert!(args(&["ear.blend", "--as", "part", "--export", "ear.fpart"]).is_ok());
        let opts = args(&["my fox.blend", "--export", "fox.json"]).unwrap();
        assert_eq!(opts.input, Some(PathBuf::from("my fox.blend")));
        assert_eq!(opts.export, Some(PathBuf::from("fox.json")));
        let sized = args(&["my fox.blend", "--size", "1024x700"]).unwrap();
        assert_eq!(sized.size, Some((1024, 700)));
        assert!(args(&["--open", "--clean"]).is_err());
        assert!(args(&["--export"]).is_err());
        assert!(args(&["--open", "a.png", "b.png"]).is_err());
        assert!(args(&["a.png", "--starter", "glider"]).is_err());
        assert!(args(&["--export", "a.json", "--capture", "a.png"]).is_err());
        assert!(args(&["--size", "huge"]).is_err());
        assert!(args(&["--template", "game", "--capture", "preview.png"]).is_ok());
        assert!(args(&["--template", "game", "--capture", "preview.png", "--view", "45"]).is_ok());
        assert!(args(&["--capture", "preview.png", "--view", "-45"]).is_ok());
        assert!(args(&["--starter", "blank", "--apply", "-"]).is_ok());
        for bad in ["inf", "NaN", "right-ish"] {
            assert!(args(&["--capture", "preview.png", "--view", bad]).is_err());
        }
        assert!(args(&["--template", "game", "--open", "user.png"]).is_err());
        assert!(args(&["--icons", "kilnivore", "--template", "game"]).is_err());
        assert!(args(&["--template", "game", "--export", "save.json"]).is_err());

        // Wave 7 flag conflict, duplicate, Windows output path, and --help precedence checks.
        assert!(args(&["--size", "800x600", "--size", "1024x768"]).is_err());
        assert!(args(&["--attach", "ear-imp", "--at", "2,0.5,1,0,0", "--at", "2,0.8,1,0,0"]).is_err());
        for combo in [
            &["--list-parts", "--starter", "pip"][..],
            &["--list-parts", "--smoke"][..],
            &["--list-parts", "--clean"][..],
            &["--list-parts", "--icons", "neutral"][..],
            &["--list-parts", "--theme", "neutral"][..],
            &["--schema", "--starter", "pip"][..],
            &["--schema", "--smoke"][..],
            &["--smoke", "--export", "a.json"][..],
            &["--smoke", "--sheet", "a.png"][..],
            &["--smoke", "--bundle", "out_dir"][..],
            &["--smoke", "--capture", "a.png"][..],
            &["--smoke", "--dry-run"][..],
            &["--clean", "--export", "a.json"][..],
            &["--clean", "--sheet", "a.png"][..],
            &["--clean", "--inspect"][..],
            &["--size", "800x600", "--sheet", "a.png"][..],
            &["--export", "out.json/"][..],
            &["--sheet", "out.png/"][..],
            &["--export", "CON.json"][..],
            &["--sheet", "NUL.png"][..],
            &["--export", "LPT1.fpart"][..],
        ] {
            assert!(args(combo).is_err(), "expected error for {combo:?}");
        }
        let bad_help = ["--badflag", "--help"].map(std::ffi::OsString::from);
        assert!(help_or_version_arg(&bad_help).is_none());
        let good_help = ["--help"].map(std::ffi::OsString::from);
        assert!(help_or_version_arg(&good_help).is_some());
    }
}
