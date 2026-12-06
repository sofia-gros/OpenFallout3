//! セグメント化三角形形状のエントリ管理の下書き。エントリは20バイト刻み。

/// セグメントエントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SegmentEntry {
    /// フィールド00
    pub unk00: u32,
    /// フィールド04（正なら有効源）
    pub unk04: u32,
    /// フィールド08（有効バイト）
    pub enabled: u8,
    /// 累積フィールド0c
    pub unk0c: u32,
    /// フラグA
    pub flag_a: u8,
    /// フラグB
    pub flag_b: u8,
}

/// エントリを有効化する: 対象の有効バイトを (値04 > 0) で設定し、
/// 全体の変更フラグを立てる。
pub fn set_entry_active(entries: &mut [SegmentEntry], index: usize, dirty: &mut bool) {
    let v = entries[index].unk04;
    entries[index].enabled = if v > 0 { 1 } else { 0 };
    *dirty = true;
}

/// エントリを無効化し、全体の有効フラグを立てる。
pub fn disable_entry(entries: &mut [SegmentEntry], index: usize, active: &mut bool) {
    entries[index].enabled = 0;
    *active = true;
}

/// エントリ列の確定: 有効フラグが無ければ何もしない。
/// 末尾エントリを初期化し、末尾から2番目以降を逆順に辿って
/// フラグBと累積値を伝播させる。最後に有効フラグを落とす。
pub fn finalize_entries(entries: &mut [SegmentEntry], active: &mut bool) {
    if !*active {
        return;
    }
    let count = entries.len();
    if count == 0 {
        *active = false;
        return;
    }
    let last = count - 1;
    if entries[last].unk04 == 0 {
        entries[last].flag_b = 0;
    } else {
        entries[last].unk0c = entries[last].unk04;
        entries[last].flag_b = entries[last].flag_a;
    }
    let mut i = count as i32 - 2;
    while i >= 0 {
        let idx = i as usize;
        let a = entries[idx].flag_a;
        if (a != 0 && entries[idx + 1].flag_b != 0)
            || (entries[idx].unk04 == 0 && entries[idx + 1].flag_b != 0)
        {
            entries[idx + 1].flag_b = 0;
            entries[idx].flag_b = 1;
            entries[idx].unk0c = entries[idx + 1].unk0c + entries[idx].unk04;
            if entries[idx].unk04 == 0 {
                entries[idx].unk00 = entries[idx + 1].unk00;
            }
        } else if entries[idx].unk04 != 0 {
            entries[idx].flag_b = a;
            entries[idx].unk0c = entries[idx].unk04;
        } else {
            entries[idx].flag_b = 0;
        }
        i -= 1;
    }
    *active = false;
}

/// エントリ複写の決定: 元が無ければ先の件数を0にし、
/// 元があれば件数・有効フラグをコピーして全エントリを複写する。
pub fn copy_entries(
    src: Option<&[SegmentEntry]>,
    src_active: bool,
    dst: &mut Vec<SegmentEntry>,
    dst_count: &mut usize,
    dst_active: &mut bool,
) {
    match src {
        None => {
            dst.clear();
            *dst_count = 0;
        }
        Some(s) => {
            *dst_count = s.len();
            *dst_active = src_active;
            *dst = s.to_vec();
        }
    }
}

/// 生成オブジェクトの初期値: エントリ無し・件数0・無効。確保サイズは0xd0。
pub fn created_target_defaults() -> (usize, usize, bool, usize) {
    (0, 0, false, 0xd0)
}

/// レコード選択の初期化: 先頭を選択し件数を入力件数へ、
/// 残りは非選択で、オブジェクトがあれば有効化。最後に変更フラグを落とす。
pub fn reset_record_selection(
    records: &mut [(bool, u32, bool, bool)], // (selected, count, has_object, active)
    input_count: u32,
    dirty: &mut bool,
) {
    if records.is_empty() {
        *dirty = false;
        return;
    }
    records[0].0 = true;
    records[0].1 = input_count;
    for r in records.iter_mut().skip(1) {
        r.0 = false;
        if r.2 {
            r.3 = true;
        }
    }
    *dirty = false;
}

