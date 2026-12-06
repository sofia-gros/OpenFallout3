//! Module m02: the save-data load at 0x006a1bf0. Field reads run in the
//! original order (raw reads for most fields, the alternate reader for
//! the three fields stored to 0x28 / 0x24 / 0x3c, each stored right after
//! its own read). Version gates: the part list is read only at
//! version >= 42, the flags word only at version >= 72, and a legacy
//! byte at version >= 65 (below 72) sets flags bits 0b110 when non-zero.
//!
//! Note: for a part type other than 5 or 6 the original still calls the
//! part's virtual load through a null pointer. That is undefined
//! behaviour in the original and is not reproduced; the call is recorded
//! with a null marker so the sequence stays visible.

use super::m01_small::{construct_hit_effect, PartKind};
use super::{ev, Events};

/// One node of the owner's part list. The head node itself holds the
/// first part; adding shifts the current head value into a fresh node.
pub struct PartList {
    pub data: Option<PartKind>,
    pub next: Option<Box<PartList>>,
}

impl PartList {
    pub fn new(data: Option<PartKind>) -> Self {
        Self { data, next: None }
    }

    /// Original add-to-head: a null value returns at once; a non-empty
    /// head moves its value into a new second node before storing.
    pub fn add_head(&mut self, value: Option<PartKind>) {
        if value.is_none() {
            return;
        }
        if self.data.is_some() {
            let node = PartList {
                data: self.data,
                next: self.next.take(),
            };
            self.next = Some(Box::new(node));
            self.data = value;
        } else {
            self.data = value;
        }
    }

    /// Values in list order (head first), for tests.
    pub fn values(&self) -> Vec<Option<PartKind>> {
        let mut out = vec![self.data];
        let mut cur = &self.next;
        while let Some(node) = cur {
            out.push(node.data);
            cur = &node.next;
        }
        out
    }
}

#[derive(Default)]
pub struct LoadOwner {
    pub field_04: u32,
    /// Bytes at 0x10..0x14, read one at a time.
    pub bytes_10_14: [u8; 5],
    pub field_1c: u32,
    pub field_20: u32,
    pub field_24: u32,
    pub field_28: u32,
    pub field_3c: u32,
    pub flags: u32,
    pub parts: Option<Box<PartList>>,
}

/// Every value the reader seam supplies, in read order.
pub struct LoadInput {
    pub field_04: u32,
    pub bytes_10_14: [u8; 5],
    pub field_1c: u32,
    pub field_20: u32,
    /// Read through the alternate reader, stored to field 0x28.
    pub signed_a: u32,
    /// Read through the alternate reader, stored to field 0x24.
    pub signed_h: u32,
    /// Read through the alternate reader, stored to field 0x3c.
    pub signed_f: u32,
    pub version: u8,
    pub part_count: u8,
    /// One type byte per part, in read order.
    pub part_types: Vec<u8>,
    pub legacy_byte: u8,
    pub flags_value: u32,
}

pub fn load_owner(owner: &mut LoadOwner, input: &LoadInput, arg: u32, events: &mut Events) {
    ev(events, "read_raw:04:4");
    owner.field_04 = input.field_04;
    for i in 0..5 {
        ev(events, &format!("read_raw:{:02x}:1", 0x10 + i));
        owner.bytes_10_14[i] = input.bytes_10_14[i];
    }
    ev(events, "read_raw:1c:4");
    owner.field_1c = input.field_1c;
    ev(events, "read_raw:20:4");
    owner.field_20 = input.field_20;
    ev(events, "read_signed:4");
    owner.field_28 = input.signed_a;
    ev(events, "read_signed:4");
    owner.field_24 = input.signed_h;
    ev(events, "read_signed:4");
    owner.field_3c = input.signed_f;
    if input.version >= 42 {
        ev(events, "read_raw:count:1");
        for b in 0..input.part_count {
            let kind_byte = input.part_types[b as usize];
            ev(events, "read_raw:type:1");
            let part = match kind_byte {
                5 => {
                    construct_hit_effect(events);
                    Some(PartKind::Type5)
                }
                6 => {
                    ev(events, "new:6");
                    Some(PartKind::Type6)
                }
                _ => None,
            };
            match part {
                Some(PartKind::Type5) => ev(events, &format!("load_part:5:{arg}")),
                Some(PartKind::Type6) => ev(events, &format!("load_part:6:{arg}")),
                None => ev(events, &format!("load_part:null:{arg}")),
            }
            if owner.parts.is_none() {
                owner.parts = Some(Box::new(PartList::new(part)));
                ev(events, "list:new");
            } else {
                owner.parts.as_mut().unwrap().add_head(part);
                ev(events, "list:add_head");
            }
        }
    }
    if input.version >= 72 {
        ev(events, "read_raw:flags:4");
        owner.flags = input.flags_value;
    } else if input.version >= 65 {
        ev(events, "read_raw:legacy:1");
        if input.legacy_byte != 0 {
            owner.flags |= 6;
            ev(events, "set_legacy");
        }
    }
}
