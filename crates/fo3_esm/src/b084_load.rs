//! B084 読み込み統括群（部分着地）。
//!
//! いずれも全体統括系で、核となる分岐・順序を実装し、ファイル入出力や
//! ワールド状態への作用は名前つきシームとして明示する。

/// 破棄順序（L10）：所有物の解放順を操作列として返す。
pub fn owner_destroy_sequence() -> Vec<&'static str> {
    vec!["destroy_map_a", "clear_list_19c", "destroy_root", "destroy_p164", "free_p5b0", "delete_global_a", "clear_global_a", "delete_global_b", "clear_global_b", "release_audio"]
}

/// 全体クリーンアップのリスト削除順（L11・部分）。
/// 前半の単体呼び出しの後に削除されるリストのオフセット列を返す。
pub fn cleanup_list_offsets() -> Vec<u32> {
    vec![0x08c, 0x134, 0x13c, 0x044, 0x04c, 0x054, 0x05c, 0x064, 0x014, 0x02c, 0x07c, 0x084, 0x0ac, 0x0b4, 0x0bc, 0x0c4, 0x0d4, 0x0cc]
}

/// ロード中のグループ状態遷移（L14・核）。
///
/// グループ未読込かつ種別3なら1へ、それ以外は「種別が3でない」に応じて
/// 1のまま／2へ進める原典の代入順を再現する。
pub fn loading_group_transition(current: u8, ref_type: u32) -> u8 {
    // 原典: if (!g && type==3) g=1; else if (g = (1 && type!=3)) g=2;
    // 代入式が条件になるため、種別3かつ既読込の場合は代入で 0 に戻る。
    if current == 0 && ref_type == 3 {
        1
    } else if ref_type != 3 {
        2
    } else {
        0
    }
}

/// 種別不一致判定（L14・核）。
/// 24と96は互いに互換として扱い、それ以外は完全一致を要求する。
pub fn form_type_mismatch(file_type: u32, existing_type: u32) -> bool {
    if file_type == existing_type {
        return false;
    }
    let compat = |t: u32| t == 24 || t == 96;
    !(compat(file_type) && compat(existing_type))
}

/// ファイル先頭処理の分岐（L15・核）。
/// 種別2のグループ種別が 4..=5 または 9 なら前進を止める。
pub fn header_group_blocks_advance(record_type: u32, group_kind: u32) -> bool {
    record_type == 2 && (4..=5).contains(&group_kind) || record_type == 2 && group_kind == 9
}

/// 種別0x50レコードの特殊オフセット判定（L15・核）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpecialOffset {
    /// -1：前進も継続もしない。
    StopBoth,
    /// -2：ジャンプ処理をして前進も継続もしない。
    JumpStop,
    /// 通常。
    Normal,
}

/// 特殊オフセットの分類。
pub fn classify_special_offset(offset: u32) -> SpecialOffset {
    if offset == u32::MAX {
        SpecialOffset::StopBoth
    } else if offset == u32::MAX - 1 {
        SpecialOffset::JumpStop
    } else {
        SpecialOffset::Normal
    }
}

/// マスター不足警告の要否（L16・核）：マスターが未読込で名前が引ければ警告する。
pub fn master_missing(load_flag_set: bool, has_name: bool) -> bool {
    !load_flag_set && has_name
}

/// 圧縮レコード解凍の前段判定（L43・核）。
/// 長さがあり、対象フォームでなく、圧縮フラグ 0x40000 を持つ場合のみ進む。
pub fn decompress_precheck(length: u32, is_sentinel_form: bool, flags: u32) -> bool {
    length != 0 && !is_sentinel_form && flags & 0x40000 != 0
}

/// 解凍後サイズの読み取り（L43・核）：先頭4バイトを必要ならバイトスワップする。
pub fn decompressed_size(header: &[u8], swap_endian: bool) -> u32 {
    let mut b = [0u8; 4];
    b.copy_from_slice(&header[..4]);
    let v = u32::from_le_bytes(b);
    if swap_endian {
        v.swap_bytes()
    } else {
        v
    }
}

/// コンテナ移送の核判定（L9・部分）。
/// アイテム個数が要求以上なら全量移送、未満なら要求個数へ切り詰める。
pub fn transfer_count(item_count: i32, requested: i32) -> i32 {
    if requested >= item_count {
        item_count
    } else {
        requested
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mismatch_compat_24_96() {
        assert!(!form_type_mismatch(24, 96));
        assert!(!form_type_mismatch(96, 24));
        assert!(form_type_mismatch(24, 10));
        assert!(!form_type_mismatch(10, 10));
    }
    #[test]
    fn group_transition_values() {
        assert_eq!(loading_group_transition(0, 3), 1);
        assert_eq!(loading_group_transition(1, 3), 0);
        assert_eq!(loading_group_transition(1, 5), 2);
        assert_eq!(loading_group_transition(0, 5), 2);
    }
    #[test]
    fn header_block_and_offset() {
        assert!(header_group_blocks_advance(2, 4));
        assert!(header_group_blocks_advance(2, 9));
        assert!(!header_group_blocks_advance(2, 6));
        assert!(!header_group_blocks_advance(3, 4));
        assert_eq!(classify_special_offset(u32::MAX), SpecialOffset::StopBoth);
        assert_eq!(classify_special_offset(u32::MAX - 1), SpecialOffset::JumpStop);
        assert_eq!(classify_special_offset(7), SpecialOffset::Normal);
    }
    #[test]
    fn decompress_helpers() {
        assert!(decompress_precheck(10, false, 0x40000));
        assert!(!decompress_precheck(0, false, 0x40000));
        assert!(!decompress_precheck(10, true, 0x40000));
        assert_eq!(decompressed_size(&[1, 0, 0, 0], false), 1);
        assert_eq!(decompressed_size(&[1, 0, 0, 0], true), 0x0100_0000);
    }
    #[test]
    fn cleanup_lists_and_transfer() {
        assert_eq!(cleanup_list_offsets().len(), 18);
        assert_eq!(cleanup_list_offsets()[0], 0x08c);
        assert_eq!(transfer_count(5, 9), 5);
        assert_eq!(transfer_count(5, 3), 3);
        assert!(master_missing(false, true));
        assert!(!master_missing(true, true));
    }
}
