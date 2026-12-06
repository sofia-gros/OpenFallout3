//! 生成系の続き（バッファ生成・深度ステンシル・アイテム追加）。

use crate::b091_factories::AllocSeam;

/// 深度ステンシルバッファ生成（ledger-G345:303）:
/// 生成して幅・高さ・レンダラデータ参照を順に書く。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepthStencilBuffer {
    /// 幅。
    pub width: u32,
    /// 高さ。
    pub height: u32,
    /// レンダラデータ参照（トークン）。
    pub renderer_data: usize,
}

/// 生成する。
pub fn create_depth_stencil_buffer(width: u32, height: u32, renderer_data: usize) -> DepthStencilBuffer {
    DepthStencilBuffer { width, height, renderer_data }
}

/// アイテム追加（ledger-G345:305）:
/// 新ブロックを生成シームで作り、各要素について容量不足なら成長シームを
/// 呼びながら配列へ追加し、最後にブロックのリンクを付け替える。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppendList {
    /// 要素配列。
    pub items: Vec<i32>,
    /// 容量。
    pub capacity: usize,
    /// 現在のブロック識別子。
    pub current_block: i32,
}

impl AppendList {
    /// `n` 個追加する。`block_items` が新ブロックの要素列、
    /// `grow(new_capacity)` が成長シーム。
    pub fn append_items(
        &mut self,
        n: usize,
        block_id: i32,
        block_items: &[i32],
        mut grow: impl FnMut(usize),
    ) -> i32 {
        for i in 0..n {
            let item = block_items[i];
            if self.items.len() == self.capacity {
                let new_cap = if self.capacity > 0 { self.capacity * 2 } else { 1 };
                grow(new_cap);
                self.capacity = new_cap;
            }
            self.items.push(item);
        }
        let previous = self.current_block;
        self.current_block = block_id;
        previous
    }
}


/// パーティクルオブジェクト生成（ledger-G345:293）: 0xcc 確保、構築シーム、
/// vtable、2 つの部材初期化シーム、バッファ初期化シーム (2)、フラグ 0 の順。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParticleObject {
    /// vtable トークン。
    pub vtable_token: usize,
    /// バッファフラグ。
    pub buffer_flags: i32,
}

/// 生成する。`init_steps` は呼び出し順序記録用のシーム列。
pub fn create_particle_object(
    alloc: &mut AllocSeam,
    vtable_token: usize,
    mut step: impl FnMut(&str, i32),
) -> Option<ParticleObject> {
    if !alloc(0xcc) {
        return None;
    }
    step("construct", 0);
    step("member1", 0);
    step("member2", 0);
    step("buffer", 2);
    Some(ParticleObject { vtable_token, buffer_flags: 0 })
}

/// 汎用オブジェクト生成（ledger-G345:294）: 0xf0 確保、初期化シームの後
/// vtable を置き、オフセット 0x9d へ 0 を書く。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenericCreated {
    /// vtable トークン。
    pub vtable_token: usize,
    /// オフセット 0x9d。
    pub byte_9d: u8,
    /// 確保サイズ。
    pub size: usize,
}

/// 生成する。
pub fn create_generic_object(
    alloc: &mut AllocSeam,
    vtable_token: usize,
    mut init: impl FnMut(),
) -> Option<GenericCreated> {
    if !alloc(0xf0) {
        return None;
    }
    init();
    Some(GenericCreated { vtable_token, byte_9d: 0, size: 0xf0 })
}

/// アルファアキュムレータ生成（ledger-G345:295）: 0x34 確保、構築シームの後
/// vtable を置き、0x30 へ 1、0x31 と 0x32 へ 0 を書く。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlphaAccumulator {
    /// vtable トークン。
    pub vtable_token: usize,
    /// 末尾 3 バイト。
    pub tail: [u8; 3],
}

/// 生成する。
pub fn create_alpha_accumulator(
    alloc: &mut AllocSeam,
    vtable_token: usize,
    mut construct: impl FnMut(),
) -> Option<AlphaAccumulator> {
    if !alloc(0x34) {
        return None;
    }
    construct();
    Some(AlphaAccumulator { vtable_token, tail: [1, 0, 0] })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_grows() {
        let mut list = AppendList::default();
        let mut grown = Vec::new();
        let prev = list.append_items(3, 77, &[10, 20, 30], |c| grown.push(c));
        assert_eq!(list.items, vec![10, 20, 30]);
        assert_eq!(grown, vec![1, 2, 4]);
        assert_eq!(prev, 0);
        assert_eq!(list.current_block, 77);
    }

    #[test]
    fn depth_stencil_fields() {
        let b = create_depth_stencil_buffer(800, 600, 42);
        assert_eq!((b.width, b.height, b.renderer_data), (800, 600, 42));
    }
}
