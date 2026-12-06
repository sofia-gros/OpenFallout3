//! 衝突データの初期化・境界体積・状態遷移・複製の下書き。
//!
//! 中核の条件評価・代入順序は台帳トレース通りに実装し、実オブジェクトへの
//! 作用は名前つきシームとして分離する。

/// 三次元点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionPoint {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

/// ゼロ点（共有既定値）をそのまま返す。
pub fn zero_point(zero: CollisionPoint) -> CollisionPoint {
    zero
}

/// 衝突データの数値フィールド群。
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionDataFields {
    /// 伝播モード（初期化で 2）。
    pub propagation_mode: i32,
    /// 衝突モード（初期化で 3）。
    pub collision_mode: i32,
    /// ローカル速度の元になる第一ベクトル。
    pub vec_a: [f32; 3],
    /// ワールド速度の元になる第二ベクトル。
    pub vec_b: [f32; 3],
    /// フラグバイト群（全て 0 へ）。
    pub flags: [u8; 4],
    /// 汎用ポインタスロット数値（全て 0 へ）。
    pub slots: [i32; 6],
}

/// 衝突データを初期化する：初期化呼び出しの後に各フィールドを順に書く。
pub fn init_collision_data(default_vec: [f32; 3]) -> CollisionDataFields {
    CollisionDataFields {
        propagation_mode: 2,
        collision_mode: 3,
        vec_a: default_vec,
        vec_b: default_vec,
        flags: [0; 4],
        slots: [0; 6],
    }
}

/// 境界体積の設定結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundingVolumeAssignment {
    /// 旧体積への解放通知回数。
    pub released_old: u32,
    /// 派生体積が設定されたか。
    pub has_derived: bool,
    /// 親へ派生体積を結び付けたか。
    pub linked: bool,
}

/// 境界体積の設定：旧 2 スロットを解放し、新体積とその派生を保持する。
pub fn assign_bounding_volume(
    had_old_a: bool,
    had_old_b: bool,
    new_present: bool,
    derived_present: bool,
    has_parent_slot: bool,
) -> BoundingVolumeAssignment {
    let mut released = 0;
    if had_old_a {
        released += 1;
    }
    if had_old_b {
        released += 1;
    }
    if new_present {
        BoundingVolumeAssignment {
            released_old: released,
            has_derived: derived_present,
            linked: derived_present && has_parent_slot,
        }
    } else {
        BoundingVolumeAssignment {
            released_old: released,
            has_derived: false,
            linked: false,
        }
    }
}

/// 衝突モード名の接尾辞を選ぶ。
pub fn collision_mode_suffix(mode: u32) -> &'static str {
    match mode {
        0 => " = USE_OBB",
        1 => " = USE_TRI",
        2 => " = USE_ABV",
        3 => " = NOTEST",
        4 => " = USE_NIBOUND",
        _ => " = UNKNOWN!!!",
    }
}

/// 接頭辞にモード接尾辞を付けた文字列を作る（必要バッファ長は接頭辞 + 0x11）。
pub fn format_collision_mode(prefix: &str, mode: u32) -> String {
    format!("{}{}", prefix, collision_mode_suffix(mode))
}

/// 名前整形のバッファ長：名前長 + 0x20。
pub fn format_name_buffer_len(name: &str) -> usize {
    name.len() + 0x20
}

/// ワールド速度の決定：親があり親側データがあれば変換＋親データ速度、
/// 親のみなら変換のみ、親がなければローカル速度をそのまま使う。
pub fn resolve_world_velocity(
    gate_open: bool,
    parent_present: bool,
    parent_data_velocity: Option<CollisionPoint>,
    transformed_local: CollisionPoint,
    local: CollisionPoint,
) -> CollisionPoint {
    if gate_open {
        if parent_present {
            if let Some(pv) = parent_data_velocity {
                return CollisionPoint {
                    x: pv.x + transformed_local.x,
                    y: pv.y + transformed_local.y,
                    z: pv.z + transformed_local.z,
                };
            }
            return transformed_local;
        }
    }
    local
}

/// 頂点データの確保条件：対象があり未確保で頂点数が正なら確保する。
pub fn should_allocate_points(
    target_present: bool,
    has_points: bool,
    vertex_count: usize,
) -> Option<usize> {
    if target_present && !has_points && vertex_count != 0 {
        Some(vertex_count)
    } else {
        None
    }
}

/// シーン設定後のフラグ付与：対象が有効でモードが 0 か 1 なら 0x33 を立てる。
pub fn scene_flag_bits(scene_ok: bool, helper_present: bool, mode: i32) -> u32 {
    if scene_ok && helper_present && (mode == 0 || mode == 1) {
        0x33
    } else {
        0
    }
}

/// 三角データ生成の分岐。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriDataBranch {
    /// 既に生成済みで即終了。
    AlreadyExists,
    /// 三角形シェイプ経路。
    TriShape,
    /// ストリップ経路。
    TriStrips,
    /// 対象なし。
    None,
}

/// 三角データ生成の経路を決める。
pub fn tri_data_branch(
    scene_present: bool,
    is_tri_shape: bool,
    is_tri_strips: bool,
    has_tri_data: bool,
) -> TriDataBranch {
    if !scene_present {
        return TriDataBranch::None;
    }
    if is_tri_shape {
        if has_tri_data {
            return TriDataBranch::AlreadyExists;
        }
        return TriDataBranch::TriShape;
    }
    if is_tri_strips {
        if has_tri_data {
            return TriDataBranch::AlreadyExists;
        }
        return TriDataBranch::TriStrips;
    }
    TriDataBranch::None
}

