//! Standalone Studio sleeps between updates. Window input always wakes it.
//! Include raw device motion only while dragging the camera, so orbiting
//! still works at the screen edge without tracking motion in other apps.
use std::time::Duration;

use bevy::{
    ecs::system::{NonSendMarker, SystemParam},
    prelude::*,
    render::view::screenshot::Screenshot,
    window::{FileDragAndDrop, PrimaryWindow, WindowEvent},
    winit::{UpdateMode, WinitSettings},
};
use bevy_ferracotta::{
    runtime::RigPlayback, CreatureAnimationDriver, CreatureBlueprintComponent, CreatureMeshCache, ImportReview,
    StudioCreatureRoot, StudioOrbitCamera, StudioState, StudioTab,
};
use ferracotta_core::AnimationActivity;

const ACTIVE_HZ: u32 = 60;
const IDLE_WARM_HZ: u32 = 15;
const IDLE_REST_HZ: u32 = 2;
const PENDING_WORK_HZ: u32 = 4;

/// Covers hover tooltips (240 ms), category flyouts (180 ms) and part-attach
/// bounces (360 ms) before stepping down after user input.
const ACTIVE_HOLD: Duration = Duration::from_millis(450);

/// Settle from warm idle (15 Hz) into resting idle (2 Hz) quickly after
/// hands-off time on Sculpt/Paint so GPU clocks and fans drop while keeping
/// subtle breathing alive.
const REST_DELAY: Duration = Duration::from_secs(2);

fn interval_hz(hz: u32) -> Duration {
    Duration::from_secs(1) / hz.max(1)
}

fn reactive_low_power_hz(hz: u32) -> UpdateMode {
    UpdateMode::reactive_low_power(interval_hz(hz))
}

/// True event-driven sleep: `ControlFlow::Wait` draws zero frames (0% CPU /
/// 0% GPU) until an actual window event wakes Studio.
fn sleep_until_event() -> UpdateMode {
    UpdateMode::reactive_low_power(Duration::MAX)
}

#[derive(Default)]
struct PacingTracker {
    occluded: bool,
    last_activity: Option<Duration>,
}

impl PacingTracker {
    fn focused_mode(
        &mut self,
        now: Duration,
        active: bool,
        animated: bool,
        paused: bool,
        pending_work: bool,
        pending_timer: bool,
    ) -> UpdateMode {
        let last = self.last_activity.get_or_insert(now);
        if active {
            *last = now;
        }
        let elapsed = now.saturating_sub(*last);
        if elapsed < ACTIVE_HOLD || animated {
            reactive_low_power_hz(ACTIVE_HZ)
        } else if paused {
            if pending_work || pending_timer {
                reactive_low_power_hz(PENDING_WORK_HZ)
            } else {
                sleep_until_event()
            }
        } else if elapsed < REST_DELAY {
            reactive_low_power_hz(IDLE_WARM_HZ)
        } else {
            reactive_low_power_hz(if pending_work { PENDING_WORK_HZ } else { IDLE_REST_HZ })
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.insert_resource(WinitSettings {
        focused_mode: reactive_low_power_hz(IDLE_WARM_HZ),
        unfocused_mode: sleep_until_event(),
    })
    .add_systems(Last, pace_preview);
}

type PreviewSubject<'a> = (&'a CreatureBlueprintComponent, &'a CreatureAnimationDriver, Option<Ref<'a, RigPlayback>>);

#[derive(SystemParam)]
struct PacingContext<'w, 's> {
    clock: Res<'w, Time<Real>>,
    events: MessageReader<'w, 's, WindowEvent>,
    mouse_buttons: Option<Res<'w, ButtonInput<MouseButton>>>,
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    state: Option<Res<'w, StudioState>>,
    cache: Option<Res<'w, CreatureMeshCache>>,
    orbit: Option<Res<'w, StudioOrbitCamera>>,
    review: Option<Res<'w, ImportReview>>,
    screenshots: Query<'w, 's, (), With<Screenshot>>,
    subject: Query<'w, 's, PreviewSubject<'static>, With<StudioCreatureRoot>>,
}

#[cfg(windows)]
fn query_windows_state(entity: Entity, currently_focused: bool) -> (bool, bool) {
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        let Some(winit_window) = windows.get_window(entity) else {
            return (false, false);
        };
        let minimized = winit_window.is_minimized().unwrap_or(false);
        // `Window { focused: true }` is only a startup request. On Windows, if
        // Studio opens behind another app or on an inactive desktop, winit
        // starts with `has_focus() == false` and never emits `Focused(false)`,
        // leaving Bevy's `Window.focused` stuck `true` until focus cycles.
        (minimized, currently_focused && !winit_window.has_focus())
    })
}

#[cfg(not(windows))]
fn query_windows_state(_entity: Entity, _currently_focused: bool) -> (bool, bool) {
    (false, false)
}

