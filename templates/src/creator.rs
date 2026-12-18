use bevy::prelude::*;
use bevy_ferracotta::prelude::*;

#[derive(Component)]
pub struct Player;

// Iterate on the template without rebuilding the game.
#[cfg(not(feature = "fixed"))]
pub fn menu() -> Result<StudioTemplate, String> {
    StudioTemplate::from_directory("tidepool")
}

// Build with --features fixed to ship a self-contained menu. The player can
// recolor the creature and add the sail. No local settings or library are read.
#[cfg(feature = "fixed")]
pub fn menu() -> Result<StudioTemplate, String> {
    let mut menu = StudioTemplate::unbranded();
    menu.rules.builtin_parts = false;
    menu.rules.forms = false;
    menu.rules.initial_view_degrees = Some(27.0);
    menu.rules.lighting = false;
    menu.rules.palette = Some(vec![[36, 94, 138], [38, 180, 136], [241, 180, 83]]);
    menu.theme.accent = [85, 238, 193];
    let card = include_bytes!("../tidepool/starter.png");
    menu.starter = Some(CreatureBlueprintComponent::from_bytes(card)?.blueprint);
    let sail = include_bytes!("../tidepool/Parts/sail.fpart");
    menu.parts.push(serde_json::from_slice(sail).map_err(|e| e.to_string())?);
    Ok(menu)
}

// Use your existing Player marker in a game. The actor, inventory and transform
// survive both acceptance and cancellation. The game decides when to save.
pub fn edit_player(
    mut commands: Commands,
    mut session: ResMut<StudioSession>,
    keys: Res<ButtonInput<KeyCode>>,
    player: Single<(Entity, &CreatureBlueprintComponent), With<Player>>,
) {
    let (entity, appearance) = *player;
    if let Some(outcome) = session.take_result() {
        if let StudioOutcome::Accepted(blueprint) = outcome {
            commands.entity(entity).insert(CreatureBlueprintComponent::new(*blueprint));
        }
    } else if !session.is_open() && keys.just_pressed(KeyCode::KeyE) {
        if let Err(error) = session.edit(appearance.blueprint.clone()) {
            warn!("Could not open the character creator: {error}");
        }
    }
}
