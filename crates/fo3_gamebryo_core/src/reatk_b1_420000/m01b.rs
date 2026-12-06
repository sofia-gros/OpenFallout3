//! m01b: 対キューの排出とキー付きエントリ設定の下書き。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m01b.rs

use crate::reatk_b1_420000::chain::{chain_find_by_key, chain_prepend, Chain};

// ================= 0x00420960 =================

/// 対キュー用ノード（+0x00 値 id、+0x04 次ノード id）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairNode {
    /// +0x00 の値 id。
    pub value_at_00: u32,
    /// +0x04 の次ノード id。
    pub next_at_04: u32,
}

/// 対キュー所有者（+0x0C 値 id、+0x10 先頭ノード id）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairQueue {
    /// +0x0C の値 id。
    pub value_at_0c: u32,
    /// +0x10 のノード id。
    pub node_at_10: u32,
}

/// 対キューの排出（0x00420960）。
///
/// トレース: どちらかのフィールドが残る間繰り返す。ノードと値を読み、
/// ノードがあれば所有者の対をノードの対で置き換え、ノードの +0x04 を
/// 0 にしてから、ノードを破棄（シーム "destroy"）→解放（シーム "free"）→
/// 値を解放する。ノードがなければ値を 0 にして値だけ解放する。
pub fn drain_pair_queue(
    obj: &mut PairQueue,
    nodes: &mut Vec<PairNode>,
    release: &mut dyn FnMut(&'static str, u32),
) {
    while obj.node_at_10 != 0 || obj.value_at_0c != 0 {
        let node = obj.node_at_10;
        let value = obj.value_at_0c;
        if node != 0 {
            let ni = (node - 1) as usize;
            obj.node_at_10 = nodes[ni].next_at_04;
            obj.value_at_0c = nodes[ni].value_at_00;
            nodes[ni].next_at_04 = 0;
            release("destroy", node);
            release("free", node);
            release("free", value);
        } else {
            obj.value_at_0c = 0;
            release("free", value);
        }
    }
}

// ================= 0x004209c0 =================

/// ベクトル対エントリ（キー、+0x04 と +0x10 に各 3 成分ベクトル）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VecEntry {
    /// キー（+0x00）。
    pub key: i32,
    /// +0x04 のベクトル。
    pub vec_at_04: [f32; 3],
    /// +0x10 のベクトル。
    pub vec_at_10: [f32; 3],
}

/// エントリへベクトル対を設定する（0x004209c0）。
///
/// トレース: キーで引き、無ければキーだけ設定した新規エントリを作って
/// リストへ挿入（挿入トレースは chain_prepend）する。その後、既存・新規
/// どちらの場合も両ベクトルを書き込む。
pub fn set_entry_vectors(
    list: &mut Chain,
    entries: &mut Vec<VecEntry>,
    key: i32,
    a: [f32; 3],
    b: [f32; 3],
) {
    let found = chain_find_by_key(list, |id| entries[(id - 1) as usize].key, key);
    let entry_id = match found {
        Some(id) => id,
        None => {
            entries.push(VecEntry { key, ..Default::default() });
            let id = entries.len() as u32;
            chain_prepend(list, id);
            id
        }
    };
    let entry = &mut entries[(entry_id - 1) as usize];
    entry.vec_at_04 = a;
    entry.vec_at_10 = b;
}

// ================= 0x00420c00 =================

/// 値エントリ（キー＋値。生成時は両方 0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ValueEntry {
    /// キー（+0x00）。
    pub key: i32,
    /// 値（+0x04）。
    pub value: i32,
}

/// エントリへ値を設定する（0x00420c00）。
///
/// トレース: キーで引き、無ければ 0 初期化の新規エントリを作ってキーを
/// 設定しリストへ挿入する。その後、値を書き込む。
pub fn set_entry_value(list: &mut Chain, entries: &mut Vec<ValueEntry>, key: i32, value: i32) {
    let found = chain_find_by_key(list, |id| entries[(id - 1) as usize].key, key);
    let entry_id = match found {
        Some(id) => id,
        None => {
            entries.push(ValueEntry::default());
            let id = entries.len() as u32;
            entries[(id - 1) as usize].key = key;
            chain_prepend(list, id);
            id
        }
    };
    entries[(entry_id - 1) as usize].value = value;
}
