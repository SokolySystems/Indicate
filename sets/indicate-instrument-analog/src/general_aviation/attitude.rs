//! Pictorial vacuum attitude indicator. The bank pointer turns with the horizon.
//! Only the horizon card travels with pitch.

use super::paint::*;

pub(super) const PLATES: &[Plate] = &[
    Plate::face(scale),
    Plate::disc(Drive::Horizon, -0.62, 1.19, horizon),
    Plate::raised(Drive::Bank, 0.58, index),
    Plate::raised(Drive::Fixed, 1.18, outline),
    Plate::raised(Drive::Fixed, 1.54, aircraft),
    Plate::raised(Drive::AttitudeFlag, 2.0, failure),
];

fn scale(p: &mut Brush<'_, '_>) -> Result {
    p.rim()?;
    p.band(Ink::rgb(40, 107, 144), 83., -92., 92., 20.)?;
    p.band(Ink::rgb(101, 56, 36), 83., 92., 268., 20.)?;
    p.band(Ink::rgb(16, 43, 61), 94., -91., 91., 2.)?;
    p.band(Ink::rgb(50, 31, 23), 94., 91., 269., 2.)?;
    p.band(BLACK, 73., -90., 270., 2.8)?;
    for side in [-1., 1.] {
        for angle in [10., 20., 30., 60., 90.] {
            let long = angle >= 30.;
            let length = if long { 14. } else { 8. };
            let width = if long { 2.4 } else { 1.7 };
            p.tick(WHITE, angle * side, 77., 77. + length, width)?;
        }
        p.tick(SILVER, 45. * side, 79., 84., 1.8)?;
    }
    p.fill(WHITE, [[-5., -92.], [5., -92.], [0., -80.]])?;
    p.text(WHITE, 0., 82., 8.1, "VACUUM")
}

fn horizon(p: &mut Brush<'_, '_>) -> Result {
    // Narrow colour bands describe the shaded edges of the drum.
    for row in 0..40 {
        let k = row as f32 / 40.;
        let v = (k * k * 63.) as u8;
        let sky = Ink::rgb(77 - v, 163 - v, 213 - v);
        let ground = Ink::rgb(168 - v, 96 - v, 69 - v);
        p.rect(sky, -100., -100. * k - 2.7, 200., 2.8)?;
        p.rect(ground, -100., 100. * k, 200., 2.7)?;
    }
    p.rect(WHITE, -100., -1.1, 200., 2.2)?;
    for step in 1..=4 {
        let y = step as f32 * 8.82;
        let w = if step % 2 == 0 { 16. } else { 8. };
        for (d, ink) in [(-1., BLACK), (1., WHITE)] {
            p.strip(ink, [-w, d * y], [w, d * y], 1.9)?;
        }
    }
    for d in [-1., 1.] {
        p.strip(WHITE, [11. * d, 2.], [46. * d, 49.], 1.8)?;
        p.strip(WHITE, [24. * d, 2.], [62. * d, 23.], 1.8)?;
        p.strip(WHITE, [18. * d, 31.], [22. * d, 56.], 1.25)?;
    }
    Ok(())
}

fn index(p: &mut Brush<'_, '_>) -> Result {
    p.fill(BLACK, [[0., -80.], [6.9, -63.], [-6.9, -63.]])?;
    p.fill(ORANGE, [[0., -78.], [5.6, -64.], [-5.6, -64.]])
}

fn outline(p: &mut Brush<'_, '_>) -> Result {
    p.disc(BLACK, [0., 0.], 4.8)?;
    for s in [-1., 1.] {
        p.fill(
            BLACK,
            [
                [s * 11., -3.7],
                [s * 73., -3.7],
                [s * 70., 4.0],
                [s * 11., 4.0],
            ],
        )?;
        p.strip(BLACK, [s * 40., 3.], [s * 16., 28.], 6.2)?;
        p.strip(BLACK, [s * 16., 28.], [s * 4., 28.], 6.2)?;
    }
    Ok(())
}

fn aircraft(p: &mut Brush<'_, '_>) -> Result {
    p.disc(ORANGE, [0., 0.], 3.1)?;
    for s in [-1., 1.] {
        p.fill(
            ORANGE,
            [
                [s * 12., -2.0],
                [s * 72., -2.0],
                [s * 69., 2.0],
                [s * 12., 2.0],
            ],
        )?;
        p.strip(SILVER, [s * 40., 3.], [s * 16., 28.], 2.5)?;
        p.strip(SILVER, [s * 16., 28.], [s * 4., 28.], 2.5)?;
    }
    Ok(())
}

fn failure(p: &mut Brush<'_, '_>) -> Result {
    p.rect(RED, -20., -56., 40., 12.)?;
    for x in [-17., -5., 7.] {
        p.strip(WHITE, [x, -45.], [x + 6., -55.], 4.)?;
    }
    Ok(())
}