fn pace_preview(
    _main_thread: NonSendMarker,
    mut tracker: Local<PacingTracker>,
    mut primary: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut settings: ResMut<WinitSettings>,
    mut ctx: PacingContext,
) {
    let Ok((window_entity, mut window)) = primary.single_mut() else {
        ctx.events.clear();
        return;
    };

    let (os_minimized, clear_stale_focus) = query_windows_state(window_entity, window.focused);
    if clear_stale_focus {
        window.focused = false;
    }

    let focused = window.focused;
    let zero_sized = window.resolution.physical_width() == 0 || window.resolution.physical_height() == 0;

    let mut input_event = false;
    for event in ctx.events.read() {
        match event {
            WindowEvent::WindowOccluded(e) if e.window == window_entity => tracker.occluded = e.occluded,
            WindowEvent::WindowFocused(e) if e.window == window_entity && e.focused => {
                tracker.occluded = false;
                input_event = true;
            }
            WindowEvent::WindowResized(e) if e.window == window_entity && e.width > 0. && e.height > 0. => {
                input_event = true;
            }
            WindowEvent::FileDragAndDrop(FileDragAndDrop::DroppedFile { window, .. }) if *window == window_entity => {
                input_event = true;
            }
            WindowEvent::CursorMoved(e) if e.window == window_entity && focused => input_event = true,
            WindowEvent::MouseButtonInput(e) if e.window == window_entity && focused => input_event = true,
            WindowEvent::MouseWheel(e) if e.window == window_entity && focused => input_event = true,
            WindowEvent::KeyboardInput(e) if e.window == window_entity && focused => input_event = true,
            WindowEvent::Ime(_)
            | WindowEvent::TouchInput(_)
            | WindowEvent::PinchGesture(_)
            | WindowEvent::RotationGesture(_)
            | WindowEvent::DoubleTapGesture(_)
            | WindowEvent::PanGesture(_)
                if focused =>
            {
                input_event = true;
            }
            _ => {}
        }
    }

    let held = |button| focused && ctx.mouse_buttons.as_ref().is_some_and(|m| m.pressed(button));
    let orbit_drag = held(MouseButton::Right) || held(MouseButton::Middle);
    let mut active = input_event
        || orbit_drag
        || held(MouseButton::Left)
        || (focused && ctx.keys.as_ref().is_some_and(|k| k.get_pressed().next().is_some()));

    let mut animated = false;
    let mut paused = ctx.review.as_deref().is_some_and(ImportReview::active);
    let mut pending_work = ctx.cache.as_deref().is_some_and(CreatureMeshCache::has_pending_jobs);
    let mut pending_timer = false;
    if let Some(state) = ctx.state.as_deref() {
        active |=
            state.dragging_node.is_some() || state.dragging_attachment.is_some() || state.dragging_limb_joint.is_some();
        animated = state.active_tab == StudioTab::TestDrive;
        pending_work |= state.has_background_work();
        pending_timer = state.has_pending_timer();
    }
    if let Ok((bp, driver, playback)) = ctx.subject.single() {
        // The rig editor only writes playback when the frame or clip changes.
        active |= bp.dirty || playback.is_some_and(|clip| clip.is_changed());
        paused |= driver.paused;
        animated |= driver.turntable_spin_rad_per_sec.abs() > 1e-4
            || !matches!(
                driver.activity,
                AnimationActivity::Idle | AnimationActivity::Sleeping | AnimationActivity::Resting
            );
    }

    // The Test Drive arena also writes the camera at zero delta when
    // paused. Real orbit and pan input already wake the window above.
    active |= !paused && ctx.orbit.as_ref().is_some_and(|o| o.is_changed());
    let capture = !ctx.screenshots.is_empty();
    let background = if capture {
        reactive_low_power_hz(ACTIVE_HZ)
    } else if pending_work {
        reactive_low_power_hz(PENDING_WORK_HZ)
    } else {
        sleep_until_event()
    };
    let foreground = if capture || os_minimized || zero_sized || tracker.occluded {
        background
    } else if orbit_drag {
        UpdateMode::reactive(interval_hz(ACTIVE_HZ))
    } else {
        tracker.focused_mode(ctx.clock.elapsed(), active, animated && !paused, paused, pending_work, pending_timer)
    };
    if settings.focused_mode != foreground || settings.unfocused_mode != background {
        *settings = WinitSettings { focused_mode: foreground, unfocused_mode: background };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::window::{CursorMoved, WindowFocused, WindowOccluded};
    use ferracotta_core::CreatureBlueprint;

    #[test]
    fn focused_idle_steps_down_from_active_to_warm_to_resting_and_wakes_immediately() {
        let mut tracker = PacingTracker::default();
        let mut step = |t, active, animated, paused| tracker.focused_mode(t, active, animated, paused, false, false);
        let warm = reactive_low_power_hz(IDLE_WARM_HZ);
        let fast = reactive_low_power_hz(ACTIVE_HZ);
        let rest = reactive_low_power_hz(IDLE_REST_HZ);
        assert_eq!(step(Duration::ZERO, false, false, false), fast);
        assert_eq!(step(ACTIVE_HOLD, false, false, false), warm);
        assert_eq!(step(REST_DELAY, false, false, false), rest);
        let wake = REST_DELAY + Duration::from_secs(2);
        assert_eq!(step(wake, true, false, false), fast);
        assert_eq!(step(wake + Duration::from_millis(250), false, false, false), fast);
        assert_eq!(step(wake + ACTIVE_HOLD, false, false, false), warm);
        assert_eq!(step(wake + REST_DELAY, false, false, false), rest);
        // Paused with no pending work/timers enters true event-driven sleep.
        assert_eq!(step(wake + REST_DELAY, false, false, true), sleep_until_event());
        assert_eq!(
            tracker.focused_mode(wake + REST_DELAY, false, false, true, true, false),
            reactive_low_power_hz(PENDING_WORK_HZ)
        );
        assert_eq!(
            tracker.focused_mode(wake + REST_DELAY, false, false, true, false, true),
            reactive_low_power_hz(PENDING_WORK_HZ)
        );
    }

    #[test]
    fn pace_preview_system_tracks_events_minimized_size_and_rig_playback() {
        let mut app = App::new();
        install(&mut app);
        app.init_resource::<Time<Real>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<StudioOrbitCamera>()
            .init_resource::<ImportReview>()
            .add_message::<WindowEvent>();

        let win = app
            .world_mut()
            .spawn((PrimaryWindow, Window { resolution: (1280u32, 760u32).into(), focused: true, ..default() }))
            .id();
        let creature = app
            .world_mut()
            .spawn((
                StudioCreatureRoot,
                CreatureBlueprintComponent { blueprint: CreatureBlueprint::preset_blank(), dirty: false },
                CreatureAnimationDriver::default(),
            ))
            .id();

        let step = |app: &mut App, dt: Duration| {
            app.world_mut().resource_mut::<Time<Real>>().advance_by(dt);
            app.update();
            let s = app.world().resource::<WinitSettings>();
            (s.focused_mode, s.unfocused_mode)
        };

        let sleep = sleep_until_event();
        assert_eq!(step(&mut app, Duration::ZERO), (reactive_low_power_hz(ACTIVE_HZ), sleep));
        assert_eq!(step(&mut app, ACTIVE_HOLD), (reactive_low_power_hz(IDLE_WARM_HZ), sleep));
        assert_eq!(step(&mut app, REST_DELAY), (reactive_low_power_hz(IDLE_REST_HZ), sleep));

        app.world_mut().write_message(WindowEvent::CursorMoved(CursorMoved {
            window: win,
            position: Vec2::new(100., 100.),
            delta: None,
        }));
        assert_eq!(step(&mut app, Duration::from_millis(16)).0, reactive_low_power_hz(ACTIVE_HZ));

        app.world_mut().write_message(WindowEvent::WindowOccluded(WindowOccluded { window: win, occluded: true }));
        assert_eq!(step(&mut app, Duration::from_millis(16)), (sleep, sleep));
        app.world_mut().write_message(WindowEvent::WindowFocused(WindowFocused { window: win, focused: true }));
        assert_eq!(step(&mut app, Duration::from_millis(16)).0, reactive_low_power_hz(ACTIVE_HZ));

        app.world_mut().get_mut::<Window>(win).unwrap().resolution.set_physical_resolution(0, 0);
        assert_eq!(step(&mut app, Duration::from_millis(16)), (sleep, sleep));
        app.world_mut().get_mut::<Window>(win).unwrap().resolution.set_physical_resolution(1280, 760);

        let screenshot = app.world_mut().spawn(Screenshot::primary_window()).id();
        let fast = reactive_low_power_hz(ACTIVE_HZ);
        assert_eq!(step(&mut app, REST_DELAY), (fast, fast));
        app.world_mut().despawn(screenshot);

        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.press(MouseButton::Right);
        assert_eq!(step(&mut app, REST_DELAY).0, UpdateMode::reactive(interval_hz(ACTIVE_HZ)));
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Right);

        app.world_mut().get_mut::<CreatureAnimationDriver>(creature).unwrap().activity = AnimationActivity::Moving;
        assert_eq!(step(&mut app, REST_DELAY), (fast, sleep));
        app.world_mut().get_mut::<CreatureAnimationDriver>(creature).unwrap().paused = true;
        app.world_mut().resource_mut::<StudioOrbitCamera>().set_changed();
        assert_eq!(step(&mut app, REST_DELAY).0, sleep);
        app.world_mut().entity_mut(creature).insert(RigPlayback { name: "Walk".into(), seconds: 0.1 });
        assert_eq!(step(&mut app, Duration::from_millis(16)).0, reactive_low_power_hz(ACTIVE_HZ));
        assert_eq!(step(&mut app, ACTIVE_HOLD).0, sleep);

        app.world_mut().get_mut::<CreatureAnimationDriver>(creature).unwrap().activity = AnimationActivity::Idle;
        app.world_mut().get_mut::<CreatureAnimationDriver>(creature).unwrap().paused = false;
        app.world_mut().get_mut::<Window>(win).unwrap().focused = false;
        app.world_mut().write_message(WindowEvent::CursorMoved(CursorMoved {
            window: win,
            position: Vec2::new(200., 200.),
            delta: None,
        }));
        assert_eq!(step(&mut app, REST_DELAY).0, reactive_low_power_hz(IDLE_REST_HZ));
    }
}
