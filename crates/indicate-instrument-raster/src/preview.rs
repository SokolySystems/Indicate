//! Supersampling for display previews.

use indicate_instrument_glyphs::typeface::FaceTable;

use crate::raster::{Placement, paint_at};
use crate::surface::Surface;
use crate::{FrameId, FramebufferDims, RasterError, RenderReport, RenderStatus};

// A rotated grid samples four distinct positions along each axis.
// Moving the scene keeps stroke widths, glyph metrics and clip coordinates in logical pixels.
const OFFSETS: [(f32, f32); 4] = [
    (-0.375, -0.125),
    (0.125, -0.375),
    (0.375, 0.125),
    (-0.125, 0.375),
];

/// Failure to prepare or paint a display preview.
#[derive(Debug, thiserror::Error, Clone, Copy, PartialEq)]
pub enum PreviewError {
    /// Each pixel needs one accumulator.
    #[error("preview scratch holds {have} pixels but needs {need}")]
    ScratchTooSmall {
        /// Number of pixels in the frame.
        need: usize,
        /// Number of available accumulators.
        have: usize,
    },
    /// The rasterizer rejected the framebuffer or scene.
    #[error(transparent)]
    Raster(#[from] RasterError),
}

/// Paints an anti-aliased RGBA8 preview over opaque black.
///
/// Supply one scratch element per pixel, excluding row padding.
/// Each sample composites the full scene before averaging to preserve overlapping edges.
/// The report counts raster work across all samples. It excludes the final color conversion.
/// Use [`crate::render`] for reference hashes and timing checks.
///
/// Invalid geometry or insufficient scratch leaves the framebuffer untouched.
/// A scene error replaces the entire preview with the failure pattern.
pub fn render_preview(
    scene: &[u8],
    pixels: &mut [u8],
    dims: FramebufferDims,
    frame: FrameId,
    scratch: &mut [[u32; 3]],
) -> Result<RenderReport, PreviewError> {
    let mut surface = Surface::new(pixels, dims)?;
    let need = dims.width as usize * dims.height as usize;
    let have = scratch.len();
    let sums = scratch
        .get_mut(..need)
        .ok_or(PreviewError::ScratchTooSmall { need, have })?;
    sums.fill([0; 3]);
    let mut metadata = (0, 0);
    for origin in OFFSETS {
        surface.clear();
        let placement = Placement {
            origin,
            extent: None,
        };
        metadata = match paint_at(scene, &mut surface, placement, &FaceTable::DEFAULT) {
            Ok(report) => report,
            Err(error) => {
                surface.spoil();
                return Err(error.into());
            }
        };
        for (sum, [r, g, b, a]) in sums.iter_mut().zip(surface.pixels_mut()) {
            let alpha = u32::from(*a);
            sum[0] += u32::from(*r) * alpha;
            sum[1] += u32::from(*g) * alpha;
            sum[2] += u32::from(*b) * alpha;
        }
    }
    // Divide only once so faint, partially covered strokes round correctly.
    const SCALE: u32 = 255 * OFFSETS.len() as u32;
    for (sum, pixel) in sums.iter().zip(surface.pixels_mut()) {
        let [r, g, b] = sum.map(|v| ((v + SCALE / 2) / SCALE) as u8);
        *pixel = [r, g, b, 255];
    }
    Ok(RenderReport {
        scene_version: scene.first().copied().unwrap_or(0),
        status: RenderStatus::Painted,
        frame,
        unknown_opcodes: metadata.0,
        layers_present: metadata.1,
        work: surface.work(),
    })
}
