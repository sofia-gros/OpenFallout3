//! 3 軸スイープ広域衝突判定の部品群。
//!
//! ビット集合、ソート済みエントリの二分探索、端点マージ、
//! ペアの挿入と収集など、スイープ処理の要素計算を記述する。

/// ビットを反転する。
pub fn toggle_bit(bits: &mut [u32], bit_index: i32) {
    let idx = (bit_index >> 5) as usize;
    let mask = 1u32 << (bit_index & 0x1f);
    bits[idx] ^= mask;
}

/// ビットを消去する。
pub fn clear_bit(bits: &mut [u32], index: i32) {
    let mask = 1u32 << (index & 0x1f);
    let w = (index >> 5) as usize;
    bits[w] &= !mask;
}

/// ビットを調べる。マスクとワードの AND 結果をそのまま返す。
pub fn test_bit(bits: &[u32], index: i32) -> u32 {
    let mask = 1u32 << (index & 31);
    mask & bits[(index >> 5) as usize]
}

/// キーつきエントリ（4 バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SweepEntry {
    /// ソートキー。
    pub key: u16,
    /// 値。
    pub value: u16,
}

/// ソート済み範囲から key 未満でない最初のエントリの位置を返す。
/// 前半は間隔を半分ずつ狭める二分探索、残りは線形に進める。
pub fn lower_bound_entry(entries: &[SweepEntry], key: u16) -> usize {
    let mut first = 0usize;
    let mut last = entries.len();
    while ((last - first) * 4) & !3 > 0x40 {
        let middle = first + (last - first) / 2;
        if entries[middle].key < key {
            first = middle;
        } else {
            last = middle;
        }
    }
    while first < entries.len() && entries[first].key < key {
        first += 1;
    }
    first
}

/// 端点。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Endpoint {
    /// ソート値。
    pub value: u32,
    /// ハンドル。
    pub handle: u32,
}

/// 端点列を scratch 経由でマージし、各書き込み位置をセル表へ記録する。
/// cell_offsets はセル位置表のシーム（添字は (value&1) + 2*axis）。
pub fn merge_endpoints(
    endpoints: &mut [Endpoint],
    cells: &mut [u8],
    extra_count: usize,
    axis: usize,
    cell_offsets: &[usize; 6],
    scratch: &mut [Endpoint],
) {
    let count = endpoints.len() - extra_count;
    scratch[..count].copy_from_slice(&endpoints[..count]);
    let mut last = 1usize;
    let mut b = count;
    let mut w = 1usize;
    let a = count - 1;
    let total = count + extra_count;
    let right_end = total;
    let write_cell = |cells: &mut [u8], endpoints_base: usize, w: usize, ep: &Endpoint| {
        let slot = ((ep.handle << 4) as usize) + cell_offsets[(ep.value as usize & 1) + 2 * axis];
        let pos = (w - endpoints_base) as u16;
        if slot + 1 < cells.len() {
            cells[slot] = (pos & 0xff) as u8;
            cells[slot + 1] = (pos >> 8) as u8;
        }
    };
    while last < a + 1 && b < right_end && scratch[last].value < endpoints[b].value {
        last += 1;
        w += 1;
    }
    if last < a && b < right_end {
        loop {
            if scratch[last].value < endpoints[b].value {
                let ep = scratch[last];
                endpoints[w] = ep;
                write_cell(cells, 0, w, &ep);
                last += 1;
                w += 1;
                if last >= a {
                    break;
                }
            } else {
                let ep = endpoints[b];
                endpoints[w] = ep;
                write_cell(cells, 0, w, &ep);
                b += 1;
                w += 1;
                if b >= right_end {
                    break;
                }
            }
        }
    }
    while b < right_end {
        let ep = endpoints[b];
        endpoints[w] = ep;
        write_cell(cells, 0, w, &ep);
        b += 1;
        w += 1;
    }
    while last <= a && w < endpoints.len() {
        let ep = scratch[last];
        endpoints[w] = ep;
        write_cell(cells, 0, w, &ep);
        last += 1;
        w += 1;
    }
}

/// 連続する 2 区間を詰める削除。first から second-1 までを 1 つずつ、
/// 残りを 2 つずつ前に詰め、長さを 2 短くする。
pub fn remove_two_entries_exact(data: &mut Vec<i32>, first: usize, second: usize) {
    let original = data.clone();
    let mut p = first;
    let p_end = second - 1;
    while p < p_end {
        data[p] = original[p + 1];
        p += 1;
    }
    let count = original.len();
    let p_last = count - 2;
    while p < p_last {
        data[p] = original[p + 2];
        p += 1;
    }
    data.truncate(count - 2);
}

/// キャッシュサイズの計算。8 * (3 * (a - b)) + 0x24 を返す。
pub fn axis_sweep_cache_size(field_a: i32, field_b: i32) -> i32 {
    8 * (3 * (field_a - field_b)) + 0x24
}

