//! The heading card follows magnetic heading. The bearing card follows
//! the omni bearing selector. The two cards share a compass rose.

use super::paint::*;

pub(super) const HSI: &[Plate] = &[
    Plate::face(blank),
    Plate::disc(Drive::Heading, 0.42, 0.953, rose),
    Plate::raised(Drive::Course, 0.84, course),
    Plate::raised(Drive::CourseBar, 1.23, deviation),
    Plate::raised(Drive::CourseTo, 1.55, course_to),
    Plate::raised(Drive::CourseFrom, 1.55, course_from),
    Plate::raised(Drive::Fixed, 1.91, airplane),
    Plate::raised(Drive::Bug, 2.23, heading_bug),
    Plate::raised(Drive::Fixed, 2.58, glide_scale),
    Plate::raised(Drive::GlideBugs, 2.92, glide_bugs),
    Plate::raised(Drive::NavFlag, 3.24, nav_flag),
    Plate::raised(Drive::HeadingFlag, 3.24, hdg_flag),
];

pub(super) const VOR_ILS: &[Plate] = &[
    Plate::face(blank),
    Plate::disc(Drive::Obs, 0.42, 0.953, rose),
    Plate::raised(Drive::Fixed, 0.91, bearing_scale),
    Plate::raised(Drive::Fixed, 0.91, vertical_scale),
    Plate::raised(Drive::Lateral, 1.32, lateral),
    Plate::raised(Drive::Glide, 1.66, glide),
    Plate::raised(Drive::To, 2.12, to),
    Plate::raised(Drive::From, 2.12, from),
    Plate::raised(Drive::NavFlag, 2.54, nav_flag),
    Plate::raised(Drive::GlideFlag, 2.54, gs_flag),
];

pub(super) const VOR_LOC: &[Plate] = &[
    Plate::face(blank),
    Plate::disc(Drive::Obs, 0.42, 0.953, rose),
    Plate::raised(Drive::Fixed, 0.91, bearing_scale),
    Plate::raised(Drive::Lateral, 1.32, lateral),
    Plate::raised(Drive::To, 2.12, to),
    Plate::raised(Drive::From, 2.12, from),
    Plate::raised(Drive::NavFlag, 2.54, nav_flag),
];

fn blank(p: &mut Brush<'_, '_>) -> Result {
    p.rect(BLACK, -100., -100., 200., 200.)
}

