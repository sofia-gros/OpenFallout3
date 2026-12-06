//! 色モディファイアの計算モデル（下書き）。
//!
//! 色データの設定（参照数つき）・色の更新・生成・リンク・ビューア文字列
//! 追加を台帳トレースの計算順序そのままにモデル化する。
//! 参照数の増減や補間は名前つきシームとして残す。

use glam::Vec4;

use crate::b029_particle_a::ViewerStringArray;

/// 色データのモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorData {
    /// キー数。
    pub num_keys: u32,
    /// キー種別ビット。
    pub type_bits: u32,
    /// 1 キーのサイズ。
    pub key_stride: u8,
    /// キー時刻列（先頭が float のバイト列として読む）。
    pub key_times: Vec<f32>,
    /// 参照数。
    pub ref_count: i32,
}

/// 色モディファイアのモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorModifier {
    /// 保持する色データ（識別子で表す）。
    pub color_data_id: usize,
    /// 最小キー時刻。
    pub lo_key_time: f32,
    /// 最大キー時刻。
    pub hi_key_time: f32,
    /// 基底読み込み済みか。
    pub base_loaded: bool,
    /// 基底リンク済みか。
    pub base_linked: bool,
}

/// 色データ設定: 同じデータなら何もしない。旧データの参照数を減らし、
/// 新データを保持して参照数を増やす。その後、最小・最大キー時刻を 0 に
/// 戻し、データが有りキー数が正なら先頭キー時刻と最終キー時刻を取り直す。
pub fn set_color_data(
    m: &mut ColorModifier,
    new_id: usize,
    data_of: &dyn Fn(usize) -> Option<ColorData>,
    dec_ref: &dyn Fn(usize),
    inc_ref: &dyn Fn(usize),
) {
    if m.color_data_id == new_id {
        return;
    }
    let old = m.color_data_id;
    if old != 0 {
        dec_ref(old);
    }
    m.color_data_id = new_id;
    if new_id != 0 {
        inc_ref(new_id);
    }
    m.lo_key_time = 0.0;
    m.hi_key_time = 0.0;
    if let Some(data) = data_of(m.color_data_id) {
        if data.num_keys != 0 {
            m.lo_key_time = data.key_times[0];
            let last = (data.num_keys - 1) as usize;
            m.hi_key_time = data.key_times[last * data.key_stride as usize / 4];
        }
    }
}

/// 粒子色の更新: 色列が無ければ何もしない。各粒子について
/// t = X 値 / Y 値を最小・最大キー時刻で挟み、補間シームで色を求めて
/// 粒子色へ書き込む。
pub fn update_color(
    m: &ColorModifier,
    color_data: &ColorData,
    particle_colors: Option<&mut [Vec4]>,
    info_xy: &[(f32, f32)],
    interpolate: &dyn Fn(f32, &ColorData, &mut u32) -> Vec4,
) {
    let colors = match particle_colors {
        Some(c) => c,
        None => return,
    };
    let active = colors.len();
    for i in 0..active {
        let (x, y) = info_xy[i];
        let mut t = x / y;
        t = t.max(m.lo_key_time);
        t = t.min(m.hi_key_time);
        let mut idx: u32 = 0;
        let c = interpolate(t, color_data, &mut idx);
        colors[i] = c;
    }
}

/// 色モディファイアの生成（ファクトリ）。
pub fn create_color_modifier() -> ColorModifier {
    ColorModifier::default()
}

/// リンク: 基底リンクの後、ストリームから読み取った色データを設定する。
pub fn color_modifier_link(
    m: &mut ColorModifier,
    linked_data_id: usize,
    data_of: &dyn Fn(usize) -> Option<ColorData>,
    dec_ref: &dyn Fn(usize),
    inc_ref: &dyn Fn(usize),
) {
    m.base_linked = true;
    set_color_data(m, linked_data_id, data_of, dec_ref, inc_ref);
}

/// バイナリ読み込み: 基底読み込みの後、ストリーム状態をリセットする。
pub fn color_modifier_load_binary(m: &mut ColorModifier, reset_stream_state: &dyn Fn()) {
    m.base_loaded = true;
    reset_stream_state();
}

