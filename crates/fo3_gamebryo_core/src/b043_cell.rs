//! B043: セル／ランド／モーフ遷移まわりのランタイム計算（台帳 G012 行群）。
//!
//! 一致基準は計算トレース（条件評価の順序・代入順序・定数）。
//! ファイル／ワールドスペース解決やロック取得など外部依存は名前つきシームとして分離する。

use glam::{Mat3, Vec3};

/// モーファーコントローラの破棄状態。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MorphControllerState {
    /// 変換データへの参照（識別子で表現）。
    pub transform_data: Option<u32>,
}

impl MorphControllerState {
    /// 破棄: transformData を 0（無効）にする。
    pub fn teardown(&mut self) {
        self.transform_data = None;
    }
}

/// モーフ遷移の状態キャプチャ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MorphTransition {
    /// 現在の第1スロット。
    pub slot_a: Option<u32>,
    /// 作業用フィールド（旧 slot_a の退避先）。
    pub saved_a: f32,
    /// 現在の第2スロット。
    pub slot_b: Option<u32>,
    /// 作業用フィールド（旧 slot_b の退避先）。
    pub saved_b: Option<u32>,
    /// 対象オブジェクト。
    pub object: Option<u32>,
    /// 作業用フィールド（旧 object の退避先）。
    pub saved_object: Option<u32>,
    /// キャプチャ時刻。
    pub captured_at: f32,
    /// 遷移先ターゲット。
    pub target: Option<u32>,
    /// 遷移先が処理中かどうか。
    pub target_busy: bool,
    /// 第2スロットが処理中かどうか。
    pub slot_b_busy: bool,
    /// 引数2（遷移先へ引き渡す値）。
    pub arg_for_target: f32,
    /// 引数3（slot_a へ引き渡す値）。
    pub arg_for_a: f32,
}

/// 遷移ターゲットの入力。
#[derive(Clone, Copy, Debug)]
pub struct TransitionTarget {
    /// ターゲット識別子。
    pub id: u32,
    /// 処理中フラグ。
    pub busy: bool,
}

impl MorphTransition {
    /// 遷移を開始する。処理中の相手がいれば false を返して何も変更しない。
    ///
    /// 代入順序: saved_a ← arg_for_a 相当の旧値…ではなく旧 slot の数値フィールド、
    /// という原典の順序をそのまま写す（退避→時刻→差し替え）。
    pub fn begin_transition(
        &mut self,
        target: Option<TransitionTarget>,
        arg2: f32,
        arg3: f32,
        object: Option<u32>,
        now: f32,
    ) -> bool {
        if (self.slot_b.is_some() && self.slot_b_busy) || target.map(|t| t.busy).unwrap_or(false) {
            return false;
        }
        self.saved_a = self.arg_for_a;
        self.saved_b = self.slot_b;
        self.saved_object = self.object;
        self.captured_at = now;
        self.slot_b = target.map(|t| t.id);
        self.target_busy = target.map(|t| t.busy).unwrap_or(false);
        self.target = target.map(|t| t.id);
        self.arg_for_target = arg2;
        self.arg_for_a = arg3;
        self.object = object;
        true
    }
}

/// セルのグリッド座標値の取得: フラグ bit0 が無く値が存在すればその値、以外は 0。
pub fn cell_grid_value(flags: u32, value: Option<i32>) -> i32 {
    if flags & 1 == 0 {
        if let Some(v) = value {
            return v;
        }
    }
    0
}

/// 浮動小数座標の整数化（原典の変換ヘルパー相当: 切り捨て）。
pub fn float_to_int(v: f32) -> i32 {
    v as i32
}

/// 位置がセルの担当範囲内か: 屋内セルは常に false、
/// 屋外は (整数化した x >> 12) と (y >> 12) がグリッド座標と一致すれば true。
pub fn cell_contains_position(is_interior: bool, pos: Vec3, grid_x: i32, grid_y: i32) -> bool {
    if is_interior {
        return false;
    }
    let x = float_to_int(pos.x);
    let y = float_to_int(pos.y);
    if (x >> 12) != grid_x {
        return false;
    }
    if (y >> 12) != grid_y {
        return false;
    }
    true
}

/// 北方向回転の適用: 角度 = (反転 ? -1 : 1) × 北回転。
/// 角度が 0 でなければ Z 回転を掛け、0 なら入力をそのまま返す。
pub fn cell_apply_north_rotation(input: Vec3, north_rotation: f32, invert: bool) -> Vec3 {
    let angle = (if invert { -1.0f32 } else { 1.0f32 }) * north_rotation;
    if angle != 0.0 {
        Mat3::from_axis_angle(Vec3::Z, angle) * input
    } else {
        input
    }
}

