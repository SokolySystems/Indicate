//! Optional simulator traffic for the screen navigation display.
use super::*;
use crate::{Contact, Domain, Identity, MAX_CONTACTS};

const RECORD: usize = 27;
const PREFIX: usize = HUD_CONTEXT_WIRE_BYTES + 3;
const INVALID: PanelDrawError = PanelDrawError::InvalidAux(AuxChannelId::HUD_CONTEXT.0);

impl HudContext {
    /// Maximum length of a screen navigation message with simulator traffic.
    pub const TRAFFIC_BYTES: usize = PREFIX + MAX_CONTACTS * RECORD;

    /// Encodes synthetic navigation traffic and the selection in the same snapshot.
    /// Send only the returned slice. The selected index belongs exclusively to this frame.
    /// Use [`Self::encode_aux`] for receivers that only accept the compact header.
    pub fn encode_traffic_aux<'a>(&self, buf: &'a mut [u8]) -> Result<&'a [u8], PanelDrawError> {
        self.require_game_view()?;
        let contacts = self.targets.contacts();
        let bytes = buf
            .get_mut(..PREFIX + RECORD * contacts.len())
            .ok_or(INVALID)?;
        let (prefix, records) = bytes.split_at_mut(PREFIX);
        let (header, ext) = prefix.split_at_mut(HUD_CONTEXT_WIRE_BYTES);
        header.copy_from_slice(&self.encode_aux());
        let selected = self.targets.designated_index().map_or(0, |i| i as u8 + 1);
        ext.copy_from_slice(&[1, contacts.len() as u8, selected]);
        for (record, contact) in records.as_chunks_mut::<RECORD>().0.iter_mut().zip(contacts) {
            let (meta, values) = record.split_at_mut(3);
            let identity = match contact.identity {
                Identity::Unknown => 0,
                Identity::Friendly => 1,
                Identity::Hostile => 2,
            };
            meta.copy_from_slice(&[
                identity,
                u8::from(contact.domain == Domain::Surface),
                status_to_u8(contact.status),
            ]);
            let fields = contact
                .relative_position_m
                .into_iter()
                .chain(contact.relative_velocity_mps);
            for (dst, value) in values.as_chunks_mut::<4>().0.iter_mut().zip(fields) {
                if !value.is_finite() {
                    return Err(INVALID);
                }
                *dst = value.to_le_bytes();
            }
        }
        Ok(bytes)
    }

    fn require_game_view(&self) -> Result<(), PanelDrawError> {
        if self.profile == HudProfile::Screen
            && self.projection.value.source == WorldSource::Synthetic
            && self.weapon == WeaponMode::Navigation
        {
            Ok(())
        } else {
            Err(INVALID)
        }
    }

    pub(super) fn with_traffic(mut self, extension: &[u8]) -> Result<Self, PanelDrawError> {
        self.require_game_view()?;
        let [1, count, selected, records @ ..] = extension else {
            return Err(INVALID);
        };
        if usize::from(*count) > MAX_CONTACTS
            || selected > count
            || records.len() != RECORD * usize::from(*count)
        {
            return Err(INVALID);
        }
        for record in records.as_chunks::<RECORD>().0 {
            self.targets.push(decode_contact(record)?).ok_or(INVALID)?;
        }
        self.targets
            .designate(usize::from(*selected).checked_sub(1));
        Ok(self)
    }
}

fn decode_contact(record: &[u8; RECORD]) -> Result<Contact, PanelDrawError> {
    let [identity, domain, status, bytes @ ..] = record;
    let identity = match *identity {
        0 => Identity::Unknown,
        1 => Identity::Friendly,
        2 => Identity::Hostile,
        _ => return Err(INVALID),
    };
    let domain = match *domain {
        0 => Domain::Air,
        1 => Domain::Surface,
        _ => return Err(INVALID),
    };
    let mut values = [0.0; 6];
    for (dst, bytes) in values.iter_mut().zip(bytes.as_chunks::<4>().0) {
        *dst = f32::from_le_bytes(*bytes);
        if !dst.is_finite() {
            return Err(INVALID);
        }
    }
    let [n, e, d, vn, ve, vd] = values;
    Ok(Contact {
        identity,
        domain,
        status: status_from_u8(*status)?,
        relative_position_m: [n, e, d],
        relative_velocity_mps: [vn, ve, vd],
    })
}

#[cfg(test)]
mod tests;
