//! Plate assembly and scene checks.

use super::*;
use indicate_instrument_scene::{MAX_SCENE_BYTES, validate_layers};

#[test]
fn every_plate_has_one_valid_scene() -> Result<(), SceneError> {
    let mut buf = [0; MAX_SCENE_BYTES];
    for instrument in INSTRUMENTS {
        let faces = instrument
            .plates
            .iter()
            .filter(|p| p.surface == Surface::Face);
        assert_eq!(faces.count(), 1);
        for p in instrument.plates {
            let mut scene = SceneWriter::new(&mut buf)?;
            p.write(&mut scene)?;
            let n = scene.finish();
            let encoded = buf.get(..n).unwrap_or_default();
            assert!(
                n > 16 && validate_layers(encoded).is_ok(),
                "{}",
                instrument.id
            );
        }
    }
    Ok(())
}

#[test]
fn independent_navigation_drives() {
    let has = |plates: &[Plate], drive| plates.iter().any(|p| p.drive == drive);
    assert!(has(navigation::HSI, Drive::CourseBar));
    assert!(has(navigation::HSI, Drive::GlideBugs));
    assert!(has(navigation::VOR_ILS, Drive::GlideFlag));
    assert!(has(navigation::VOR_LOC, Drive::NavFlag));
    assert!(!has(navigation::VOR_LOC, Drive::Glide));
}

#[test]
fn only_the_marker_lamps_give_light() {
    for instrument in INSTRUMENTS {
        for p in instrument.plates {
            let lamp = matches!(
                p.drive,
                Drive::OuterMarker | Drive::MiddleMarker | Drive::InnerMarker
            );
            assert_eq!(p.lit, lamp, "{}", instrument.id);
        }
    }
}
