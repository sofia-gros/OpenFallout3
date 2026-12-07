// 3 軸スイープ広域衝突判定の共有型。
//
// b053_axis_sweep2 が使う型だけを置く（関数は nb5_e 系の検証済み版を使う）。

/// キーつきエントリ（4 バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SweepEntry {
    /// ソートキー。
    pub key: u16,
    /// 値。
    pub value: u16,
}


/// ノード。
#[derive(Clone, Copy, Debug)]
pub struct SweepNode {
    /// オフセット 0xc の値。
    pub field_0c: u32,
    /// ノードのフラグ。
    pub flags: u32,
}

