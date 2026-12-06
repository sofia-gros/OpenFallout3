//! パス補間器まわりの下書き（末尾: ストリーム・生成・変換更新・複製）。
//! 配置先: crates/fo3_gamebryo_core/src/b060_path3.rs

/// ストリーム読み取り結果（G061:247）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathStreamData {
    /// 先頭の 2 バイト値。
    pub channel: u16,
    /// +0x38 へ入る 4 バイト値。
    pub value38: u32,
    /// +0x28 へ入る 4 バイト値。
    pub value28: u32,
    /// +0x2C へ入る 4 バイト値。
    pub value2c: u32,
    /// +0x30 へ入る 2 バイト値。
    pub channel30: u16,
}

/// ストリームから読み取る（G061:247）: 2,4,4,4,2 バイトの順に読み、最後にリンク読み取りを 2 回行う。
pub fn read_path_stream(
    read: &mut dyn FnMut(usize) -> Vec<u8>,
    read_link: &mut dyn FnMut(),
    bytes_read: &mut usize,
) -> PathStreamData {
    let mut take = |n: usize, read: &mut dyn FnMut(usize) -> Vec<u8>| -> Vec<u8> {
        let v = read(n);
        *bytes_read += v.len();
        v
    };
    let c = take(2, read);
    let v38 = take(4, read);
    let v28 = take(4, read);
    let v2c = take(4, read);
    let c30 = take(2, read);
    read_link();
    read_link();
    PathStreamData {
        channel: u16::from_le_bytes([c[0], c[1]]),
        value38: u32::from_le_bytes(v38.try_into().unwrap()),
        value28: u32::from_le_bytes(v28.try_into().unwrap()),
        value2c: u32::from_le_bytes(v2c.try_into().unwrap()),
        channel30: u16::from_le_bytes([c30[0], c30[1]]),
    }
}

/// リンク読み込み後の状態（G061:248、部分着地: 基底・リンク取得・曲率計算は名前つきシーム）。
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkState {
    /// パス対象があるか。
    pub has_path: bool,
    /// 割合対象があるか。
    pub has_pct: bool,
    /// 定速か。
    pub constant_velocity: bool,
    /// 定速データ更新要否。
    pub cv_needs_update: bool,
    /// 総長。
    pub total_length: f32,
    /// 曲率係数（+0x34 へ入る値）。
    pub curvature_factor: f32,
}

/// リンク読み込み（G061:248）。更新要否を立て、定速かつ要更新なら総長を取り直して要否を下ろし、
/// パス対象があれば曲率係数をシームから得る。
pub fn load_link(
    state: &mut LinkState,
    accumulated: impl FnOnce() -> f32,
    curvature: Option<impl FnOnce() -> f32>,
) {
    state.cv_needs_update = true;
    if state.constant_velocity && state.cv_needs_update {
        state.total_length = accumulated();
        state.cv_needs_update = false;
    }
    if state.has_path {
        if let Some(c) = curvature {
            state.curvature_factor = c();
        }
    }
}

/// ストリーム書き出し（G061:249）: 2,4,4,4,2 バイトの順に書き、リンク書き出しを 2 回行う。
pub fn write_path_stream(
    data: &PathStreamData,
    write: &mut dyn FnMut(&[u8]),
    write_link: &mut dyn FnMut(),
) {
    write(&data.channel.to_le_bytes());
    write(&data.value38.to_le_bytes());
    write(&data.value28.to_le_bytes());
    write(&data.value2c.to_le_bytes());
    write(&data.channel30.to_le_bytes());
    write_link();
    write_link();
}

/// パス補間器の初期状態（G061:250）。
#[derive(Clone, Debug, PartialEq)]
pub struct PathInterpolatorState {
    /// パス対象があるか。
    pub has_path: bool,
    /// 割合対象があるか。
    pub has_pct: bool,
    /// 前回時刻（初期 0）。
    pub previous_time: f32,
    /// 前回割合（初期 0）。
    pub last_percent: f32,
    /// パス長（初期 0）。
    pub path_length: f32,
    /// 総長（初期 -1）。
    pub total_length: f32,
    /// 前回値（初期は負の最大値）。
    pub last_value: f32,
    /// パスキー数（初期 0）。
    pub path_key_count: u32,
    /// 割合キー数（初期 0）。
    pub percent_key_count: u32,
    /// パス点数（初期 1）。
    pub point_count: i32,
    /// 前回添字（初期 0）。
    pub last_index: i16,
    /// 部分長配列があるか（初期なし）。
    pub has_lengths: bool,
    /// フラグ（初期 3）。
    pub flags: u32,
    /// オフセットがゼロか（初期は真）。
    pub offset_is_zero: bool,
}

/// 初期状態を作る（G061:250）。
pub fn new_path_interpolator(has_path: bool, has_pct: bool) -> PathInterpolatorState {
    PathInterpolatorState {
        has_path,
        has_pct,
        previous_time: 0.0,
        last_percent: 0.0,
        path_length: 0.0,
        total_length: -1.0,
        last_value: -f32::MAX,
        path_key_count: 0,
        percent_key_count: 0,
        point_count: 1,
        last_index: 0,
        has_lengths: false,
        flags: 3,
        offset_is_zero: true,
    }
}

/// 変換更新（G061:251、部分着地: 時刻不変時の分岐と全体の制御順序を着地し、
/// 補間・キーペア・基底評価の実体は名前つきシーム）。
#[allow(clippy::too_many_arguments)]
pub fn update_transform(
    state: &mut PathInterpolatorState,
    time: f32,
    time_changed: bool,
    follow: bool,
    has_pct_keys: bool,
    has_path_keys: bool,
    interpolate_percent: impl FnOnce(f32) -> f32,
    find_pair: impl FnOnce(f32) -> (u32, u32, f32),
    evaluate: impl FnOnce(u32, u32, f32),
    apply_offset: impl FnOnce(u32, u32, f32),
    set_rotation: impl FnOnce(),
    make_invalid: impl FnOnce(),
    apply_offset_to_value: impl FnOnce(),
    time_slot: &mut f32,
) -> bool {
    if !time_changed {
        if state.offset_is_zero {
            make_invalid();
            return false;
        }
        apply_offset_to_value();
        if follow {
            set_rotation();
        }
        return true;
    }
    if !has_pct_keys {
        return false;
    }
    if !has_path_keys {
        return false;
    }
    let pct = interpolate_percent(time);
    let (i1, i2, local) = find_pair(pct);
    if follow {
        evaluate(i1, i2, local);
    }
    apply_offset(i1, i2, local);
    apply_offset_to_value();
    if follow {
        set_rotation();
    }
    *time_slot = time;
    true
}

/// メンバ複製（G061:252）。フラグ群・時刻群を写し、対象は共有複製シーム経由、部分長は複写する。
pub fn copy_member_data(
    src: &PathInterpolatorState,
    src_lengths: Option<&[f32]>,
    dst: &mut PathInterpolatorState,
    dst_lengths: &mut Option<Vec<f32>>,
    clone_path: impl FnOnce() -> bool,
    clone_pct: impl FnOnce() -> bool,
) {
    dst.flags = src.flags;
    if src.has_path {
        dst.has_path = clone_path();
    }
    if src.has_pct {
        dst.has_pct = clone_pct();
    }
    dst.point_count = src.point_count;
    dst.previous_time = src.previous_time;
    dst.last_percent = src.last_percent;
    dst.last_index = src.last_index;
    if let Some(l) = src_lengths {
        *dst_lengths = Some(l.to_vec());
    }
    dst.total_length = src.total_length;
}
