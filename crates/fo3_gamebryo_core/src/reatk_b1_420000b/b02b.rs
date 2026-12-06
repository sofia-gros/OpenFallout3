//! b02b: 木走査・整列・シーケンス生成系の下書き群（3行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b02b.rs

use crate::reatk_b1_420000b::b01::{ptr_assign, RefCounted};

#[cfg(test)]
#[path = "b02b_tests.rs"]
mod tests;

// ================= 0x0043e450 =================

/// テーブル A のタグ（named seam）。
pub const TABLE_A: u8 = 0;
/// テーブル B のタグ（named seam）。
pub const TABLE_B: u8 = 1;

/// テーブル引きで得られるエントリ。
#[derive(Clone, Debug, PartialEq)]
pub struct EntryInfo {
    /// スロット 5 つの項目 id（+04, +08, +0C, +10, +14 の順。0 が null）。
    pub slots: [u32; 5],
    /// 個数フィールド（上位バイト列から個数を切り出す元）。
    pub count_field: u16,
    /// 項目 id の列。
    pub items: Vec<u32>,
}

/// 木ノード情報（子列と子数）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeInfo {
    /// 子ノード id の列。
    pub children: Vec<u32>,
    /// 子の個数（+0xa6）。
    pub child_count: u16,
}

/// ノードまわりのシーム群。
pub trait NodeSeams {
    /// コンテナ判定シーム（仮想スロット 0x1c）。
    fn is_container(&mut self, node: u32) -> bool;
    /// 親判定シーム（仮想スロット 0x0c）。
    fn is_parent(&mut self, node: u32) -> bool;
    /// 種別値の取得シーム。
    fn kind_value(&mut self, node: u32, kind: i32) -> i32;
    /// テーブル引きシーム（結果は呼び出し側で使われない場合もある）。
    fn lookup(&mut self, table: u8, key: i32) -> Option<EntryInfo>;
}

/// ノード木を処理する（0x0043e450、再帰）。
///
/// トレース: ノードが null なら戻る。コンテナなら種別 3 の取得（結果は
/// 破棄）、種別 5 の値でテーブル A を引き、エントリがあればスロットを
/// +08, +14, +10, +0C, +04 の順に調べ、非 null の項目のキーで
/// テーブル B を引く（結果は破棄）。続いて個数
/// ((count_field >> 4) & 0xff) 件の項目列を同じく引く。
/// コンテナでなく親なら、子数ぶん子を辿り非 null の子へ再帰する。
pub fn process_node_tree(
    nodes: &[NodeInfo],
    item_keys: &[i32],
    node: u32,
    arg: i32,
    seams: &mut impl NodeSeams,
) {
    if node == 0 {
        return;
    }
    if seams.is_container(node) {
        let _ = seams.kind_value(node, 3);
        let key = seams.kind_value(node, 5);
        if let Some(entry) = seams.lookup(TABLE_A, key) {
            for &slot_idx in &[1usize, 4, 3, 2, 0] {
                let item = entry.slots[slot_idx];
                if item != 0 {
                    let _ = seams.lookup(TABLE_B, item_keys[(item - 1) as usize]);
                }
            }
            let count = ((entry.count_field >> 4) & 0xff) as usize;
            for i in 0..count {
                let item = entry.items[i];
                if item != 0 {
                    let _ = seams.lookup(TABLE_B, item_keys[(item - 1) as usize]);
                }
            }
        }
    } else if seams.is_parent(node) {
        let info = &nodes[(node - 1) as usize];
        let n = info.child_count as usize;
        for i in 0..n {
            let child = info.children[i];
            if child != 0 {
                process_node_tree(nodes, item_keys, child, arg, seams);
            }
        }
    }
}

// ================= 0x0043ec60 =================

/// ポインタ列（data / size / used を保持する配列モデル）。
#[derive(Clone, Debug, PartialEq)]
pub struct PtrArray {
    /// 要素 id の列（0 が null）。
    pub data: Vec<u32>,
    /// 容量（有効長）。
    pub size: u16,
    /// 非 null 要素数。
    pub used: u16,
}

impl PtrArray {
    /// 位置への代入（SetAt のトレース）。
    ///
    /// 添字が size 以上なら size を伸ばし、項目が非 null なら used を
    /// 増やす。範囲内で非 null を置く場合は既存が null のときだけ増やし、
    /// null を置く場合は既存が非 null のときだけ減らす。最後に代入する。
    pub fn set_at(&mut self, index: usize, item: u32) {
        if index >= self.size as usize {
            self.size = (index + 1) as u16;
            if item != 0 {
                self.used += 1;
            }
        } else if item != 0 {
            if self.data[index] == 0 {
                self.used += 1;
            }
        } else if self.data[index] != 0 {
            self.used -= 1;
        }
        self.data[index] = item;
    }
}

