//! Compatibility for Forest's original, pre-tinted sculpts. Keep saved
//! library files and their content keys intact. Only adapt a working copy
//! for display, placement or an opened creature.
use super::*;
use crate::{AttachmentAnchor, CreatureBlueprint, ModularAttachment};

// The original vertex colors survived extraction, renaming and rescaling.
// Identify those exact buffers by the first eight bytes of their BLAKE3
// digest. A user painting a similar purple part must keep their own colors.
#[derive(Clone, Copy)]
enum Tint {
    Relief(f32),
    Body,
    Eyelids,
}

impl Tint {
    fn forest(source: &SourceMesh) -> Option<Self> {
        use Tint::*;
        // Reject unrelated models by length before visiting the colors.
        // Gains mirror the head, mane and ears in the current part tray.
        let (fingerprint, tint): (u64, _) = match source.colors.len() {
            1384 => (0x496d_35fc_7e93_8519, Eyelids),
            7320 => (0x46cf_b513_e525_0b3b, Relief(1.42)), // Head
            5412 => (0x69e0_1f07_9e99_21d2, Relief(1.35)), // Mane
            1106 => (0xb5ac_76e8_7f34_f064, Relief(1.48)), // Ears
            1079 => (0x3849_7760_7aa6_fb81, Relief(1.48)),
            // Early Forest cards and their separately collectible regions.
            48235 => (0x9020_1ae5_7fe7_e836, Body),
            25930 => (0x0be3_2ecf_8502_ea83, Body),
            10520 => (0x8f8f_8d80_b804_36b4, Relief(1.42)), // Mask
            8592 => (0xf98a_1b57_b989_f318, Relief(1.42)),  // Crown
            7716 => (0x1b89_ab5a_f8c0_8548, Relief(1.42)),  // Mantle
            7439 => (0x7a6f_c482_c6cc_8d0a, Relief(1.42)),  // Plume
            3106 => (0x7bc7_a709_4963_4fcb, Relief(1.42)),  // Muzzle
            6485 => (0xc1fb_d07d_b692_a261, Relief(1.42)),  // Torso
            1371 => (0x218f_f5eb_d565_5110, Relief(1.42)),  // Arms
            1369 => (0x5cd2_797d_2a49_399f, Relief(1.42)),
            515 => (0x39c3_4c2f_a44d_4196, Relief(1.42)), // Paws
            512 => (0xa2f5_7666_fe80_5d29, Relief(1.42)),
            947 => (0xe846_df33_f5d9_1a49, Relief(1.42)), // Legs
            1029 => (0x431f_8a59_97bf_70ff, Relief(1.42)),
            353 => (0x633b_00e8_8e7c_52a6, Relief(1.42)), // Feet
            758 => (0x61ae_9ef4_b279_6e4f, Relief(1.42)),
            _ => return None,
        };
        let hash = blake3::hash(source.colors.as_flattened());
        (hash.as_bytes()[..8] == fingerprint.to_be_bytes()).then_some(tint)
    }

    fn neutralize(self, source: &mut Arc<SourceMesh>) {
        let (bias, gain) = match self {
            Self::Eyelids => (165., 0.48),
            Self::Body => (0., 1.42),
            Self::Relief(gain) => (0., gain),
        };
        for color in &mut Arc::make_mut(source).colors {
            *color = [(color[0] as f32 * gain + bias).round_ties_even() as u8; 3];
        }
    }
}

impl PartDesign {
    /// Recover coat shading from the distributed, full-color Forest parts.
    /// Do this after resolving any stored library key, never when hashing it.
    pub fn adapt_sample_colors(&mut self) {
        let Some(source) = self.source.as_mut() else { return };
        if self.palette.is_some() || source.colors.is_empty() {
            return;
        }
        let Some(tint) = Tint::forest(source) else { return };
        tint.neutralize(source);
        if self.pigment == Some([255; 3]) {
            self.pigment = None;
        }
        if matches!(tint, Tint::Eyelids) {
            // The apparent "brow" is a pair of complete orbital rims. They
            // must stay seated when a separate eyebrow would rise or tilt.
            self.surface.get_or_insert(SurfaceTexture::SmoothSkin);
            if let Some(tag) = self.tag.as_mut() {
                if tag.label == "Forest brow" {
                    tag.label = "Forest eyelids".into();
                }
                if tag.kind == "Brows" {
                    tag.kind = "Eyelids".into();
                }
            }
        }
    }

    fn eyelids(&self) -> bool {
        self.tag.as_ref().is_some_and(|tag| tag.kind.eq_ignore_ascii_case("eyelids"))
    }
}

impl CreatureBlueprint {
    pub(crate) fn upgrade_sample_colors(&mut self) {
        if let Some(src) = &mut self.design.source {
            if let Some(Tint::Body) = Tint::forest(src) {
                Tint::Body.neutralize(src);
                if self.coat.primary_rgb == [255; 3] {
                    self.coat.primary_rgb = [185, 116, 149];
                }
            }
        }
        for a in &mut self.attachments {
            a.design.upgrade_legacy_palette();
            a.design.adapt_sample_colors();
        }
    }

    /// A skin rim inherits the local head finish unless explicitly painted.
    pub fn attachment_coat(&self, part: &ModularAttachment) -> CoatAppearance {
        if part.design.eyelids() {
            let mut skin = match part.anchor {
                AttachmentAnchor::PartSurface { parent_attachment_id, .. } => self
                    .attachments
                    .iter()
                    .find(|p| p.id == parent_attachment_id)
                    .map_or(self.coat, |head| head.coat(&self.coat)),
                _ => self.coat,
            };
            // Erasing Part Finish also clears the explicit surface. Keep
            // that action from regrowing fur over the opening.
            skin.surface = SurfaceTexture::SmoothSkin;
            return part.coat(&skin);
        }
        part.coat(&self.coat)
    }

    /// The cover on a painted eye meets its matching socket, if present.
    pub fn eyelid_coat(&self, eye: &ModularAttachment) -> CoatAppearance {
        if let AttachmentAnchor::PartSurface { parent_attachment_id, .. } = eye.anchor {
            if let Some(rim) = self.attachments.iter().find(|a| {
                a.design.eyelids() && matches!(a.anchor, AttachmentAnchor::PartSurface { parent_attachment_id: id, .. } if id == parent_attachment_id)
            }) {
                return self.attachment_coat(rim);
            }
        }
        self.coat
    }
}
