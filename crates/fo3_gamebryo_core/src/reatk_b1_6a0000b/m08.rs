//! 50–99行帯その8: 詠唱・照準・フェード・比較・解放。

/// 0x006ad450: 選択中の呪文が無ければ戻る。アイテムが無ければ戻る。
/// source があればアクタ有無で発射位置と方向を計算し（詳細は seam の内側）、
/// ノードがあれば位置を上書きし、プレイヤー自身でなく対象がいれば照準を
/// 補正し、発射して対象ライトを消す。
pub fn cast_targeting(
    has_spell: bool, has_item: bool, has_source: bool, mut ev: impl FnMut(&str),
) {
    if !has_spell {
        return;
    }
    if !has_item {
        return;
    }
    if has_source {
        ev("launch");
        ev("clear");
    }
}

/// 0x006b85b0: 対象が無ければ fallback の結果を返す。対象があれば、
/// カテゴリフラグ bit6 が無く caster の v1C が真でない場合に限り内側へ進み、
/// caster の v20 が偽なら v2C を試し（成功すれば v1C を呼んで false）、
/// v28 を試す（成功すれば v20 を呼んで false）。どれも無ければ fallback。
pub fn targeting_gate(
    has_target: bool, category_flags: u32, caster_v1c: bool, caster_v20: bool,
    v2c_ok: bool, v28_ok: bool, fallback_result: bool, mut ev: impl FnMut(&str),
) -> bool {
    if has_target {
        let bit6 = (category_flags >> 6) & 1 != 0;
        if !bit6 || !caster_v1c {
            if !caster_v20 {
                if v2c_ok {
                    ev("call1c");
                    return false;
                }
                if v28_ok {
                    ev("call20");
                    return false;
                }
            }
        }
    }
    ev("fallback");
    fallback_result
}

/// 0x006b22b0 のフェード状態。divisor は未同定の大域定数のため seam。
pub struct FadeState {
    pub has_source: bool,
    pub elapsed: f32,
    pub duration: f32,
    pub fade_in: bool,
    pub color: u32,
    pub divisor: f32,
}

/// 0x006b22b0: source が無ければ戻る。duration>0 なら経過を加算し、
/// 色を (r, g, b) に分解してフェード率（fade_in なら dt/duration、
/// 他は 1-dt/duration、範囲外では duration を 0 にしてクランプ）を掛け、
/// divisor で割って diffuse 色を設定する。最後に必ず refresh を呼ぶ。
pub fn fade_light(state: &mut FadeState, dt: f32, mut ev: impl FnMut(&str)) {
    if !state.has_source {
        return;
    }
    if state.duration > 0.0 {
        let mut t = dt + state.elapsed;
        state.elapsed = t;
        let rgba = state.color;
        let r = (rgba as u8) as f32;
        let g = ((rgba as u16) >> 8) as u8 as f32;
        let b = ((rgba >> 16) as u8) as f32;
        t = if state.fade_in { t / state.duration } else { 1.0 - t / state.duration };
        if t > 1.0 {
            state.duration = 0.0;
            t = 1.0;
        } else if t < 0.0 {
            state.duration = 0.0;
            t = 0.0;
        }
        let scale = t / state.divisor;
        ev(&format!("color:{}:{}:{}", r * scale, g * scale, b * scale));
    }
    ev("refresh");
}

/// 0x006b7a70 の比較対象。
pub struct SortObj {
    pub flags: u32,
    pub name: String,
    pub v1c: f32,
    pub v20: f32,
}

fn sort_key(obj: &SortObj) -> String {
    let hi_a = ((obj.flags >> 7) as u8) & 1;
    let v20 = if hi_a != 0 { 1000.0 } else { obj.v20 };
    let hi_b = ((obj.flags >> 8) as u8) & 1;
    let v1c = if hi_b != 0 { 1000.0 } else { obj.v1c };
    format!("A{:.30}{:.1}{:.1}", obj.name, v1c, v20)
}

/// 0x006b7a70: 両者のソートキー（'A' + 名前30字 + 値2つ）を構築し、
/// 大文字小文字を区別せず比較する。
pub fn compare_by_name(a: &SortObj, b: &SortObj) -> i32 {
    let ka = sort_key(a).to_lowercase();
    let kb = sort_key(b).to_lowercase();
    match ka.cmp(&kb) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// 0x006a8920 の解放状態。
pub struct ReleaseState {
    pub has_object: bool,
    pub counter: i32,
}

/// 0x006a8920: object があるときだけ、訪問者がいれば訪問し、ハンドラが
/// いれば呼び、data があれば通知し、参照を減らして object を消し、
/// カウンタを減らす（負になれば 0 に戻す）。
pub fn release_object(
    state: &mut ReleaseState, has_visitor: bool, has_handler: bool, has_data: bool,
    mut ev: impl FnMut(&str),
) {
    if state.has_object {
        if has_visitor {
            ev("visit");
        }
        if has_handler {
            ev("handler");
        }
        if has_data {
            ev("data:true");
        }
        ev("dec");
        state.has_object = false;
        state.counter -= 1;
        if state.counter < 0 {
            state.counter = 0;
        }
    }
}

/// 0x006b1e40: source があれば lookup を source のものに差し替える。
/// target と lookup とその値があり、holder の値と異なれば適用(1) する。
/// holder が無ければそのまま適用する。
pub fn assign_lookup(
    has_source: bool, has_target: bool, lookup_value: Option<i32>,
    holder_value: Option<i32>, mut ev: impl FnMut(&str),
) {
    if has_source {
        if has_target {
            if let Some(value) = lookup_value {
                if let Some(held) = holder_value {
                    if held == value {
                        return;
                    }
                }
                ev("apply:1");
            }
        }
    }
}

/// 0x006a7790: 基底処理の後、版>=0x37 でスロット列を走査し、
/// 最初に真の位置（無ければ -1）を書く。
pub fn save_armor_slot(version: u8, slots: Option<&[bool; 20]>, mut ev: impl FnMut(&str)) {
    ev("base");
    if version >= 0x37 {
        let mut arg: i32 = -1;
        if let Some(s) = slots {
            for i in 0..20usize {
                if s[i] {
                    arg = i as i32;
                    break;
                }
            }
        }
        ev(&format!("w:{}", arg));
    }
}

/// 0x006b9030: まず値を他方へ適用する。フィールドがあり、その応答があり、
/// 仮想クエリ(0) が真のときだけフラグ(1) を設定する。
pub fn gated_set_flag(
    value: f32, has_field: bool, has_answer: bool, query_ok: bool,
    mut ev: impl FnMut(&str),
) {
    ev(&format!("apply:{}", value));
    if has_field && has_answer && query_ok {
        ev("set:1");
    }
}
