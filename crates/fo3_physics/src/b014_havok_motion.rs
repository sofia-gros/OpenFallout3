//! B014 下書き: Havok 運動（キャラクタ／球）・ファントム・世界操作の計算群。
//!
//! 慣性逆数のような純計算はそのまま写し、世界や島の再編を伴う箇所は
//! 手順の分岐・順序を保ったうえでエンジン接続を名前つきシームにする。

use crate::b014_havok_math::Vec4;

/// 3x3 行列（列優先の 3 列 × 4 成分。元の行列レイアウト相当）。
pub type Matrix3 = [Vec4; 3];

/// 慣性行列をゼロクリアしたうえで、対角 3 成分へ `1 / 局所慣性` を置く。
pub fn character_inertia_matrix(local_inertia: f32) -> [f32; 12] {
    let value = 1.0f32 / local_inertia;
    let mut values = [0.0f32; 12];
    for v in values.iter_mut() {
        *v = 0.0;
    }
    values[0] = value;
    values[5] = value;
    values[10] = value;
    values
}

/// 対角最大成分の逆数を 3 成分すべてへ設定する（キャラクタ／球で共通の形）。
///
/// 最大値が正でなければ逆数は 0。
pub fn inertia_and_mass_inv_from_max_diag(inertia: &Matrix3) -> [f32; 3] {
    let a = inertia[0][0].max(inertia[1][1]).max(inertia[2][2]);
    let inv = if a > 0.0 { 1.0 / a } else { 0.0 };
    [inv, inv, inv]
}

/// 平坦な 16 成分行列の対角 (0, 5, 10) の最小値を 3 成分すべてへ設定する。
pub fn inertia_and_mass_inv_from_min_diag_flat(src: &[f32; 16]) -> [f32; 3] {
    let a = src[0];
    let b = src[5];
    let c = if a < b { a } else { b };
    let third = src[10];
    let min_all = if c < third { c } else { third };
    [min_all, min_all, min_all]
}

/// 平坦な 16 成分行列の対角最小（if/else 形の比較順序版）。
pub fn inertia_and_mass_inv_from_min_diag_flat_ifelse(param: &[f32; 16]) -> [f32; 3] {
    let v0 = param[0];
    let v5 = param[5];
    let min_val = if v0 < v5 { v0 } else { v5 };
    let v10 = param[10];
    let result = if min_val < v10 { min_val } else { v10 };
    [result, result, result]
}

/// 4 成分だけを持つ保存用ベクトル値（元の保存構造体の形）。
///
/// コンストラクタは w 成分だけを与え、他成分は元の未初期化相当として
/// 0 で置く（この差異は検証フェーズで要確認）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SavedVector4 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

impl SavedVector4 {
    /// w = value で構築する。
    pub fn new(value: f32) -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0, w: value }
    }
}

/// 単純形状ファントムの重なり一覧から対象を取り除く。
///
/// 形状を持つ対象について末尾から探し、見つかれば通知（除去=true）→
/// 件数を 1 減らし → 末尾要素をその位置へ詰める。見つからなければ
/// 通知（除去=false）だけを行う。形状が無ければ何もしない。
pub fn simple_phantom_remove_collidable<T: PartialEq>(
    overlaps: &mut Vec<T>,
    target: &T,
    has_shape: bool,
    notify: &mut dyn FnMut(bool),
) {
    if has_shape {
        let mut i = overlaps.len() as i32 - 1;
        while i >= 0 {
            if &overlaps[i as usize] == target {
                notify(true);
                overlaps.remove(i as usize);
                // 元は末尾要素の詰め替え（順序は保たれない）。
                let last = overlaps.pop().unwrap();
                if (i as usize) < overlaps.len() {
                    overlaps.insert(i as usize, last);
                } else {
                    overlaps.push(last);
                }
                return;
            }
            i -= 1;
        }
        notify(false);
    }
}

/// 形状ファントムへ形状を設定する際のキュー接続シーム。
pub trait ShapePhantomSeam {
    /// 保留中操作の件数（0 なら即時経路）。
    fn pending_operation_count(&self) -> i32;
    /// 操作（種別 5 = 形状設定）をキューへ積む。
    fn enqueue_operation(&mut self, op_type: i32, shape_id: usize);
    /// ロック取得を伴う即時経路の開始。
    fn begin_immediate(&mut self);
    /// 旧形状の参照を外す。
    fn release_old_shape(&mut self);
    /// 形状変更の通知。
    fn notify_shape_changed(&mut self);
    /// 即時経路の終了処理（後処理＋アンロック）。
    fn end_immediate(&mut self);
}

/// 形状設定の本体手順: キューに保留操作があれば種別 5 の操作を積んで 0 を返す。
/// 無ければ即時経路（開始 → 参照付け替えは呼び出し側状態 → 通知 → 終了）で 1 を返す。
pub fn shape_phantom_set_shape<S: ShapePhantomSeam>(seam: &mut S, has_queue: bool, shape_id: usize) -> u32 {
    if has_queue && seam.pending_operation_count() != 0 {
        seam.enqueue_operation(5, shape_id);
        return 0;
    }
    if has_queue {
        seam.begin_immediate();
    }
    seam.release_old_shape();
    seam.notify_shape_changed();
    if has_queue {
        seam.end_immediate();
    }
    1
}

