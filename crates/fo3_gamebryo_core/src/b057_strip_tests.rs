// B057 ストリップデータ分のテスト（b057_tests.rs からストリップ分のみ抽出、本文は e21edfe と同一（ただし表示文字列テスト2件は VV-41 修正形 afc7fdb の本文と同一））。

#[cfg(test)]
mod tests {
    use crate::b057_strip_data::*;
    #[test]
    fn エントリリセットはフィルタ値を3か所へ入れる() {
        let mut d = StripData { f80: 7, entries: vec![StripEntry::default()], ..Default::default() };
        reset_entry(&mut d, 0);
        let e = &d.entries[0];
        assert_eq!((e.v10, e.v0c, e.v08), (7, 7, 7));
        assert_eq!(e.v14, -1);
        assert_eq!(e.v1c, -f32::MAX);
    }

    #[test]
    fn エントリ読みはオフセット計算どおり() {
        let mut bytes = vec![0u8; 128];
        bytes[4 + 32..4 + 34].copy_from_slice(&0x1234u16.to_le_bytes());
        assert_eq!(entry_u16(&bytes, 1), 0x1234);
        bytes[0x1c + 6..0x1c + 10].copy_from_slice(&2.5f32.to_le_bytes());
        // index 0 の f32 は 0x1c 位置
        bytes[0x1c..0x20].copy_from_slice(&2.5f32.to_le_bytes());
        assert_eq!(entry_f32(&bytes, 0), 2.5);
    }

    #[test]
    fn 逆数は値から1を引いた逆数() {
        let mut bytes = vec![0u8; 64];
        bytes[6..8].copy_from_slice(&3u16.to_le_bytes());
        assert_eq!(reciprocal_from_entry(&bytes, 0), 0.5);
    }

    #[test]
    fn スロットオフセットは0x84刻み() {
        let d = StripData { entries: vec![StripEntry { data_offset: 100, ..Default::default() }], ..Default::default() };
        assert_eq!(slot_data_offset(&d, 0, 2), 100 + 2 * 0x84);
        assert_eq!(element_field_offset(&[50], 0, 1), 50 + 0x84 + 0xc);
        assert_eq!(element_field_offset_48(&[50], 0, 1), 50 + 0x84 + 0x48);
    }

    #[test]
    fn 記録取り出しはリング側でカーソルを進める() {
        let mut d = StripData {
            entries: vec![StripEntry { v04: 3, v10: 4, v14: 3, v0c: 10, ..Default::default() }],
            total_entries: 1,
            ..Default::default()
        };
        let mut seam = 0usize;
        assert_eq!(pop_record(&mut d, 0, &mut seam), PopOutcome::Ring);
        assert_eq!(d.entries[0].v14, 0);
        assert_eq!(d.entries[0].v04, 2);
        assert_eq!(d.entries[0].v0c, 9);
    }

    #[test]
    fn ストリップ保存は11バイト書く() {
        let d = StripData { f80: 1, f84: 2, f88: 3, f8c: 4, ..Default::default() };
        let mut seam = 0usize;
        let (bytes, written) = save_strip(&d, &mut seam);
        assert_eq!(seam, 1);
        assert_eq!(written, 11);
        assert_eq!(bytes.len(), 11);
        let loaded = load_strip(&bytes, 2);
        assert_eq!(loaded.entries.len(), 2);
        assert_eq!(loaded.entries[0].v10, 1);
        assert_eq!(loaded.entries[0].v1c, f32::NEG_INFINITY);
    }

    #[test]
    fn 内側の値はスロット内オフセットで変わる() {
        let mut data = vec![0u8; 0x84 * 2];
        data[0x84 + 0x7c..0x84 + 0x80].copy_from_slice(&1.5f32.to_le_bytes());
        data[0x84 + 0x80..0x84 + 0x84].copy_from_slice(&2.5f32.to_le_bytes());
        assert_eq!(inner_value(&data, 1), 1.5);
        assert_eq!(inner_value_tail(&data, 1), 2.5);
    }

    #[test]
    fn 複製は基本複製シームを先に呼ぶ() {
        let src = StripData {
            f80: 9,
            entries: vec![StripEntry { v04: 1, v10: 1, data: vec![7u8; 0x84], ..Default::default() }],
            ..Default::default()
        };
        let mut dest = StripData::default();
        let mut seam = 0usize;
        clone_strip(&src, &mut dest, &mut seam);
        assert_eq!(seam, 1);
        assert_eq!(dest.f80, 9);
        assert_eq!(dest.entries.len(), 1);
        assert_eq!(dest.entries[0].data.len(), 0x84);
        assert_eq!(dest.entries[0].data[0], 7);
    }

    #[test]
    fn 表示文字列は基本列のあとに整形済み要素が続く() {
        let d = StripData { f80: 3, f84: 1.5f32.to_bits(), f88: 0, f8c: 1, ..Default::default() };
        let out = append_strip_strings(&d, &["base".to_string()], "BSStripPSysData");
        assert_eq!(out[0], "base");
        assert_eq!(out[1], "--- BSStripPSysData ---");
        assert_eq!(out[2], "usMaxPointCount = 3");
        assert_eq!(out[3], "fStartCapSize = 1.5");
        assert_eq!(out[4], "fEndCapSize = 0");
        assert_eq!(out[5], "bDoZPrePass = true");
        assert_eq!(strip_rtti().name(), "BSStripPSysData");
    }

    #[test]
    fn 表示文字列は偽フラグと小数と指数を原典書式で出す() {
        let d = StripData {
            f80: 65535,
            f84: 0.25f32.to_bits(),
            f88: 1.0e20f32.to_bits(),
            f8c: 0,
            ..Default::default()
        };
        let out = append_strip_strings(&d, &[], "BSStripPSysData");
        assert_eq!(out.len(), 5);
        assert_eq!(out[0], "--- BSStripPSysData ---");
        assert_eq!(out[1], "usMaxPointCount = 65535");
        assert_eq!(out[2], "fStartCapSize = 0.25");
        assert_eq!(out[3], "fEndCapSize = 1e+020");
        assert_eq!(out[4], "bDoZPrePass = false");
    }

    #[test]
    fn ストリップ等価判定() {
        let a = StripData { max_point_count: 5, ..Default::default() };
        let b = a.clone();
        assert!(strip_is_equal(&a, true, &b));
        assert!(!strip_is_equal(&a, false, &b));
    }

}
