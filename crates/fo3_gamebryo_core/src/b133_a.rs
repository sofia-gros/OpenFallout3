//! B133 下書きパートA: 005a0000 ステージングブロックの自由関数群。
//! テスト期待値は実装前に原典トレースだけから導出した。

/// sqrt(y*y + x*x) を f64 で計算し f32 で返す。
pub fn point_len_5a3b00(x: f32, y: f32) -> f32 {
    let v2 = (y as f64) * (y as f64) + (x as f64) * (x as f64);
    v2.sqrt() as f32
}

/// a == b のとき 1、そうでなければ 0。
pub fn eq_u16_5b8520(a: u16, b: u16) -> i32 {
    (a == b) as i32
}

/// ローカル値そのものを呼び先シームへ渡す。
pub fn fwd_addr_5ac770(a: i32, callee: impl Fn(i32)) {
    callee(a);
}

/// value > minimum の比較による最大値選択。
pub fn clamp_min_5b4fe0(value: f64, minimum: f32) -> f64 {
    if value > minimum as f64 { value } else { minimum as f64 }
}

/// callee(a, 0) の結果を返す。
pub fn call_zero_5bb120(a: i32, callee: impl Fn(i32, i32) -> i32) -> i32 {
    callee(a, 0)
}

/// グローバルオブジェクトに対するクリーンアップシーム呼び出し。
pub fn global_cleanup_5a1d60(callee: impl Fn()) {
    callee();
}

/// バイトバッファの +4 に short、+6 に int を書き込む。
pub fn pack_5b8540(buf: &mut [u8], a2: i16, a3: i32) {
    buf[4..6].copy_from_slice(&a2.to_le_bytes());
    buf[6..10].copy_from_slice(&a3.to_le_bytes());
}

/// 先頭 u16 同士の三方比較: 1 / -1 / 0。
pub fn cmp_u16_5bcd20(left: u16, right: u16) -> i32 {
    if left > right { return 1; }
    if left < right { -1 } else { 0 }
}

/// テーブル参照: 要素があれば +4 フィールド、なければ 0。
pub fn table_field_5a1990(table: &[Option<(i32, i32)>], index: usize) -> i32 {
    match table.get(index).copied().flatten() {
        Some(e) => e.1,
        None => 0,
    }
}

/// 0..=2 のとき 1、それ以外は 0。
pub fn in_0_2_5a19d0(a: i32) -> i8 {
    match a { 0 | 1 | 2 => 1, _ => 0 }
}

/// 7 と 8 のとき true。
pub fn in_7_8_5a19f0(a: i32) -> bool {
    matches!(a, 7 | 8)
}

/// 0..=8 のとき true。
pub fn in_0_8_5a19b0(a: i32) -> bool {
    matches!(a, 0..=8)
}

/// ヌルチェック付きテーブル読み: a1 があれば table[20 * *a1]。
pub fn table20_5aeda0(a1: Option<u16>, table: &[i32]) -> i32 {
    let mut result = 0;
    if let Some(v) = a1 {
        result = table.get(20 * v as usize).copied().unwrap_or(0);
    }
    result
}

/// 範囲付きテーブル読み: idx <= 0x48 のときだけ table[idx]、それ以外は 0。
pub fn table_bounded_5a2320(a: i32, table: &[i32]) -> i32 {
    let idx = a as u32;
    let mut res = 0;
    if idx <= 0x48 {
        res = table.get(idx as usize).copied().unwrap_or(0);
    }
    res
}

/// 範囲付きポインタテーブル検査: 要素が非ヌルで要素[21] != 0 のとき 1。
pub fn table_ptr_check_5a25b0(a1: u32, table: &[Option<&[i32]>]) -> i32 {
    if a1 <= 0x48 {
        if let Some(Some(v1)) = table.get(a1 as usize) {
            if v1.get(21).copied().unwrap_or(0) != 0 {
                return 1;
            }
        }
    }
    0
}

/// b を 2 倍にしてからヒープシームを呼ぶ。
pub fn heap_double_5b8e80(a: i32, b: i32, heap: impl Fn(i32, i32)) {
    let b = b + b;
    heap(a, b);
}

/// メモリマネージャシーム: manager(memory, count * 40)。
pub fn mm_scale_5b9010(memory: usize, count: u32, manager: impl Fn(usize, u32) -> usize) -> usize {
    manager(memory, count * 40)
}

/// パーセント判定: percent = current/maximum*100（maximum <= 0 のとき 100）、
/// percent > threshold を返す。
pub fn percent_over_5a3a20(current: f32, maximum: f32, threshold: i32) -> bool {
    let percent: i32 = if maximum > 0.0 {
        (current / maximum * 100.0) as i32
    } else {
        100
    };
    percent > threshold
}

/// 4 文字タグ呼び出し: まずグローバルシームに tag1、子があれば子シームに tag2。
pub fn tag_calls_5ab120(child_present: bool, global: impl Fn(u32), child: impl Fn(u32)) {
    global(0x4449_5550);
    if child_present {
        child(0x3244_4c50);
    }
}