/// ストリップから退化三角形を除いた有効三角形数を数える。
pub fn count_nondegenerate_triangles(indices: &[[u16; 3]]) -> usize {
    let mut count = 0;
    for p in indices {
        if p[0] != p[1] && p[0] != p[2] && p[1] != p[2] {
            count += 1;
        }
    }
    count
}

/// 衝突状態の遷移結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollideStateTransition {
    /// 遷移後の状態値。
    pub next_state: i32,
    /// サブ状態（対象ありの場合に 2）。
    pub sub_state: Option<i32>,
    /// 対象あり経路を取ったか。
    pub took_then: bool,
}

/// バージョン上限未満でのみ状態遷移する（上限以上は即終了）。
pub fn transition_collide_state(
    version: u32,
    state: i32,
    has_target: bool,
) -> Option<CollideStateTransition> {
    if version >= 0x0a00_0106 {
        return None;
    }
    let (next, apply) = match state {
        0 => (3, true),
        1 => (3, false),
        2 => (0, true),
        3 => (2, true),
        4 => (2, false),
        _ => return None,
    };
    Some(CollideStateTransition {
        next_state: next,
        sub_state: if apply && has_target { Some(2) } else { None },
        took_then: apply && has_target,
    })
}

/// ストリーム読み込み：新版では 2 値、旧版では 1 値だけを読む。
pub fn load_mode_values(new_version: bool, first: i32, second: i32) -> (i32, Option<i32>) {
    if new_version {
        (first, Some(second))
    } else {
        (first, None)
    }
}

/// リンク後のフラグ付与条件：版が古く対象が有効でモードが 0/1 なら 0x33。
pub fn link_flag_bits(old_version: bool, target_ok: bool, mode: i32) -> u32 {
    if old_version && target_ok && (mode == 0 || mode == 1) {
        0x33
    } else {
        0
    }
}

/// 子の有無で保存する真偽値が変わる二値保存。
pub fn save_child_flag(has_child: bool) -> bool {
    has_child
}

/// 複製時の手順：境界体積があれば複製して設定し、衝突対象があれば
/// 頂点確保・補助処理・三角生成（引数 1）の順に進める。
pub fn clone_steps(has_bv: bool, has_collision_object: bool, dest_has_vertices: bool) -> Vec<u8> {
    let mut steps = Vec::new();
    if has_bv {
        steps.push(1); // 境界体積の複製と設定
    }
    if has_collision_object {
        if !dest_has_vertices {
            steps.push(2); // 頂点確保
            steps.push(3); // 補助処理
        }
        steps.push(4); // 三角データ生成
    }
    steps
}

/// フラグ付き破棄：破棄処理の後にフラグ 1 があればメモリを解放する。
pub fn destroy_if_flagged(flags: u32) -> bool {
    flags & 1 != 0
}

/// 他方との一致判定の中核：モード値が一致し、境界体積の種別が一致すれば真。
pub fn matches_other(
    probe_ok: bool,
    other_present: bool,
    node_found: bool,
    mode_a_match: bool,
    mode_b_match: bool,
    bv_kind_a: Option<i32>,
    bv_kind_b: Option<i32>,
    same_bv: bool,
) -> bool {
    if !probe_ok {
        if !other_present {
            return false;
        }
        if !node_found {
            return false;
        }
    }
    if !mode_a_match {
        return false;
    }
    if !mode_b_match {
        return false;
    }
    match (bv_kind_a, bv_kind_b) {
        (Some(a), Some(b)) => {
            if a != b {
                return false;
            }
        }
        _ => {}
    }
    same_bv
}

/// 共有テーブルへの参照を返すだけの取得（識別子は引数で表す）。
pub fn shared_table_ref<T>(table: &T) -> &T {
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_and_mode_names() {
        let f = init_collision_data([1.0, 2.0, 3.0]);
        assert_eq!(f.propagation_mode, 2);
        assert_eq!(f.collision_mode, 3);
        assert_eq!(
            format_collision_mode("m", 0),
            "m = USE_OBB".to_string()
        );
        assert_eq!(
            format_collision_mode("m", 99),
            "m = UNKNOWN!!!".to_string()
        );
        assert_eq!(format_name_buffer_len("abcd"), 4 + 0x20);
    }

    #[test]
    fn transitions_and_triangles() {
        assert_eq!(
            transition_collide_state(0x0a00_0106, 0, true),
            None
        );
        let t = transition_collide_state(1, 0, true).unwrap();
        assert_eq!(t.next_state, 3);
        assert_eq!(t.sub_state, Some(2));
        let t2 = transition_collide_state(1, 1, true).unwrap();
        assert_eq!(t2.next_state, 3);
        assert_eq!(t2.sub_state, None);
        assert_eq!(
            count_nondegenerate_triangles(&[[0, 1, 2], [0, 0, 2], [3, 4, 5]]),
            2
        );
        assert_eq!(link_flag_bits(true, true, 1), 0x33);
        assert_eq!(link_flag_bits(false, true, 1), 0);
    }

    #[test]
    fn velocity_and_clone() {
        let local = CollisionPoint { x: 1.0, y: 0.0, z: 0.0 };
        let trans = CollisionPoint { x: 0.0, y: 2.0, z: 0.0 };
        let pv = CollisionPoint { x: 0.0, y: 0.0, z: 3.0 };
        assert_eq!(
            resolve_world_velocity(true, true, Some(pv), trans, local),
            CollisionPoint { x: 0.0, y: 2.0, z: 3.0 }
        );
        assert_eq!(
            resolve_world_velocity(false, true, Some(pv), trans, local),
            local
        );
        assert_eq!(clone_steps(true, true, false), vec![1, 2, 3, 4]);
        assert_eq!(clone_steps(false, true, true), vec![4]);
        assert!(destroy_if_flagged(1));
        assert!(!destroy_if_flagged(2));
    }
}