/// セル内参照の最小モデル（参照リスト走査用）。
#[derive(Clone, Copy, Debug)]
pub struct CellRefEntry {
    /// 参照識別子。
    pub id: u32,
    /// 第1の種別述語。
    pub kind_a: bool,
    /// 第2の種別述語。
    pub kind_b: bool,
    /// ベース側フラグ。
    pub base_flags: u32,
    /// 参照側フラグ。
    pub flags: u32,
    /// 持ち主ノード識別子（無ければ None）。
    pub owner_node: Option<u32>,
}

/// 一括処理（フラグ付き）: 状態フラグか設定フラグが立っていれば何もしない。
/// 各参照について kind_a が真で、かつ（flag が偽か kind_b が真）なら適用する。
/// 戻り値: 適用した参照 id の列（処理順）。
pub fn cell_apply_to_refs(
    refs: &[Option<CellRefEntry>],
    flag: bool,
    state_blocked: bool,
    settings_blocked: bool,
) -> Vec<u32> {
    let mut applied = Vec::new();
    if !state_blocked && !settings_blocked {
        for entry in refs.iter().flatten() {
            if entry.kind_a && (!flag || entry.kind_b) {
                applied.push(entry.id);
            }
        }
    }
    applied
}

/// 全参照を管理側へ登録解除する走査: 存在する参照を順に返す。
pub fn cell_collect_refs_for_removal(refs: &[Option<CellRefEntry>]) -> Vec<u32> {
    refs.iter().flatten().map(|e| e.id).collect()
}

/// 全参照の再登録走査で発生するノード処理の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeProcessing {
    /// 通常処理。
    Normal,
    /// フラグ付き処理（処理側のフラグ28も立つ）。
    Flagged,
}

/// 再登録走査: 全参照を登録対象として返し、条件を満たす参照については
/// ノード処理（通常／フラグ付き）も返す。
/// 条件: 全体チェックが真 かつ ベースフラグ bit6 が立つ かつ ノードが存在する。
/// フラグ付きになるのは参照フラグ bit11 が立つ場合。
pub fn cell_reregister_refs(
    refs: &[Option<CellRefEntry>],
    global_check: bool,
) -> (Vec<u32>, Vec<(u32, NodeProcessing)>) {
    let mut registered = Vec::new();
    let mut processed = Vec::new();
    for entry in refs.iter().flatten() {
        registered.push(entry.id);
        if global_check && ((entry.base_flags >> 6) & 1) == 1 {
            if let Some(node) = entry.owner_node {
                if ((entry.flags >> 11) & 1) == 0 {
                    processed.push((node, NodeProcessing::Normal));
                } else {
                    processed.push((node, NodeProcessing::Flagged));
                }
            }
        }
    }
    (registered, processed)
}

/// セルのアイテム可否テストの入力シーム。
pub trait CellItemSeams {
    /// 種別 0 のベーステスト。
    fn base_test(&mut self, item_kind_data: u32) -> bool;
    /// 第1の数値取得。
    fn value_a(&mut self) -> u32;
    /// 第2の数値取得。
    fn value_b(&mut self) -> u32;
    /// フォーム解決＋仮想テスト（種別 6/8/9 と 1 用、解決先種別で分岐）。
    fn resolve_and_test(&mut self, form_id: u32, worldspace_form: bool) -> Option<bool>;
}