/// 衝突フィルタ値の設定に伴うスケーリング済み一時値の生成シーム。
pub trait CollisionFilterSeam {
    /// 内部係数（元の +4 フィールド）。
    fn inner_factor(&self) -> f32;
    /// 一時値を生成して破棄するまでの処理（元の生成＋後始末）。
    fn with_temporary(&mut self, value: i32, scaled: f32);
}

/// フィルタ設定: 接続先があれば、内部係数 × 全体係数でスケーリングした
/// 一時値を生成して処理する。接続先が無ければ値の転送だけ。
pub fn shape_phantom_apply_filter<S: CollisionFilterSeam>(
    seam: &mut S,
    has_world_link: bool,
    value: i32,
    set_base_value: &mut dyn FnMut(i32),
) {
    set_base_value(value);
    if has_world_link {
        let scaled = seam.inner_factor() * COLLISION_FILTER_SCALE;
        seam.with_temporary(value, scaled);
    }
}

/// 衝突フィルタの全体係数（元の大域名定数）。
pub const COLLISION_FILTER_SCALE: f32 = 0.03125;

/// 変換コピー: 4 成分をそのまま写し、接続先があれば半分のスケーリング
/// （内部値 +4 のフィールド × 0.5）を加えた中間値で中間処理シームを呼ぶ。
pub fn phantom_copy_transform(
    source: Vec4,
    dest: &mut Vec4,
    link_factor: Option<f32>,
    extra: f32,
    apply: &mut dyn FnMut(Vec4, f32),
) {
    *dest = source;
    if let Some(factor) = link_factor {
        let scaled = factor * 0.5;
        let sum = scaled + extra;
        apply(*dest, sum);
    }
}

/// 運動種別の列挙（元の運動種別と同じ並び）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionKind {
    /// 無効。
    Invalid,
    /// 動的。
    Dynamic,
    /// 球慣性。
    SphereInertia,
    /// 箱慣性。
    BoxInertia,
    /// キーフレーム。
    Keyframed,
    /// 固定。
    Fixed,
    /// 薄箱慣性。
    ThinBoxInertia,
    /// キャラクタ。
    Character,
}

/// 慣性が必要な種別か（固定とキーフレーム以外）。
pub fn motion_needs_inertia(kind: MotionKind) -> bool {
    kind != MotionKind::Fixed && kind != MotionKind::Keyframed
}

/// 運動種別変更の世界再編シーム。
pub trait MotionTypeChangeSeam {
    /// 参照を 1 つ増やす。
    fn add_reference(&mut self);
    /// 参照を 1 つ外す。
    fn remove_reference(&mut self);
    /// 保存済み運動があるか。
    fn has_saved_motion(&self) -> bool;
    /// 世界が存在するか。
    fn has_world(&self) -> bool;
    /// 保留操作の実行を止める／再開する。
    fn block_pending_operations(&mut self, block: bool);
    /// クリティカル操作を許可／禁止する。
    fn allow_critical_operations(&mut self, allow: bool);
    /// 付随する制約を外して移動リストへ移す。
    fn remove_attached_constraints(&mut self);
    /// 固定島から動作を外す。
    fn remove_attached_actions_from_fixed_island(&mut self);
    /// 動的島から動作を外す。
    fn remove_attached_actions_from_dynamic_island(&mut self);
    /// 固定相手とつながるエージェントを外す。
    fn remove_attached_agents(&mut self);
    /// 島の分割チェックを要求する。
    fn request_split_check(&mut self);
    /// 実体を島から外す。
    fn remove_entity_from_island(&mut self);
    /// 運動オブジェクトを差し替える。
    fn replace_motion_object(&mut self, new_kind: MotionKind, new_needs: bool, old_needs: bool);
    /// 実体を島へ加える。
    fn add_entity_to_island(&mut self);
    /// 動作を実体の島へ加える。
    fn add_actions_to_island(&mut self);
    /// 外した制約を即時追加し直し、各参照を外す。
    fn readd_constraints_immediately(&mut self);
    /// 衝突相手との島統合が必要なら行う。
    fn merge_islands_with_partners(&mut self);
    /// エージェントトラックを島へ戻す。
    fn append_agent_track(&mut self);
    /// 固定化時の運動状態凍結と衝突情報の再計算。
    fn freeze_and_recollide(&mut self);
    /// 衝突フィルタを更新する。
    fn update_collision_filter(&mut self);
    /// 保留操作の実行を試みる。
    fn attempt_pending_operations(&mut self);
}

