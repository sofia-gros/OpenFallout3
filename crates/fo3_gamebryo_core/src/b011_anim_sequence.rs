//! B011 ドラフト: コントローラシーケンスの配列拡張と複製。
//!
//! 根拠はステップ1監査台帳の要素トレース。

/// シーケンス配列の拡張 (台帳 G061:140)。
/// IDタグ数が0なら false。制御ブロック数+IDタグ数の新配列を作り、
/// 既存分を先頭へ複写して差し替え、制御ブロック数を更新して true を返す。
pub fn grow_sequence_arrays<T: Clone + Default, U: Clone + Default>(
    interp_array: &mut Vec<T>,
    id_tags: &mut Vec<U>,
    num_controlled_blocks: &mut u32,
    num_id_tags: u32,
) -> bool {
    if num_id_tags == 0 {
        return false;
    }
    let new_size = (*num_controlled_blocks + num_id_tags) as usize;
    let mut new_interp = vec![T::default(); new_size];
    let mut new_tags = vec![U::default(); new_size];
    for i in 0..(*num_controlled_blocks as usize) {
        new_interp[i] = interp_array[i].clone();
        new_tags[i] = id_tags[i].clone();
    }
    *interp_array = new_interp;
    *id_tags = new_tags;
    *num_controlled_blocks = new_size as u32;
    true
}

/// シーケンス複製の制御項目 (台帳 G061:151)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SequenceControlItem {
    /// 補間器番号 (0 は無し)
    pub interpolator: u32,
    /// コントローラ番号 (0 は無し)
    pub controller: u32,
    /// ブレンドインデックス
    pub blend_index: u32,
    /// 優先度
    pub priority: i32,
}

/// シーケンス本体のスカラ部。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequenceScalars {
    /// 名前
    pub name: String,
    /// 重み
    pub weight: f32,
    /// テキストキー参照 (番号でモデル化)
    pub text_keys: u32,
    /// サイクル
    pub cycle: u32,
    /// 周波数
    pub frequency: f32,
    /// 開始
    pub begin: f32,
    /// 終了
    pub end: f32,
    /// ルート名
    pub root_name: String,
    /// 未知フィールド
    pub unk68: u32,
}

/// シーケンスの複製 (台帳 G061:151)。
/// 制御項目列とタグ列を新規確保し、補間器/コントローラを複製規則で付け替え、
/// スカラ部と注記列を複写する。複製操作自体はクロージャで受ける。
#[allow(clippy::too_many_arguments)]
pub fn clone_sequence<CI: FnMut(u32) -> u32 + ?Sized, CC: FnMut(u32) -> u32 + ?Sized, SI: FnMut(u32) -> u32 + ?Sized, TC: FnMut(u32) -> u32 + ?Sized>(
    src_controls: &[SequenceControlItem],
    src_tags: &[u32],
    src_scalars: &SequenceScalars,
    src_notes: &[u32],
    has_owner: bool,
    clone_interp: &mut CI,
    clone_controller: &mut CC,
    shallow_interp: &mut SI,
    copy_tag: &mut TC,
) -> (Vec<SequenceControlItem>, Vec<u32>, SequenceScalars, Vec<u32>) {
    let count = src_controls.len();
    let mut dest_controls = vec![SequenceControlItem::default(); count];
    let mut dest_tags = vec![0u32; count];
    for i in 0..count {
        let item = src_controls[i];
        if item.interpolator != 0 {
            if !has_owner {
                dest_controls[i].interpolator = clone_interp(item.interpolator);
            }
            if item.controller != 0 {
                dest_controls[i].controller = clone_controller(item.controller);
            } else {
                dest_controls[i].interpolator = shallow_interp(item.interpolator);
            }
            dest_controls[i].blend_index = item.blend_index;
            dest_controls[i].priority = item.priority;
            dest_tags[i] = copy_tag(src_tags[i]);
        }
    }
    let dest_scalars = src_scalars.clone();
    let dest_notes = src_notes.to_vec();
    (dest_controls, dest_tags, dest_scalars, dest_notes)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grow_arrays_copies_existing_prefix() {
        let mut interp = vec![1u32, 2];
        let mut tags = vec![5u32, 6];
        let mut blocks = 2u32;
        assert!(grow_sequence_arrays(&mut interp, &mut tags, &mut blocks, 3));
        assert_eq!(blocks, 5);
        assert_eq!(interp, [1, 2, 0, 0, 0]);
        assert_eq!(tags, [5, 6, 0, 0, 0]);
    }

    #[test]
    fn grow_arrays_zero_tags_returns_false() {
        let mut interp = vec![1u32];
        let mut tags = vec![5u32];
        let mut blocks = 1u32;
        assert!(!grow_sequence_arrays(&mut interp, &mut tags, &mut blocks, 0));
    }

}
