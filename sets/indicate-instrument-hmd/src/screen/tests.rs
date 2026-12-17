use super::*;
use indicate_instrument_scene::{Cmd, SceneCmds, validate_layers};
use indicate_instrument_state::{AircraftState, FreshnessPolicy, Sig, resolve};

#[test]
fn camera_hysteresis_ignores_roll_and_fails_closed() {
    let mut view = ScreenView::default();
    let yaw = |deg: f32| Quat::from_euler(0.7, 0.0, deg.to_radians());
    assert_eq!(view.update(yaw(2.0)), ScreenView::Forward);
    assert_eq!(view.update(yaw(-4.0)), ScreenView::Glance);
    assert_eq!(view.update(yaw(2.0)), ScreenView::Glance);
    assert_eq!(view.update(yaw(0.0)), ScreenView::Forward);
    assert_eq!(
        view.update(Quat::from_euler(0.0, 0.25, 0.0)),
        ScreenView::Glance
    );
    assert_eq!(view.update(Quat::IDENTITY), ScreenView::Forward);
    assert_eq!(view.update(yaw(f32::NAN)), ScreenView::Glance);
}

#[test]
fn portrait_glance_fits_the_same_aircraft_reference_in_every_layer() {
    let data = resolve(&AircraftState::default(), &FreshnessPolicy::default());
    let mut storage = [0; 8192];
    let mut writer = SceneWriter::new(&mut storage).expect("buffer");
    let frame = DesignFrame {
        width: 600.0,
        height: 800.0,
    };
    draw_screen_glance(&data, None, frame, &mut writer).expect("draw");
    let n = writer.finish();
    validate_layers(&storage[..n]).expect("isolated layers");
    let mut origins = 0usize;
    let mut found = false;
    for cmd in SceneCmds::new(&storage[..n]).expect("scene") {
        match cmd.expect("command") {
            Cmd::Translate { x: 0.0, y: 250.0 } => origins = origins.wrapping_add(1),
            Cmd::Text {
                x: 300.0,
                size: 6.0,
                text: "AIRCRAFT ATTITUDE",
                ..
            } => found = true,
            _ => {}
        }
    }
    assert_eq!(origins, 3);
    assert!(found);
}

#[test]
fn projected_glance_draws_horizon_compass_when_looking_off_nose() {
    let mut data = resolve(&AircraftState::default(), &FreshnessPolicy::default());
    data.heading.value_rad = Sig::valid(0.0);
    data.heading.reference = HeadingReference::True;
    let mut storage = [0; 16_384];
    let mut writer = SceneWriter::new(&mut storage).expect("buffer");
    let frame = DesignFrame {
        width: 1200.0,
        height: 800.0,
    };
    let projection = ScreenProjection {
        body_from_view: Quat::from_euler(0.0, 0.0, 90.0_f32.to_radians()),
        vertical_fov_rad: 52.0_f32.to_radians(),
    };
    draw_screen_glance_projected(&data, projection, None, frame, &mut writer).expect("draw");
    let n = writer.finish();
    let report = validate_layers(&storage[..n]).expect("isolated layers");
    assert!(report.contains(LayerId::Attitude));

    let line_count = SceneCmds::new(&storage[..n])
        .expect("scene")
        .filter(|cmd| matches!(cmd.as_ref().ok(), Some(Cmd::Line { .. })))
        .count();
    assert!(line_count >= 10, "expected compass strokes during glance");
}

#[test]
fn projected_glance_omits_compass_layer_without_true_world_heading() {
    let data = resolve(&AircraftState::default(), &FreshnessPolicy::default());
    let mut storage = [0; 8192];
    let mut writer = SceneWriter::new(&mut storage).expect("buffer");
    let frame = DesignFrame {
        width: 1200.0,
        height: 800.0,
    };
    let projection = ScreenProjection {
        body_from_view: Quat::from_euler(0.0, 0.0, 45.0_f32.to_radians()),
        vertical_fov_rad: 52.0_f32.to_radians(),
    };
    draw_screen_glance_projected(&data, projection, None, frame, &mut writer).expect("draw");
    let n = writer.finish();
    let report = validate_layers(&storage[..n]).expect("isolated layers");
    assert!(!report.contains(LayerId::Attitude));
}
