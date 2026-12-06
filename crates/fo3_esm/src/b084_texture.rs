//! B084 テクスチャ差し替えと参照解決群。

/// テクスチャ一覧チャンクの分割（L498）。
/// チャンクサイズが24の倍数のときだけ、24バイト単位の件数へ変換する。
pub fn texture_chunk_count(chunk_size: usize) -> Option<usize> {
    if chunk_size % 24 == 0 {
        Some(chunk_size / 24)
    } else {
        None
    }
}

/// アーカイブ検索の前提（L497・核）。
/// 設定があり有効で、検索基盤がある場合のみ進む。
pub fn archive_lookup_enabled(config_present: bool, config_enabled: bool, archive_present: bool) -> bool {
    config_present && config_enabled && archive_present
}

/// モデルへのテクスチャ一覧適用のゲート（L500）。
/// モデルと件数の両方がある場合のみ末尾適用を呼ぶ。
pub fn model_tail_applies(has_model: bool, count: i32) -> bool {
    has_model && count != 0
}

/// テクスチャ差し替えの再帰探索（L521・核）。
#[derive(Clone, Default, Debug)]
pub struct SwapNode {
    /// 子ノード。
    pub children: Vec<SwapNode>,
    /// ジオメトリか。
    pub is_geometry: bool,
    /// 差し替え対象として見つかったか。
    pub swap_found: bool,
    /// 差し替え先テクスチャが既定テクスチャか。
    pub swap_is_default_texture: bool,
    /// 対象プロパティ種別（7..=11 が有効）。
    pub property_type: Option<u32>,
    /// フラグを立てたか。
    pub flagged: bool,
    /// プロパティを更新したか。
    pub property_updated: bool,
}

/// ノード木を走査し、ジオメトリで差し替えを適用する。マップを消費し尽くしたら true。
pub fn apply_texture_swaps(node: &mut SwapNode, remaining_swaps: &mut usize) -> bool {
    if node.children.is_empty() && !node.is_geometry {
        // 葉ノード（元は子一覧を持つノードのみ再帰する）
    }
    if !node.children.is_empty() {
        for child in node.children.iter_mut() {
            if apply_texture_swaps(child, remaining_swaps) {
                return true;
            }
        }
        return false;
    }
    if node.is_geometry && node.swap_found {
        if node.swap_is_default_texture {
            node.flagged = true;
        } else if let Some(t) = node.property_type {
            if (7..=11).contains(&t) {
                node.property_updated = true;
            }
        }
        if *remaining_swaps > 0 {
            *remaining_swaps -= 1;
        }
        if *remaining_swaps == 0 {
            return true;
        }
    }
    false
}

/// 参照ID解決の共通形（L538/L543/L569 の核）。
/// 保持IDがあれば所有者ファイルで解決し、引けなければ警告種別を返す。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResolveOutcome {
    /// 保持していない（何もしない）。
    Absent,
    /// 解決できた。
    Resolved(u32),
    /// 引けず警告（所有者あり・名前あり）。
    WarnOwnerNamed(u32),
    /// 引けず警告（所有者あり・名前なし）。
    WarnOwnerUnnamed(u32),
    /// 引けず警告（所有者なし）。
    WarnNoOwner(u32),
}

/// ID解決の判定。
pub fn resolve_form_ref(held: Option<u32>, resolved: Option<u32>, has_owner: bool, owner_name_len: usize) -> ResolveOutcome {
    let Some(id) = held else { return ResolveOutcome::Absent };
    if let Some(r) = resolved {
        return ResolveOutcome::Resolved(r);
    }
    if has_owner {
        if owner_name_len != 0 {
            ResolveOutcome::WarnOwnerNamed(id)
        } else {
            ResolveOutcome::WarnOwnerUnnamed(id)
        }
    } else {
        ResolveOutcome::WarnNoOwner(id)
    }
}

