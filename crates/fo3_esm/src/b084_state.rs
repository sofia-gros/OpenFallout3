//! B084 状態保存とアニメーション混合群（部分着地）。

/// スロット有効マスク（L675・核）。
/// 8枠のうち、キーが 0xff でも 0xffff でもない枠にビットを立てる。
pub fn slot_mask(keys: &[u16; 8]) -> u8 {
    let mut mask = 0u8;
    for (i, k) in keys.iter().enumerate() {
        if *k != 0xff && *k != 0xffff {
            mask |= 1 << i;
        }
    }
    mask
}

/// シーケンス添字の決定（L675・核）。
/// オブジェクトが無ければ 0xfe、引けなければ 0xff、引ければその添字。
pub fn sequence_index(has_object: bool, looked_up: Option<u8>) -> u8 {
    if !has_object {
        return 0xfe;
    }
    looked_up.unwrap_or(0xff)
}

/// 保存対象の基底選択（L675・核）：上書きがあれば上書き、無ければ基底。
pub fn choose_state_source<'a, T>(override_src: Option<&'a T>, base: &'a T) -> &'a T {
    override_src.unwrap_or(base)
}

/// 状態保存の書込み順（L678・核）：先頭フィールド群のサイズ列を返す。
pub fn state_field_sizes() -> Vec<u32> {
    vec![4, 4, 12, 4, 1, 4, 2]
}

/// 混合対象区間の正規化（L683・核）。
/// 要求区間が -1 なら種別表の既定区間を使い、20→1、21→4 へ読み替える。
pub fn normalize_section(requested: i32, type_default: i32) -> i32 {
    let mut section = requested;
    if section == -1 {
        section = type_default;
    }
    match section {
        20 => 1,
        21 => 4,
        other => other,
    }
}

/// アイドルシーケンス判定の入口（L683・核）。
/// アイドル扱いのシーケンス、シーケンスなし、グループ255 はいずれも対象外。
pub fn blend_rejected(is_idle: bool, has_sequence: bool, group: u16) -> bool {
    is_idle || !has_sequence || group == 255
}

/// 区間ごとの初期重み（L683・核）。
/// 区間4・5・6 のみ対象。プレイヤー本人の専用区間なら区間4で1.0、それ以外0.0。
/// それ以外は前任プロセスの重みがあればそれ、無ければ区間5・6で0.0へ戻す。
pub fn blend_initial_weight(section: i32, is_player_main: bool, prior_weight: Option<f32>) -> Option<f32> {
    if !(4..=6).contains(&section) {
        return None;
    }
    if is_player_main {
        return Some(if section == 4 { 1.0 } else { 0.0 });
    }
    if let Some(w) = prior_weight {
        return Some(w);
    }
    if section == 5 || section == 6 {
        return Some(0.0);
    }
    None
}

/// 状態3のシーケンスの扱い（L683・核）：非活性化対象。
pub fn sequence_needs_deactivate(state: u32) -> bool {
    state == 3
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mask_bits() {
        let keys = [0xff, 1, 0xffff, 2, 0xff, 3, 4, 0xffff];
        assert_eq!(slot_mask(&keys), 0b0110_1010);
    }
    #[test]
    fn seq_index_values() {
        assert_eq!(sequence_index(false, Some(3)), 0xfe);
        assert_eq!(sequence_index(true, None), 0xff);
        assert_eq!(sequence_index(true, Some(7)), 7);
    }
    #[test]
    fn section_normalization() {
        assert_eq!(normalize_section(-1, 20), 1);
        assert_eq!(normalize_section(-1, 21), 4);
        assert_eq!(normalize_section(5, 20), 5);
        assert_eq!(normalize_section(20, 0), 1);
    }
    #[test]
    fn blend_gates() {
        assert!(blend_rejected(true, true, 3));
        assert!(blend_rejected(false, false, 3));
        assert!(blend_rejected(false, true, 255));
        assert!(!blend_rejected(false, true, 3));
        assert_eq!(blend_initial_weight(4, true, None), Some(1.0));
        assert_eq!(blend_initial_weight(5, true, None), Some(0.0));
        assert_eq!(blend_initial_weight(5, false, Some(0.7)), Some(0.7));
        assert_eq!(blend_initial_weight(6, false, None), Some(0.0));
        assert_eq!(blend_initial_weight(4, false, None), None);
        assert_eq!(blend_initial_weight(2, true, None), None);
        assert!(sequence_needs_deactivate(3));
        assert!(!sequence_needs_deactivate(1));
    }
    #[test]
    fn state_helpers() {
        assert_eq!(state_field_sizes(), vec![4, 4, 12, 4, 1, 4, 2]);
        let base = 10;
        let over = 20;
        assert_eq!(*choose_state_source(Some(&over), &base), 20);
        assert_eq!(*choose_state_source(None, &base), 10);
    }
}
