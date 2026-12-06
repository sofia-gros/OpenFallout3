//! Module group D: seven drafted functions from the 0x005a0000 staging file.
//! Hex addresses in comments are evidence pointers to the canon bodies.

use crate::av_table::AV_REGISTRATIONS;
use crate::measured_b::{register_actor_value, ActorValueInfo};

// ---- 0x005b05f0: decal effect constructor ------------------------------------
// Trace: base constructed with (a0, a1) first (seam), then assignments in
// canon order: f28=0, p1C=0, f24=0, p2C=a3, f30=a3.f18, f38..f4C=a4..a9,
// f50=a10, f54=a11, f60=a12, f5C=0, f58=a2.f30.
pub struct DecalCtorArgs {
    pub a3_field18: usize,
    pub a4: i32,
    pub a5: i32,
    pub a6: i32,
    pub a7: i32,
    pub a8: i32,
    pub a9: i32,
    pub a10: f32,
    pub a11: f32,
    pub a12: i32,
    pub a2_field30: usize,
}

#[derive(Default)]
pub struct DecalEffectObj {
    pub flag28: u8,
    pub ptr1c: usize,
    pub unk24: i32,
    pub ptr2c: usize,
    pub field30: usize,
    pub unk38: i32,
    pub unk3c: i32,
    pub unk40: i32,
    pub unk44: i32,
    pub unk48: i32,
    pub unk4c: i32,
    pub unk50: f32,
    pub unk54: f32,
    pub unk58: usize,
    pub unk5c: i32,
    pub unk60: i32,
}

// 0x005b05f0
pub fn construct_decal_effect<S: FnMut()>(mut base_ctor: S, a3: usize, args: &DecalCtorArgs) -> DecalEffectObj {
    base_ctor();
    let mut o = DecalEffectObj::default();
    o.flag28 = 0;
    o.ptr1c = 0;
    o.unk24 = 0;
    o.ptr2c = a3;
    o.field30 = args.a3_field18;
    o.unk38 = args.a4;
    o.unk3c = args.a5;
    o.unk40 = args.a6;
    o.unk44 = args.a7;
    o.unk48 = args.a8;
    o.unk4c = args.a9;
    o.unk50 = args.a10;
    o.unk54 = args.a11;
    o.unk60 = args.a12;
    o.unk5c = 0;
    o.unk58 = args.a2_field30;
    o
}