/// アイテム種別スイッチによるセル受け入れ可否。
///
/// `item` は (種別タグが期待値と一致するか, 種別, 比較値, フォームID)。
/// 種別タグ不一致・アイテム無しは false。
#[allow(clippy::too_many_arguments)]
pub fn cell_test_item<S: CellItemSeams>(
    seams: &mut S,
    item: Option<(bool, u32, u32, u32)>,
    flag_word_a: u32,
    flag_word_b: u32,
) -> bool {
    let mut result = false;
    if let Some((type_matches, kind, value, form_id)) = item {
        if type_matches {
            match kind {
                0 => result = seams.base_test(value),
                2 => {
                    if flag_word_a & 1 != 0 && seams.value_a() < value {
                        result = true;
                    }
                }
                3 => {
                    if flag_word_a & 1 != 0 && seams.value_b() < value {
                        result = true;
                    }
                }
                6 | 8 | 9 => {
                    if let Some(r) = seams.resolve_and_test(form_id, false) {
                        result = r;
                    }
                }
                4 => {
                    if flag_word_a & 1 != 0 || flag_word_b & 0x400 != 0 {
                        result = true;
                    } else if seams.value_a() < value {
                        result = true;
                    }
                }
                5 => {
                    if flag_word_a & 1 != 0 || flag_word_b & 0x400 != 0 {
                        result = true;
                    } else if seams.value_b() < value {
                        result = true;
                    }
                }
                1 => {
                    if flag_word_a & 1 != 0 {
                        result = true;
                    } else if let Some(r) = seams.resolve_and_test(form_id, true) {
                        result = r;
                    }
                }
                7 => result = true,
                _ => {}
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morph_teardown_clears_transform_data() {
        let mut s = MorphControllerState { transform_data: Some(7) };
        s.teardown();
        assert_eq!(s.transform_data, None);
    }

    #[test]
    fn transition_busy_target_rejected() {
        let mut t = MorphTransition::default();
        let busy = TransitionTarget { id: 3, busy: true };
        assert!(!t.begin_transition(Some(busy), 1.0, 2.0, None, 0.5));
        assert_eq!(t.target, None);
    }

    #[test]
    fn transition_captures_in_order() {
        let mut t = MorphTransition {
            slot_b: Some(9),
            object: Some(5),
            arg_for_a: 4.0,
            ..Default::default()
        };
        let tgt = TransitionTarget { id: 3, busy: false };
        assert!(t.begin_transition(Some(tgt), 1.5, 2.5, Some(8), 7.0));
        assert_eq!(t.saved_b, Some(9));
        assert_eq!(t.saved_object, Some(5));
        assert_eq!(t.saved_a, 4.0);
        assert_eq!(t.captured_at, 7.0);
        assert_eq!(t.slot_b, Some(3));
        assert_eq!(t.arg_for_target, 1.5);
        assert_eq!(t.arg_for_a, 2.5);
        assert_eq!(t.object, Some(8));
    }

    #[test]
    fn grid_value_rules() {
        assert_eq!(cell_grid_value(0, Some(42)), 42);
        assert_eq!(cell_grid_value(1, Some(42)), 0);
        assert_eq!(cell_grid_value(0, None), 0);
    }

    #[test]
    fn contains_position_rules() {
        assert!(!cell_contains_position(true, Vec3::ZERO, 0, 0));
        assert!(cell_contains_position(false, Vec3::new(4096.0, 0.0, 0.0), 1, 0));
        assert!(!cell_contains_position(false, Vec3::new(4095.0, 0.0, 0.0), 1, 0));
        assert!(!cell_contains_position(false, Vec3::new(4096.0, 8192.0, 0.0), 1, 0));
    }

    #[test]
    fn north_rotation_zero_is_identity() {
        let v = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(cell_apply_north_rotation(v, 0.0, false), v);
        let r = cell_apply_north_rotation(Vec3::X, std::f32::consts::FRAC_PI_2, false);
        assert!((r - Vec3::Y).length() < 1e-5);
        let ri = cell_apply_north_rotation(Vec3::X, std::f32::consts::FRAC_PI_2, true);
        assert!((ri + Vec3::Y).length() < 1e-5);
    }

    struct TestSeams;
    impl CellItemSeams for TestSeams {
        fn base_test(&mut self, _v: u32) -> bool {
            true
        }
        fn value_a(&mut self) -> u32 {
            3
        }
        fn value_b(&mut self) -> u32 {
            9
        }
        fn resolve_and_test(&mut self, _f: u32, _w: bool) -> Option<bool> {
            Some(true)
        }
    }

    #[test]
    fn item_switch_cases() {
        let mut s = TestSeams;
        assert!(cell_test_item(&mut s, Some((true, 7, 0, 0)), 0, 0));
        assert!(!cell_test_item(&mut s, Some((false, 7, 0, 0)), 0, 0));
        assert!(!cell_test_item(&mut s, None, 0, 0));
        // 種別2: フラグ無しでは false、フラグ有りで value_a(3) < 5 なら true
        assert!(!cell_test_item(&mut s, Some((true, 2, 5, 0)), 0, 0));
        assert!(cell_test_item(&mut s, Some((true, 2, 5, 0)), 1, 0));
        assert!(!cell_test_item(&mut s, Some((true, 2, 2, 0)), 1, 0));
        // 種別4: フラグ無しでも value_a(3) < 5 で true
        assert!(cell_test_item(&mut s, Some((true, 4, 5, 0)), 0, 0));
        // 種別5: value_b(9) < 5 は false
        assert!(!cell_test_item(&mut s, Some((true, 5, 5, 0)), 0, 0));
    }
}