/// ペアバッファ。
#[derive(Clone, Debug, Default)]
pub struct PairBuffer {
    /// ペア列。各ペアは 2 つの識別子。
    pub data: Vec<[i32; 2]>,
    /// 容量フラグ（上位ビットはフラグ、下位 30 ビットが容量）。
    pub capacity_flags: u32,
}

/// オフセット 0xc の識別子を持つ対象。
#[derive(Clone, Copy, Debug)]
pub struct IdentifiedObject {
    /// オフセット 0xc の識別子。
    pub id_at_0c: i32,
}

/// バッファ末尾へペアを追加する。杯数杯なら拡張する（Vec が担う）。
pub fn append_pair_to_buffer(buffer: &mut PairBuffer, first: &IdentifiedObject, second: &IdentifiedObject) {
    let count = buffer.data.len() as u32;
    if count == (buffer.capacity_flags & 0x3fff_ffff) {
        buffer.capacity_flags = (buffer.capacity_flags & !0x3fff_ffff) | (count * 2 + 8);
    }
    buffer.data.push([first.id_at_0c, second.id_at_0c]);
}

/// 動的配列（u16 版）。
#[derive(Clone, Debug, Default)]
pub struct DynArrayU16 {
    /// 要素列。
    pub data: Vec<u16>,
    /// 容量フラグ。
    pub capacity_flags: u32,
}

/// 動的配列（ペア版）。
#[derive(Clone, Debug, Default)]
pub struct DynArrayPair {
    /// ペア列。
    pub data: Vec<[u32; 2]>,
    /// 容量フラグ。
    pub capacity_flags: u32,
}

/// ノード。
#[derive(Clone, Copy, Debug)]
pub struct SweepNode {
    /// オフセット 0xc の値。
    pub field_0c: u32,
    /// ノードのフラグ。
    pub flags: u32,
}

/// ペア追加か値追加かをノード値の bit0 で振り分ける。
/// bit0 が 0 ならペア配列へ、1 なら呼び出し側が解決した副配列へ値を追加する。
pub fn add_pair_or_value(
    node: &SweepNode,
    other: &SweepNode,
    value: u16,
    pair_array: &mut DynArrayPair,
    secondary: &mut DynArrayU16,
) {
    if (other.field_0c & 1) == 0 {
        if pair_array.data.len() as u32 == (pair_array.capacity_flags & 0x3fff_ffff) {
            pair_array.capacity_flags =
                (pair_array.capacity_flags & !0x3fff_ffff) | (pair_array.data.len() as u32 * 2 + 8);
        }
        pair_array.data.push([node.field_0c, other.field_0c]);
    } else {
        if secondary.data.len() as u32 == (secondary.capacity_flags & 0x3fff_ffff) {
            secondary.capacity_flags =
                (secondary.capacity_flags & !0x3fff_ffff) | (secondary.data.len() as u32 * 2 + 2);
        }
        secondary.data.push(value);
    }
}

/// ソート済みエントリ列へ 2 件を挿入し、それぞれの位置を返す。
pub struct InsertPairArray {
    /// エントリ列。
    pub data: Vec<SweepEntry>,
    /// 容量フラグ。
    pub capacity_flags: u32,
}

/// 2 件挿入。key1 を先に、key2 を後に、それぞれ後方へ詰めながら置く。
pub fn insert_pair(
    array: &mut InsertPairArray,
    value: u32,
    key2: u16,
    key1: u16,
) -> (usize, usize) {
    let n = array.data.len() + 2;
    let cap = (array.capacity_flags & 0x3fff_ffff) as usize;
    if cap < n {
        let mut new_cap = cap + cap;
        if n >= new_cap {
            new_cap = n;
        }
        array.capacity_flags = (array.capacity_flags & !0x3fff_ffff) | new_cap as u32;
    }
    array.data.resize(n, SweepEntry::default());
    // p は n-3 の位置から開始する（新規 2 件分の末尾を除いた最後尾）。
    let mut p = (n - 3) as i32;
    while p >= 0 && key1 <= array.data[p as usize].key {
        let pu = p as usize;
        array.data[pu + 2] = array.data[pu];
        p -= 1;
    }
    let pu = (p + 2) as usize;
    array.data[pu].key = key1;
    array.data[pu].value = value as u16;
    let index1 = pu;
    let mut q = p + 2 - 1;
    // q は p の次の挿入位置から開始する。
    let qq = index1 as i32 - 1;
    let _ = q;
    q = qq;
    while q >= 0 && key2 < array.data[q as usize].key {
        let qu = q as usize;
        array.data[qu + 1] = array.data[qu];
        q -= 1;
    }
    let qu = (q + 1) as usize;
    array.data[qu].value = value as u16;
    array.data[qu].key = key2;
    let index2 = qu;
    (index2, index1)
}

