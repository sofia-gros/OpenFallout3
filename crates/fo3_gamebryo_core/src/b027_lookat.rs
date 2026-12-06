//! 注視コントローラの下書き。
//!
//! 更新の中核: 対象と自身のワールド位置から視線方向を作り、距離二乗が
//! 0.001 未満なら単位回転、そうでなければ方向を正規化し、上方向を
//! 方向 Z 成分で分岐して直交化し、反転フラグと軸設定で回転の列を組む。
//! 3 次元ベクトル演算は成分計算で直接書く。

use crate::b027_anim_common::Point3;

/// ベクトルの内積。
fn dot(a: Point3, b: Point3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// ベクトルの外積。
fn cross(a: Point3, b: Point3) -> Point3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// ベクトルの正規化（原典の正規化呼び出しと同じ位置で使う）。
fn normalize(v: Point3) -> Point3 {
    let len = dot(v, v).sqrt();
    if len == 0.0 {
        return v;
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

/// 注視コントローラのモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct LookAtController {
    /// 注視先オブジェクトのトークン。
    pub look_at: Option<u64>,
    /// 軸設定（0/1/2）。
    pub axis: u32,
    /// 反転フラグ。
    pub flip: bool,
    /// 有効フラグ。
    pub active: bool,
    /// 対象が存在するか。
    pub has_target: bool,
}

impl Default for LookAtController {
    fn default() -> Self {
        Self { look_at: None, axis: 0, flip: false, active: false, has_target: false }
    }
}

/// 注視更新の入力（対象と自身と親のワールド変換）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookAtFrame {
    /// 対象のワールド平行移動。
    pub target_world_translation: Point3,
    /// 自身のローカル平行移動。
    pub node_translation: Point3,
    /// 親のワールド平行移動（親なしなら未使用）。
    pub parent_world_translation: Point3,
    /// 親のワールド回転の列ベクトル（親なしなら単位行列）。
    pub parent_rotation_cols: [Point3; 3],
    /// 親のワールドスケール。
    pub parent_scale: f32,
    /// 親が存在するか。
    pub has_parent: bool,
}

/// 行列の列ベクトルで点を回す（列×成分の線形結合）。
fn apply_columns(cols: [Point3; 3], p: Point3) -> Point3 {
    [
        cols[0][0] * p[0] + cols[1][0] * p[1] + cols[2][0] * p[2],
        cols[0][1] * p[0] + cols[1][1] * p[1] + cols[2][1] * p[2],
        cols[0][2] * p[0] + cols[1][2] * p[1] + cols[2][2] * p[2],
    ]
}

impl LookAtController {
    /// リンク読み込みトレース: 基底リンクシーム→読み込み済みオブジェクトを
    /// 注視先へ代入する。
    pub fn link_object(&mut self, base_link: &mut dyn FnMut(), loaded_object: &mut dyn FnMut() -> Option<u64>) {
        base_link();
        self.look_at = loaded_object();
    }

    /// 注視更新トレース。
    ///
    /// 対象がないか無効なら何もしない。ワールド位置は親があれば
    /// 親平行移動＋親回転×（自平行移動）×親スケール、なければ自平行移動。
    /// 視線方向の距離二乗が 0.001 未満なら単位回転を返す。それ以外は
    /// 方向を正規化し、Z が 0.999〜1.001 の範囲なら上方向候補と d=方向 Y、
    /// そうでなければ別の上方向候補と d=方向 Z を選び、上方向から方向×d を
    /// 引いて正規化する。反転フラグがなければ方向を反転し、右方向=
    /// 上×方向として軸設定で列を組む。最後に親回転の逆変換シームを掛ける。
    /// 戻り値は設定される回転の列（更新しない場合は None）。
    pub fn update(&self, frame: &LookAtFrame, parent_inverse_apply: &mut dyn FnMut([Point3; 3]) -> [Point3; 3]) -> Option<[Point3; 3]> {
        if !self.has_target || !self.active {
            return None;
        }
        let target_pos = frame.target_world_translation;
        let (parent_rot, world_pos) = if frame.has_parent {
            let rotated = apply_columns(frame.parent_rotation_cols, frame.node_translation);
            let scaled = [rotated[0] * frame.parent_scale, rotated[1] * frame.parent_scale, rotated[2] * frame.parent_scale];
            (
                frame.parent_rotation_cols,
                [
                    frame.parent_world_translation[0] + scaled[0],
                    frame.parent_world_translation[1] + scaled[1],
                    frame.parent_world_translation[2] + scaled[2],
                ],
            )
        } else {
            ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], frame.node_translation)
        };
        let _ = parent_rot;
        let mut at = [target_pos[0] - world_pos[0], target_pos[1] - world_pos[1], target_pos[2] - world_pos[2]];
        let dist_sq = dot(at, at);
        if dist_sq < 0.001 {
            return Some([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        }
        at = normalize(at);
        let (mut up, d) = if at[2] < 1.001 && at[2] > 0.999_000_012_874_603_3 {
            ([0.0, 1.0, 0.0], at[1])
        } else {
            ([0.0, 0.0, 1.0], at[2])
        };
        // 上方向候補の実値は原典の大域定数（シーム値として代表軸を使う）。
        up = [up[0] - at[0] * d, up[1] - at[1] * d, up[2] - at[2] * d];
        up = normalize(up);
        if !self.flip {
            at = [-at[0], -at[1], -at[2]];
        }
        let right = cross(up, at);
        let neg_right = [-right[0], -right[1], -right[2]];
        let neg_up = [-up[0], -up[1], -up[2]];
        let cols = match self.axis {
            0 => [at, up, neg_right],
            1 => [right, at, neg_up],
            _ => [right, up, at],
        };
        Some(parent_inverse_apply(cols))
    }
}

/// マップ経由リンク解決トレース: 項目の管理マップで自身を引いて相手を
/// 得て、保持参照があればその解決先を項目の参照へ書き込む。
pub fn lookup_and_link_item(
    item_manager_lookup: &mut dyn FnMut(u64) -> Option<u64>,
    held_ref: Option<u64>,
    item_ref: &mut Option<u64>,
    self_key: u64,
) {
    let _resolved_self = item_manager_lookup(self_key);
    if let Some(held) = held_ref {
        let found = item_manager_lookup(held);
        let resolved = found.unwrap_or(held);
        *item_ref = Some(resolved);
    }
}

/// 複製トレース: 新規構築→基底複写シーム→フィールド複写→ビットと
/// フィールドの写しシーム（ビット 1 とフィールド 6/1）。
pub fn clone_controller_fields(
    source_field_a: u32,
    source_ref: Option<u64>,
    base_copy: &mut dyn FnMut(&mut (u32, Option<u64>)),
    bit: bool,
    field: u32,
) -> (u32, Option<u64>, bool, u32) {
    let mut dest = (0u32, None);
    base_copy(&mut dest);
    dest.0 = source_field_a;
    dest.1 = source_ref;
    (dest.0, dest.1, bit, field)
}

/// 形態データ生成トレース: 新規オブジェクトのトークンを返すだけの生成。
pub fn create_morph_data(alloc_ok: bool) -> Option<u64> {
    if alloc_ok { Some(0) } else { None }
}

/// 基底読み込みのみのトレース（この行は基底読み込みシームの呼び出しだけ）。
pub fn base_only_load(base_load: &mut dyn FnMut()) {
    base_load();
}

/// ストリーム書き出しトレース: 基底シーム→ハンドラ経由で 2 バイト書く→
/// 参照のリンク書き出しシーム。
pub fn stream_write_fields(
    base_write: &mut dyn FnMut(),
    handler_write: &mut dyn FnMut(&[u8; 2]) -> usize,
    counter: &mut usize,
    field_a: u16,
    ref_write: &mut dyn FnMut(),
) {
    base_write();
    let bytes = field_a.to_le_bytes();
    let local = handler_write(&bytes);
    *counter += local;
    ref_write();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(target: Point3) -> LookAtFrame {
        LookAtFrame {
            target_world_translation: target,
            node_translation: [0.0, 0.0, 0.0],
            parent_world_translation: [0.0, 0.0, 0.0],
            parent_rotation_cols: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            parent_scale: 1.0,
            has_parent: false,
        }
    }

    #[test]
    fn update_inactive_returns_none() {
        let ctl = LookAtController::default();
        assert!(ctl.update(&frame([1.0, 0.0, 0.0]), &mut |c| c).is_none());
    }

    #[test]
    fn update_close_target_gives_identity() {
        let mut ctl = LookAtController::default();
        ctl.active = true;
        ctl.has_target = true;
        let cols = ctl.update(&frame([0.01, 0.0, 0.0]), &mut |c| c).unwrap();
        assert_eq!(cols, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    }

    #[test]
    fn update_axis2_columns_are_orthonormal() {
        let mut ctl = LookAtController::default();
        ctl.active = true;
        ctl.has_target = true;
        ctl.axis = 2;
        ctl.flip = true;
        let cols = ctl.update(&frame([0.0, 3.0, 0.0]), &mut |c| c).unwrap();
        // 視線は +Y、上は +Z 方向へ直交化されるため列は軸の置換になる。
        assert_eq!(cols[2], [0.0, 1.0, 0.0]);
        for col in cols {
            assert!((dot(col, col) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn lookup_resolves_held_ref() {
        let mut item_ref = None;
        lookup_and_link_item(&mut |k| if k == 9 { Some(77) } else { None }, Some(9), &mut item_ref, 1);
        assert_eq!(item_ref, Some(77));
        let mut item_ref2 = None;
        lookup_and_link_item(&mut |_| None, Some(9), &mut item_ref2, 1);
        assert_eq!(item_ref2, Some(9));
    }
}
