//! Exercise the same dynamics contract through the public display entry points.
#![allow(clippy::expect_used)]

use indicate_instrument_hmd::{
    DisplayContext, DisplayRole, HMD_FRAME, ScreenProjection, ViewRegion, draw_hwd,
    draw_screen_glance, draw_screen_glance_projected,
};
use indicate_instrument_hud::{
    HUD_SCREEN_DESCRIPTOR, HudContext, HudProfile, HudProjection, WorldSource, draw_hud,
};
use indicate_instrument_registry::{DesignFrame, RenderSpace, states};
use indicate_instrument_scene::{
    Cmd, LayerId, MAX_SCENE_BYTES, PaintMode, SceneCmds, SceneWriter, validate_layers,
};
use indicate_instrument_state::{
    AircraftState, FreshnessPolicy, PanelData, Quat, Sig, SignalStatus, TurnBasis, resolve,
};

#[derive(Clone, Copy, Debug)]
enum View {
    Hud(HudProfile, bool),
    Glance(bool),
    Hwd(bool),
}

const VIEWS: [View; 7] = [
    View::Hud(HudProfile::Screen, true),
    View::Hud(HudProfile::Combiner, true),
    View::Hud(HudProfile::Combiner, false),
    View::Glance(true),
    View::Glance(false),
    View::Hwd(true),
    View::Hwd(false),
];

fn flight(rate: f32, slip: Option<f32>) -> AircraftState {
    let mut state = states::typical();
    state.valid.turn = true;
    state.valid.slip = slip.is_some();
    state.attitude.data.as_mut().expect("attitude").quat = Quat::from_euler(0.2, 0.03, 0.17);
    state.heading.data.as_mut().expect("heading").heading_rad = 0.17;
    let dynamics = state.dynamics.data.as_mut().expect("dynamics");
    dynamics.turn.as_mut().expect("turn").rate_rps = rate.to_radians();
    dynamics.lateral_mps2 = slip;
    state
}

fn resolved(rate: f32, slip: f32) -> PanelData {
    resolve(&flight(rate, Some(slip)), &FreshnessPolicy::default())
}

fn scene(
    view: View,
    frame: DesignFrame,
    data: &PanelData,
    yaw: f32,
    ctx: DisplayContext,
) -> Vec<u8> {
    let mut bytes = vec![0; MAX_SCENE_BYTES];
    let mut writer = SceneWriter::new(&mut bytes).expect("buffer");
    let body_from_view = Quat::from_euler(0.0, 0.0, yaw);
    let vertical_fov_rad = 0.9;
    match view {
        View::Hud(profile, calibrated) => {
            let mut projection = Sig::valid(HudProjection {
                vertical_fov_rad,
                body_from_view,
                source: WorldSource::Synthetic,
            });
            if !calibrated {
                projection.status = SignalStatus::Missing;
            }
            let hud = HudContext {
                profile,
                projection,
                ..HudContext::default()
            };
            draw_hud(data, &hud, None, frame, &mut writer)
        }
        View::Glance(true) => draw_screen_glance_projected(
            data,
            ScreenProjection {
                body_from_view,
                vertical_fov_rad,
            },
            None,
            frame,
            &mut writer,
        ),
        View::Glance(false) => draw_screen_glance(data, None, frame, &mut writer),
        View::Hwd(compact) => draw_hwd(data, ctx, compact, None, &mut writer),
    }
    .expect("draw");
    let len = writer.finish();
    bytes.truncate(len);
    validate_layers(&bytes).expect("isolated layers");
    bytes
}

#[derive(Debug, Default, PartialEq)]
struct Ink {
    lines: Vec<[f32; 4]>,
    bars: Vec<[f32; 4]>,
    balls: Vec<[f32; 3]>,
    labels: Vec<String>,
}

