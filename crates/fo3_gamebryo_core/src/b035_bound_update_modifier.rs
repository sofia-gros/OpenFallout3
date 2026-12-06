//! バウンド更新モディファイアの下書き。
//!
//! 粒子群のバウンドを間引きサンプリングで再計算する本体群。
//! サンプルごとの最小・最大から中心と半径を求め、スロットへ
//! 蓄えた後でマージして対象のバウンドへ書き込む。

/// バウンド（中心と半径）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bound {
    /// 中心。
    pub center: [f32; 3],
    /// 半径。
    pub radius: f32,
}

impl Bound {
    /// 原点・半径 0 のバウンド。
    pub const ZERO: Bound = Bound { center: [0.0; 3], radius: 0.0 };
}

/// バウンド更新モディファイアの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct BoundUpdateState {
    /// 更新間引き数（-1 は未初期化）。
    pub update_skip: i16,
    /// 現在のバウンドスロット。
    pub current_bound: u16,
    /// 現在のサンプル位置。
    pub current_sample: i32,
    /// スロット列。
    pub bounds: Vec<Bound>,
    /// フラグ語。
    pub flags: u16,
}

impl Default for BoundUpdateState {
    fn default() -> Self {
        Self {
            update_skip: -1,
            current_bound: 0,
            current_sample: 0,
            bounds: Vec::new(),
            flags: 0,
        }
    }
}

/// 対象システムの設定本体。旧システムがあれば有効バイトを 0 に
/// し、新システムがあれば有効バイトを 1 にして基底設定フックを
/// 呼ぶ。
pub fn set_bound_target_system(
    old_system: Option<&mut u8>,
    new_system: Option<&mut u8>,
    base_set: &mut dyn FnMut(),
) {
    if let Some(old) = old_system {
        *old = 0;
    }
    if let Some(new) = new_system {
        *new = 1;
        base_set();
    }
}

/// 破棄本体。バウンド列の解放フック、基底破棄フックの順に呼び、
/// 削除フラグのビット 0 が立っているときだけ自身の解放フック
/// （大きさ 0x20）を呼ぶ。
pub fn destroy_bound_update_modifier(
    flags: u32,
    deallocate_bounds: &mut dyn FnMut(),
    base_destroy: &mut dyn FnMut(),
    delete_self: &mut dyn FnMut(u32),
) {
    deallocate_bounds();
    base_destroy();
    if flags & 1 != 0 {
        delete_self(0x20);
    }
}

/// 複製本体。生成フックで複製先を作り、メンバコピーフックの後、
/// 間引き数設定フックへ自分の間引き数を渡す。
pub fn clone_bound_update_modifier(
    state: &BoundUpdateState,
    create: &mut dyn FnMut() -> BoundUpdateState,
    copy_members: &mut dyn FnMut(&mut BoundUpdateState),
    set_skip: &mut dyn FnMut(&mut BoundUpdateState, i16),
) -> BoundUpdateState {
    let mut clone = create();
    copy_members(&mut clone);
    let skip = state.update_skip;
    set_skip(&mut clone, skip);
    clone
}

/// 汎用バウンド再計算本体。位置・半径・大きさの列から、間引き
/// ストライドでサンプルした点群の最小・最大を求め、中心と半径
/// を現在スロットへ書く。残りスロットを 0 にし、半径非 0 の
/// スロットをマージし、半径が 0 なら先頭の半径×大きさで
/// 代替する。サンプル位置はストライドで回る。
#[allow(clippy::too_many_arguments)]
pub fn recompute_bounds_generic(
    state: &mut BoundUpdateState,
    positions: &[[f32; 3]],
    radii: &[f32],
    sizes: &[f32],
    set_skip: &mut dyn FnMut(&mut BoundUpdateState, i16),
    merge: &mut dyn FnMut(&mut Bound, &Bound),
    out_bound: &mut Bound,
) {
    let num = positions.len() as i32;
    if state.update_skip == -1 {
        let v = (num / 50 + 1) as i16;
        set_skip(state, v);
    }
    let slots = num / 50 + 1;
    let mut stride = state.update_skip as i32;
    if stride >= slots {
        stride = slots;
    }
    if stride <= 1 {
        stride = 1;
    }
    let sample = state.current_sample;
    let mut lo = positions[0];
    let mut hi = positions[0];
    let mut i = sample;
    while i < num {
        let r = sizes[i as usize] * radii[i as usize];
        let p = positions[i as usize];
        for axis in 0..3 {
            let low = p[axis] - r;
            if !(low > lo[axis]) {
                lo[axis] = low;
            }
            let high = p[axis] + r;
            if !(hi[axis] > high) {
                hi[axis] = high;
            }
        }
        i += stride;
    }
    let center = [
        (hi[0] + lo[0]) * 0.5,
        (hi[1] + lo[1]) * 0.5,
        (hi[2] + lo[2]) * 0.5,
    ];
    let extent = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let radius = (extent[0] * extent[0] + extent[1] * extent[1] + extent[2] * extent[2]).sqrt() * 0.5;
    let slot = sample as usize;
    if state.bounds.len() <= slot {
        state.bounds.resize(slot + 1, Bound::ZERO);
    }
    state.bounds[slot] = Bound { center, radius };
    let skip = state.update_skip as i32;
    for k in stride..skip {
        let ku = k as usize;
        if state.bounds.len() <= ku {
            state.bounds.resize(ku + 1, Bound::ZERO);
        }
        state.bounds[ku] = Bound::ZERO;
    }
    let mut merged = state.bounds[slot];
    if stride > 1 {
        for k in 1..stride {
            let ku = k as usize;
            if ku < state.bounds.len() && state.bounds[ku].radius != 0.0 {
                let b = state.bounds[ku];
                merge(&mut merged, &b);
            }
        }
    }
    out_bound.radius = merged.radius;
    out_bound.center = merged.center;
    if merged.radius == 0.0 {
        out_bound.radius = radii[0] * sizes[0];
    }
    state.current_sample += 1;
    if state.current_sample >= stride {
        state.current_sample = 0;
    }
}

