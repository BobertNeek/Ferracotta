//! Dice rolls are siblings of one design. Never breed a variation with itself.
use super::*;

pub(super) struct Variation {
    original: Arc<CreatureBlueprint>,
    // Hosts may also edit the active blueprint outside Studio's undo stack.
    result: [u8; 32],
}

pub(super) fn roll(history: &mut StudioHistory, current: &mut CreatureBlueprint, seed: u64) {
    let original = match &history.variation {
        Some(v) if v.result == current.digest() => v.original.clone(),
        _ => Arc::new(current.clone()),
    };
    let next = ferracotta_core::variation::vary(&original, current, seed);
    history.push(std::mem::replace(current, next));
    history.variation = Some(Variation { original, result: current.digest() });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rerolling_past_history_capacity_keeps_the_original_anatomy() {
        for starter in files::STARTERS {
            let original = starter.build();
            let mut current = original.clone();
            let mut history = StudioHistory::default();
            let mut changed = 0;
            for seed in 0..128 {
                let previous = current.coat.primary_rgb;
                roll(&mut history, &mut current, seed);
                current.validate().unwrap();
                assert_ne!(current.coat.primary_rgb, previous);
                assert_eq!(current.coat.surface, original.coat.surface);
                assert_eq!(current.design, original.design);
                assert_eq!(current.attachments.len(), original.attachments.len());
                for (a, b) in current.attachments.iter().zip(&original.attachments) {
                    let factor = a.scale[0] / b.scale[0];
                    assert!((0.809..=1.191).contains(&factor));
                    assert!(math::distance(a.scale, math::scale(b.scale, factor)) < 1e-5);
                    assert_eq!(*a, ModularAttachment { scale: a.scale, ..b.clone() });
                }
                if current.core != original.core {
                    changed += 1;
                    let (BodyCore::SdfSpine { nodes, .. }, BodyCore::SdfSpine { nodes: base, .. }) =
                        (&current.core, &original.core)
                    else {
                        panic!("unexpected change of body plan")
                    };
                    assert_eq!(nodes.len(), base.len());
                    for (a, b) in nodes.iter().zip(base) {
                        assert_eq!(a.stretch, b.stretch);
                        assert_eq!(a.roll_rad, b.roll_rad);
                        assert!((0.849..=1.151).contains(&(a.radius / b.radius)));
                    }
                }
            }
            if original.design.paint.is_empty() {
                assert!(changed > 64, "{} only changed shape {changed} times", starter.id);
            } else {
                assert_eq!(changed, 0);
                assert_eq!(current.attachments, original.attachments);
            }
        }
    }

    #[test]
    fn dice_respects_undo_redo_manual_edits_and_form_changes() {
        let base = CreatureBlueprint::preset_kilnivore();
        let mut bank = StudioFormBank::new(base.clone());
        let mut bp = CreatureBlueprintComponent::new(base.clone());
        let mut state = StudioState::initial(PathBuf::new());
        let mut history = StudioHistory::default();
        let mut driver = CreatureAnimationDriver::default();
        let mut apply = |action, history: &mut StudioHistory, bp: &mut CreatureBlueprintComponent| {
            apply_studio_action(&action, &mut state, &mut bank, history, bp, &mut driver);
        };
        apply(StudioAction::MutateSlight, &mut history, &mut bp);
        let first = bp.blueprint.clone();
        apply(StudioAction::MutateSlight, &mut history, &mut bp);
        let second = bp.blueprint.clone();
        assert_ne!(first, second);
        apply(StudioAction::UndoEdit, &mut history, &mut bp);
        assert_eq!(bp.blueprint, first);
        apply(StudioAction::RedoEdit, &mut history, &mut bp);
        assert_eq!(bp.blueprint, second);
        apply(StudioAction::MutateSlight, &mut history, &mut bp);
        assert_eq!(*history.variation.as_ref().unwrap().original, base);
        history.push(bp.blueprint.clone());
        bp.blueprint.attachments[0].rotation_xyz[0] += 0.1;
        let edited = bp.blueprint.clone();
        apply(StudioAction::MutateSlight, &mut history, &mut bp);
        assert_eq!(*history.variation.as_ref().unwrap().original, edited);
        apply(StudioAction::SwitchForm(CreatureFormId::Baby), &mut history, &mut bp);
        let baby = bp.blueprint.clone();
        apply(StudioAction::MutateSlight, &mut history, &mut bp);
        assert_eq!(*history.variation.as_ref().unwrap().original, baby);
    }

    #[test]
    fn rigged_creatures_only_change_pigments() {
        let original = CreatureBlueprint::preset_rigged_hybrid();
        let mut current = original.clone();
        roll(&mut StudioHistory::default(), &mut current, 123);
        assert_ne!(current.coat, original.coat);
        current.coat = original.coat;
        assert_eq!(current, original);
    }
}