fn ink(view: View, frame: DesignFrame, bytes: &[u8]) -> Ink {
    let mut result = Ink::default();
    let mut tapes = false;
    let fit = (frame.width / HMD_FRAME.width).min(frame.height / HMD_FRAME.height);
    let unit = (frame.width.min(frame.height) / 600.0).clamp(0.8, 2.4);
    let inside = |y: f32| match view {
        View::Hud(..) => y > frame.height * 0.86 + 9.0 * unit,
        _ => (115.0..160.0).contains(&(y / fit)),
    };
    for cmd in SceneCmds::new(bytes).expect("scene") {
        let cmd = cmd.expect("command");
        if let Cmd::Text { text, .. } = cmd {
            assert!(!matches!(text, "SLIP" | "TRN"), "optional cue flag");
            if matches!(text, "HDG" | "TRK") {
                assert!(tapes, "basis outside fixed tapes");
            }
        }
        match cmd {
            Cmd::BeginLayer { layer } => tapes = layer == LayerId::Tapes,
            Cmd::Text { text, x, y, .. }
                if tapes && inside(y) && (matches!(view, View::Hud(..)) || x / fit > 450.0) =>
            {
                result.labels.push(text.into())
            }
            Cmd::Line { x1, y1, x2, y2 } if tapes && inside(y1) => {
                result.lines.push([x1, y1, x2, y2]);
            }
            Cmd::Rect {
                mode: PaintMode::Fill,
                x,
                y,
                w,
                h,
            } if tapes && inside(y) => {
                result.bars.push([x, y, w, h]);
            }
            Cmd::Circle {
                mode: PaintMode::Fill,
                cx,
                cy,
                r,
            } if tapes && inside(cy) => {
                result.balls.push([cx, cy, r]);
            }
            _ => {}
        }
    }
    result
}

fn draw(view: View, data: &PanelData) -> Ink {
    ink(
        view,
        HMD_FRAME,
        &scene(view, HMD_FRAME, data, 0.0, DisplayContext::default()),
    )
}

fn check(view: View, ink: &Ink, turn: Option<(&str, f32)>, ball: Option<f32>) {
    let count = usize::from(turn.is_some()) * 3 + usize::from(ball.is_some()) * 2;
    assert_eq!(
        ink.lines.len(),
        count,
        "{view:?} scale and bracket strokes: {ink:?}"
    );
    assert_eq!(
        ink.labels,
        turn.map(|(label, _)| label).into_iter().collect::<Vec<_>>()
    );
    assert_eq!(ink.bars.len(), usize::from(turn.is_some()));
    assert_eq!(ink.balls.len(), usize::from(ball.is_some()));
    let (cx, y, scale) = match view {
        View::Hud(..) => (600.0, 532.6, 0.8),
        View::Hwd(false) => (600.0, 130.0, 1.25),
        _ => (600.0, 130.0, 1.0),
    };
    let line = |x: f32, dy: f32, half: f32| {
        let x = cx + x * scale;
        assert!(
            ink.lines
                .contains(&[x, y + (dy - half) * scale, x, y + (dy + half) * scale]),
            "{ink:?}"
        );
    };
    if let Some((_, length)) = turn {
        line(-62.0, 0.0, 6.0);
        line(62.0, 0.0, 6.0);
        line(0.0, 0.0, 4.0);
        let [x, top, width, height] = ink.bars[0];
        assert!((x - cx - length.min(0.0) * scale).abs() < 0.001);
        assert!((width - length.abs() * scale).abs() < 0.001);
        assert_eq!([top, height], [y - 3.0 * scale, 6.0 * scale]);
    }
    if let Some(offset) = ball {
        line(-7.0, 14.0, 5.0);
        line(7.0, 14.0, 5.0);
        assert_eq!(
            ink.balls[0],
            [cx + offset * scale, y + 14.0 * scale, 4.0 * scale]
        );
    }
}

#[test]
fn signed_ticks_zero_limits_and_declared_basis() {
    for view in VIEWS {
        for (rate, force, length, offset) in [
            (3.0, 2.0, 62.0, -14.0),
            (-3.0, -2.0, -62.0, 14.0),
            (1.5, -1.0, 31.0, 7.0),
            (0.0, 0.0, 0.0, 0.0),
            (20.0, 9.0, 73.0, -21.0),
            (-20.0, -9.0, -73.0, 21.0),
        ] {
            let data = resolved(rate, force);
            check(
                view,
                &draw(view, &data),
                Some(("HDG", length)),
                Some(offset),
            );
            assert_eq!(data.turn.rate_rps.value, rate.to_radians());
            assert_eq!(data.slip_lat_mps2.value, force);
        }
        let mut data = resolved(3.0, 0.0);
        data.turn.basis = TurnBasis::TrackRate;
        check(view, &draw(view, &data), Some(("TRK", 62.0)), Some(0.0));
    }
}

const BAD: [SignalStatus; 4] = [
    SignalStatus::Missing,
    SignalStatus::Stale,
    SignalStatus::Failed,
    SignalStatus::Degraded,
];

