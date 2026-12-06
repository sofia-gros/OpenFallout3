//! 3 軸スイープ広域衝突判定の部品群（後半）。
//!
//! レコード走査、ペア出力、AABB キャッシュ構築、最小値探索と
//! 下位ワードによるソートを記述する。

use crate::b053_axis_sweep::{SweepEntry, SweepNode};

/// スイープレコード。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepRecord {
    /// オフセット 0。
    pub f00: i32,
    /// オフセット 4。
    pub f04: i32,
    /// オフセット 8（型表への添字に使う）。
    pub f08: usize,
    /// オフセット 0xc のフラグ。
    pub f0c: u32,
}

/// スイープイベント。
#[derive(Clone, Copy, Debug)]
pub struct SweepEvent {
    /// 対象レコードの添字（ポインタとして渡された値）。
    pub index: usize,
    /// フラグ値。
    pub value: u32,
}

/// イベント一覧。
#[derive(Clone, Debug, Default)]
pub struct EventList {
    /// イベント列。
    pub data: Vec<SweepEvent>,
    /// 容量フラグ。
    pub capacity_flags: u32,
}

/// 軸スイープの候補走査。ビット語の生成は名前付きシームに委ね、
/// ビット走査・重なり判定・イベント追加をここで行う。
pub fn axis_sweep_scan(
    records: &[SweepRecord],
    types: &[u16],
    index: usize,
    events: &mut EventList,
    bit_words_seam: &mut dyn FnMut(usize, u16, usize) -> Vec<u32>,
) {
    let count = records.len();
    let target = records[index];
    let code = types[target.f08];
    let mut words = bit_words_seam(count, code, index);
    let word_count = (count >> 5) + 1;
    words.resize(word_count, 0);
    let mut candidates = 0usize;
    for word in words.iter() {
        let mut other = candidates;
        let mut bits = *word;
        while bits != 0 {
            if bits & 0xff == 0 {
                other += 8;
                bits >>= 8;
                continue;
            }
            if bits & 1 != 0 && other < records.len() {
                let o = records[other];
                if ((target.f04 - o.f00) | (o.f04 - target.f00)) & 0x8000_8000u32 as i32 == 0 {
                    let flags = o.f0c;
                    if flags & 1 == 0 {
                        if events.data.len() as u32 == (events.capacity_flags & 0x3fff_ffff) {
                            events.capacity_flags = (events.capacity_flags & !0x3fff_ffff)
                                | (events.data.len() as u32 * 2 + 8);
                        }
                        events.data.push(SweepEvent { index, value: flags });
                    }
                }
            }
            other += 1;
            bits >>= 1;
        }
        candidates += 32;
    }
}

/// 出力ペア。
#[derive(Clone, Copy, Debug, Default)]
pub struct OutPair {
    /// 値。
    pub values: [u32; 8],
}

/// ノード列から、フラグ bit0 が立っていないノードだけを出力へ詰める。
pub fn copy_pairs_out(
    nodes: &[SweepNode],
    base: usize,
    out: &mut Vec<OutPair>,
    out_capacity_flags: &mut u32,
    convert: &mut dyn FnMut(&SweepNode, &mut OutPair),
) {
    if ((*out_capacity_flags & 0x3fff_ffff) as usize) < nodes.len() - base {
        *out_capacity_flags =
            (*out_capacity_flags & !0x3fff_ffff) | (nodes.len() - base) as u32;
    }
    out.clear();
    out.resize(nodes.len() - base, OutPair::default());
    let mut pair_index = 0usize;
    for node in nodes {
        if node.flags & 1 == 0 {
            convert(node, &mut out[pair_index]);
            pair_index += 1;
        }
    }
}

/// ハンドルが指すエントリを変換シームへ渡す。
pub fn convert_entry_for_handle(
    entries: &[SweepEntry],
    base_entries: usize,
    handle_offset: usize,
    convert: &mut dyn FnMut(&SweepEntry),
) {
    let entry = &entries[base_entries + handle_offset];
    convert(entry);
}

/// AABB キャッシュ用の端点。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheEndpoint {
    /// ソート値。
    pub value: u32,
    /// フィルタ値。
    pub filter_value: u16,
}

/// キャッシュ用ノード。各軸の最小・最大端点の添字を持つ。
#[derive(Clone, Copy, Debug, Default)]
pub struct CacheNode {
    /// X 最小。
    pub min_x: usize,
    /// X 最大。
    pub max_x: usize,
    /// Y 最小。
    pub min_y: usize,
    /// Y 最大。
    pub max_y: usize,
    /// Z 最小。
    pub min_z: usize,
    /// Z 最大。
    pub max_z: usize,
}

/// AABB キャッシュを構築する。3 軸分を作り、番兵を置き、
/// ノードを逆順に走査して端点を追加し、番兵の後ろをソートする。
pub fn build_aabb_cache(
    nodes: &[CacheNode],
    axes: &[Vec<CacheEndpoint>; 3],
    less: &dyn Fn(&CacheEndpoint, &CacheEndpoint) -> bool,
) -> [Vec<CacheEndpoint>; 3] {
    let n = (nodes.len() + 1) * 2;
    let mut cache: [Vec<CacheEndpoint>; 3] = [
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
    ];
    let mut sentry = CacheEndpoint {
        value: 0,
        filter_value: 0,
    };
    for c in cache.iter_mut() {
        c.push(sentry);
    }
    for node in nodes.iter() {
        cache[0].push(axes[0][node.min_x]);
        cache[0].push(axes[0][node.max_x]);
        cache[1].push(axes[1][node.min_y]);
        cache[1].push(axes[1][node.max_y]);
        cache[2].push(axes[2][node.min_z]);
        cache[2].push(axes[2][node.max_z]);
    }
    for c in cache.iter_mut() {
        let count = c.len() - 1;
        if count > 1 {
            c[1..].sort_by(|a, b| {
                if less(a, b) {
                    std::cmp::Ordering::Less
                } else if less(b, a) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
        }
    }
    sentry.filter_value = 0xfffc;
    for c in cache.iter_mut() {
        c.push(sentry);
    }
    cache
}

/// 3 値の最小値とその添字を返す。分岐順序は原典通り。
pub fn index_of_min3(values: [f32; 3], out_min: &mut f32) -> i32 {
    if values[0] < values[1] {
        if values[0] < values[2] {
            *out_min = values[0];
            return 0;
        }
    } else if values[1] < values[2] {
        *out_min = values[1];
        return 1;
    }
    *out_min = values[2];
    2
}

/// 下位 16 ビットをキーとしてクイックソートする。
pub fn quick_sort_by_low_word(array: &mut [u32], lo: i32, hi: i32) {
    let mut lo = lo;
    let hi_bound = hi;
    loop {
        let mut j = hi_bound;
        let mut i = lo;
        let pivot = array[((i + j) >> 1) as usize];
        loop {
            while (array[i as usize] as u16) < (pivot as u16) {
                i += 1;
            }
            while (pivot as u16) < (array[j as usize] as u16) {
                j -= 1;
            }
            if j < i {
                break;
            }
            if j != i {
                let left = array[i as usize];
                let right = array[j as usize];
                array[j as usize] = left;
                array[i as usize] = right;
            }
            j -= 1;
            i += 1;
            if i > j {
                break;
            }
        }
        if lo < j {
            quick_sort_by_low_word(array, lo, j);
        }
        if i >= hi_bound {
            return;
        }
        lo = i;
    }
}
