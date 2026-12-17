//! The host supplies a player, camera and light. Menu choices live in creator.rs.
mod creator;

use bevy::prelude::*;
use bevy_ferracotta::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Tidepool   ·   E to edit".into(),
            resolution: (1280, 760).into(),
            ..default()
        }),
        ..default()
    }));

    let menu = creator::menu()?;
    let starter = menu.starter.clone().unwrap_or_else(|| {
        if menu.rules.branding {
            CreatureBlueprint::default()
        } else {
            CreatureBlueprint::preset_blank()
        }
    });
    menu.install(&mut app)?;
    app.world_mut().spawn((creator::Player, Transform::default(), CreatureBlueprintComponent::new(starter)));
    app.add_systems(Startup, scene)
        .add_systems(Update, creator::edit_player)
        .add_systems(Update, turn.run_if(|s: Res<StudioSession>| !s.is_open()));

    if !app.run().is_success() {
        return Err("Bevy exited with an error".into());
    }
    Ok(())
}

fn scene(mut commands: Commands, mut session: ResMut<StudioSession>) {
    commands.spawn((
        Camera3d::default(),
        IsDefaultUiCamera,
        Transform::from_xyz(1.55, 1.15, -2.2).looking_at(Vec3::Y * 0.58, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 11500., ..default() },
        Transform::from_xyz(3., 4., -3.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    session.open().expect("first edit");
}

fn turn(time: Res<Time>, mut player: Single<&mut Transform, With<creator::Player>>) {
    player.rotate_y(0.45 * time.delta_secs());
}
