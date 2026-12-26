#![allow(clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
//! The altitude readout can be read while it rolls: in the painted
//! picture, a dark gap parts the old face of a column from the new one.

use std::vec::Vec;

use super::readout_bounds::pfd_scene;
use crate::{FrameId, FramebufferDims, render};

const W: usize = 480;
const H: usize = 360;
/// Interior of the readout box, clear of its border.
const TOP: usize = 157;
const BOTTOM: usize = 203;
/// Clear of the box border, and of the vertical-speed bar on the right.
const LEFT: usize = 407;
const RIGHT: usize = 464;

/// The rows of the readout's interior that hold white ink.
fn inked_rows(alt_ft: f32) -> Vec<bool> {
    let mut pixels = std::vec![0u8; W * H * 4];
    render(
        &pfd_scene(alt_ft, 100.0),
        &mut pixels,
        FramebufferDims::tight(W as u32, H as u32),
        FrameId::default(),
    )
    .expect("render");
    (TOP..BOTTOM)
        .map(|y| {
            (LEFT..RIGHT).any(|x| {
                let at = (y * W + x) * 4;
                pixels[at..at + 3].iter().all(|&channel| channel > 128)
            })
        })
        .collect()
}

/// Lengths of the inked bands and of the gaps between them, top down.
fn bands(rows: &[bool]) -> Vec<(bool, usize)> {
    let mut out: Vec<(bool, usize)> = Vec::new();
    for &ink in rows {
        match out.last_mut() {
            Some((kind, length)) if *kind == ink => *length += 1,
            _ => out.push((ink, 1)),
        }
    }
    out
}

#[test]
fn a_dark_gap_parts_the_faces_halfway_through_a_roll() {
    // Every column rolls at these altitudes.
    for ft in [90.0, 990.0, 1990.0, 9990.0] {
        let bands = bands(&inked_rows(ft));
        let inked: Vec<_> = bands.iter().filter(|(ink, _)| *ink).collect();
        assert_eq!(inked.len(), 2, "two faces at {ft} ft: {bands:?}");
        let middle = bands
            .iter()
            .skip_while(|(ink, _)| !ink)
            .nth(1)
            .expect("a gap");
        assert!(middle.1 >= 5, "gap at {ft} ft: {bands:?}");
    }
}

#[test]
fn a_parked_value_shows_one_face() {
    for ft in [80.0, 980.0, 1240.0, 1980.0, 9980.0, 12_500.0] {
        let bands = bands(&inked_rows(ft));
        let inked = bands.iter().filter(|(ink, _)| *ink).count();
        assert_eq!(inked, 1, "one face at {ft} ft: {bands:?}");
    }
}
