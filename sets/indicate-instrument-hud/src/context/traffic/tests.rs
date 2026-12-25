use super::*;

#[test]
fn selection_survives_transport_without_changing_the_compact_header() {
    let mut ctx = HudContext {
        profile: HudProfile::Screen,
        ..HudContext::default()
    };
    ctx.projection.value.source = WorldSource::Synthetic;
    let mut buf = [0; HudContext::TRAFFIC_BYTES];
    for i in 0..MAX_CONTACTS {
        let contact = Contact {
            identity: Identity::Friendly,
            relative_position_m: [i as f32, 15.0, -3.0],
            status: SignalStatus::Valid,
            ..Contact::default()
        };
        let selected = ctx.targets.push(contact);
        ctx.targets.designate(selected);
        let bytes = ctx.encode_traffic_aux(&mut buf).expect("traffic");
        assert_eq!(&bytes[..HUD_CONTEXT_WIRE_BYTES], &ctx.encode_aux());
        let decoded = HudContext::decode_aux(bytes).expect("decode");
        assert_eq!(decoded.targets, ctx.targets);
        assert_eq!(decoded.targets.designated(), Some(&contact));
        assert!(HudContext::decode_aux(&bytes[..bytes.len() - 1]).is_err());
    }
    assert!(ctx.encode_traffic_aux(&mut buf[..PREFIX]).is_err());
    buf[HUD_CONTEXT_WIRE_BYTES + 2] = 255;
    assert!(HudContext::decode_aux(&buf).is_err());
    ctx.targets.designate(None);
    let bytes = ctx.encode_traffic_aux(&mut buf).expect("clear");
    assert_eq!(
        HudContext::decode_aux(bytes)
            .expect("decode")
            .targets
            .designated(),
        None
    );
    buf[PREFIX + 3..PREFIX + 7].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(HudContext::decode_aux(&buf).is_err());
}
