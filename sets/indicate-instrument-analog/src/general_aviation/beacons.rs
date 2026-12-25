//! The pointer of an automatic direction finder, and the lamps of a marker
//! beacon receiver.
//!
//! The direction finder drives a KI 227. A slaved compass turns the card, so the
//! arrow shows the magnetic bearing of the beacon. The tail shows the bearing
//! from the beacon.

use super::paint::*;

/// Lamp glass without a tone.
const BLUE_DARK: Ink = Ink::rgb(10, 20, 58);
const AMBER_DARK: Ink = Ink::rgb(62, 34, 8);
const WHITE_DARK: Ink = Ink::rgb(74, 74, 68);
const BLUE: Ink = Ink::rgb(70, 132, 255);
const AMBER: Ink = Ink::rgb(255, 164, 32);
const BRIGHT: Ink = Ink::rgb(255, 252, 236);

/// Distance between two lamps, and the radius of one.
const PITCH: f32 = 62.;
const LAMP: f32 = 22.;

pub(super) const ADF: &[Plate] = &[
    Plate::face(blank),
    Plate::disc(Drive::Heading, 0.42, 0.953, card),
    Plate::raised(Drive::Bearing, 1.10, pointer),
    Plate::raised(Drive::Fixed, 1.72, airplane),
];

pub(super) const MARKER_LAMPS: &[Plate] = &[
    Plate::face(lenses),
    Plate::lamp(Drive::OuterMarker, 0.30, outer),
    Plate::lamp(Drive::MiddleMarker, 0.30, middle),
    Plate::lamp(Drive::InnerMarker, 0.30, inner),
];

fn blank(p: &mut Brush<'_, '_>) -> Result {
    p.rect(BLACK, -100., -100., 200., 200.)
}

/// The numerals stand outside the scale. The arrow reaches the scale.
fn card(p: &mut Brush<'_, '_>) -> Result {
    p.rim()?;
    for i in 0..72 {
        let long = i % 2 == 0;
        p.tick(
            WHITE,
            5. * i as f32,
            69.,
            if long { 78. } else { 74. },
            if i % 6 == 0 { 2.2 } else { 1.4 },
        )?;
    }
    for (i, label) in [
        "N", "3", "6", "E", "12", "15", "S", "21", "24", "W", "30", "33",
    ]
    .iter()
    .enumerate()
    {
        p.0.save()?;
        let centre = super::SIDE as f32 * 0.5;
        p.0.translate(centre, centre)?;
        p.0.rotate((i as f32 * 30.).to_radians())?;
        p.0.translate(-centre, -centre)?;
        p.text(WHITE, 0., -88., 16., label)?;
        p.0.restore()?;
    }
    Ok(())
}

fn pointer(p: &mut Brush<'_, '_>) -> Result {
    p.fill(YELLOW, [[-6.4, -52.], [0., -69.], [6.4, -52.]])?;
    p.rect(YELLOW, -2.2, -53., 4.4, 110.)?;
    p.fill(YELLOW, [[-2.2, 57.], [2.2, 57.], [0., 66.]])
}

/// The aircraft seen from above, and the index for its nose.
fn airplane(p: &mut Brush<'_, '_>) -> Result {
    p.fill(ORANGE, [[-5., -98.], [5., -98.], [0., -84.]])?;
    p.rect(WHITE, -1.5, -14., 3., 33.)?;
    p.rect(WHITE, -16., -2., 32., 3.)?;
    p.rect(WHITE, -7., 13., 14., 2.6)
}

fn lenses(p: &mut Brush<'_, '_>) -> Result {
    blank(p)?;
    for (i, glass) in [BLUE_DARK, AMBER_DARK, WHITE_DARK].into_iter().enumerate() {
        let y = (i as f32 - 1.) * PITCH;
        p.disc(SILVER, [0., y], LAMP + 5.)?;
        p.disc(BLACK, [0., y], LAMP + 2.)?;
        p.disc(glass, [0., y], LAMP)?;
    }
    Ok(())
}

fn outer(p: &mut Brush<'_, '_>) -> Result {
    p.disc(BLUE, [0., -PITCH], LAMP)
}

fn middle(p: &mut Brush<'_, '_>) -> Result {
    p.disc(AMBER, [0., 0.], LAMP)
}

fn inner(p: &mut Brush<'_, '_>) -> Result {
    p.disc(BRIGHT, [0., PITCH], LAMP)
}