/// ビューア文字列追加: 基底追加の後、型名文字列を追加し、保持オブジェクト
/// のビューア文字列追加（仮想呼び出しシーム）を呼ぶ。
pub fn color_modifier_append_strings(
    m: &ColorModifier,
    array: &mut ViewerStringArray,
    base_append: &dyn Fn(&mut ViewerStringArray),
    type_name: &str,
    child_append: &dyn Fn(usize, &mut ViewerStringArray),
    child_object_id: usize,
) {
    base_append(array);
    array.append_entry(type_name.to_string());
    child_append(child_object_id, array);
    let _ = m;
}

/// 生成と初期化: 0x24 バイトの割り当てシームが成功したら生成し
/// （参照数 0・最小/最大キー時刻 0）、初期化シームを呼び、
/// 自分の保持データ識別子で色データを設定する。失敗時は None。
pub fn color_modifier_create_and_init(
    alloc_ok: bool,
    init: &dyn Fn(&mut ColorModifier, i32),
    arg: i32,
    held_data_id: usize,
    data_of: &dyn Fn(usize) -> Option<ColorData>,
    dec_ref: &dyn Fn(usize),
    inc_ref: &dyn Fn(usize),
) -> Option<ColorModifier> {
    if !alloc_ok {
        return None;
    }
    let mut obj = ColorModifier::default();
    obj.lo_key_time = 0.0;
    obj.hi_key_time = 0.0;
    init(&mut obj, arg);
    set_color_data(&mut obj, held_data_id, data_of, dec_ref, inc_ref);
    Some(obj)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn sample_data() -> ColorData {
        ColorData {
            num_keys: 3,
            type_bits: 0,
            key_stride: 4,
            key_times: vec![0.25, 0.5, 0.75],
            ref_count: 0,
        }
    }

    #[test]
    fn set_color_data_updates_refs_and_key_range() {
        let dec = RefCell::new(Vec::new());
        let inc = RefCell::new(Vec::new());
        let mut m = ColorModifier::default();
        m.color_data_id = 7;
        set_color_data(
            &mut m,
            9,
            &|id| if id == 9 { Some(sample_data()) } else { None },
            &|id| dec.borrow_mut().push(id),
            &|id| inc.borrow_mut().push(id),
        );
        assert_eq!(*dec.borrow(), vec![7]);
        assert_eq!(*inc.borrow(), vec![9]);
        assert_eq!(m.lo_key_time, 0.25);
        assert_eq!(m.hi_key_time, 0.75);
        // 同じデータなら何もしない
        set_color_data(
            &mut m,
            9,
            &|_| None,
            &|id| dec.borrow_mut().push(id),
            &|id| inc.borrow_mut().push(id),
        );
        assert_eq!(dec.borrow().len(), 1);
    }

    #[test]
    fn update_color_clamps_time() {
        let m = ColorModifier { lo_key_time: 0.2, hi_key_time: 0.8, ..Default::default() };
        let data = sample_data();
        let mut colors = vec![Vec4::ZERO, Vec4::ZERO];
        let info = [(2.0f32, 1.0f32), (0.1, 1.0)];
        update_color(&m, &data, Some(&mut colors), &info, &|t, _, _| Vec4::splat(t));
        assert_eq!(colors[0], Vec4::splat(0.8));
        assert_eq!(colors[1], Vec4::splat(0.2));
        // 色列が無ければ何もしない
        update_color(&m, &data, None, &info, &|_, _, _| panic!());
    }

    #[test]
    fn create_and_init_sets_held_data() {
        let obj = color_modifier_create_and_init(
            true,
            &|_, _| {},
            0,
            9,
            &|id| if id == 9 { Some(sample_data()) } else { None },
            &|_| {},
            &|_| {},
        )
        .unwrap();
        assert_eq!(obj.color_data_id, 9);
        assert_eq!(obj.hi_key_time, 0.75);
        assert!(color_modifier_create_and_init(false, &|_, _| {}, 0, 0, &|_| None, &|_| {}, &|_| {}).is_none());
    }
}