/// エントリ列を整列する（0x0043ec60）。
///
/// トレース: まず配列リセットシームを呼ぶ。個数は used。選択整列の
/// 変形で、各 i について j を i+1 から走査し、best が null なら候補を
/// 無条件に採用し、そうでなければ候補が非 null かつ名前比較シームが
/// 負を返した場合のみ採用する。本体では比較シームの引数は同一の大域
/// 文字列同士であり、結果はエントリに依存しない（named seam として
/// そのまま写す）。best があり現在要素と異なれば SetAt で交換する。
pub fn sort_entries(
    arr: &mut PtrArray,
    reset: &mut impl FnMut(&mut PtrArray),
    name_cmp: &mut impl FnMut() -> i32,
) {
    reset(arr);
    let count = arr.used as i32;
    let mut i = 0i32;
    while i < count - 1 {
        let iu = i as usize;
        let cur = arr.data[iu];
        let mut best = cur;
        let mut best_idx = i;
        let mut j = i + 1;
        while j < count {
            let cand = arr.data[j as usize];
            if best == 0 {
                best = cand;
                best_idx = j;
            } else if cand != 0 && name_cmp() < 0 {
                best = cand;
                best_idx = j;
            }
            j += 1;
        }
        if best != 0 && best != cur {
            arr.set_at(iu, best);
            arr.set_at(best_idx as usize, cur);
        }
        i += 1;
    }
}

// ================= 0x0042bd10 =================

/// シーケンス生成まわりのシーム群。
pub trait SeqSeams {
    /// 確保シーム（バイト数）。
    fn alloc(&mut self, size: usize);
    /// 文字列コピーシーム（サイズと元文字列）。
    fn copy_str(&mut self, size: usize, src: &str);
    /// 読み込みシーム（ストリーム, フラグ）→ 生成した参照 id。
    fn load(&mut self, stream: u32, flag: i32) -> u32;
    /// 名前からの初期化シーム。
    fn init_from_name(&mut self, name: &str);
    /// 書式付きログ出力シーム（整形済み文字列を受け取る）。
    fn log(&mut self, msg: String);
}

/// 生成されるシーケンス。
#[derive(Clone, Debug, PartialEq)]
pub struct SequenceObj {
    /// コピーされた名前。
    pub name: String,
    /// 名前確保のバイト数（strlen+1）。
    pub name_alloc_len: usize,
    /// アニメーション参照 id。
    pub anim: u32,
    /// テキストキー参照 id。
    pub text_keys: u32,
    /// 未使用フィールド 0x0c。
    pub unk0c: i32,
    /// 未使用フィールド 0x10。
    pub unk10: i32,
}

/// スマートポインタの Clear トレース（非 null なら DecRef して 0 に）。
fn clear_smart(objs: &mut [RefCounted], slot: &mut u32) {
    if *slot != 0 {
        ptr_assign(objs, slot, 0);
    }
}

/// シーケンスを生成する（0x0042bd10）。
///
/// トレース: フィールド 0x0c と 0x10 を 0 初期化し、テキストキー参照を
/// Clear する（生成時は null なので無変化）。名前の長さ+1 を確保シーム
/// で確保しコピーシームで写す。読み込みシーム (ストリーム, 0) で
/// アニメーション参照を得て、得られれば名前初期化シームを呼び、
/// 得られなければ名前つきの失敗ログを出す。
pub fn construct_sequence(
    name: &str,
    stream: u32,
    objs: &mut [RefCounted],
    seams: &mut impl SeqSeams,
) -> SequenceObj {
    let mut text_keys = 0u32;
    clear_smart(objs, &mut text_keys);
    let len = name.len() + 1;
    seams.alloc(len);
    seams.copy_str(len, name);
    let anim = seams.load(stream, 0);
    if anim != 0 {
        seams.init_from_name(name);
    } else {
        seams.log(format!(
            "ANIMATION: Could not create ControllerManager Sequence for \"{name}\".\r\n"
        ));
    }
    SequenceObj {
        name: name.to_string(),
        name_alloc_len: len,
        anim,
        text_keys,
        unk0c: 0,
        unk10: 0,
    }
}
