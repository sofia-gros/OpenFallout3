//! チェーンマッパの下書き（スロット値収集、生成、デストラクタ群、
//! リンクベクトル設定）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 範囲のモデル。
#[derive(Debug, Clone, Copy)]
pub struct SlotRange {
    /// 参照列の開始位置。
    pub ray_start: usize,
    /// 件数。
    pub item_count: usize,
}

/// 参照のモデル（表と行を指す）。
#[derive(Debug, Clone, Copy)]
pub struct SlotRef {
    /// 表の添字。
    pub table: usize,
    /// 行の添字。
    pub row: usize,
}

/// 収集先配列のモデル。
#[derive(Debug, Default)]
pub struct CollectOut {
    /// データ。
    pub data: Vec<i32>,
    /// 容量状態（下位 30 ビットが容量）。
    pub capacity_state: u32,
}

/// スロット値を収集する。
///
/// 範囲内の参照を順にたどり、表の行のスロット値を読み、0 でない
/// ものだけを収集先へ追加する。容量が杯一杯なら成長シームを呼ぶ。
pub fn collect_slot_values<Grow>(
    ranges: &[SlotRange],
    refs: &[SlotRef],
    tables: &[Vec<Vec<i32>>],
    range_index: usize,
    slot: usize,
    out: &mut CollectOut,
    grow: Grow,
) where
    Grow: FnMut(&mut CollectOut),
{
    let mut grow = grow;
    let range = &ranges[range_index];
    for i in 0..range.item_count {
        let r = &refs[range.ray_start + i];
        let v = tables[r.table][r.row][slot];
        if v != 0 {
            if out.data.len() as u32 == (out.capacity_state & 0x3fff_ffff) {
                grow(out);
            }
            out.data.push(v);
        }
    }
}

/// エントリのモデル（参照解放対象）。
#[derive(Debug, Clone, Copy)]
pub struct ChainEntry {
    /// 拘束トークン。
    pub constraint: usize,
}

/// チェーンマッパを破棄する（エントリ側）。
///
/// 件数を先に控え、その件数だけ順に参照解放シームを呼ぶ。
pub fn destroy_chain_entries(entries: &[ChainEntry], remove_reference: impl FnMut(&ChainEntry)) {
    let mut remove_reference = remove_reference;
    let count = entries.len();
    for entry in entries.iter().take(count) {
        remove_reference(entry);
    }
}

/// リンク情報のモデル。
#[derive(Debug, Clone, Copy)]
pub struct LinkInfo {
    /// リンク数（ループ回数に使う）。
    pub link_count: i32,
    /// チェーン側の開始添字。
    pub chain_start: i32,
}

/// ターゲットスロットのモデル。
#[derive(Debug, Clone, Copy)]
pub struct TargetSlot {
    /// 対象インスタンスの添字。
    pub instance: usize,
    /// ランタイム内の対象添字。
    pub target_index: usize,
}

/// チェーンインスタンスのモデル。
#[derive(Debug, Clone, Default)]
pub struct ChainInstance {
    /// ランタイムのベクトル列。
    pub runtime_vectors: Vec<[f32; 4]>,
}

/// リンクベクトルを設定する。
///
/// リンク情報の件数だけ、チェーン開始位置からのターゲットを
/// たどり、各ランタイムのベクトルスロットへ値を書く。
pub fn set_link_vector(
    links: &[LinkInfo],
    targets: &[TargetSlot],
    instances: &mut [ChainInstance],
    chain_index: usize,
    vec: [f32; 4],
) {
    let link = &links[chain_index];
    let mut i = 0i32;
    while i < link.link_count {
        let target = &targets[(link.chain_start + i) as usize];
        instances[target.instance].runtime_vectors[target.target_index] = vec;
        i += 1;
    }
}

/// 強化チェーンマッパを破棄する。
///
/// リンク側（拘束があるものだけ）→ チェーンインスタンス側の順に
/// 解放シームを呼ぶ。
pub fn destroy_powered_chain_mapper(
    links: &[Option<usize>],
    instances: &[usize],
    release: impl FnMut(usize),
) {
    let mut release = release;
    for link in links {
        if let Some(token) = link {
            release(*token);
        }
    }
    for instance in instances {
        release(*instance);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_skips_zero() {
        let ranges = vec![SlotRange {
            ray_start: 0,
            item_count: 3,
        }];
        let refs = vec![
            SlotRef { table: 0, row: 0 },
            SlotRef { table: 0, row: 1 },
            SlotRef { table: 0, row: 2 },
        ];
        let tables = vec![vec![vec![0, 5], vec![0, 0], vec![0, 7]]];
        let mut out = CollectOut {
            data: Vec::new(),
            capacity_state: 16,
        };
        collect_slot_values(&ranges, &refs, &tables, 0, 1, &mut out, |_| {});
        assert_eq!(out.data, vec![5, 7]);
    }

    #[test]
    fn set_link_vector_writes() {
        let links = vec![LinkInfo {
            link_count: 2,
            chain_start: 0,
        }];
        let targets = vec![
            TargetSlot {
                instance: 0,
                target_index: 0,
            },
            TargetSlot {
                instance: 0,
                target_index: 1,
            },
        ];
        let mut instances = vec![ChainInstance {
            runtime_vectors: vec![[0.0; 4], [0.0; 4]],
        }];
        set_link_vector(&links, &targets, &mut instances, 0, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(instances[0].runtime_vectors[0], [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(instances[0].runtime_vectors[1], [1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn destroy_orders() {
        let mut order = Vec::new();
        destroy_powered_chain_mapper(&[Some(1), None, Some(2)], &[9], |t| order.push(t));
        assert_eq!(order, vec![1, 2, 9]);
        let entries = vec![ChainEntry { constraint: 3 }, ChainEntry { constraint: 4 }];
        let mut removed = Vec::new();
        destroy_chain_entries(&entries, |e| removed.push(e.constraint));
        assert_eq!(removed, vec![3, 4]);
    }
}
