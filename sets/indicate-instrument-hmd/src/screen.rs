//! Flat screens use a compact aircraft reference when the camera leaves the nose.
use crate::{DetailLevel, DisplayContext, HMD_FRAME, panel::live};
use indicate_alerts::AlertOutput;
use indicate_frames::{Quat, ROTATION_NORM_TOLERANCE};
use indicate_instrument_descriptor::{DesignFrame, PanelDrawError};
use indicate_instrument_scene::{LayerId, Rgba8, SceneWriter};
use indicate_instrument_state::{HeadingReference, PanelData};

/// Time to hold a temporary view after touch release, in milliseconds.
pub const GLANCE_HOLD_MS: u32 = 3000;

/// View pose and vertical field of view used to project conformal horizon azimuth cues during glance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenProjection {
    /// Camera rotation relative to the aircraft body axes (`FRD`).
    pub body_from_view: Quat,
    /// Vertical field of view of the host camera in radians.
    pub vertical_fov_rad: f32,
}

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
    draw_screen_glance_inner(data, None, alerts, frame, scene)
}

/// Draws compact glance instruments with a world-aligned horizon compass projected through `projection`.
/// Reuses the conformal `angular::compass_directions` scene without duplicating compass geometry.
pub fn draw_screen_glance_projected(
    data: &PanelData,
    projection: ScreenProjection,
    alerts: Option<&AlertOutput>,
    frame: DesignFrame,
    scene: &mut SceneWriter<'_>,
) -> Result<(), PanelDrawError> {
    draw_screen_glance_inner(data, Some(projection), alerts, frame, scene)
}

fn draw_screen_glance_inner(
    data: &PanelData,
    projection: Option<ScreenProjection>,
    alerts: Option<&AlertOutput>,
    frame: DesignFrame,
    scene: &mut SceneWriter<'_>,
) -> Result<(), PanelDrawError> {
    scene.fit(
        [HMD_FRAME.width, HMD_FRAME.height],
        [frame.width, frame.height],
    )?;
    if let Some(proj) = projection {
        draw_horizon_compass(data, proj, frame, scene)?;
    }
    let context = DisplayContext {
        detail: DetailLevel::Reduced,
        ..DisplayContext::default()
    };
    crate::panel::draw_overlay(data, context, true, alerts, scene, "GLANCE")
}

fn draw_horizon_compass(
    data: &PanelData,
    projection: ScreenProjection,
    frame: DesignFrame,
    scene: &mut SceneWriter<'_>,
) -> Result<(), PanelDrawError> {
    let Some(view_from_ned) = resolve_view_from_ned(data, projection.body_from_view) else {
        return Ok(());
    };
    let fov = projection.vertical_fov_rad;
    if !fov.is_finite()
        || fov < 5.0_f32.to_radians()
        || fov > 120.0_f32.to_radians()
        || !frame.width.is_finite()
        || !frame.height.is_finite()
        || frame.width <= 0.0
        || frame.height <= 0.0
    {
        return Ok(());
    }
    let fit_scale = (frame.width / HMD_FRAME.width).min(frame.height / HMD_FRAME.height);
    if !fit_scale.is_finite() || fit_scale <= 0.0 {
        return Ok(());
    }
    let clip = [
        (HMD_FRAME.width - frame.width / fit_scale) * 0.5,
        (HMD_FRAME.height - frame.height / fit_scale) * 0.5,
        frame.width / fit_scale,
        frame.height / fit_scale,
    ];
    let focal = (frame.height * 0.5 / libm::tanf(fov * 0.5)) / fit_scale;
    if !focal.is_finite() || focal <= 0.0 {
        return Ok(());
    }
    emit_compass_layer(data, view_from_ned, clip, focal, fit_scale, scene)
}

fn emit_compass_layer(
    data: &PanelData,
    view_from_ned: Quat,
    [clip_x, clip_y, clip_w, clip_h]: [f32; 4],
    focal: f32,
    fit_scale: f32,
    scene: &mut SceneWriter<'_>,
) -> Result<(), PanelDrawError> {
    const HALO: Rgba8 = Rgba8::rgba(0, 10, 6, 150);
    const HUD_GREEN: Rgba8 = Rgba8::rgba(90, 255, 130, 255);
    let angular_scene = crate::angular::compass_directions(data);
    let len = (angular_scene.length as usize).min(angular_scene.strokes.len());
    let Some(strokes) = angular_scene.strokes.get(..len) else {
        return Ok(());
    };
    let mut segments = [[0.0_f32; 4]; 512];
    let mut seg_count = 0usize;
    for stroke in strokes {
        if let Some(coords) = project_stroke(
            stroke.a,
            stroke.b,
            view_from_ned,
            HMD_FRAME.width * 0.5,
            HMD_FRAME.height * 0.5,
            focal,
            clip_x,
            clip_y,
            clip_w,
            clip_h,
            fit_scale,
        ) && let Some(slot) = segments.get_mut(seg_count)
        {
            *slot = coords;
            seg_count = seg_count.wrapping_add(1);
        }
    }
    let Some(visible) = segments.get(..seg_count).filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    scene.begin_layer(LayerId::Attitude)?;
    scene.clip_rect(clip_x, clip_y, clip_w, clip_h)?;
    scene.stroke(HALO, 3.4 / fit_scale)?;
    for &[x1, y1, x2, y2] in visible {
        scene.line(x1, y1, x2, y2)?;
    }
    scene.stroke(HUD_GREEN, 1.6 / fit_scale)?;
    for &[x1, y1, x2, y2] in visible {
        scene.line(x1, y1, x2, y2)?;
    }
    scene.end_layer(LayerId::Attitude)?;
    Ok(())
}

