//! Electric turn coordinator with a two-minute scale and a curved slip tube.

use super::paint::*;

pub(super) const PLATES: &[Plate] = &[
    Plate::face(face),
    Plate::raised(Drive::Turn, 1.20, plane),
    Plate::raised(Drive::Ball, 0.38, ball),
    Plate::raised(Drive::Ball, 0.66, glint),
    Plate::raised(Drive::Fixed, 0.97, references),
    Plate::raised(Drive::TurnFlag, 1.70, flag),
];

fn face(p: &mut Brush<'_, '_>) -> Result {
    p.rim()?;
    p.disc(Ink::rgb(35, 37, 39), [0., 0.], 74.)?;
    p.text(WHITE, 0., -71., 8.5, "D.C. ELEC.")?;
    p.text(WHITE, 0., -51., 9.9, "TURN COORDINATOR")?;
    p.strip(SILVER, [-36., -44.], [36., -44.], 0.8)?;
    p.text(WHITE, 0., 33., 11.2, "2 MIN")?;
    p.text(WHITE, 0., 72., 7.7, "NO PITCH")?;
    p.text(WHITE, 0., 82., 7.7, "INFORMATION")?;
    for (s, letter) in [(-1., "L"), (1., "R")] {
        p.tick(WHITE, s * 90., 72., 92., 4.2)?;
        p.tick(WHITE, s * 110., 71., 91., 6.3)?;
        p.text(WHITE, s * 74., 45., 11., letter)?;
    }
    p.rect(Ink::rgb(85, 87, 89), 48., -27., 19., 13.)?;
    p.rect(BLACK, 49., -26., 17., 11.)?;
    // Circular tube. Its centre lies 100 units above the spindle.
    p.0.save()?;
    p.0.translate(0., -100. * 3.84)?;
    p.band(BLACK, 155., 159., 201., 24.)?;
    p.band(Ink::rgb(138, 142, 136), 155., 160., 200., 19.5)?;
    p.band(Ink::rgb(197, 202, 191), 155., 160., 200., 16.)?;
    p.band(WHITE, 158., 160., 200., 6.)?;
    p.band(WHITE, 150., 160., 200., 1.5)?;
    p.0.restore()
}

fn plane(p: &mut Brush<'_, '_>) -> Result {
    for side in [-1., 1.] {
        p.fill(
            WHITE,
            [[0., -3.1], [side * 67., -2.], [side * 67., 1.1], [0., 2.8]],
        )?;
        p.strip(SILVER, [side * 6., 3.], [side * 59., 1.8], 0.9)?;
    }
    p.disc(WHITE, [0., 0.], 5.8)?;
    p.rect(WHITE, -1.5, -18., 3., 14.)?;
    p.rect(WHITE, -16., -12., 32., 2.5)?;
    p.rect(WHITE, -1.4, 3., 2.8, 4.5)?;
    p.disc(SILVER, [0., 0.], 1.8)?;
    Ok(())
}

fn ball(p: &mut Brush<'_, '_>) -> Result {
    p.disc(Ink::rgb(10, 11, 16), [0., 55.], 9.0)
}

fn glint(p: &mut Brush<'_, '_>) -> Result {
    p.disc(SILVER, [-2.5, 51.5], 1.9)
}

fn references(p: &mut Brush<'_, '_>) -> Result {
    for s in [-1., 1.] {
        p.strip(BLACK, [10. * s, 44.5], [11.6 * s, 65.], 2.1)?;
    }
    Ok(())
}

fn flag(p: &mut Brush<'_, '_>) -> Result {
    p.rect(RED, 49., -26., 17., 11.)
}