/// 仮想呼び出しシーム: オブジェクトか内部がヌルなら 0、それ以外はシーム結果。
pub fn vtbl_call_5a6320(a1: Option<Option<i32>>, seam: impl Fn(i32) -> i8) -> i8 {
    let mut result = 0i8;
    if let Some(inner) = a1 {
        if let Some(v2) = inner {
            result = seam(v2);
        }
    }
    result
}

/// 4 点をコピーして呼び先シームへ転送する。
pub fn copy4_5bcbd0(
    a: (f32, f32),
    b: (f32, f32),
    c: (f32, f32),
    d: (f32, f32),
    callee: impl Fn((f32, f32), (f32, f32), (f32, f32), (f32, f32)),
) {
    callee(a, b, c, d);
}

/// 確保して問い合わせ: ヌルなら 0、それ以外はオブジェクトの問い合わせ結果。
pub fn alloc_query_5a4fb0(alloc: impl Fn() -> Option<i32>, query: impl Fn(i32) -> i32) -> i32 {
    if let Some(p) = alloc() {
        return query(p);
    }
    0
}

/// unk0C を 0 にしてからマネージャシームで解放する。
pub fn free_header_5be7d0(header: &mut [i32; 4], dealloc: impl Fn()) {
    header[3] = 0;
    dealloc();
}

/// count > 0 の間、各要素の unk04=0・unk08=0xffff・unk00=-1 を書く。
/// ポインタがヌルでもカーソルと count は進む（要素は [unk00, unk04, unk08] 並び）。
pub fn clear_entries_5b85e0(entries: Option<&mut [[i32; 3]]>, count: u32) {
    let mut entries = entries;
    let mut count = count;
    let mut idx = 0usize;
    while count > 0 {
        if let Some(list) = entries.as_deref_mut() {
            if let Some(e) = list.get_mut(idx) {
                e[1] = 0;
                e[2] = 0xffff;
                e[0] = -1;
            }
        }
        idx += 1;
        count -= 1;
    }
}

/// レコードへ first/second/third を格納する（unk00 は不変）。
pub fn store_record_5bd070(record: &mut (i32, i32, u16, i32), first: i32, second: u16, third: i32) {
    record.1 = first;
    record.2 = second;
    record.3 = third;
}

/// ペア等価: 両フィールドが等しければ 1、そうでなければ 0。
pub fn pair_eq_5bd040(first: i32, second: u16, other_first: i32, other_second: u16) -> i32 {
    if first == other_first && second == other_second { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn t_len() { assert_eq!(point_len_5a3b00(3.0, 4.0), 5.0); }
    #[test]
    fn t_eq() { assert_eq!(eq_u16_5b8520(7, 7), 1); assert_eq!(eq_u16_5b8520(7, 8), 0); }
    #[test]
    fn t_clamp() { assert_eq!(clamp_min_5b4fe0(2.0, 3.0), 3.0); assert_eq!(clamp_min_5b4fe0(4.0, 3.0), 4.0); }
    #[test]
    fn t_cmp() { assert_eq!(cmp_u16_5bcd20(5, 3), 1); assert_eq!(cmp_u16_5bcd20(3, 5), -1); assert_eq!(cmp_u16_5bcd20(4, 4), 0); }
    #[test]
    fn t_switches() {
        assert_eq!(in_0_2_5a19d0(2), 1); assert_eq!(in_0_2_5a19d0(3), 0);
        assert!(in_7_8_5a19f0(8)); assert!(!in_7_8_5a19f0(9));
        assert!(in_0_8_5a19b0(0)); assert!(!in_0_8_5a19b0(-1));
    }
    #[test]
    fn t_tables() {
        let t = [Some((1, 42)), None];
        assert_eq!(table_field_5a1990(&t, 0), 42);
        assert_eq!(table_field_5a1990(&t, 1), 0);
        let tab: Vec<i32> = (0..100).collect();
        assert_eq!(table_bounded_5a2320(0x48, &tab), 0x48);
        assert_eq!(table_bounded_5a2320(0x49, &tab), 0);
        assert_eq!(table20_5aeda0(None, &tab), 0);
        assert_eq!(table20_5aeda0(Some(2), &tab), 40);
    }
    #[test]
    fn t_percent() {
        assert!(percent_over_5a3a20(50.0, 100.0, 49));
        assert!(!percent_over_5a3a20(50.0, 100.0, 50));
        assert!(percent_over_5a3a20(0.0, 0.0, 99));
    }
    #[test]
    fn t_pack() {
        let mut buf = [0u8; 10];
        pack_5b8540(&mut buf, 0x1234, 0x55667788);
        assert_eq!(&buf[4..6], &[0x34, 0x12]);
        assert_eq!(&buf[6..10], &[0x88, 0x77, 0x66, 0x55]);
    }
    #[test]
    fn t_pair() { assert_eq!(pair_eq_5bd040(1, 2, 1, 2), 1); assert_eq!(pair_eq_5bd040(1, 2, 1, 3), 0); }
    #[test]
    fn t_entries() {
        let mut e = [[9, 9, 9], [8, 8, 8]];
        clear_entries_5b85e0(Some(&mut e), 2);
        assert_eq!(e[0], [-1, 0, 0xffff]);
        assert_eq!(e[1], [-1, 0, 0xffff]);
    }
}
