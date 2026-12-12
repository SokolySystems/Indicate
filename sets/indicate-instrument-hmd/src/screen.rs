//! Flat screens use a compact aircraft reference when the camera leaves the nose.
use crate::{DetailLevel, DisplayContext, HMD_FRAME};
use indicate_alerts::AlertOutput;
use indicate_frames::{Quat, ROTATION_NORM_TOLERANCE};
use indicate_instrument_descriptor::{DesignFrame, PanelDrawError};
use indicate_instrument_scene::SceneWriter;
use indicate_instrument_state::PanelData;

/// Time to hold a temporary view after touch release, in milliseconds.
pub const GLANCE_HOLD_MS: u32 = 3000;

/// Persistent layout choice for one flat viewport.
/// Spatial displays use [`crate::use_compact`] with measured head alignment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ScreenView {
    /// The host draws the forward HUD.
    #[default]
    Forward,
    /// The host draws [`draw_screen_glance`] without world cues.
    Glance,
}

impl ScreenView {
    /// Selects the layout from the camera rotation relative to the aircraft.
    /// Separate thresholds reject jitter around the centered camera.
    pub fn update(&mut self, body_from_view: Quat) -> Self {
        let degrees: f32 = match self {
            Self::Forward => 3.0,
            Self::Glance => 1.0,
        };
        let forward = body_from_view
            .renormalized(ROTATION_NORM_TOLERANCE)
            .is_ok_and(|q| {
                let [alignment, ..] = q.rotate([1.0, 0.0, 0.0]);
                alignment >= f64::from(libm::cosf(degrees.to_radians()))
            });
        *self = if forward { Self::Forward } else { Self::Glance };
        *self
    }
}

/// Draws the compact aircraft instruments in a centered, undistorted screen frame.
/// The host supplies a fresh writer and retains camera control.
pub fn draw_screen_glance(
    data: &PanelData,
    alerts: Option<&AlertOutput>,
    frame: DesignFrame,
    scene: &mut SceneWriter<'_>,
) -> Result<(), PanelDrawError> {
    scene.fit(
        [HMD_FRAME.width, HMD_FRAME.height],
        [frame.width, frame.height],
    )?;
    let context = DisplayContext {
        detail: DetailLevel::Reduced,
        ..DisplayContext::default()
    };
    crate::panel::draw_overlay(data, context, true, alerts, scene, "GLANCE")
}

#[cfg(test)]
mod tests;
