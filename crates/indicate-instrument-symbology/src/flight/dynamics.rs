//! Turn rate and slip share one geometry in the fixed instrument layer.

use crate::{palette, status_paint};
use indicate_instrument_scene::{Anchor, PaintMode, Rgba8, SceneError, SceneWriter};
use indicate_instrument_state::{PanelData, Sig, SignalStatus, TurnBasis, units::RAD_TO_DEG};

/// The primary flight display retains its scales and flags required inputs.
pub fn draw_panel(
    scene: &mut SceneWriter<'_>,
    data: &PanelData,
    center: [f32; 2],
) -> Result<(), SceneError> {
    let [x, y] = center;
    let scale = Scale {
        center,
        unit: 1.0,
        ink: palette::WHITE,
    };
    scale.ticks(scene)?;
    if data.turn.rate_rps.status.shows_value() {
        scale.bar(scene, data, palette::MAGENTA, 70.0)?;
    } else if data.require_dynamics_cue {
        status_paint::draw_flag(scene, x, y - 12.0, "TRN")?;
    }
    scale.brackets(scene)?;
    if data.slip_lat_mps2.status.shows_value() {
        scale.ball(scene, data.slip_lat_mps2.value)?;
    } else if data.require_dynamics_cue {
        status_paint::draw_flag(scene, x + 30.0, y + 14.0, "SLIP")?;
    }
    Ok(())
}

/// Draws each optional cue only with fresh data and valid attitude.
/// The center marks zero turn rate. One unit scales all lengths equally.
pub fn draw_overlay(
    scene: &mut SceneWriter<'_>,
    data: &PanelData,
    center: [f32; 2],
    unit: f32,
    ink: Rgba8,
) -> Result<(), SceneError> {
    let live = |s: Sig<f32>| s.status == SignalStatus::Valid && s.value.is_finite();
    if data.presentation.unusual
        || !live(data.roll_rad)
        || !live(data.pitch_rad)
        || data.roll_rad.value.abs() > core::f32::consts::PI
        || data.pitch_rad.value.abs() > core::f32::consts::FRAC_PI_2
    {
        return Ok(());
    }
    let scale = Scale { center, unit, ink };
    if live(data.turn.rate_rps)
        && matches!(
            data.turn.basis,
            TurnBasis::HeadingRate | TurnBasis::TrackRate
        )
    {
        scale.ticks(scene)?;
        // Leave a gap after a saturated right turn.
        scale.bar(scene, data, ink, 79.0)?;
    }
    if live(data.slip_lat_mps2) {
        scale.brackets(scene)?;
        scale.ball(scene, data.slip_lat_mps2.value)?;
    }
    Ok(())
}

struct Scale {
    center: [f32; 2],
    unit: f32,
    ink: Rgba8,
}

impl Scale {
    fn ticks(&self, scene: &mut SceneWriter<'_>) -> Result<(), SceneError> {
        let [x, y] = self.center;
        let u = self.unit;
        scene.stroke(self.ink, 2.0 * u)?;
        for tick in [x - 62.0 * u, x + 62.0 * u] {
            scene.line(tick, y - 6.0 * u, tick, y + 6.0 * u)?;
        }
        scene.line(x, y - 4.0 * u, x, y + 4.0 * u)
    }

    fn bar(
        &self,
        scene: &mut SceneWriter<'_>,
        data: &PanelData,
        color: Rgba8,
        label_offset: f32,
    ) -> Result<(), SceneError> {
        let [x, y] = self.center;
        let u = self.unit;
        // A standard turn of 3 degrees per second reaches the tick on its side.
        let dps = data.turn.rate_rps.value * RAD_TO_DEG;
        let len = (dps / 3.0 * 62.0).clamp(-73.0, 73.0) * u;
        let (left, width) = if len >= 0.0 {
            (x, len)
        } else {
            (x + len, -len)
        };
        scene.fill_color(color)?;
        scene.rect(PaintMode::Fill, left, y - 3.0 * u, width, 6.0 * u)?;
        scene.fill_color(self.ink)?;
        scene.text(
            x + label_offset * u,
            y + 4.0 * u,
            10.0 * u,
            Anchor::BASELINE_LEFT,
            data.turn.basis.label(),
        )
    }

    fn brackets(&self, scene: &mut SceneWriter<'_>) -> Result<(), SceneError> {
        let [x, y] = self.center;
        let u = self.unit;
        scene.stroke(self.ink, 1.5 * u)?;
        for edge in [x - 7.0 * u, x + 7.0 * u] {
            scene.line(edge, y + 9.0 * u, edge, y + 19.0 * u)?;
        }
        Ok(())
    }

    fn ball(&self, scene: &mut SceneWriter<'_>, lateral_mps2: f32) -> Result<(), SceneError> {
        let [x, y] = self.center;
        let u = self.unit;
        // The ball moves against the lateral force by one bracket width per 2 m/s².
        let dx = (-lateral_mps2 / 2.0 * 14.0).clamp(-21.0, 21.0);
        scene.fill_color(self.ink)?;
        scene.circle(PaintMode::Fill, x + dx * u, y + 14.0 * u, 4.0 * u)
    }
}
