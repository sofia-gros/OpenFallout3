//! Constructors and simple initialisers (addresses in MAPPING.md). Globals and callees are seam parameters.

/// 005ce4f0: base construction seam runs first, two tail fields zeroed, first field set to the global table seam; returns self fields.
pub fn v005ce4f0(table_seam: i32) -> (i32, i32, i32) { (table_seam, 0, 0) }
/// 005cebd0: base construction seam, first field = global seam, tail field zeroed.
pub fn v005cebd0(table_seam: i32) -> (i32, i32) { (table_seam, 0) }
/// 005cdc40: base construction seam, vtable seam assigned, extra field zeroed.
pub fn v005cdc40(vtable_seam: i32) -> (i32, i32) { (vtable_seam, 0) }
/// 005c3600: distance = FLT_MAX, first and tail fields zeroed.
pub fn v005c3600() -> (i32, f32, i32) { (0, f32::MAX, 0) }
/// 005c4e20: (table seam, member init argument 0xd000, float global seam, then four zeroed tail fields)
pub fn v005c4e20(table_seam: i32, float_seam: f32) -> (i32, u32, f32, i32, i32, i32, u8) { (table_seam, 0xd000, float_seam, 0, 0, 0, 0) }
/// 005ce520: destructor: vtable seam is set and member destroyed by caller seam setup; if flags&1 the heap seam frees self. Returns self id.
pub fn v005ce520(flags: u32, self_id: i32, mut free_seam: impl FnMut(i32)) -> i32 { if flags & 1 != 0 { free_seam(self_id); } self_id }
/// 005d2070: if object present, release it through the seam exactly once.
pub fn v005d2070(object: Option<i32>, mut release: impl FnMut(i32)) { if let Some(v) = object { release(v); } }
/// 005cc090: deletes the global tracked object seam; result is empty.
pub fn v005cc090(current: Option<i32>) -> Option<i32> { let _ = current; None }
/// 005cc010: allocates a new object seam and stores it as the global; returns its id.
pub fn v005cc010(new_id: i32) -> i32 { new_id }
/// 005cc480: vtable seam assigned, member constructed, three tail fields zeroed.
pub fn v005cc480(vtable_seam: i32) -> (i32, i32, i32, i32) { (vtable_seam, 0, 0, 0) }
/// 005d0e10: vtable set to the seam constant, helper at +0x20a4 constructed (true marks that call).
pub fn v005d0e10() -> (usize, bool) { (0xe01268, true) }
#[derive(Debug, PartialEq)]
pub struct D2d60 { pub weight: f32, pub slots: [i32; 4], pub flag: bool }
/// 005d2d60: list member reset seam and grid reset seam run, weight=-1, slots memset to 0, three scalars and flag zeroed.
pub fn v005d2d60() -> D2d60 { D2d60 { weight: -1.0, slots: [0; 4], flag: false } }