/// 運動種別変更の本体手順。
///
/// 同種別なら即戻り。慣性が必要になる変更で保存済み運動が無ければ戻る。
/// 固定⇔非固定の切替かつ世界がある場合は島の再編一式を行い、
/// それ以外は運動オブジェクトの差し替え（＋世界があればフィルタ更新）だけ。
pub fn set_motion_type<S: MotionTypeChangeSeam>(
    seam: &mut S,
    old_kind: MotionKind,
    new_kind: MotionKind,
    island_entity_count: i32,
) {
    if old_kind == new_kind {
        return;
    }
    let new_needs = motion_needs_inertia(new_kind);
    let old_needs = motion_needs_inertia(old_kind);
    if new_needs && !old_needs && !seam.has_saved_motion() {
        return;
    }
    seam.add_reference();
    let has_world = seam.has_world();
    let change_fixed = (old_kind == MotionKind::Fixed) != (new_kind == MotionKind::Fixed);
    if has_world && change_fixed {
        seam.block_pending_operations(true);
        seam.allow_critical_operations(false);
        seam.remove_attached_constraints();
        if new_kind != MotionKind::Fixed {
            seam.remove_attached_actions_from_fixed_island();
        } else {
            seam.remove_attached_actions_from_dynamic_island();
        }
        seam.remove_attached_agents();
        if old_kind != MotionKind::Fixed && island_entity_count > 2 {
            seam.request_split_check();
        }
        seam.remove_entity_from_island();
        seam.replace_motion_object(new_kind, new_needs, old_needs);
        seam.add_entity_to_island();
        seam.add_actions_to_island();
        seam.allow_critical_operations(true);
        seam.readd_constraints_immediately();
        if new_kind != MotionKind::Fixed {
            seam.merge_islands_with_partners();
        }
        seam.append_agent_track();
        if new_kind == MotionKind::Fixed {
            seam.freeze_and_recollide();
        }
        seam.update_collision_filter();
        seam.block_pending_operations(false);
        seam.attempt_pending_operations();
    } else {
        seam.replace_motion_object(new_kind, new_needs, old_needs);
        if has_world {
            seam.update_collision_filter();
        }
    }
    seam.remove_reference();
}

/// 列挙型の名前引き（元の列挙クラスへの名前照会の転送形）。
pub trait EnumNameSeam {
    /// 名前から列挙値を取得する（成否は戻り値の有無）。
    fn enum_value_of_name(&self, type_name: &str) -> Option<i32>;
}

/// 名前引きの本体: 取得した値を 16 ビットへ切り詰めて返す。
pub fn enum_value_of_name_as_i16<S: EnumNameSeam>(seam: &S, type_name: &str) -> i16 {
    let ret = seam.enum_value_of_name(type_name).unwrap_or(0);
    ret as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_inertia_diag() {
        let m = character_inertia_matrix(4.0);
        assert_eq!(m[0], 0.25);
        assert_eq!(m[5], 0.25);
        assert_eq!(m[10], 0.25);
        assert_eq!(m[1], 0.0);
        assert_eq!(m[11], 0.0);
    }

    #[test]
    fn max_diag_inertia_inv() {
        let inertia: Matrix3 = [
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 8.0, 0.0, 0.0],
            [0.0, 0.0, 4.0, 0.0],
        ];
        assert_eq!(inertia_and_mass_inv_from_max_diag(&inertia), [0.125, 0.125, 0.125]);
        let zero: Matrix3 = [[0.0; 4]; 3];
        assert_eq!(inertia_and_mass_inv_from_max_diag(&zero), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn min_diag_flat() {
        let mut src = [0.0f32; 16];
        src[0] = 9.0;
        src[5] = 3.0;
        src[10] = 5.0;
        assert_eq!(inertia_and_mass_inv_from_min_diag_flat(&src), [3.0, 3.0, 3.0]);
        assert_eq!(inertia_and_mass_inv_from_min_diag_flat_ifelse(&src), [3.0, 3.0, 3.0]);
    }

    #[test]
    fn phantom_remove_swaps_last() {
        let mut overlaps = vec![10, 20, 30, 40];
        let mut notes = Vec::new();
        simple_phantom_remove_collidable(&mut overlaps, &20, true, &mut |removed| notes.push(removed));
        assert_eq!(notes, vec![true]);
        assert_eq!(overlaps.len(), 3);
        assert!(overlaps.contains(&40) && overlaps.contains(&10) && overlaps.contains(&30));
        let mut notes2 = Vec::new();
        simple_phantom_remove_collidable(&mut overlaps, &99, true, &mut |removed| notes2.push(removed));
        assert_eq!(notes2, vec![false]);
        assert_eq!(overlaps.len(), 3);
    }

    #[test]
    fn motion_needs_inertia_kinds() {
        assert!(!motion_needs_inertia(MotionKind::Fixed));
        assert!(!motion_needs_inertia(MotionKind::Keyframed));
        assert!(motion_needs_inertia(MotionKind::Dynamic));
    }

    #[test]
    fn enum_name_truncates_to_i16() {
        struct Seam;
        impl EnumNameSeam for Seam {
            fn enum_value_of_name(&self, _name: &str) -> Option<i32> {
                Some(0x1_0005)
            }
        }
        assert_eq!(enum_value_of_name_as_i16(&Seam, "x"), 5);
    }
}
