//! パス制御の下書き。
//!
//! 曲線キーの微分長・積分長・全体長、時刻からキー区間への変換、
//! 複製・読み込み・等価判定などを表す。

pub fn process_clone(has_path: bool, has_interp: bool,
    base: &mut dyn FnMut(), path: &mut dyn FnMut(), interp: &mut dyn FnMut()) {
    base();
    if has_path {
        path();
        if has_interp { interp(); }
    }
}

/// インデックス付きコールバック。内側データが無い場合だけ
/// 種別表シームを添字 0 で呼び、引数オブジェクトをそのまま返す。
/// 内側がある場合は読み取りだけでコールバックは呼ばれない。
pub fn invoke_indexed_callback(has_inner: bool, value: f32, out: &mut [f32; 3],
    table: &mut dyn FnMut(u32, f32, usize, usize, &mut [f32; 3])) -> bool {
    if !has_inner {
        table(0, value, 0, 0, out);
    }
    true
}

/// キー微分の長さ。データが無ければ種別・要素寸法は 0 とし、
/// 微分シームで得た 3 成分の二乗和の平方根を返す。
pub fn key_derivative_length(has_data: bool, request_type: u32, key_size: usize,
    key1: u32, key2: u32, time: f32,
    deriv: &mut dyn FnMut(u32, f32, usize, usize) -> [f32; 3]) -> f32 {
    let (rt, sz) = if has_data { (request_type, key_size) } else { (0, 0) };
    let d = deriv(rt, time, (key1 as usize) * sz, (key2 as usize) * sz);
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// 5 点求積による区間長。標本点と重みは名前つきシーム（外部表）。
/// 標本時刻は節点×倍率、合計に最後に倍率を掛ける。
pub fn integrate_segment(nodes: &[f32; 5], weights: &[f32; 5], scale: f32,
    deriv_len: &mut dyn FnMut(f32) -> f32) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..5 {
        let t = nodes[i] * scale;
        sum += deriv_len(t) * weights[i];
    }
    sum * scale
}

/// パス制御の等価判定に使うスカラー欄群。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathScalars {
    /// 欄 4c。
    pub f4c: f32,
    /// 欄 60。
    pub f60: f32,
    /// 欄 50。
    pub f50: f32,
    /// 欄 54。
    pub f54: f32,
    /// 欄 58。
    pub f58: f32,
    /// ビット群（添字 0..=6）。
    pub bits: [bool; 7],
}

/// 等価判定。基底不一致、部分長配列の有無不一致、内容不一致、
/// スカラー欄とビット群の不一致の順に偽を返し、全て一致すれば真。
pub fn path_controllers_equal(base_equal: bool,
    lengths: Option<&[u32]>, other_lengths: Option<&[u32]>, item_count: usize,
    a: &PathScalars, b: &PathScalars) -> bool {
    if !base_equal { return false; }
    match (lengths, other_lengths) {
        (Some(_), None) | (None, Some(_)) => return false,
        _ => {}
    }
    if let (Some(x), Some(y)) = (lengths, other_lengths) {
        if x[..item_count] != y[..item_count] { return false; }
    }
    !(a.f4c != b.f4c || a.bits[0] != b.bits[0] || a.bits[1] != b.bits[1]
        || a.f60 != b.f60 || a.bits[2] != b.bits[2] || a.bits[3] != b.bits[3]
        || a.bits[4] != b.bits[4] || a.bits[5] != b.bits[5]
        || a.f50 != b.f50 || a.f54 != b.f54 || a.f58 != b.f58 || a.bits[6] != b.bits[6])
}

/// 全体長の遅延計算。全体長が負の場合だけ部分長配列を作り直す。
/// 先頭は 0、以後は区間積分の累積。全体長は最終要素。
pub fn total_length(state_total: f32, key_count: usize,
    segment: &mut dyn FnMut(u32, u32) -> f32) -> (f32, Vec<f32>) {
    if state_total >= 0.0 { return (state_total, Vec::new()); }
    let mut lengths = vec![0.0f32; key_count];
    if key_count == 0 { return (state_total, lengths); }
    lengths[0] = 0.0;
    for i in 0..key_count.saturating_sub(1) {
        let seg = segment(i as u32, (i + 1) as u32);
        lengths[i + 1] = lengths[i] + seg;
    }
    (lengths[key_count - 1], lengths)
}

