//! Pixel checks for the bench display path.

use indicate_instrument_raster::{FrameId, FramebufferDims, PreviewError, render, render_preview};
use indicate_instrument_scene::{LayerId, PaintMode, Rgba8, SceneWriter};

#[cfg(test)]
fn scene(draw: impl FnOnce(&mut SceneWriter<'_>)) -> Vec<u8> {
    let mut buf = [0; 256];
    let mut writer = SceneWriter::new(&mut buf).expect("writer");
    writer.begin_layer(LayerId::Background).expect("layer");
    draw(&mut writer);
    writer.end_layer(LayerId::Background).expect("layer");
    let used = writer.finish();
    buf[..used].to_vec()
}

#[test]
fn diagonal_edges_have_partial_coverage_only_in_the_preview() {
    let bytes = scene(|writer| {
        writer
            .stroke(Rgba8::rgb(255, 255, 255), 1.0)
            .expect("stroke");
        writer.line(0.0, 0.0, 8.0, 8.0).expect("line");
    });
    let dims = FramebufferDims::tight(8, 8);
    let id = FrameId {
        frame_generation: 3,
        render_generation: 7,
    };
    let mut pixels = [0; 256];
    let reference = render(&bytes, &mut pixels, dims, id).expect("reference");
    assert!(pixels.iter().all(|&v| v == 0 || v == 255));
    let preview =
        render_preview(&bytes, &mut pixels, dims, id, &mut [[0; 3]; 64]).expect("preview");
    assert_eq!(preview.frame, id);
    assert_eq!(preview.layers_present, reference.layers_present);
    assert!(preview.work.coverage_samples > reference.work.coverage_samples);
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[0] > 0 && p[0] < 255)
    );
    assert_eq!(&pixels[28..32], &[0, 0, 0, 255]);
}

#[test]
fn translucent_edges_composite_per_sample_and_preserve_row_padding() {
    let bytes = scene(|writer| {
        writer
            .fill_color(Rgba8::rgba(255, 0, 0, 128))
            .expect("color");
        for _ in 0..2 {
            writer
                .rect(PaintMode::Fill, 0.0, 0.0, 1.5, 2.0)
                .expect("rect");
        }
    });
    let dims = FramebufferDims {
        width: 3,
        height: 2,
        stride_bytes: 15,
    };
    let mut pixels = [42; 27];
    let mut sums = [[u32::MAX; 3]; 6];
    let report =
        render_preview(&bytes, &mut pixels, dims, FrameId::default(), &mut sums).expect("preview");
    assert_eq!(report.work.composites, 24);
    for row in pixels.chunks(15) {
        assert_eq!(&row[..12], &[192, 0, 0, 255, 96, 0, 0, 255, 0, 0, 0, 255]);
    }
    assert_eq!(&pixels[12..15], &[42; 3]);
}

#[test]
fn scratch_errors_preserve_pixels_and_scene_errors_spoil_the_frame() {
    let mut pixels = [42; 64];
    let dims = FramebufferDims::tight(4, 4);
    let frame = FrameId::default();
    let mut sums = [[0; 3]; 16];
    assert_eq!(
        render_preview(&[], &mut pixels, dims, frame, &mut sums[..15]),
        Err(PreviewError::ScratchTooSmall { need: 16, have: 15 })
    );
    assert_eq!(pixels, [42; 64]);
    let mut reference = pixels;
    assert!(render(&[], &mut reference, dims, frame).is_err());
    assert!(render_preview(&[], &mut pixels, dims, frame, &mut sums).is_err());
    assert_eq!(pixels, reference);
    assert_ne!(pixels, [42; 64]);
}