/// バウンド更新の振り分け本体。粒子数が 0 以下なら対象バウンド
/// を 0 にしサンプル位置を戻して終わる。システム種別なら
/// システム経路フック、対象種別なら対象経路フック、それ以外は
/// 汎用再計算へ進む（部分着地：種別判定と各経路は名前つき
/// シーム）。
#[allow(clippy::too_many_arguments)]
pub fn update_bounds_dispatch(
    state: &mut BoundUpdateState,
    num_particles: i32,
    is_system_kind: bool,
    is_bounds_kind: bool,
    system_path: &mut dyn FnMut(&mut BoundUpdateState),
    bounds_path: &mut dyn FnMut(&mut BoundUpdateState),
    generic: &mut dyn FnMut(&mut BoundUpdateState),
    out_bound: &mut Bound,
) {
    if num_particles <= 0 {
        *out_bound = Bound::ZERO;
        state.current_sample = 0;
        return;
    }
    if is_system_kind {
        system_path(state);
        return;
    }
    if is_bounds_kind {
        bounds_path(state);
        return;
    }
    generic(state);
}

/// バイナリ読み込み本体。基底読み込みの後、ファイル版数が境界
/// 以下なら局所変数へフラグを読み取って設定フックへ渡し、
/// そうでなければメンバへ読み取って設定フックへ渡す。
pub fn load_binary_bound_modifier(
    state: &mut BoundUpdateState,
    file_version: u32,
    base_load: &mut dyn FnMut(),
    read_flags: &mut dyn FnMut() -> u16,
    set_flags: &mut dyn FnMut(&mut BoundUpdateState, u16),
) {
    base_load();
    if file_version <= 0x0A01_0064 {
        let flags = read_flags();
        set_flags(state, flags);
    } else {
        state.flags = read_flags();
        let flags = state.flags;
        set_flags(state, flags);
    }
}

/// バイナリ保存本体。基底保存フックの後、間引き数の 2 バイトを
/// 書き込みフックへ渡す。
pub fn save_binary_bound_modifier(
    state: &BoundUpdateState,
    base_save: &mut dyn FnMut(),
    write: &mut dyn FnMut(&[u8]),
) {
    base_save();
    write(&state.update_skip.to_le_bytes());
}

/// 閲覧文字列書き出し本体。基底書き出しフック、型名文字列の
/// 追加、間引き数の名前つき値の追加の順に進む。
pub fn bound_modifier_viewer_strings(
    state: &BoundUpdateState,
    strings: &mut Vec<String>,
    base_write: &mut dyn FnMut(&mut Vec<String>),
    type_name: String,
    format_skip: &mut dyn FnMut(u16) -> String,
) {
    base_write(strings);
    strings.push(type_name);
    strings.push(format_skip(state.update_skip as u16));
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destroy_deletes_self_only_with_flag() {
        let mut deleted = 0u32;
        destroy_bound_update_modifier(0, &mut || {}, &mut || {}, &mut |s| deleted = s);
        assert_eq!(deleted, 0);
        destroy_bound_update_modifier(1, &mut || {}, &mut || {}, &mut |s| deleted = s);
        assert_eq!(deleted, 0x20);
    }

    #[test]
    fn set_target_system_toggles_bytes() {
        let mut old = 7u8;
        let mut new = 0u8;
        let mut base = false;
        set_bound_target_system(Some(&mut old), Some(&mut new), &mut || base = true);
        assert_eq!((old, new, base), (0, 1, true));
    }

    #[test]
    fn recompute_single_particle_bound() {
        let mut state = BoundUpdateState { update_skip: 1, ..Default::default() };
        let positions = [[2.0, 0.0, 0.0]];
        let radii = [3.0f32];
        let sizes = [2.0f32];
        let mut out = Bound::ZERO;
        recompute_bounds_generic(
            &mut state,
            &positions,
            &radii,
            &sizes,
            &mut |_, _| panic!("skip preset"),
            &mut |_, _| panic!("no merge for stride 1"),
            &mut out,
        );
        assert_eq!(out.center, [2.0, 0.0, 0.0]);
        // 半径は (12,12,12) の対角半分 = sqrt(432)/2。
        assert!((out.radius - 10.392_305).abs() < 0.001);
        assert_eq!(state.current_sample, 0);
    }

    #[test]
    fn dispatch_zero_particles_zeroes_bound() {
        let mut state = BoundUpdateState { current_sample: 5, ..Default::default() };
        let mut out = Bound { center: [1.0; 3], radius: 9.0 };
        update_bounds_dispatch(
            &mut state,
            0,
            false,
            false,
            &mut |_| panic!("no path"),
            &mut |_| panic!("no path"),
            &mut |_| panic!("no path"),
            &mut out,
        );
        assert_eq!(out, Bound::ZERO);
        assert_eq!(state.current_sample, 0);
    }

    #[test]
    fn load_binary_branches_on_version() {
        let mut state = BoundUpdateState::default();
        load_binary_bound_modifier(&mut state, 0x0A01_0064, &mut || {}, &mut || 0x1234, &mut |s, f| s.flags = f);
        assert_eq!(state.flags, 0x1234);
    }
}
