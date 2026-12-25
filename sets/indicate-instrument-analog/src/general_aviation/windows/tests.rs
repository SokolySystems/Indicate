//! Window layouts.

use super::*;

fn dme_at(nm: f32, knots: f32) -> Window {
    dme(Some(Distance { nm, knots }))
}

#[test]
fn a_nav_window_shows_frequency_station_and_course() {
    let khz = NavTuning::Khz(108_700);
    assert_eq!(nav(true, khz, *b"ILSQ", 219), *b">108.70 ILSQ 219");
    let quiet = nav(false, NavTuning::Khz(111_450), [0; 4], 0);
    assert_eq!(quiet, *b" 111.45 ---- 000");
    let label = NavTuning::Label(*b"SIM RW");
    assert_eq!(nav(false, label, *b"22L\0", 7), *b" SIM RW 22L  007");
}

#[test]
fn an_adf_window_shows_whole_kilohertz() {
    assert_eq!(adf(true, 344, *b"AW\0\0"), *b"> 344   AW   ADF");
    assert_eq!(adf(false, 1_799, [0; 4]), *b" 1799   ---- ADF");
}

#[test]
fn a_dme_window_shows_tenths_near_the_station_and_whole_miles_far_from_it() {
    assert_eq!(dme_at(12.34, 118.4), *b"12.3NM 118KT  6M");
    assert_eq!(dme_at(4.0, 95.0), *b" 4.0NM  95KT  3M");
    assert_eq!(dme_at(99.94, 480.0), *b"99.9NM 480KT 12M");
    assert_eq!(dme_at(99.96, 480.0), *b" 100NM 480KT 12M");
    assert_eq!(dme_at(389.0, 1_500.0), *b" 389NM 999KT 16M");
}

#[test]
fn a_dme_window_shows_dashes_for_what_it_does_not_know() {
    let dashes = *b"--.-NM ---KT --M";
    assert_eq!(dme(None), dashes);
    assert_eq!(dme_at(390.0, 100.0), dashes);
    assert_eq!(dme_at(f32::NAN, 100.0), dashes);
    // On an arc about the station the range stays the same.
    assert_eq!(dme_at(10.0, 0.0), *b"10.0NM   0KT --M");
    assert_eq!(dme_at(50.0, 3.0), *b"50.0NM   3KT 99M");
}

#[test]
fn a_transponder_window_shows_function_altitude_reply_and_code() {
    let set = Transponder {
        mode: TransponderMode::Altitude,
        code: [1, 2, 0, 0],
        flight_level: Some(35),
        replying: true,
        identifying: false,
    };
    assert_eq!(transponder(true, set), *b">ALT 035 R  1200");
    let low = Transponder {
        flight_level: Some(-4),
        replying: false,
        ..set
    };
    assert_eq!(transponder(false, low), *b" ALT -04    1200");
    let blind = Transponder {
        flight_level: None,
        identifying: true,
        ..set
    };
    assert_eq!(transponder(false, blind), *b" ALT --- ID 1200");
}

#[test]
fn a_transponder_shows_its_altitude_only_when_it_reports_it() {
    let show = |mode| {
        transponder(
            true,
            Transponder {
                mode,
                code: [7, 0, 6, 1],
                flight_level: Some(120),
                ..Transponder::default()
            },
        )
    };
    assert_eq!(show(TransponderMode::On), *b">ON         7061");
    assert_eq!(show(TransponderMode::Standby), *b">SBY        7061");
    assert_eq!(show(TransponderMode::Off), *b">               ");
}
