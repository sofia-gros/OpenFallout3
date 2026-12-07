//! 影対象オブジェクトの走査群。
//!
//! 処理対象走査・追加対象走査・対象追加の 3 関数を、条件評価と
//! 呼び出しの順序を保って記述する。視錐台テスト・距離テスト・
//! 形状追加は名前付きシーム（トレイト）として分離する。

use crate::b055_shadow_light::{should_recurse_child, ShadowObjectView};

/// バウンド（中心と半径）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkBound {
    /// 中心。
    pub center: [f32; 3],
    /// 半径。
    pub radius: f32,
}

/// 走査対象オブジェクトの読み取り値。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WalkObject {
    /// オブジェクトフラグ。
    pub flags: u32,
    /// 子を持つノードかどうか。
    pub is_node: bool,
    /// 子オブジェクトの添字列（順序保持）。
    pub children: Vec<usize>,
    /// 形状を持つかどうか。
    pub has_geometry: bool,
    /// ワールドバウンド。無い場合は `None`。
    pub world_bound: Option<WalkBound>,
}

/// 走査側の状態。
#[derive(Clone, Debug, PartialEq)]
pub struct ShadowWalkState {
    /// 光源オブジェクトを飛ばすか。
    pub skip_light_object: bool,
    /// 光源ノードの添字。
    pub light_node: Option<usize>,
    /// メニュー光の識別子。
    pub menu_light: usize,
    /// 視錐台平面の有効マスク。
    pub active_plane_mask: u32,
    /// バウンドが無い場合に使う既定バウンド。
    pub default_bound: WalkBound,
}

/// 走査から呼ばれる外部処理のシーム。
pub trait WalkSeams {
    /// 球と視錐台のテスト。真なら内側。
    fn test_sphere_frustum(&mut self, bound: &WalkBound) -> bool;
    /// 光源との距離テスト。真なら追加対象。
    fn test_light_distance(&mut self, bound: &WalkBound, light: usize, scale: f32) -> bool;
    /// 形状を追加する。
    fn add_geometry(&mut self, object: usize);
}

/// 子判定用の読み取り値へ変換する。
fn child_view(object: &WalkObject) -> ShadowObjectView {
    ShadowObjectView {
        flags: object.flags,
        bound_radius: object.world_bound.map(|b| b.radius),
        is_node: object.is_node,
        has_geometry: object.has_geometry,
        is_light_node: false,
    }
}

/// 処理対象走査。有効マスクを控えてから判定し、最後に復元する。
/// 光源ノード自身、または第 23 ビットの反転が 0 の場合は何もしない。
/// マスクが非 0 で第 11 ビットが立たない場合は視錐台テストを行い、
/// 外側なら何もしない。ノードなら子を順に走査し、そうでなく
/// 形状があれば形状追加へ渡す。
pub fn process_shadow_object(
    state: &mut ShadowWalkState,
    objects: &[WalkObject],
    index: usize,
    seams: &mut impl WalkSeams,
) {
    let active = state.active_plane_mask;
    let object = &objects[index];
    let skip = state.light_node == Some(index) || ((!(object.flags >> 23) & 1) as u8) == 0;
    if !skip {
        let mut culled = false;
        if active != 0 && ((object.flags >> 11) & 1) == 0 {
            let bound = object.world_bound.unwrap_or(state.default_bound);
            if !seams.test_sphere_frustum(&bound) {
                culled = true;
            }
        }
        if !culled {
            if object.is_node {
                for &child in &object.children {
                    if should_recurse_child(Some(&child_view(&objects[child]))) {
                        process_shadow_object(state, objects, child, seams);
                    }
                }
            } else if object.has_geometry {
                seams.add_geometry(index);
            }
        }
    }
    state.active_plane_mask = active;
}

/// 追加対象走査。有効マスクを控えてから判定し、最後に復元する。
/// 第 11 ビットが立たない場合は距離テストを行い、失敗なら何もしない。
/// ノードなら子を順に走査し、そうでなく形状があれば形状追加へ渡す。
pub fn add_shadow_object(
    state: &mut ShadowWalkState,
    objects: &[WalkObject],
    index: usize,
    seams: &mut impl WalkSeams,
) {
    let active = state.active_plane_mask;
    let object = &objects[index];
    let mut rejected = false;
    if ((object.flags >> 11) & 1) == 0 {
        let bound = object.world_bound.unwrap_or(state.default_bound);
        if !seams.test_light_distance(&bound, state.menu_light, 1.0) {
            rejected = true;
        }
    }
    if !rejected {
        if object.is_node {
            for &child in &object.children {
                if should_recurse_child(Some(&child_view(&objects[child]))) {
                    add_shadow_object(state, objects, child, seams);
                }
            }
        } else if object.has_geometry {
            seams.add_geometry(index);
        }
    }
    state.active_plane_mask = active;
}

/// 対象追加。オブジェクトがノードとして読め、第 0 ビットが立たず、
/// ノードのバウンドが存在し半径が非 0 なら走査へ振り分ける。
/// 飛ばす設定で光源ノード自身かつ第 23 ビットの反転が立つ場合は
/// 表示形状側へ落ちる。振り分け先は、飛ばす設定なら処理対象走査、
/// そうでなければ追加対象走査。どちらでもない場合は形状があれば
/// 形状追加へ渡す。
pub fn add_object(
    state: &mut ShadowWalkState,
    objects: &[WalkObject],
    object: Option<usize>,
    seams: &mut impl WalkSeams,
) {
    if let Some(index) = object {
        let entry = &objects[index];
        let node = if entry.is_node { Some(index) } else { None };
        let mut dispatched = false;
        if let Some(node_index) = node {
            let node_object = &objects[node_index];
            let bound_ok = match node_object.world_bound {
                Some(bound) => bound.radius != 0.0,
                None => false,
            };
            if (entry.flags & 1) == 0 && bound_ok {
                let goto_display = state.skip_light_object
                    && state.light_node == Some(index)
                    && ((!(entry.flags >> 23) & 1) as u8) != 0;
                if !goto_display {
                    if state.skip_light_object {
                        process_shadow_object(state, objects, node_index, seams);
                    } else {
                        add_shadow_object(state, objects, node_index, seams);
                    }
                    dispatched = true;
                }
            }
        }
        if !dispatched && entry.has_geometry {
            seams.add_geometry(index);
        }
    }
}
