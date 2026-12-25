//! Artwork in hundredths of face radius. The origin is the shaft.

use super::SIDE;
pub(super) use super::{Drive, Plate};
pub(super) use indicate_instrument_scene::Rgba8 as Ink;
use indicate_instrument_scene::{Anchor, FaceSlot, PaintMode::Fill, SceneError, SceneWriter};

pub(super) type Result = core::result::Result<(), SceneError>;
pub(super) const BLACK: Ink = Ink::rgb(13, 15, 17);
pub(super) const CHARCOAL: Ink = Ink::rgb(28, 31, 33);
pub(super) const WHITE: Ink = Ink::rgb(244, 242, 221);
pub(super) const SILVER: Ink = Ink::rgb(175, 181, 176);
pub(super) const ORANGE: Ink = Ink::rgb(255, 131, 29);
pub(super) const YELLOW: Ink = Ink::rgb(255, 210, 54);
pub(super) const RED: Ink = Ink::rgb(220, 29, 14);
const SCALE: f32 = SIDE as f32 * 0.005;

fn at(p: f32) -> f32 {
    (100.0 + p) * SCALE
}

pub(super) fn radial(angle: f32, r: f32) -> [f32; 2] {
    let a = angle.to_radians();
    [libm::sinf(a) * r, -libm::cosf(a) * r]
}

pub(super) struct Brush<'a, 'b>(pub(super) &'a mut SceneWriter<'b>);

impl Brush<'_, '_> {
    pub(super) fn disc(&mut self, ink: Ink, [x, y]: [f32; 2], r: f32) -> Result {
        self.0.fill_color(ink)?;
        self.0.circle(Fill, at(x), at(y), r * SCALE)
    }

    pub(super) fn rect(&mut self, ink: Ink, x: f32, y: f32, w: f32, h: f32) -> Result {
        self.0.fill_color(ink)?;
        self.0.rect(Fill, at(x), at(y), w * SCALE, h * SCALE)
    }

    pub(super) fn strip(&mut self, ink: Ink, [x, y]: [f32; 2], [u, v]: [f32; 2], w: f32) -> Result {
        self.0.stroke(ink, w * SCALE)?;
        self.0.line(at(x), at(y), at(u), at(v))
    }

    pub(super) fn tick(&mut self, ink: Ink, angle: f32, a: f32, b: f32, w: f32) -> Result {
        self.strip(ink, radial(angle, a), radial(angle, b), w)
    }

    pub(super) fn fill<const N: usize>(&mut self, ink: Ink, points: [[f32; 2]; N]) -> Result {
        self.0.fill_color(ink)?;
        self.0.polygon(Fill, &points.map(|p| p.map(at)))
    }

    pub(super) fn text(&mut self, ink: Ink, x: f32, y: f32, height: f32, text: &str) -> Result {
        self.0.fill_color(ink)?;
        self.0.font(FaceSlot(1))?;
        self.0
            .text(at(x), at(y), height * SCALE, Anchor::CENTER, text)
    }

    pub(super) fn rim(&mut self) -> Result {
        self.rect(BLACK, -100., -100., 200., 200.)?;
        for (r, value) in [(98., 18), (95., 22), (91., 25), (86., 28)] {
            self.disc(Ink::rgb(value, value + 2, value + 4), [0., 0.], r)?;
        }
        Ok(())
    }

    pub(super) fn band(&mut self, ink: Ink, r: f32, start: f32, end: f32, width: f32) -> Result {
        self.0.stroke(ink, width * SCALE)?;
        self.0.arc(
            at(0.),
            at(0.),
            r * SCALE,
            (start - 90.0).to_radians(),
            (end - start).to_radians(),
        )
    }
}
