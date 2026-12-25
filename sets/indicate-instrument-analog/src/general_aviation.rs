//! Layered flight instruments for light aircraft.
//!
//! A plate is a rigid component of an instrument. Its scene uses the same
//! coordinates for a painted scale and for a raised metal pointer.
//! A host draws each plate once. The host moves the plates with its measured
//! indications and hides failed pointers independently of the warning flags.
//!
//! The instruments follow the conventions of the Sigma Tek 5000B, the
//! Mid-Continent 1394T100, and the KI 525A, KI 209A, KI 208A and KI 227 indicators.
//! The artwork describes these instrument families. It has no manufacturer marks.

use indicate_instrument_scene::{LayerId, SceneError, SceneWriter};

mod attitude;
mod beacons;
mod coordinator;
mod navigation;
mod paint;
pub mod windows;
use paint::Brush;

/// Width and height of the design square in scene units.
pub const SIDE: u32 = 768;

/// How a host makes the plate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// Print on the face of the instrument case.
    Face,
    /// Print on a circular moving card behind or in front of the face.
    Disc,
    /// Extrude the filled outlines and straight strokes as thin solids.
    Relief,
}

/// One plate motion in pilot coordinates. Positive angles turn clockwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    /// Fixed to the case.
    Fixed,
    /// Turn against bank. Move down by 0.021 face radii per degree of pitch.
    Horizon,
    /// Turn against bank without pitch travel.
    Bank,
    /// Indicate a standard turn at 20 degrees of miniature aircraft bank.
    Turn,
    /// Follow the curved slip tube with a radius of 1.55 face radii.
    Ball,
    /// Show the loss of attitude information.
    AttitudeFlag,
    /// Show the loss of turn information.
    TurnFlag,
    /// Show magnetic heading under the index.
    Heading,
    /// Show the selected course under the index.
    Obs,
    /// Show the selected heading relative to magnetic heading.
    Bug,
    /// Show the selected course relative to magnetic heading.
    Course,
    /// Move the course bar across the course pointer by up to 0.28 face radii.
    CourseBar,
    /// Point to the station along the course arrow.
    CourseTo,
    /// Point away from the station along the course arrow.
    CourseFrom,
    /// Move the vertical needle by up to 0.42 face radii.
    Lateral,
    /// Move the horizontal needle by up to 0.42 face radii.
    Glide,
    /// Move paired glide pointers by up to 0.30 face radii.
    GlideBugs,
    /// Point towards the selected course index.
    To,
    /// Point away from the selected course index.
    From,
    /// Show the loss of lateral guidance.
    NavFlag,
    /// Show the loss of vertical guidance.
    GlideFlag,
    /// Show the loss of heading information.
    HeadingFlag,
    /// Point to the radio beacon. Stay at 90 degrees without a bearing.
    Bearing,
    /// Show the lamp of the outer marker while its tone sounds.
    OuterMarker,
    /// Show the lamp of the middle marker while its tone sounds.
    MiddleMarker,
    /// Show the lamp of the inner marker while its tone sounds.
    InnerMarker,
}

type Draw = fn(&mut Brush<'_, '_>) -> Result<(), SceneError>;

/// One component of a round instrument.
#[derive(Clone, Copy)]
pub struct Plate {
    /// Type of artwork.
    pub surface: Surface,
    /// Indication that moves or hides the plate.
    pub drive: Drive,
    /// Position towards the pilot in millimetres from the printed face.
    pub height_mm: f32,
    /// Radius of the drawing as a fraction of the face radius.
    pub radius: f32,
    /// Whether the plate gives off its own light.
    pub lit: bool,
    draw: Draw,
}

impl Plate {
    const fn face(draw: Draw) -> Self {
        Self {
            surface: Surface::Face,
            drive: Drive::Fixed,
            height_mm: 0.0,
            radius: 1.0,
            lit: false,
            draw,
        }
    }

    const fn disc(drive: Drive, height_mm: f32, radius: f32, draw: Draw) -> Self {
        Self {
            surface: Surface::Disc,
            drive,
            height_mm,
            radius,
            lit: false,
            draw,
        }
    }

    const fn raised(drive: Drive, height_mm: f32, draw: Draw) -> Self {
        Self {
            surface: Surface::Relief,
            drive,
            height_mm,
            radius: 1.0,
            lit: false,
            draw,
        }
    }

    const fn lamp(drive: Drive, height_mm: f32, draw: Draw) -> Self {
        Self {
            lit: true,
            ..Self::raised(drive, height_mm, draw)
        }
    }

    /// Write a complete scene for this plate. Face slot 1 supplies the lettering.
    pub fn write(&self, writer: &mut SceneWriter<'_>) -> Result<(), SceneError> {
        writer.begin_layer(LayerId::Tapes)?;
        (self.draw)(&mut Brush(writer))?;
        writer.end_layer(LayerId::Tapes)
    }
}

/// A set of plates for one instrument case.
pub struct Instrument {
    /// The stable name that selects this instrument in a panel layout.
    pub id: &'static str,
    /// Components in assembly order.
    pub plates: &'static [Plate],
}

/// Round instruments for a conventional general aviation panel.
pub const INSTRUMENTS: &[Instrument] = &[
    Instrument {
        id: "pictorial-attitude",
        plates: attitude::PLATES,
    },
    Instrument {
        id: "turn-coordinator",
        plates: coordinator::PLATES,
    },
    Instrument {
        id: "slaved-hsi",
        plates: navigation::HSI,
    },
    Instrument {
        id: "vor-ils",
        plates: navigation::VOR_ILS,
    },
    Instrument {
        id: "vor-loc",
        plates: navigation::VOR_LOC,
    },
    Instrument {
        id: "adf",
        plates: beacons::ADF,
    },
    Instrument {
        id: "marker-lamps",
        plates: beacons::MARKER_LAMPS,
    },
];

#[cfg(test)]
mod tests;
