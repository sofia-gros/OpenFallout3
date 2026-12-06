//! REATK-R3: 原典ファイル f3iso_006d3130 系の1行の下書き。
//! 根拠: f3_decomp の当該本体。識別子復号は移植済み依存の seam。

/// 屋外レコード（原典の Exterior 形）: 参照ID、位置12バイト、回転12バイト、
/// ワールドID、セル座標 x/y。
#[derive(Clone, Debug)]
pub struct ExteriorRec {
    /// 参照IDの3バイト
    pub ref_id: [u8; 3],
    /// 位置（12バイト、そのままコピーされる）
    pub pos: [u8; 12],
    /// 回転（12バイト、そのままコピーされる）
    pub rot: [u8; 12],
    /// ワールドIDの3バイト
    pub world_id: [u8; 3],
    /// セル座標 x
    pub x: i16,
    /// セル座標 y
    pub y: i16,
}

/// 復号後のレコード。
#[derive(Clone, Debug, Default)]
pub struct DecodedRec {
    /// 復号した参照ID
    pub ref_id: u32,
    /// セルID（本体が 0 を代入）
    pub cell: u32,
    /// 復号したワールドID
    pub world: u32,
    /// セル座標 x
    pub x: i32,
    /// セル座標 y
    pub y: i32,
    /// 位置（12バイトを float 3個としてコピー）
    pub pos: [f32; 3],
    /// 回転（12バイトを float 3個としてコピー）
    pub rot: [f32; 3],
    /// フラグ（本体が 0 を代入）
    pub flag: u8,
}

/// 屋外レコードの復号。本体の代入順どおり:
/// ref復号、cell=0、world復号、x、y、posコピー、rotコピー、flag=0。
pub fn decode_exterior(dec: &mut DecodedRec, r: &ExteriorRec, decode_id: &dyn Fn(&[u8; 3]) -> u32) {
    dec.ref_id = decode_id(&r.ref_id);
    dec.cell = 0;
    dec.world = decode_id(&r.world_id);
    dec.x = r.x as i32;
    dec.y = r.y as i32;
    dec.pos = [
        f32::from_le_bytes(r.pos[0..4].try_into().unwrap()),
        f32::from_le_bytes(r.pos[4..8].try_into().unwrap()),
        f32::from_le_bytes(r.pos[8..12].try_into().unwrap()),
    ];
    dec.rot = [
        f32::from_le_bytes(r.rot[0..4].try_into().unwrap()),
        f32::from_le_bytes(r.rot[4..8].try_into().unwrap()),
        f32::from_le_bytes(r.rot[8..12].try_into().unwrap()),
    ];
    dec.flag = 0;
}