/// 剰余（符号は被除数に従う浮動小数の剰余）。
pub fn path_remainder(a: f32, b: f32) -> f32 { a % b }

/// 時刻からキー区間と局所パラメータを求める。
/// 0 は先頭区間、負は剰余で正へ寄せ、1 は末尾区間、1 超は剰余を取る。
/// 通常は距離比例で区間を探し、ニュートン反復（最大 32 回、許容誤差はシーム）で詰める。
#[allow(clippy::too_many_arguments)]
pub fn find_keys_for_time(time_in: f32, key_count: usize, total: f32, lengths: &[f32],
    tolerance: f32, segment_len: &mut dyn FnMut(u32, u32, f32) -> f32,
    deriv_len: &mut dyn FnMut(u32, u32, f32) -> f32) -> (u32, u32, f32) {
    let mut time = time_in;
    if time == 0.0 { return (0, 1, 0.0); }
    if time < 0.0 { time = path_remainder(time, 1.0) + 1.0; }
    if time == 1.0 { return ((key_count - 2) as u32, (key_count - 1) as u32, 1.0); }
    if time > 1.0 { time = path_remainder(time, 1.0); }
    let distance = time * total;
    let mut i = 0usize;
    let mut second = 1usize;
    let mut base = 0.0f32;
    let mut t = 0.0f32;
    while i < key_count - 1 {
        if lengths[second] >= distance {
            base = distance - lengths[i];
            t = base / (lengths[second] - lengths[i]);
            break;
        }
        i += 1;
        second += 1;
    }
    let mut iteration = 0;
    loop {
        let error = segment_len(i as u32, second as u32, t) - base;
        if error.abs() <= tolerance { break; }
        t -= error / deriv_len(i as u32, second as u32, t);
        iteration += 1;
        if iteration >= 32 { break; }
    }
    (i as u32, second as u32, t)
}

/// キー時刻列から区間を探す。前回位置から走査し、末尾まで行ったら先頭へ戻る。
/// 時刻列シームは (件数, 時刻取得) を表す。
pub fn find_keys_by_key_time(time: f32, count: usize, last: usize,
    key_time: &dyn Fn(usize) -> f32) -> (usize, usize, f32, usize) {
    if time <= key_time(0) { return (0, 1, 0.0, last); }
    if time >= key_time(count - 1) { return (count - 2, count - 1, 1.0, last); }
    let mut idx = last;
    let mut first = true;
    let mut new_last = last;
    let mut next = 0usize;
    let mut found = false;
    while idx < count - 1 {
        if time == key_time(idx) {
            new_last = idx; next = idx + 1; found = true; break;
        } else if key_time(idx) < time && time < key_time(idx + 1) {
            new_last = idx; next = idx + 1; found = true; break;
        }
        if idx == count - 2 && first { idx = 0; first = false; } else { idx += 1; }
    }
    let _ = found;
    let frac = (time - key_time(idx)) / (key_time(next) - key_time(idx));
    (idx, next, frac, new_last)
}

/// 追従モードでは距離ベースの区間探索へ委ね、それ以外はキー時刻探索を行う振り分け。
#[allow(clippy::too_many_arguments)]
pub fn find_keys_dispatch(follow: bool, time: f32, key_count: usize, total: f32,
    lengths: &[f32], tolerance: f32, count: usize, last: usize,
    key_time: &dyn Fn(usize) -> f32,
    segment_len: &mut dyn FnMut(u32, u32, f32) -> f32,
    deriv_len: &mut dyn FnMut(u32, u32, f32) -> f32) -> (usize, usize, f32, usize) {
    if follow {
        let (a, b, f) = find_keys_for_time(time, key_count, total, lengths, tolerance, segment_len, deriv_len);
        return (a as usize, b as usize, f, a as usize);
    }
    find_keys_by_key_time(time, count, last, key_time)
}

/// ストリーム読み込みのフィールド順序を表す記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadStep {
    /// 基底読み込み。
    Base,
    /// 版数による旧式フラグ取得。
    LegacyFlags,
    /// 欄 34。
    Field34,
    /// モード欄（60 へ）。
    Mode,
    /// 欄 50。
    Field50,
    /// 欄 54。
    Field54,
    /// 欄 58。
    Field58,
    /// リンク読み込み。
    Link,
}

