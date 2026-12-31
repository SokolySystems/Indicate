//! Mode, simulation, weapon, failure, and alert annunciations.
use super::*;
use crate::context::{HudProfile, WeaponMode, WorldSource};
use indicate_instrument_symbology::annunciation::draw_alert_stack_at;

// Distances from the bottom edge in layout units.
const IDENTITY_ROW: f32 = 27.0;
const PATH_ROW: f32 = 44.0;
const TARGET_ROW: f32 = 59.0;
const ROW_SIZE: f32 = 11.0;

/// The same warning decisions drive text and the space above it.
#[derive(Clone, Copy)]
pub(super) struct Footer {
    path_unavailable: bool,
    target: Option<&'static str>,
}

impl Footer {
    pub(super) fn new(
        data: &PanelData,
        context: &HudContext,
        mode: HudMode,
        camera: &Camera,
    ) -> Self {
        let conformal = mode == HudMode::Conformal;
        let attitude = shown_status(data.roll_rad).worst(shown_status(data.pitch_rad));
        let contacts = !context.targets.contacts().is_empty();
        let combat_shown = conformal && context.profile == HudProfile::Screen;
        let target = if !combat_shown && (contacts || context.weapon != WeaponMode::Navigation) {
            Some("TGT CUES OFF")
        } else if combat_shown && contacts && !camera.world_basis() {
            Some("TGT NO TRUE HDG")
        } else {
            None
        };
        Self {
            path_unavailable: conformal
                && attitude.shows_value()
                && ladder::velocity_ned(data).is_none(),
            target,
        }
    }

    /// Reserve as many warning rows as the frame permits, even when quiet.
    pub(super) fn dynamics_position(self, layout: &Layout) -> ([f32; 2], f32) {
        let u = layout.unit;
        let [cx, cy] = layout.centre;
        let [_, half_height] = layout.field;
        // The limited flight path marker extends nine units below the ladder.
        let top = cy + half_height + 11.0 * u;
        let occupied = if self.target.is_some() {
            TARGET_ROW
        } else if self.path_unavailable {
            PATH_ROW
        } else {
            IDENTITY_ROW
        };
        for row in [TARGET_ROW, PATH_ROW, IDENTITY_ROW] {
            // Allow 1.5 units above the text. Ink spans -7 to +20 around the turn bar.
            let room = layout.height - (row + ROW_SIZE * 0.5 + 1.5) * u - top;
            if room >= 27.0 * 0.8 * u && row >= occupied {
                let scale = if room >= 27.0 * u { u } else { 0.8 * u };
                return ([cx, top + 7.0 * scale], scale);
            }
        }
        // Keep the lower-right position clear of warning text and the frame edge.
        let scale = u.min((cx - 92.0 * u) / 184.0);
        (
            [cx + 84.0 * u + 73.0 * scale, layout.height - 41.0 * u],
            scale,
        )
    }
}

pub(super) fn draw(
    data: &PanelData,
    context: &HudContext,
    mode: HudMode,
    footer: Footer,
    alerts: Option<&AlertOutput>,
    layout: &Layout,
    scene: &mut SceneWriter<'_>,
) -> Result<(), PanelDrawError> {
    scene.begin_layer(LayerId::Annunciation)?;
    let u = layout.unit;
    let [cx, _] = layout.centre;
    let bottom = layout.height - 12.0 * u;
    scene.fill_color(HUD_GREEN)?;
    if let Some(identity) = identity(context, mode) {
        scene.text(
            cx,
            layout.height - IDENTITY_ROW * u,
            layout.text(ROW_SIZE),
            Anchor::CENTER,
            identity,
        )?;
    }
    scene.text(
        cx,
        bottom,
        layout.text(10.0),
        Anchor::CENTER,
        "SIM / NOT FOR FLIGHT",
    )?;
    if context.approach.as_ref().is_some_and(|r| r.usable()) {
        scene.text(
            70.0 * u,
            18.0 * u,
            layout.text(15.0),
            Anchor::MIDDLE_LEFT,
            "APP",
        )?;
    }
    if context.profile == HudProfile::Screen {
        let weapon = match context.weapon {
            WeaponMode::Navigation => "NAV",
            WeaponMode::Gun => "GUN",
            WeaponMode::ShortRangeMissile => "SRM",
            WeaponMode::MediumRangeMissile => "MRM",
            WeaponMode::Rockets => "RKT",
            WeaponMode::GuidedBomb => "LGB",
            WeaponMode::DirectedEnergy => "DEW",
        };
        scene.text(
            14.0 * u,
            18.0 * u,
            layout.text(15.0),
            Anchor::MIDDLE_LEFT,
            weapon,
        )?;
    }
    flags(data, footer, mode, layout, scene)?;
    if let Some(alerts) = alerts {
        let origin = [layout.width - 170.0 * u, 86.0 * u];
        // The stack grows upward from its origin by up to four rows.
        draw_alert_stack_at(scene, alerts, origin, 17.0 * u, layout.text(12.0))?;
    }
    scene.end_layer(LayerId::Annunciation)?;
    Ok(())
}