/// エントリ読込みのオフセット列: 件数分、20バイトずつ進む。
/// 各エントリでは1バイトのフラグ読込み（保存しない）の後に
/// 4バイト×2フィールドを読む。
pub fn read_entry_offsets(count: u32) -> Vec<usize> {
    (0..count as usize).map(|i| i * 0x14).collect()
}

/// 閲覧文字列の集計: エントリがあれば、値04が非0の件数を有効/無効で分け、
/// 0の件数を数える。
pub fn item_list_counts(entries: Option<&[SegmentEntry]>) -> Option<(usize, usize, usize)> {
    entries.map(|es| {
        let mut enabled = 0;
        let mut disabled = 0;
        let mut null_count = 0;
        for e in es {
            if e.unk04 != 0 {
                if e.enabled != 0 {
                    enabled += 1;
                } else {
                    disabled += 1;
                }
            } else {
                null_count += 1;
            }
        }
        (enabled, disabled, null_count)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(unk04: u32, flag_a: u8) -> SegmentEntry {
        SegmentEntry { unk04, flag_a, ..Default::default() }
    }
    #[test]
    fn active_disable() {
        let mut es = vec![entry(3, 0), entry(0, 0)];
        let mut dirty = false;
        set_entry_active(&mut es, 0, &mut dirty);
        assert_eq!(es[0].enabled, 1);
        assert!(dirty);
        set_entry_active(&mut es, 1, &mut dirty);
        assert_eq!(es[1].enabled, 0);
        let mut active = false;
        disable_entry(&mut es, 0, &mut active);
        assert_eq!(es[0].enabled, 0);
        assert!(active);
    }
    #[test]
    fn finalize_propagates() {
        let mut es = vec![entry(2, 1), entry(0, 0), entry(5, 1)];
        let mut active = true;
        finalize_entries(&mut es, &mut active);
        assert!(!active);
        assert_eq!(es[2].unk0c, 5);
        // i=1: unk04==0 かつ次 flag_b!=0 -> 次を0にし自分を1、累積=5+0
        // その後 i=0 の分岐で es[1].flag_b は再び0へ戻される
        assert_eq!(es[1].flag_b, 0);
        assert_eq!(es[1].unk0c, 5);
        assert_eq!(es[2].flag_b, 0);
        // i=0: a=1 かつ次 flag_b=1 -> 累積 = 5+2
        assert_eq!(es[0].unk0c, 7);
        let mut es2 = vec![entry(1, 1)];
        let mut inactive = false;
        finalize_entries(&mut es2, &mut inactive);
        assert_eq!(es2[0].unk0c, 0); // 無効なら何もしない
    }
    #[test]
    fn copy_reset_counts() {
        let src = vec![entry(1, 1), entry(0, 0)];
        let mut dst = Vec::new();
        let (mut c, mut a) = (0usize, false);
        copy_entries(Some(&src), true, &mut dst, &mut c, &mut a);
        assert_eq!((c, a, dst.len()), (2, true, 2));
        copy_entries(None, false, &mut dst, &mut c, &mut a);
        assert_eq!((c, dst.len()), (0, 0));
        let mut recs = vec![(false, 0, false, false), (true, 0, true, false), (true, 0, false, false)];
        let mut dirty = true;
        reset_record_selection(&mut recs, 42, &mut dirty);
        assert!(recs[0].0 && recs[0].1 == 42);
        assert!(!recs[1].0 && recs[1].3);
        assert!(!dirty);
        assert_eq!(read_entry_offsets(3), vec![0, 20, 40]);
        assert_eq!(item_list_counts(Some(&src)), Some((0, 1, 1)));
    }
}
