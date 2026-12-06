//! Module m01: three small bodies — a flag toggle, a zero-argument
//! forward to an already-drafted callee, and a hit-effect constructor
//! drafted in this lane because both of its callers live in this wave.

use super::{ev, Events};

/// Identity tag for the two part/effect kinds the load functions in
/// m02/m03 construct: kind 5 (constructed by the function drafted below
/// at 0x006b2820) and kind 6 (constructor already drafted by an earlier
/// lane at 0x006b59f0). Only identity and null-ness matter to the traces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Type5,
    Type6,
}

// 0x006a8f80: set or clear bit 0x100000 of the flags word stored at
// offset 0x294 of the owner object. The branch is on the argument only;
// no other field is touched.
pub fn set_flag_bit_100000(flags: &mut u32, on: bool) {
    if on {
        *flags |= 0x100000;
    } else {
        *flags &= !0x100000u32;
    }
}

// 0x006b0130: answer the owner's zero-value query by forwarding to the
// callee at 0x006aff40 (already drafted by an earlier lane) with the
// constant argument 0, returning its result unchanged.
pub fn query_with_zero(query: &mut dyn FnMut(i32) -> bool) -> bool {
    query(0)
}

// 0x006b2820: hit-effect constructor (callee of the two load functions in
// m02/m03, drafted here because it was still unported). Construction
// order: the base part is constructed first (seam event), the trailing
// field is zeroed by the initializer, then the body assigns, in order:
// first smart pointer = null, second smart pointer = null, flag at 0x29
// = false, field at 0x2c = 0, flag at 0x28 = false. Assigning null to a
// freshly-null smart pointer performs no refcount traffic in the
// original (old == new), so no release/acquire events occur.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitEffectConstructed {
    /// Smart-pointer field at 0x30 (null after construction).
    pub pointer_30: Option<u32>,
    /// Smart-pointer field at 0x34 (null after construction).
    pub pointer_34: Option<u32>,
    /// Flag byte at 0x28.
    pub flag_28: bool,
    /// Flag byte at 0x29.
    pub flag_29: bool,
    /// Field at 0x2c.
    pub field_2c: i32,
    /// Field at 0x38, zeroed by the initializer before the body runs.
    pub field_38: i32,
}

pub fn construct_hit_effect(events: &mut Events) -> HitEffectConstructed {
    ev(events, "base_ctor");
    let mut made = HitEffectConstructed {
        field_38: 0,
        ..Default::default()
    };
    ev(events, "init:38=0");
    made.pointer_30 = None;
    ev(events, "assign:30=null");
    made.pointer_34 = None;
    ev(events, "assign:34=null");
    made.flag_29 = false;
    ev(events, "assign:29=false");
    made.field_2c = 0;
    ev(events, "assign:2c=0");
    made.flag_28 = false;
    ev(events, "assign:28=false");
    made
}
