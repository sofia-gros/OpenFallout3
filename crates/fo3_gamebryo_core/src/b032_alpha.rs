//! アルファ蓄積器群の下書き: 幾何の収集とソート値計算、複製時の初期値、
//! 可視配列の振り分け、単体登録判定、チャネル値、派生生成、
//! グローバル初期化、リンク名登録。

/// ソート対象の幾何の要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlphaGeometry {
    /// フォグ深度（インタフェース時にソート値として使う）
    pub fog_depth: f32,
    /// 境界球の中心
    pub bound_center: [f32; 3],
    /// 境界球の半径
    pub bound_radius: f32,
    /// アルファブレンディング有効
    pub alpha_blending: bool,
    /// ソータ無効フラグ
    pub no_sorter: bool,
    /// ソート対象かどうか
    pub sort_object: bool,
    /// 登録可否フラグ集合
    pub flags_word: u32,
    /// 第2フラグ語
    pub flag_word2: u32,
}

/// 収集結果。
#[derive(Clone, Debug, PartialEq)]
pub struct AlphaCollect {
    /// 幾何数
    pub count: usize,
    /// 容量（不足時に幾何数へ広げる）
    pub capacity: usize,
    /// 再確保が起きたかどうか
    pub reallocated: bool,
    /// ソート値列
    pub sort_values: Vec<f32>,
}

/// 収集中核: リストが無ければ未ソートリストを使う（呼び出し側シーム）。
/// 数が 0 なら即終了。容量不足なら旧配列を解放して数まで広げる（シーム）。
/// ソート値はインタフェース時=フォグ深度、フラグ14スキップ時=最近接値
/// （シーム関数）、それ以外=中心と視方向の内積、の順で分岐する。
pub fn collect_alpha_geometry(
    geometries: &[AlphaGeometry],
    capacity: usize,
    interface_mode: bool,
    skip_flag14: bool,
    view_dir: [f32; 3],
    closest: fn(f32, [f32; 3], [f32; 3]) -> f32,
) -> AlphaCollect {
    let count = geometries.len();
    if count == 0 {
        return AlphaCollect { count: 0, capacity, reallocated: false, sort_values: Vec::new() };
    }
    let mut cap = capacity;
    let mut realloc = false;
    if count > cap {
        cap = count;
        realloc = true;
    }
    let mut values = Vec::with_capacity(count);
    for g in geometries {
        if interface_mode {
            values.push(g.fog_depth);
        } else if skip_flag14 {
            values.push(closest(g.bound_radius, g.bound_center, view_dir));
        } else {
            values.push(g.bound_center[0] * view_dir[0] + g.bound_center[1] * view_dir[1] + g.bound_center[2] * view_dir[2]);
        }
    }
    AlphaCollect { count, capacity: cap, reallocated: realloc, sort_values: values }
}

/// 複製時の中核: 生成直後の既定値はスキップ13=true、スキップ14=false、
/// インタフェース=false。その後で元の2フラグだけを上書きコピーする。
pub fn clone_alpha_flags(src_skip13: bool, src_skip14: bool) -> (bool, bool, bool) {
    // 既定値 (true, false, false) のうち後の2フラグは元で上書きされる
    (src_skip13, src_skip14, false)
}

/// 可視配列の振り分け: アルファブレンディング有効で、
/// （スキップ13 かつ ソータ無効）の否定で、ソート対象なら末尾追加。
/// それ以外は即時描画。戻り値は要素ごとの「末尾追加なら true」。
pub fn classify_visible(geometries: &[AlphaGeometry], skip_flag13: bool) -> Vec<bool> {
    geometries
        .iter()
        .map(|g| g.alpha_blending && !(skip_flag13 && g.no_sorter) && g.sort_object)
        .collect()
}

/// 単体登録判定: フラグ語の bit0 が立ち、（スキップ13 でないか bit13 が
/// 立っていない）かつ、第2フラグ語 bit6 が立っていなければ未ソートへ追加。
/// どちらの分岐でも戻り値は true（追加でない場合は即時描画シーム）。
pub fn register_single_object(g: &AlphaGeometry, skip_flag13: bool) -> bool {
    let bit13 = ((g.flags_word >> 13) & 1) as u8;
    if (g.flags_word & 1) != 0 && (!skip_flag13 || bit13 == 0) && ((g.flag_word2 >> 6) & 1) == 0 {
        // 未ソートリストへ追加する分岐
        return true;
    }
    // 即時描画する分岐（シーム）
    true
}

/// チャネル値: 0 でなければ 6、0 なら 0。
pub fn channel_value(channel: u16) -> u32 {
    if channel != 0 {
        6
    } else {
        0
    }
}

/// 派生オブジェクト生成時の初期値。
/// 並びは 整数0、整数0、浮動0、浮動0、整数0、ポインタ0。
pub fn derived_defaults() -> (i32, i32, f32, f32, i32, usize) {
    (0, 0, 0.0, 0.0, 0, 0)
}

/// グローバル値からの初期化: 8値を2回繰り返して16フィールドへ入れ、
/// 最後に空文字列マーカー（0）を置く。
pub fn init_from_globals(globals: [u32; 8]) -> [u32; 17] {
    let mut out = [0u32; 17];
    out[..8].copy_from_slice(&globals);
    out[8..16].copy_from_slice(&globals);
    out[16] = 0;
    out
}

/// リンク登録の中核: 基底呼出しが真のときだけ、各リンク名を登録し、
/// データがあればそのストリーム登録（シーム）も行う。
/// 戻り値は (登録した名前数, データ登録したか)。
pub fn register_link_names(base_ok: bool, link_count: usize, has_data: bool) -> (usize, bool) {
    if !base_ok {
        return (0, false);
    }
    (link_count, has_data)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn geom() -> AlphaGeometry {
        AlphaGeometry { fog_depth: 3.0, bound_center: [1.0, 2.0, 3.0], bound_radius: 0.5, alpha_blending: true, no_sorter: false, sort_object: true, flags_word: 1, flag_word2: 0 }
    }
    #[test]
    fn collect_modes() {
        let gs = [geom()];
        let c = collect_alpha_geometry(&gs, 0, false, false, [0.0, 0.0, 1.0], |r, c, _| c[2] - r);
        assert!(c.reallocated);
        assert_eq!(c.sort_values, vec![3.0]);
        let c = collect_alpha_geometry(&gs, 4, true, false, [0.0; 3], |_, _, _| 9.0);
        assert_eq!(c.sort_values, vec![3.0]);
        assert!(!c.reallocated);
        let c = collect_alpha_geometry(&gs, 4, false, true, [0.0; 3], |r, c, _| c[2] - r);
        assert_eq!(c.sort_values, vec![2.5]);
        assert_eq!(collect_alpha_geometry(&[], 2, false, false, [0.0; 3], |_, _, _| 0.0).count, 0);
    }
    #[test]
    fn flags_and_channel() {
        assert_eq!(clone_alpha_flags(false, true), (false, true, false));
        assert_eq!(channel_value(0), 0);
        assert_eq!(channel_value(7), 6);
        assert_eq!(classify_visible(&[geom()], true), vec![true]);
        let mut g = geom();
        g.no_sorter = true;
        assert_eq!(classify_visible(&[g], true), vec![false]);
        assert!(register_single_object(&geom(), false));
    }
    #[test]
    fn globals_repeat() {
        let out = init_from_globals([1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(&out[..8], &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(&out[8..16], &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(out[16], 0);
        assert_eq!(register_link_names(false, 3, true), (0, false));
        assert_eq!(register_link_names(true, 3, true), (3, true));
    }
}