/// The conformality label. A screen over its own synthetic world makes no HUD
/// claim to qualify; a combiner or camera video always carries one.
fn identity(context: &HudContext, mode: HudMode) -> Option<&'static str> {
    let video = context.projection.value.source == WorldSource::Video;
    match (context.profile, mode) {
        (HudProfile::Combiner, HudMode::Conformal) => Some("HUD-SIM"),
        // The outside view itself is synthetic vision; the label says so.
        (HudProfile::Screen, HudMode::Conformal) if !video => Some("SVS"),
        (HudProfile::Screen, HudMode::Conformal) => None,
        (HudProfile::Screen, HudMode::Repeater) if !video => Some("CAMERA INVALID"),
        (_, HudMode::Repeater) => Some("NON-CONFORMAL / NOT A HUD"),
    }
}

fn flags(
    data: &PanelData,
    footer: Footer,
    mode: HudMode,
    layout: &Layout,
    scene: &mut SceneWriter<'_>,
) -> Result<(), PanelDrawError> {
    let u = layout.unit;
    let [cx, cy] = layout.centre;
    let attitude = shown_status(data.roll_rad).worst(shown_status(data.pitch_rad));
    if mode == HudMode::Conformal && attitude != SignalStatus::Valid {
        scene.fill_color(status_color(layout, attitude))?;
        let text = fmt_label!(24, "ATT {}", status_label(attitude));
        scene.text(
            cx,
            cy - 40.0 * u,
            layout.text(18.0),
            Anchor::CENTER,
            text.as_str(),
        )?;
    }
    if data.presentation.unusual && attitude.shows_value() {
        unusual_attitude(data, mode == HudMode::Conformal, layout, scene)?;
    }
    scene.fill_color(layout.ink(safety::CAUTION_AMBER))?;
    if footer.path_unavailable {
        scene.text(
            cx,
            layout.height - PATH_ROW * u,
            layout.text(ROW_SIZE),
            Anchor::CENTER,
            "FPM UNAVAILABLE",
        )?;
    }
    if let Some(label) = footer.target {
        scene.text(
            cx,
            layout.height - TARGET_ROW * u,
            layout.text(ROW_SIZE),
            Anchor::CENTER,
            label,
        )?;
    }
    Ok(())
}

/// The unusual-attitude label, its sense, and the non-conformal ladder state.
fn unusual_attitude(
    data: &PanelData,
    compressed: bool,
    layout: &Layout,
    scene: &mut SceneWriter<'_>,
) -> Result<(), PanelDrawError> {
    let u = layout.unit;
    let [cx, _] = layout.centre;
    scene.fill_color(layout.ink(safety::CAUTION_AMBER))?;
    scene.text(
        cx,
        recovery::label_band(layout),
        layout.text(16.0),
        Anchor::CENTER,
        "UNUSUAL ATTITUDE",
    )?;
    let sense = if data.presentation.inverted {
        "INVERTED"
    } else if data.presentation.nose_high {
        "NOSE HIGH"
    } else if data.presentation.nose_low {
        "NOSE LOW"
    } else {
        "HIGH BANK"
    };
    scene.text(
        cx,
        recovery::label_band(layout) + 18.0 * u,
        layout.text(13.0),
        Anchor::CENTER,
        sense,
    )?;
    if compressed {
        scene.text(
            cx,
            recovery::label_band(layout) + 33.0 * u,
            layout.text(11.0),
            Anchor::CENTER,
            "ATT COMPRESSED",
        )?;
    }
    Ok(())
}
