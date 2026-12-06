//! 第一群その3: 格納値の選択、述語、範囲フラグ、セル走査。
//! 未同定の呼び先は seam クロージャで受け取り、原典の呼び出し順・回数を保つ。

/// 0x006f4580: データが無い場合は 0、ビット4が立っていれば格納値、そうでなければ取得元を引く。
pub fn stored_value_flag4(data: Option<(u32, f32)>, source: impl Fn() -> f32) -> f32 {
    match data {
        None => 0.0,
        Some((flags, stored)) => {
            if (flags >> 4) & 1 != 0 {
                stored
            } else {
                source()
            }
        }
    }
}

/// 0x006f4710: データが無い場合は 0、ビット9が立っていれば格納値、そうでなければ取得元を引く。
pub fn stored_value_flag9(data: Option<(u32, f32)>, source: impl Fn() -> f32) -> f32 {
    match data {
        None => 0.0,
        Some((flags, stored)) => {
            if (flags >> 9) & 1 != 0 {
                stored
            } else {
                source()
            }
        }
    }
}

/// 0x006f44e0: データが無い場合は 0、ビット15が立っていれば格納値、そうでなければ取得元を引く。
pub fn stored_value_flag15(data: Option<(u32, f32)>, source: impl Fn() -> f32) -> f32 {
    match data {
        None => 0.0,
        Some((flags, stored)) => {
            if (flags >> 15) & 1 != 0 {
                stored
            } else {
                source()
            }
        }
    }
}

/// 0x006f9d10: 判定が偽なら格納値を返し、真なら 1.0 を返す。
pub fn fallback_value(check: impl Fn() -> bool, stored: f32) -> f32 {
    if !check() {
        return stored;
    }
    1.0
}

/// 0x006f8f50: (取得0x1d==0 または 取得0x1e==0) かつ 取得0x48==0 のとき真。
/// 短絡評価の順序と呼び出し回数は原典どおり。
pub fn idle_check(get: &mut dyn FnMut(i32) -> f32) -> bool {
    if (get(0x1d) == 0.0 || get(0x1e) == 0.0) && get(0x48) == 0.0 {
        return true;
    }
    false
}

/// 0x006fc850: 処理対象かどうかの複合述語。
/// 呼び先は全て seam。原典の再取得（2回呼ばれる取得系）も回数どおり再現する。
/// 注: プロセスが無いのに末尾の取得を呼ぶ分岐は原典では無効参照であり、一致対象外として記録のみ（seam が受ける）。
#[allow(clippy::too_many_arguments)]
pub fn process_predicate(
    has_process: bool,
    self_dead: &mut dyn FnMut() -> bool,
    field_19c: i32,
    field_fc: i32,
    process_ready: &mut dyn FnMut() -> bool,
    base_present: bool,
    base_flag1: bool,
    self_z: f32,
    other_z: f32,
    process_object: &mut dyn FnMut() -> Option<(u32, u16)>,
    mode: &mut dyn FnMut() -> i32,
    get_data: &mut dyn FnMut() -> Option<bool>,
    process_height: &mut dyn FnMut() -> f32,
) -> bool {
    let mut result = false;
    if !has_process && !self_dead() && field_19c != 9 && field_fc != 3 && process_ready() {
        return false;
    }
    if base_present && base_flag1 {
        if (self_z - other_z).abs() > 90.0 {
            return false;
        }
    }
    if has_process && process_object().is_some() {
        let obj = process_object();
        if let Some((flags_word, flags_short)) = obj {
            if ((flags_word >> 12) as u8 & 1) != 0 {
                if ((flags_short >> 1) as u8 & 1) == 0 {
                    return false;
                }
            }
        }
    }
    if mode() == 4 || mode() == 0 {
        if get_data().is_none() || get_data().map(|ok| !ok).unwrap_or(false) {
            if process_height() <= 0.0 {
                result = true;
            }
        }
    }
    result
}

/// 範囲判定の対象参照。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeRef {
    pub is_actor: bool,
    pub dist: f32,
    pub process_state: Option<u32>,
    pub is_player: bool,
}

/// 0x006fb0f0: 距離と状態からフラグ 0x100／0x200 を付け替える。
pub fn range_flags(
    flags: u32,
    range: f32,
    target: Option<&RangeRef>,
    near_of: &mut dyn FnMut(f32) -> f32,
    far_of: &mut dyn FnMut(f32) -> f32,
    self_check: &mut dyn FnMut() -> bool,
) -> u32 {
    let mut result = flags;
    if let Some(info) = target {
        if info.is_actor {
            let dist = info.dist;
            let near_range = near_of(range);
            let far_range = far_of(range);
            let state = info.process_state.unwrap_or(0);
            if dist < near_range && (state & 0xf) == 0 {
                result &= !0x200;
                result |= 0x100;
            } else if self_check() {
                if (state & 0x500) == 0x400
                    || dist > far_range
                    || (info.is_player && (result & 0x800) != 0)
                    || (state & 0x200) != 0
                {
                    result &= !0x100;
                    result |= 0x200;
                }
            }
        }
    }
    result
}

/// ビットマスク（ワード配列）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CellMask {
    pub bits: Vec<u32>,
}

impl CellMask {
    pub fn is_set(&self, i: u32) -> bool {
        let w = (i >> 5) as usize;
        (self.bits[w] & (1u32 << (i - ((w as u32) << 5)))) != 0
    }
    pub fn set(&mut self, i: u32) {
        let w = (i / 32) as usize;
        self.bits[w] |= 1u32 << (i - (w as u32) * 32);
    }
}

/// 0x006f0a30: 未設定のセル中心が半径内なら設定し、設定済み総数が閾値以上か返す。
pub fn cell_scan(
    mask: &mut CellMask,
    total: u32,
    center: [f32; 3],
    offset: [f32; 3],
    fetch: &mut dyn FnMut(u32) -> [f32; 3],
    radius: f32,
    threshold: i32,
) -> bool {
    let mut count: i32 = 0;
    for i in 0..total {
        if mask.is_set(i) {
            count += 1;
            continue;
        }
        let mut pt = fetch(i);
        pt[0] += offset[0];
        pt[1] += offset[1];
        pt[2] += offset[2];
        let d = [pt[0] - center[0], pt[1] - center[1], pt[2] - center[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if len < radius {
            mask.set(i);
            count += 1;
        }
    }
    count >= threshold
}