/// 一度だけ解決する参照（L569・核）。
/// 未解決フラグが落ちていれば解決を試み、成否によらず解決済みにする。
pub fn resolve_once(resolved_flag: &mut bool, held: Option<u32>, resolved: Option<u32>, has_owner: bool, owner_name_len: usize) -> ResolveOutcome {
    if *resolved_flag {
        return ResolveOutcome::Absent;
    }
    let out = resolve_form_ref(held, resolved, has_owner, owner_name_len);
    *resolved_flag = true;
    out
}

/// モデルテクスチャ一覧の解決走査（L525・核）。
/// 引けないエントリは一覧から外す。残るエントリのID列を返す。
pub fn resolve_model_textures(entries: &[u32], mut lookup: impl FnMut(u32) -> Option<u32>) -> Vec<u32> {
    let mut kept = Vec::new();
    for e in entries {
        if let Some(r) = lookup(*e) {
            kept.push(r);
        }
    }
    kept
}

/// 差し替えマップ構築時の不正添字の扱い（L529・核）。
/// 添字 -1 は不正として警告対象、それ以外は登録対象。
pub fn swap_index_valid(index: i32) -> bool {
    index != -1
}

/// 参照カウンタの増減と負値クランプ（L529・核）。
pub fn interlocked_add_clamped(counter: &mut i32, delta: i32) {
    *counter += delta;
    if *counter < 0 {
        *counter = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunk_counts() {
        assert_eq!(texture_chunk_count(48), Some(2));
        assert_eq!(texture_chunk_count(0), Some(0));
        assert_eq!(texture_chunk_count(25), None);
    }
    #[test]
    fn gates() {
        assert!(archive_lookup_enabled(true, true, true));
        assert!(!archive_lookup_enabled(true, false, true));
        assert!(model_tail_applies(true, 3));
        assert!(!model_tail_applies(true, 0));
        assert!(!model_tail_applies(false, 3));
    }
    #[test]
    fn swap_recursion_consumes() {
        let mut root = SwapNode {
            children: vec![
                SwapNode { is_geometry: true, swap_found: true, swap_is_default_texture: true, ..Default::default() },
                SwapNode { is_geometry: true, swap_found: true, swap_is_default_texture: false, property_type: Some(9), ..Default::default() },
            ],
            ..Default::default()
        };
        let mut remaining = 2usize;
        assert!(apply_texture_swaps(&mut root, &mut remaining));
        assert_eq!(remaining, 0);
        assert!(root.children[0].flagged);
        assert!(root.children[1].property_updated);
    }
    #[test]
    fn resolve_outcomes() {
        assert_eq!(resolve_form_ref(None, None, false, 0), ResolveOutcome::Absent);
        assert_eq!(resolve_form_ref(Some(7), Some(9), true, 0), ResolveOutcome::Resolved(9));
        assert_eq!(resolve_form_ref(Some(7), None, true, 3), ResolveOutcome::WarnOwnerNamed(7));
        assert_eq!(resolve_form_ref(Some(7), None, true, 0), ResolveOutcome::WarnOwnerUnnamed(7));
        assert_eq!(resolve_form_ref(Some(7), None, false, 0), ResolveOutcome::WarnNoOwner(7));
    }
    #[test]
    fn resolve_once_and_textures() {
        let mut flag = false;
        assert_eq!(resolve_once(&mut flag, Some(1), Some(2), false, 0), ResolveOutcome::Resolved(2));
        assert!(flag);
        assert_eq!(resolve_once(&mut flag, Some(1), Some(2), false, 0), ResolveOutcome::Absent);
        let kept = resolve_model_textures(&[1, 2, 3], |id| if id == 2 { None } else { Some(id * 10) });
        assert_eq!(kept, vec![10, 30]);
    }
    #[test]
    fn counter_clamp() {
        let mut c = 0i32;
        interlocked_add_clamped(&mut c, 1);
        assert_eq!(c, 1);
        interlocked_add_clamped(&mut c, -5);
        assert_eq!(c, 0);
        assert!(swap_index_valid(0));
        assert!(!swap_index_valid(-1));
    }
}
