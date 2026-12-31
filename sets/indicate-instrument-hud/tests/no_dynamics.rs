//! Pin the screen HUD image from before the optional turn and slip cues.
#![allow(clippy::expect_used)]

use indicate_instrument_hud::HUD_SCREEN_DESCRIPTOR;
use indicate_instrument_raster::{FrameId, FramebufferDims, render};
use indicate_instrument_registry::{DesignFrame, DrawContext, SceneTarget, states};
use indicate_instrument_scene::{MAX_SCENE_BYTES, SceneWriter};
use indicate_instrument_state::{FreshnessPolicy, GroupId, Quat, resolve, withhold_group};
use sha2::{Digest, Sha256};

#[test]
fn missing_dynamics_preserves_the_original_hud_pixels() {
    let mut state = withhold_group(&states::typical(), GroupId::Dynamics);
    state.attitude.data.as_mut().expect("attitude").quat = Quat::from_euler(0.2, 0.03, 0.6);
    let data = resolve(&state, &FreshnessPolicy::default());
    assert!(data.require_dynamics_cue && !data.presentation.unusual);
    let frame = DesignFrame {
        width: 1280.0,
        height: 720.0,
    };
    let mut storage = vec![0; MAX_SCENE_BYTES];
    let mut writer = SceneWriter::new(&mut storage).expect("buffer");
    (HUD_SCREEN_DESCRIPTOR.draw)(
        &DrawContext::new(&data),
        SceneTarget::Planar2D {
            frame,
            writer: &mut writer,
        },
    )
    .expect("the descriptor accepts a missing dynamics group");
    let len = writer.finish();
    let mut pixels = vec![0; 1280 * 720 * 4];
    render(
        &storage[..len],
        &mut pixels,
        FramebufferDims::tight(1280, 720),
        FrameId::default(),
    )
    .expect("screen HUD");
    // Reference raster from 0659dd0 with the same input and frame.
    let mut hash = String::new();
    for byte in Sha256::digest(&pixels) {
        use std::fmt::Write;
        write!(hash, "{byte:02x}").expect("hex digit");
    }
    assert_eq!(
        hash,
        "27de1b2d444f57d43eb31e4f6727acd09724eb4b1a568e4385e24ca309f5f743"
    );
}
