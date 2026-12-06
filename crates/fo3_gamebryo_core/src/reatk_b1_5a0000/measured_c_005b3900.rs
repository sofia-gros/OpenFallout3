// ---- 0x005b3900: attach-effect constructor ---------------------------------
// Trace: base constructed with (first, second); the self-reference member
// is initialised then immediately zeroed; other = target; the +0x24 member
// is initialised via its routine; raw = data; +0x58 = 0.
pub struct AttachEffect {
    pub self_ref: usize,
    pub other: usize,
    pub raw: usize,
    pub tail58: i32,
}

// 0x005b3900
pub fn construct_attach_effect<S: FnMut(), T: FnMut()>(
    mut base_ctor: S,
    mut member_init: T,
    data: usize,
    target: usize,
) -> AttachEffect {
    base_ctor();
    let mut fx = AttachEffect { self_ref: usize::MAX, other: 0, raw: 0, tail58: -1 };
    fx.self_ref = 0;
    fx.other = target;
    member_init();
    fx.raw = data;
    fx.tail58 = 0;
    fx
}