/// 版数で分岐する読み込み手順。旧版では旧式フラグ欄から 5 ビットずらして欄 34 を得て、
/// それ以外では直接読む。以後モード・3 欄・リンク 2 回の順。
pub fn load_step_order(version: u32) -> Vec<LoadStep> {
    let mut v = vec![LoadStep::Base];
    if version < 0x0a000102 { v.push(LoadStep::LegacyFlags); } else { v.push(LoadStep::Field34); }
    v.extend([LoadStep::Mode, LoadStep::Field50, LoadStep::Field54, LoadStep::Field58, LoadStep::Link, LoadStep::Link]);
    v
}

/// 生バイト読み込みの並び（位置, 寸法）。各読み込みは読み取り量を位置累積へ加える。
pub fn raw_load_layout() -> [(usize, usize); 5] {
    [(0x34, 2), (0x60, 4), (0x50, 4), (0x54, 4), (0x58, 2)]
}

#[allow(clippy::too_many_arguments)]
pub fn set_spawned_args(current_a: i32, new_a: i32, current_b: i32, new_b: i32,
    flags: u32, sample_count: i32, sample_value: f32,
    total_len: &mut dyn FnMut() -> f32, sample_fn: &mut dyn FnMut(f32, i32) -> f32) -> (u32, Option<f32>, Option<f32>) {
    let _ = (current_a, new_a, current_b, new_b);
    let mut flags = flags | 1;
    let mut total = None;
    let mut sampled = None;
    let hi = (flags >> 4) as u8;
    if (hi & 1) != 0 && (flags as u8 & 1) != 0 {
        total = Some(total_len());
        flags &= !1;
    }
    if sample_count > 0 {
        sampled = Some(sample_fn(sample_value, sample_count));
    }
    (flags, total, sampled)
}

#[allow(clippy::too_many_arguments)]
pub fn update_path_target(has_interp: bool, has_pct_keys: bool, has_path_obj: bool,
    has_path_keys: bool, time_gate_pass: bool, follow: bool,
    interpolate: &mut dyn FnMut() -> f32,
    find: &mut dyn FnMut(f32) -> (u32, u32, f32),
    apply_rotation: &mut dyn FnMut(u32, u32, f32),
    apply_translation: &mut dyn FnMut(u32, u32, f32)) -> bool {
    if !has_interp { return false; }
    if !has_pct_keys || !has_path_obj { return false; }
    if !has_path_keys { return false; }
    if !time_gate_pass { return false; }
    let pct = interpolate();
    let (first, second, frac) = find(pct);
    if follow {
        apply_rotation(first, second, frac);
        apply_translation(first, second, frac);
    }
    true
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathCopyState {
    /// オブジェクトフラグ。
    pub object_flags: u32,
    /// ビット群。
    pub bits: [bool; 7],
    /// 欄 60。
    pub f60: f32,
    /// 欄 50。
    pub f50: f32,
    /// 欄 54。
    pub f54: f32,
    /// 欄 58。
    pub f58: f32,
    /// 部分長配列。
    pub lengths: Vec<f32>,
    /// 全体長。
    pub total: f32,
    /// パスキー件数。
    pub num_keys: usize,
}

/// 複製先へ欄を複写する（従属複製はシーム）。
pub fn copy_path_state(src: &PathCopyState, has_path: bool, has_interp: bool,
    clone_path: &mut dyn FnMut(), clone_interp: &mut dyn FnMut()) -> PathCopyState {
    let mut dst = PathCopyState::default();
    dst.object_flags = src.object_flags;
    if has_path { clone_path(); }
    if has_interp { clone_interp(); }
    dst.bits[2] = src.bits[2];
    dst.bits[3] = src.bits[3];
    dst.f60 = src.f60;
    dst.bits[4] = src.bits[4];
    dst.bits[5] = src.bits[5];
    dst.f50 = src.f50;
    dst.f54 = src.f54;
    dst.f58 = src.f58;
    dst.bits[6] = src.bits[6];
    dst.bits[1] = src.bits[1];
    dst.num_keys = src.num_keys;
    if !src.lengths.is_empty() {
        dst.lengths = src.lengths.clone();
    }
    dst.total = src.total;
    dst
}

/// スポーンオブジェクトの既定値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnedDefaults {
    /// 欄 40。
    pub f40: i32,
    /// 欄 44。
    pub f44: i32,
    /// 欄 50。
    pub f50: f32,
    /// 欄 54。
    pub f54: f32,
    /// 欄 38。
    pub f38: i32,
    /// 欄 5c。
    pub f5c: f32,
    /// 欄 3c。
    pub f3c: i32,
    /// 欄 58。
    pub f58: u16,
    /// 欄 48 有無。
    pub f48_present: bool,
    /// 欄 4c（全体定数シーム）。
    pub f4c: f32,
    /// 欄 60。
    pub f60: i32,
    /// 欄 34。
    pub f34: i32,
}

