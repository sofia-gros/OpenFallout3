// 00574340 / 0056c6e0: phantom creation. Filter = (group << 16) | constant
// (0x28 for 00574340, 0x27 for 0056c6e0); shape handle taken when allocation
// succeeded; identity transform; owner group stored; active flag set.
pub struct PhantomInit { pub filter: i32, pub group: i32, pub shape_present: bool, pub active: bool }
pub fn phantom_00574340(radius: f32, group: i32, shape_ok: bool) -> PhantomInit {
    let _ = radius;
    PhantomInit { filter: (group << 16) | 0x28, group, shape_present: shape_ok, active: true }
}
pub fn phantom_0056c6e0(radius: f32, group: i32, shape_ok: bool) -> PhantomInit {
    let _ = radius;
    PhantomInit { filter: (group << 16) | 0x27, group, shape_present: shape_ok, active: true }
}
