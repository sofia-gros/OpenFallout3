//! p02: split from m02 for the 400-line module rule.

// ---- 0x00460660: large constructor ----

/// Map stub created by the constructor with hash size 101.
pub struct MapStub {
    /// Hash size passed at creation.
    pub hash_size: u32,
    /// Entry count (0 at creation).
    pub count: u32,
    /// Whether the bucket array was zero-filled.
    pub buckets_zeroed: bool,
}

/// 0x00460660: the large object built by the constructor. Field order in
/// the body: member-init fields (108, 12c) are 0 before the body runs.
pub struct BigCtor {
    /// +0x00 byte, set to 0.
    pub flag_00: u8,
    /// +0x04, set to 0.
    pub field_04: i32,
    /// +0x08 smart pointer, assigned null.
    pub ptr_08: Option<usize>,
    /// +0x0c, set to 0.
    pub field_0c: i32,
    /// +0x10 point, set from the global point seam constant.
    pub point_10: [f32; 3],
    /// +0x1c point, set from the same global.
    pub point_1c: [f32; 3],
    /// +0x28 array, zero-filled.
    pub arr_28: [i32; 8],
    /// +0x48 float, set to 0.0.
    pub field_48: f32,
    /// +0x4c array, filled with 0xff bytes (-1 each).
    pub arr_4c: [i32; 4],
    /// +0x5c array, filled with 0xff bytes.
    pub arr_5c: [i32; 8],
    /// +0x7c array, filled with 0xff bytes.
    pub arr_7c: [i32; 8],
    /// +0x9c array, filled with 0xff bytes.
    pub arr_9c: [i32; 4],
    /// +0xac array, filled with 0xff bytes.
    pub arr_ac: [i32; 8],
    /// +0xcc byte, set to (char)0xff.
    pub flag_cc: i8,
    /// +0xcd bool, set to false.
    pub flag_cd: bool,
    /// +0xd0 float, set to 0.0.
    pub field_d0: f32,
    /// +0xd8 smart pointer, assigned null.
    pub ptr_d8: Option<usize>,
    /// +0xdc map, newly created with hash size 101.
    pub map_dc: Option<MapStub>,
    /// +0xe0 array, zero-filled.
    pub arr_e0: [i32; 8],
    /// +0x100, set to 0.
    pub field_100: i32,
    /// +0x104 smart pointer (default null, untouched by the body).
    pub ptr_104: Option<usize>,
    /// +0x108, member-initialized to 0.
    pub field_108: i32,
    /// +0x10c float, set to 1.0.
    pub field_10c: f32,
    /// +0x110 float, set to 1.0.
    pub field_110: f32,
    /// +0x114 byte, set to 0.
    pub flag_114: u8,
    /// +0x116 short, set to 0xff (255).
    pub field_116: i16,
    /// +0x118 smart pointer, assigned null.
    pub ptr_118: Option<usize>,
    /// +0x11c smart pointer, assigned null.
    pub ptr_11c: Option<usize>,
    /// +0x120 smart pointer pair, both assigned null.
    pub ptr_120: [Option<usize>; 2],
    /// +0x128 smart pointer (default null, untouched by the body).
    pub ptr_128: Option<usize>,
    /// +0x12c, member-initialized to 0.
    pub field_12c: i32,
}

impl BigCtor {
    /// 0x00460660: `global_point` is the unidentified global point
    /// constant (seam input). Body assignments run in canon order.
    pub fn new(global_point: [f32; 3]) -> Self {
        Self {
            flag_00: 0,
            field_04: 0,
            ptr_08: None,
            field_0c: 0,
            point_10: global_point,
            point_1c: global_point,
            arr_28: [0; 8],
            field_48: 0.0,
            arr_4c: [-1; 4],
            arr_5c: [-1; 8],
            arr_7c: [-1; 8],
            arr_9c: [-1; 4],
            arr_ac: [-1; 8],
            flag_cc: -1,
            flag_cd: false,
            field_d0: 0.0,
            ptr_d8: None,
            map_dc: Some(MapStub { hash_size: 101, count: 0, buckets_zeroed: true }),
            arr_e0: [0; 8],
            field_100: 0,
            ptr_104: None,
            field_108: 0,
            field_10c: 1.0,
            field_110: 1.0,
            flag_114: 0,
            field_116: 0xff,
            ptr_118: None,
            ptr_11c: None,
            ptr_120: [None, None],
            ptr_128: None,
            field_12c: 0,
        }
    }
}