/// スポーンオブジェクト生成。確保できなければ無し、できれば既定値を順に書く。
pub fn create_spawned(allocated: bool, global_value: f32) -> Option<SpawnedDefaults> {
    if !allocated { return None; }
    Some(SpawnedDefaults {
        f40: 0, f44: 0, f50: 0.0, f54: 0.0, f38: 0, f5c: 0.0, f3c: 0,
        f58: 0, f48_present: false, f4c: global_value, f60: 1, f34: 3,
    })
}

/// パスオブジェクト生成。確保の成否にかかわらず複写シームを呼び、
/// 確保できた場合のオブジェクトだけを返す。
pub fn create_path_object(allocated: bool, value: i32,
    copy: &mut dyn FnMut(Option<()>, i32)) -> Option<()> {
    let obj = if allocated { Some(()) } else { None };
    copy(obj, value);
    obj
}

/// フレーム行列（3 行ぶんのベクトル）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathFrame {
    /// 行 0, 1, 2。
    pub row0: [f32; 3],
    /// 行 1。
    pub row1: [f32; 3],
    /// 行 2。
    pub row2: [f32; 3],
}

/// 経路フレーム構築（部分着地：分岐と行組立てを実装、フレネ枠・平滑化・バンク回転はシーム）。
#[allow(clippy::too_many_arguments)]
pub fn build_path_frame(key_count: usize, follow: bool, reverse: bool, bank: bool,
    axis: i32, identity: PathFrame,
    frenet: &mut dyn FnMut() -> ([f32; 3], [f32; 3], [f32; 3], f32),
    up_from_position: &mut dyn FnMut([f32; 3]) -> [f32; 3],
    bank_rotate: &mut dyn FnMut(&mut PathFrame, f32, [f32; 3]),
    bank_factor: f32, bank_angle: f32, bank_direction: f32, max_curvature: f32) -> PathFrame {
    if key_count < 2 { return identity; }
    let (position, tangent, normal, curvature) = frenet();
    let mut result = identity;
    if follow {
        result.row0 = position;
        result.row1 = [-tangent[0], -tangent[1], -tangent[2]];
        result.row2 = [-normal[0], -normal[1], -normal[2]];
    } else {
        let up = up_from_position(position);
        result.row0 = position;
        result.row1 = up;
        result.row2 = [
            position[1] * up[2] - position[2] * up[1],
            position[2] * up[0] - position[0] * up[2],
            position[0] * up[1] - position[1] * up[0],
        ];
    }
    if reverse {
        result.row0 = [-result.row0[0], -result.row0[1], -result.row0[2]];
        result.row1 = [-result.row1[0], -result.row1[1], -result.row1[2]];
        match axis {
            1 => { let old = result.row0; result.row0 = [-result.row1[0], -result.row1[1], -result.row1[2]]; result.row1 = old; }
            2 => { let old = result.row0; result.row0 = [-result.row2[0], -result.row2[1], -result.row2[2]]; result.row2 = old; }
            _ => {}
        }
    }
    if bank {
        let mut angle = bank_direction * bank_angle;
        if curvature < max_curvature {
            let ratio = (curvature / max_curvature).atan();
            angle = ratio * bank_factor * angle;
        }
        bank_rotate(&mut result, angle, position);
    }
    result
}
