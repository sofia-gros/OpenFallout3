//! Module m03: the game-load variant at 0x006a23a0. Reads run in the
//! original order: the scalar fields, the three form references, the
//! form lookup whose result is cast and stored at 0x3c, then the effect
//! count and, per effect, a type byte. Unknown types log the original
//! error line and continue with a null effect.
//!
//! Note: with a null effect the original still stores the owner pointer
//! into it and calls its virtual load — undefined behaviour, not
//! reproduced; both calls are recorded with null markers. Unlike the
//! m02 list, this list's add has no null guard: a null effect is stored
//! like any other value.

use super::m01_small::{construct_hit_effect, PartKind};
use super::{ev, Events};

/// One node of the owner's effect list (head node holds the first
/// effect, exactly as in m02 but without the null guard on add).
pub struct EffectList {
    pub item: Option<PartKind>,
    pub next: Option<Box<EffectList>>,
}

impl EffectList {
    pub fn new(item: Option<PartKind>) -> Self {
        Self { item, next: None }
    }

    pub fn add(&mut self, value: Option<PartKind>) {
        if self.item.is_some() {
            let node = EffectList {
                item: self.item,
                next: self.next.take(),
            };
            self.next = Some(Box::new(node));
            self.item = value;
        } else {
            self.item = value;
        }
    }

    pub fn values(&self) -> Vec<Option<PartKind>> {
        let mut out = vec![self.item];
        let mut cur = &self.next;
        while let Some(node) = cur {
            out.push(node.item);
            cur = &node.next;
        }
        out
    }
}

#[derive(Default)]
pub struct LoadGameOwner {
    pub field_04: u32,
    /// Bytes at 0x10..0x14, read one at a time.
    pub bytes_10_14: [u8; 5],
    pub field_18: u32,
    pub field_1c: u32,
    pub field_20: u32,
    pub ref_24: u32,
    pub ref_28: u32,
    pub ref_44: u32,
    /// Cast lookup result stored at 0x3c (form id when found).
    pub form_3c: Option<u32>,
    pub list_40: Option<Box<EffectList>>,
}

/// Every value the buffer seam supplies, in read order.
pub struct LoadGameInput {
    pub field_04: u32,
    pub bytes_10_14: [u8; 5],
    pub field_1c: u32,
    pub field_20: u32,
    pub field_18: u32,
    /// Reference values read in the order 0x28, 0x24, 0x44.
    pub ref_28: u32,
    pub ref_24: u32,
    pub ref_44: u32,
    pub form_id: u32,
    /// Whether the form lookup found a form (the cast result stored at
    /// 0x3c is null when it did not).
    pub form_found: bool,
    pub effect_count: u32,
    /// One type byte per effect, in read order.
    pub effect_types: Vec<u8>,
}

pub fn load_game_owner(owner: &mut LoadGameOwner, input: &LoadGameInput, events: &mut Events) {
    ev(events, "read:04:4");
    owner.field_04 = input.field_04;
    for i in 0..5 {
        ev(events, &format!("read:{:02x}:1", 0x10 + i));
        owner.bytes_10_14[i] = input.bytes_10_14[i];
    }
    ev(events, "read:1c:4");
    owner.field_1c = input.field_1c;
    ev(events, "read:20:4");
    owner.field_20 = input.field_20;
    ev(events, "read:18:4");
    owner.field_18 = input.field_18;
    ev(events, "read_ref:28");
    owner.ref_28 = input.ref_28;
    ev(events, "read_ref:24");
    owner.ref_24 = input.ref_24;
    ev(events, "read_ref:44");
    owner.ref_44 = input.ref_44;
    ev(events, &format!("read_form_id:{}", input.form_id));
    ev(events, &format!("lookup_form:{}", input.form_id));
    owner.form_3c = if input.form_found {
        ev(events, "cast_form:ok");
        Some(input.form_id)
    } else {
        ev(events, "cast_form:null");
        None
    };
    ev(events, "read_count");
    for i in 0..input.effect_count {
        let kind_byte = input.effect_types[i as usize];
        ev(events, "read:type:1");
        let effect = match kind_byte {
            5 => {
                construct_hit_effect(events);
                Some(PartKind::Type5)
            }
            6 => {
                ev(events, "new:6");
                Some(PartKind::Type6)
            }
            _ => {
                ev(
                    events,
                    &format!("log:SAVELOAD: Unknown magic hit effect type: {kind_byte}"),
                );
                None
            }
        };
        match effect {
            Some(PartKind::Type5) => {
                ev(events, "set_owner:5");
                ev(events, "load_game:5");
            }
            Some(PartKind::Type6) => {
                ev(events, "set_owner:6");
                ev(events, "load_game:6");
            }
            None => {
                ev(events, "set_owner:null");
                ev(events, "load_game:null");
            }
        }
        if owner.list_40.is_none() {
            owner.list_40 = Some(Box::new(EffectList::new(effect)));
            ev(events, "list:new");
        } else {
            owner.list_40.as_mut().unwrap().add(effect);
            ev(events, "list:add");
        }
    }
}
