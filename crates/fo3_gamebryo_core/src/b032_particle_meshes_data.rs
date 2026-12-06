//! 粒子メッシュデータ群の下書き: 有効数の切り詰め、ノードのリンク保存、
//! 生成時初期値、粒子メッシュ除去、位置・回転・拡縮の同期、
//! 参照カウント付きリンク差し替え、バイナリ読込み順序。

/// 有効数の切り詰めの中核: usActive から保持数 m50 まで対象呼出し
/// （シーム）を繰り返し、その後 m50 = min(usActive, 容量 m8)。
/// 戻り値は (呼出し回数, 新しい m50)。
pub fn trim_active(active: u16, held: u16, capacity: u16) -> (u16, u16) {
    let calls = held.saturating_sub(active);
    let new_held = if active <= capacity { active } else { capacity };
    (calls, new_held)
}

/// ノード保存の中核順序: 基底保存の後、保持ノードをストリームへ渡す。
pub fn save_node_order() -> [&'static str; 2] {
    ["base_save", "node_to_stream"]
}

/// 生成時の初期値: ルートノードあり、修飾子有効フラグは偽。
pub fn particle_meshes_data_defaults() -> (bool, bool) {
    (true, false)
}

/// 子要素列（要素は参照カウント付き識別子）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshChildren {
    /// 子要素列
    pub children: Vec<Option<u32>>,
    /// 参照カウントを下げた要素の記録
    pub decremented: Vec<u32>,
    /// 基底除去（シーム）が呼ばれた粒子番号
    pub base_removed: Option<u16>,
}

/// 粒子メッシュ除去の中核: 最終要素の除去ならそのまま子を外す。
/// それ以外は最終要素を取り出して外し、対象を外し、空いた位置へ
/// 最終要素を置き、最終要素があれば参照カウントを下げる。
/// 最後に基底除去（シーム）を粒子番号で呼ぶ。
pub fn remove_particle_mesh(children: &mut MeshChildren, active_vertices: u16, particle: u16) {
    let final_index = active_vertices - 1;
    if particle == final_index {
        if (final_index as usize) < children.children.len() {
            children.children[final_index as usize] = None;
        }
    } else {
        let pk_final = children.children.get(final_index as usize).copied().flatten();
        if (final_index as usize) < children.children.len() {
            children.children[final_index as usize] = None;
        }
        if (particle as usize) < children.children.len() {
            children.children[particle as usize] = None;
            children.children[particle as usize] = pk_final;
        }
        if let Some(f) = pk_final {
            children.decremented.push(f);
        }
    }
    children.base_removed = Some(particle);
}

/// メッシュ同期先の要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshSyncTarget {
    /// 移動
    pub translate: [f32; 3],
    /// 回転が適用されたかどうか
    pub rotation_applied: bool,
    /// 拡縮
    pub scale: f32,
}

/// 粒子メッシュ同期の中核: 子がある要素だけ、移動=頂点、回転列が
/// あれば回転適用（シーム）、拡縮 = |サイズ×半径| を設定する。
pub fn update_particle_meshes(
    child_present: &[bool],
    vertices: &[[f32; 3]],
    rotations_present: bool,
    sizes: &[f32],
    radii: &[f32],
) -> Vec<Option<MeshSyncTarget>> {
    let mut out = Vec::with_capacity(child_present.len());
    for i in 0..child_present.len() {
        if child_present[i] {
            out.push(Some(MeshSyncTarget {
                translate: vertices[i],
                rotation_applied: rotations_present,
                scale: (sizes[i] * radii[i]).abs(),
            }));
        } else {
            out.push(None);
        }
    }
    out
}

/// 生成の中核: 既定オブジェクトを作り、+0x40 の真偽フラグを真にする。
pub fn create_data_object() -> bool {
    true
}

/// 参照カウント付き保持の差し替え結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefReplace {
    /// 旧要素が破棄されたかどうか
    pub old_deleted: bool,
    /// 新要素の参照カウント（保持後）
    pub new_count: i32,
}

/// リンク差し替えの中核: 基底リンク（シーム）の後、読み込まれた要素が
/// 現在と違えば、旧要素のカウントを下げて 0 なら破棄し、新要素を保持
/// してカウントを上げる。
pub fn replace_linked(old: Option<(u32, i32)>, new: Option<(u32, i32)>) -> (Option<(u32, i32)>, RefReplace) {
    if old == new {
        let c = new.map(|(_, n)| n).unwrap_or(0);
        return (old, RefReplace { old_deleted: false, new_count: c });
    }
    let mut deleted = false;
    if let Some((_, count)) = old {
        if count - 1 == 0 {
            deleted = true;
        }
    }
    let held = new.map(|(id, count)| (id, count + 1));
    (held, RefReplace { old_deleted: deleted, new_count: held.map(|(_, n)| n).unwrap_or(0) })
}

/// バイナリ読込みの中核順序: 基底読込みの後、ストリーム状態を初期化する。
pub fn load_binary_order() -> [&'static str; 2] {
    ["particles_data_load", "reset_stream_state"]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trim_counts() {
        assert_eq!(trim_active(2, 5, 10), (3, 2));
        assert_eq!(trim_active(9, 9, 4), (0, 4));
    }
    #[test]
    fn remove_swaps_final() {
        let mut c = MeshChildren { children: vec![Some(10), Some(20), Some(30)], decremented: vec![], base_removed: None };
        remove_particle_mesh(&mut c, 3, 0);
        assert_eq!(c.children, vec![Some(30), Some(20), None]);
        assert_eq!(c.decremented, vec![30]);
        assert_eq!(c.base_removed, Some(0));
        let mut c2 = MeshChildren { children: vec![Some(10), Some(20)], decremented: vec![], base_removed: None };
        remove_particle_mesh(&mut c2, 2, 1);
        assert_eq!(c2.children, vec![Some(10), None]);
        assert!(c2.decremented.is_empty());
    }
    #[test]
    fn sync_and_replace() {
        let out = update_particle_meshes(&[true, false], &[[1.0, 2.0, 3.0], [0.0; 3]], true, &[2.0, 1.0], &[-0.5, 1.0]);
        assert_eq!(out[0].unwrap().scale, 1.0);
        assert_eq!(out[1], None);
        let (held, r) = replace_linked(Some((1, 1)), Some((2, 0)));
        assert!(r.old_deleted);
        assert_eq!(held, Some((2, 1)));
        let (held2, r2) = replace_linked(Some((1, 3)), Some((1, 3)));
        assert_eq!(held2, Some((1, 3)));
        assert!(!r2.old_deleted);
    }
}