fn resolve_view_from_ned(data: &PanelData, body_from_view: Quat) -> Option<Quat> {
    let body_from_view = body_from_view.renormalized(ROTATION_NORM_TOLERANCE).ok()?;
    let track = data.true_track_rad();
    let true_heading = live(data.heading.value_rad)
        && matches!(
            data.heading.reference,
            HeadingReference::True | HeadingReference::SimLocalTrue
        );
    let has_attitude = live(data.roll_rad) && live(data.pitch_rad);
    let ned_from_body = if true_heading && has_attitude {
        Quat::from_euler(
            data.roll_rad.value,
            data.pitch_rad.value,
            data.heading.value_rad.value,
        )
    } else if true_heading {
        Quat::from_euler(0.0, 0.0, data.heading.value_rad.value)
    } else if live(track) {
        Quat::from_euler(0.0, 0.0, track.value)
    } else {
        return None;
    };
    let ned_from_view = ned_from_body
        .compose(body_from_view)
        .renormalized(ROTATION_NORM_TOLERANCE)
        .ok()?;
    Some(ned_from_view.inverse())
}

#[allow(clippy::too_many_arguments)]
fn project_stroke(
    enu_a: [f32; 3],
    enu_b: [f32; 3],
    view_from_ned: Quat,
    cx: f32,
    cy: f32,
    focal: f32,
    clip_x: f32,
    clip_y: f32,
    clip_w: f32,
    clip_h: f32,
    fit_scale: f32,
) -> Option<[f32; 4]> {
    const MIN_FORWARD: f64 = 0.12;
    const MAX_COORD: f32 = 16_384.0;
    const MARGIN_PX: f32 = 64.0;
    let margin = MARGIN_PX / fit_scale;
    let ned_a = [
        f64::from(enu_a[1]),
        f64::from(enu_a[0]),
        -f64::from(enu_a[2]),
    ];
    let ned_b = [
        f64::from(enu_b[1]),
        f64::from(enu_b[0]),
        -f64::from(enu_b[2]),
    ];
    let mut va = view_from_ned.rotate(ned_a);
    let mut vb = view_from_ned.rotate(ned_b);
    if !va.iter().chain(vb.iter()).all(|v| v.is_finite()) {
        return None;
    }
    if va[0] < MIN_FORWARD && vb[0] < MIN_FORWARD {
        return None;
    }
    if va[0] < MIN_FORWARD {
        let t = (MIN_FORWARD - va[0]) / (vb[0] - va[0]);
        va = [
            MIN_FORWARD,
            va[1] + (vb[1] - va[1]) * t,
            va[2] + (vb[2] - va[2]) * t,
        ];
    } else if vb[0] < MIN_FORWARD {
        let t = (MIN_FORWARD - vb[0]) / (va[0] - vb[0]);
        vb = [
            MIN_FORWARD,
            vb[1] + (va[1] - vb[1]) * t,
            vb[2] + (va[2] - vb[2]) * t,
        ];
    }
    let x1 = cx + focal * (va[1] / va[0]) as f32;
    let y1 = cy + focal * (va[2] / va[0]) as f32;
    let x2 = cx + focal * (vb[1] / vb[0]) as f32;
    let y2 = cy + focal * (vb[2] / vb[0]) as f32;
    let coords = [x1, y1, x2, y2];
    if !coords
        .iter()
        .all(|v| v.is_finite() && (v * fit_scale).abs() <= MAX_COORD)
    {
        return None;
    }
    let out_left = x1 < clip_x - margin && x2 < clip_x - margin;
    let out_right = x1 > clip_x + clip_w + margin && x2 > clip_x + clip_w + margin;
    let out_top = y1 < clip_y - margin && y2 < clip_y - margin;
    let out_bottom = y1 > clip_y + clip_h + margin && y2 > clip_y + clip_h + margin;
    if out_left || out_right || out_top || out_bottom {
        return None;
    }
    Some(coords)
}

#[cfg(test)]
mod tests;