fn after_good(view: View, data: &PanelData, turn: bool, ball: bool) {
    let rate = ("HDG", 62.0);
    check(
        view,
        &draw(view, &resolved(3.0, 2.0)),
        Some(rate),
        Some(-14.0),
    );
    check(
        view,
        &draw(view, data),
        turn.then_some(rate),
        ball.then_some(-14.0),
    );
}

#[test]
fn each_signal_withdraws_independently_after_good_data() {
    for view in VIEWS {
        let good = resolved(3.0, 2.0);
        for status in BAD {
            let mut data = good;
            data.turn.rate_rps.status = status;
            after_good(view, &data, false, true);
            let mut data = good;
            data.slip_lat_mps2.status = status;
            after_good(view, &data, true, false);
        }
        let mut data = good;
        data.turn.basis = TurnBasis::from_u8(99);
        after_good(view, &data, false, true);
        let mut data = good;
        data.turn.rate_rps.value = f32::INFINITY;
        after_good(view, &data, false, true);
        let mut data = good;
        data.slip_lat_mps2.value = f32::NAN;
        after_good(view, &data, true, false);
    }
}

#[test]
fn no_substitution_for_absent_or_expired_samples() {
    for view in VIEWS {
        let policy = FreshnessPolicy::default();
        let mut state = flight(3.0, None);
        let data = resolve(&state, &policy);
        assert!(data.require_dynamics_cue);
        after_good(view, &data, true, false);
        state.dynamics.data = None;
        let data = resolve(&state, &policy);
        assert_eq!(data.yaw_rate_rps.status, SignalStatus::Valid);
        assert_eq!(data.true_track_rad().status, SignalStatus::Valid);
        after_good(view, &data, false, false);
        let mut state = flight(3.0, Some(2.0));
        state.dynamics.age_ms = Some(policy.stale_after_ms());
        after_good(view, &resolve(&state, &policy), false, false);
    }
}

#[test]
fn impossible_attitude_angles_withdraw_both_even_with_valid_status() {
    for view in VIEWS {
        let mut data = resolved(3.0, 2.0);
        data.pitch_rad.value = 2.0;
        after_good(view, &data, false, false);
        let mut data = resolved(3.0, 2.0);
        data.roll_rad.value = -4.0;
        after_good(view, &data, false, false);
    }
}

#[test]
fn invalid_attitude_recovery_and_blanking_remove_both() {
    for view in VIEWS {
        for status in BAD {
            let mut data = resolved(3.0, 2.0);
            data.roll_rad.status = status;
            after_good(view, &data, false, false);
            let mut data = resolved(3.0, 2.0);
            data.pitch_rad.status = status;
            after_good(view, &data, false, false);
        }
        let mut data = resolved(3.0, 2.0);
        data.pitch_rad.value = f32::NAN;
        after_good(view, &data, false, false);
        let mut data = resolved(3.0, 2.0);
        data.presentation.unusual = true;
        after_good(view, &data, false, false);
        if let View::Hwd(_) = view {
            let ctx = DisplayContext {
                role: DisplayRole::Supplemental,
                region: ViewRegion::Hud,
                alternate_flight_display: Sig::valid(true),
                ..DisplayContext::default()
            };
            let data = resolved(3.0, 2.0);
            check(view, &draw(view, &data), Some(("HDG", 62.0)), Some(-14.0));
            let blank = scene(view, HMD_FRAME, &data, 0.0, ctx);
            check(view, &ink(view, HMD_FRAME, &blank), None, None);
        }
    }
}

