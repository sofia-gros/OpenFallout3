//! その6: 小型の述語・取得・転送群。

/// 0x006f3a10: メニューオブジェクトがあり、フラグ bit0 が無く、内部判定が真なら 1。
pub fn menu_check(menu: Option<(u32, bool)>) -> i32 {
    if let Some((flags, inner)) = menu {
        if flags & 1 == 0 && inner {
            return 1;
        }
    }
    0
}

/// 0x006f4b50: テーブル判定 || データ判定A || !データ判定B || データ判定C（短絡順）。
pub fn combined_check(
    table: &mut dyn FnMut() -> bool,
    a: &mut dyn FnMut() -> bool,
    b: &mut dyn FnMut() -> bool,
    c: &mut dyn FnMut() -> bool,
) -> bool {
    if table() || a() || !b() || c() {
        return true;
    }
    false
}

/// 0x006f4bb0: 子が type=0x39 かつ flags bit0 を持つときだけ子を返す。
pub fn typed_child_a(child: Option<(u8, u8, u32)>) -> u32 {
    let mut result = 0;
    if let Some((ty, flags, id)) = child {
        if ty == 0x39 {
            if flags & 1 == 0 {
                return result;
            }
            result = id;
        }
    }
    result
}

/// 0x006f4c30: 対象があれば位置・回転（z=scale）・対象を書き出して真。
pub fn placement_query(
    object: Option<u32>,
    position: [f32; 3],
    scale: f32,
) -> Option<([f32; 3], [f32; 3], u32)> {
    let obj = object?;
    Some((position, [0.0, 0.0, scale], obj))
}

/// 0x006f4d10: 対象があれば値をトリガー seam へ転送する。
pub fn forward_trigger(target: Option<&mut dyn FnMut(u32)>, value: u32) {
    if let Some(t) = target {
        t(value);
    }
}

/// 0x006f5580: プロセス経由の情報が有効なら部品側の情報を優先して返す。
pub fn process_info(process: Option<Option<(u32, bool)>>, part_info: u32) -> u32 {
    let mut result = 0;
    if let Some(info) = process {
        if let Some((info_id, valid)) = info {
            result = info_id;
            if valid {
                result = part_info;
            }
        }
    }
    result
}

/// 0x006f5600: 現在値0なら1。value が現在値を上限幅より大きく上回り、対象が無いか
/// そのフラグ bit1(0x2 ではなく unk1E&1) が無ければ 1。それ以外は 0。
pub fn threshold_check(current: u32, value: u32, limit: u32, probe: &mut dyn FnMut() -> Option<u32>) -> u8 {
    let mut result = 0u8;
    if current == 0 {
        result = 1;
    } else if value > current && value - current > limit {
        let obj = probe();
        if obj.is_none() || obj.map(|f| f & 1).unwrap_or(0) == 0 {
            result = 1;
        }
    }
    result
}
