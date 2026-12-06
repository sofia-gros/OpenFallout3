//! B025 ドラフト: ボリュームエミッタの等値判定・複製付け替え・
//! ビューア文字列行数。
//!
//! 基底等値やクローンマップ参照は名前付きシーム (引数) として明示する。

// ---------------------------------------------------------------- エミッタ

/// ボリュームエミッタの等値判定。原典トレース: 基底等値 (シーム) が偽
/// なら偽。エミッタ対象の有無が相手と食い違えば偽。両方無い、または
/// 両方ある場合は真。
pub fn volume_emitter_equals(
    base_equal: bool,
    self_has_object: bool,
    other_has_object: bool,
) -> bool {
    if !base_equal {
        return false;
    }
    if self_has_object && !other_has_object {
        return false;
    }
    if !self_has_object && other_has_object {
        return false;
    }
    true
}

/// 複製マップ経由の対象付け替え。原典トレース: 自身の対象がある場合、
/// クローンマップで対象の複製を引けた場合はそれを、引けない場合は
/// 元の対象をそのまま複製先へ設定する。戻り値は設定すべき対象 ID。
pub fn volume_emitter_clone_target(
    self_target: Option<u64>,
    lookup_clone: impl Fn(u64) -> Option<u64>,
) -> Option<u64> {
    match self_target {
        None => None,
        Some(target) => Some(lookup_clone(target).unwrap_or(target)),
    }
}

/// エミッタのビューア文字列: 対象がある場合のみ 2 行目が追加される。
/// 原典トレース: RTTI 名行を常に追加し、保持者があればその整数データを
/// "Emitter Object" 行として追加する。
pub fn volume_emitter_viewer_row_count(has_holder: bool) -> usize {
    if has_holder { 2 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_emitter_equality_and_clone_target() {
        assert!(volume_emitter_equals(true, false, false));
        assert!(!volume_emitter_equals(true, true, false));
        assert_eq!(volume_emitter_clone_target(Some(9), |_| None), Some(9));
        assert_eq!(volume_emitter_clone_target(Some(9), |_| Some(3)), Some(3));
        assert_eq!(volume_emitter_clone_target(None, |_| Some(3)), None);
    }
}