#[test]
fn fixed_band_clears_the_field_and_status_in_each_frame() -> Result<(), &'static str> {
    let RenderSpace::Planar2D {
        canonical_frames, ..
    } = HUD_SCREEN_DESCRIPTOR.space
    else {
        return Err("HUD needs planar frames");
    };
    let data = resolved(9.0, 5.0);
    let extra = [
        (600.0, 800.0),
        (1200.0, 800.0),
        (720.0, 1600.0),
        (936.0, 390.0),
    ];
    let extra = extra.map(|(width, height)| DesignFrame { width, height });
    for frame in canonical_frames.iter().copied().chain(extra) {
        for view in VIEWS {
            if matches!(view, View::Hwd(_)) {
                continue;
            }
            let at = |yaw| {
                ink(
                    view,
                    frame,
                    &scene(view, frame, &data, yaw, DisplayContext::default()),
                )
            };
            let fixed = at(0.0);
            assert_eq!(fixed, at(0.8));
            assert_eq!(fixed.lines.len(), 5, "{view:?} {frame:?}");
            let [x, y, w, _] = fixed.bars[0];
            let [bx, by, r] = fixed.balls[0];
            let unit = (frame.width.min(frame.height) / 600.0).clamp(0.8, 2.4);
            if matches!(view, View::Hud(..)) {
                // The limited marker extends nine units below the conformal field.
                assert!(y - r > frame.height * 0.86 + 9.0 * unit);
                assert_eq!(x, frame.width * 0.5, "{frame:?} bank axis");
                assert!((0.8 * unit..=unit).contains(&(r / 4.0)));
                assert!(by + 1.5 * r < frame.height - 32.5 * unit);
                assert!(bx < x && x + w + 36.0 * unit < frame.width);
            } else {
                let fit = (frame.width / 1200.0).min(frame.height / 600.0);
                assert!(y > 120.0 * fit && by + 2.0 * r < 160.0 * fit);
                assert!(x - w > 450.0 * fit && x + w + 36.0 * fit < 840.0 * fit);
            }
        }
    }
    Ok(())
}

fn warning_scene(frame: DesignFrame, fpm: bool, target: bool) -> Vec<u8> {
    let mut data = resolved(3.0, 2.0);
    let mut context = HudContext {
        profile: HudProfile::Screen,
        projection: Sig::valid(HudProjection {
            vertical_fov_rad: 0.9,
            body_from_view: Quat::IDENTITY,
            source: WorldSource::Synthetic,
        }),
        ..HudContext::default()
    };
    if fpm {
        data.gs_kt = Sig::missing();
    }
    if target {
        data.heading.value_rad = Sig::missing();
        context
            .targets
            .push(indicate_instrument_hud::Contact {
                relative_position_m: [100.0, 0.0, 0.0],
                status: SignalStatus::Valid,
                ..Default::default()
            })
            .expect("one contact");
    }
    let mut storage = vec![0; MAX_SCENE_BYTES];
    let mut writer = SceneWriter::new(&mut storage).expect("buffer");
    draw_hud(&data, &context, None, frame, &mut writer).expect("HUD");
    let n = writer.finish();
    storage.truncate(n);
    storage
}

#[test]
fn only_conflicting_warnings_displace_the_centered_cues() {
    for (width, height, room) in [
        (390.0, 390.0, 0),
        (844.0, 390.0, 0),
        (390.0, 844.0, 2),
        (1024.0, 768.0, 1),
        (1280.0, 720.0, 1),
        (2560.0, 1600.0, 1),
        (1440.0, 810.0, 1),
    ] {
        let frame = DesignFrame { width, height };
        let view = View::Hud(HudProfile::Screen, true);
        let quiet = ink(view, frame, &warning_scene(frame, false, false));
        let unit = (width.min(height) / 600.0).clamp(0.8, 2.4);
        for (fpm, target, rows) in [(true, false, 1), (false, true, 2), (true, true, 2)] {
            let bytes = warning_scene(frame, fpm, target);
            let cues = ink(view, frame, &bytes);
            let [x, _, _, _] = cues.bars[0];
            let [bx, by, r] = cues.balls[0];
            let mut warnings = 0_usize;
            for cmd in SceneCmds::new(&bytes).expect("scene") {
                if let Cmd::Text {
                    text: "FPM UNAVAILABLE" | "TGT NO TRUE HDG",
                    y,
                    size,
                    ..
                } = cmd.expect("command")
                {
                    warnings = warnings.wrapping_add(1);
                    assert!(
                        by + 1.5 * r < y - size * 0.5
                            || x - 73.0 * unit > width * 0.5 + 71.0 * unit
                    );
                }
            }
            assert_eq!(warnings, usize::from(fpm) + usize::from(target));
            if rows <= room {
                assert_eq!(x, width * 0.5, "{frame:?} unnecessary move");
                assert_eq!(cues, quiet);
            } else {
                let scale = unit.min((width * 0.5 - 92.0 * unit) / 184.0);
                assert_eq!(x, width * 0.5 + 84.0 * unit + 73.0 * scale);
                assert!(bx - r > width * 0.5 + 118.0 * unit);
            }
        }
    }
}