fn rose(p: &mut Brush<'_, '_>) -> Result {
    p.rim()?;
    p.disc(BLACK, [0., 0.], 63.)?;
    p.disc(CHARCOAL, [0., 0.], 61.6)?;
    for i in 0..72 {
        let long = i % 2 == 0;
        let width = if i % 6 == 0 {
            2.9
        } else if long {
            1.9
        } else {
            1.25
        };
        p.tick(
            WHITE,
            5. * i as f32,
            if long { 86. } else { 91. },
            97.,
            width,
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
        p.text(WHITE, 0., -74., if i % 3 == 0 { 17.1 } else { 15.4 }, label)?;
        p.0.restore()?;
    }
    Ok(())
}

fn course(p: &mut Brush<'_, '_>) -> Result {
    for i in 1..=5 {
        for side in [-1., 1.] {
            p.disc(WHITE, [side * i as f32 * 5.6, 0.], 1.54)?;
        }
    }
    p.rect(WHITE, -1.8, -61., 3.6, 32.)?;
    p.rect(WHITE, -1.8, 29., 3.6, 34.)?;
    for side in [-1., 1.] {
        p.strip(WHITE, [0., -63.], [side * 7., -46.], 3.2)?;
    }
    Ok(())
}

fn deviation(p: &mut Brush<'_, '_>) -> Result {
    p.rect(WHITE, -1.64, -27., 3.28, 54.)
}

fn course_to(p: &mut Brush<'_, '_>) -> Result {
    p.fill(WHITE, [[-6., -18.], [0., -30.], [6., -18.]])
}

fn course_from(p: &mut Brush<'_, '_>) -> Result {
    p.fill(WHITE, [[-6., 18.], [6., 18.], [0., 30.]])
}

fn index(p: &mut Brush<'_, '_>) -> Result {
    p.fill(ORANGE, [[-6., -98.], [6., -98.], [0., -83.]])?;
    p.fill(ORANGE, [[-4., 98.], [4., 98.], [0., 88.]])?;
    for a in [45., 90., 135., 225., 270., 315.] {
        p.tick(WHITE, a, 92., 99., 2.5)?;
    }
    Ok(())
}

fn airplane(p: &mut Brush<'_, '_>) -> Result {
    index(p)?;
    p.fill(
        YELLOW,
        [
            [-2.1, -12.],
            [0., -15.],
            [2.1, -12.],
            [1.1, 15.],
            [-1.1, 15.],
        ],
    )?;
    p.rect(YELLOW, -15., -5.8, 30., 3.5)?;
    p.rect(YELLOW, -6.4, 10., 12.8, 2.8)
}

fn heading_bug(p: &mut Brush<'_, '_>) -> Result {
    for side in [-1., 1.] {
        p.fill(
            ORANGE,
            [
                [side * 11., -95.],
                [side * 11., -83.],
                [side * 2., -92.],
                [side * 2., -96.],
            ],
        )?;
    }
    Ok(())
}

fn glide_scale(p: &mut Brush<'_, '_>) -> Result {
    for side in [-1., 1.] {
        p.rect(BLACK, side * 54. - 4.4, -37., 8.8, 74.)?;
        for i in [-2., -1., 1., 2.] {
            p.disc(WHITE, [side * 54., i * 15.], 2.05)?;
        }
        p.rect(WHITE, side * 54. - 4., -1.3, 8., 2.6)?;
    }
    Ok(())
}

fn glide_bugs(p: &mut Brush<'_, '_>) -> Result {
    for side in [-1., 1.] {
        p.fill(
            YELLOW,
            [[side * 44., 0.], [side * 58., -5.6], [side * 58., 5.6]],
        )?;
    }
    Ok(())
}

fn bearing_scale(p: &mut Brush<'_, '_>) -> Result {
    index(p)?;
    for i in 1..=5 {
        for s in [-1., 1.] {
            p.disc(WHITE, [s * i as f32 * 8.4, 0.], 1.85)?;
        }
    }
    for i in 0..20 {
        p.strip(
            WHITE,
            radial(i as f32 * 18., 5.1),
            radial((i + 1) as f32 * 18., 5.1),
            1.4,
        )?;
    }
    Ok(())
}

fn vertical_scale(p: &mut Brush<'_, '_>) -> Result {
    for i in 1..=5 {
        for s in [-1., 1.] {
            p.disc(WHITE, [0., s * i as f32 * 8.4], 1.85)?;
        }
    }
    Ok(())
}

fn lateral(p: &mut Brush<'_, '_>) -> Result {
    p.rect(WHITE, -1.51, -52., 3.02, 104.)
}

fn glide(p: &mut Brush<'_, '_>) -> Result {
    p.rect(WHITE, -52., -1.51, 104., 3.02)
}

fn to(p: &mut Brush<'_, '_>) -> Result {
    p.fill(YELLOW, [[24., -16.], [31., -29.], [38., -16.]])
}

fn from(p: &mut Brush<'_, '_>) -> Result {
    p.fill(YELLOW, [[24., 16.], [31., 29.], [38., 16.]])
}

// The stripes move with each shutter. The shutters have separate drives.
fn flag(p: &mut Brush<'_, '_>, x: f32) -> Result {
    p.rect(RED, x - 11., -34., 22., 12.)?;
    for dx in [-8., -1.5, 5.] {
        p.strip(WHITE, [x + dx, -23.], [x + dx + 3.7, -33.], 2.6)?;
    }
    Ok(())
}

fn nav_flag(p: &mut Brush<'_, '_>) -> Result {
    flag(p, 29.)
}
fn gs_flag(p: &mut Brush<'_, '_>) -> Result {
    flag(p, -29.)
}
fn hdg_flag(p: &mut Brush<'_, '_>) -> Result {
    flag(p, -29.)
}
