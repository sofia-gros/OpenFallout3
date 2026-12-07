//! Module m12: VV-87 drafts for the five previously undrafted rows of this
//! block (four bodies here; the fifth row is a marker, see the status file).

// ---- v007f1410: package-data save size: take the base size from the base
// size seam, add 8, and return it. The addition is on an unsigned 16-bit
// value, so it wraps.
pub fn v007f1410(base_size: &dyn Fn() -> u16) -> u16 {
    let r = base_size();
    r.wrapping_add(8)
}

// ---- Shared shape for the two single-field utility objects below: only a
// vtable word is modelled; the payload word exists so tests can prove the
// destructor-style bodies touch nothing else.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct VtableObj {
    pub vtable: u32,
    pub payload: i32,
}

/// Address of the first utility class's base vtable in the original data.
pub const BASE_VTABLE_FIRST: u32 = 0x00e2_0034;
/// Address of the second utility class's base vtable in the original data.
pub const BASE_VTABLE_SECOND: u32 = 0x00e2_00a8;

// ---- v007f9320: destructor-style body: reset only the vtable word to the
// base class vtable. No other field is written.
pub fn v007f9320(obj: &mut VtableObj) {
    obj.vtable = BASE_VTABLE_FIRST;
}

// ---- v007f9940: destructor-style body: reset only the vtable word to this
// class's base vtable. No other field is written.
pub fn v007f9940(obj: &mut VtableObj) {
    obj.vtable = BASE_VTABLE_SECOND;
}

// ---- v00ec1570: player-state reset: five integer fields to 0, the scale
// float to 1.0, the other two floats to 0.0, the last integer to 0 and the
// flag to false, written in body order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PlayerState {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
    pub e: i32,
    pub f: f32,
    pub g: f32,
    pub h: f32,
    pub i: i32,
    pub j: bool,
}

pub fn v00ec1570(p: &mut PlayerState) {
    p.a = 0;
    p.b = 0;
    p.c = 0;
    p.d = 0;
    p.e = 0;
    p.f = 1.0;
    p.g = 0.0;
    p.h = 0.0;
    p.i = 0;
    p.j = false;
}
