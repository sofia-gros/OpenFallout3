//! B100: 量子化アニメーション変換（VA 009356e0）と子収集（VA 009284c0 本体）。
//! バッファへの各書き込み段階はシーム（段階関数が消費バイト数を返す）。
//! 下書きであり PASS は自己認証しない。

use crate::b100_gather::KidEntry;
use crate::b100_refl::ReflObj;
use crate::b100_world::HkArray;

/// VA 009356e0 の段階シーム束。各段階は書き込んだバイト数を返す。
pub struct N56Steps {
    /// offset / scale の float 列書き込み（FUN_00935c10）。
    pub write_floats: Box<dyn FnMut(&ReflObj, i32, i32) -> i32>,
    /// 汎用書き込み（FUN_00935d90）。
    pub write_generic: Box<dyn FnMut(&ReflObj, i32) -> i32>,
    /// 静的マスク書き込み（FUN_00935c90）。
    pub write_mask: Box<dyn FnMut(&ReflObj, i32) -> i32>,
    /// ビット幅書き込み（FUN_00935e10）。最大値スロットを伴う。
    pub write_bitwidth: Box<dyn FnMut(&ReflObj, i32, i32) -> i32>,
    /// 量子化データ書き込み（FUN_00935d10）。
    pub write_quantized: Box<dyn FnMut(&ReflObj, i32) -> i32>,
}

/// VA 009356e0: 量子化フォーマット変換の骨格。
/// 手順: 種別分類シーム → 次元数取得 → numD 書き込み → 各段階を offset 累積で実行 →
/// dataBuffer へ割り当てシームで確保してコピー → tracker へ登録。
/// 戻り値は最終的な量子化データサイズ。
#[allow(clippy::too_many_arguments)]
pub fn convert_quantized(
    old: &ReflObj,
    new: &mut ReflObj,
    classify: &mut dyn FnMut(&ReflObj, &mut ReflObj),
    steps: &mut N56Steps,
    buffer: &[u8],
    alloc: &mut dyn FnMut(i32) -> Vec<u8>,
    tracker_pointed_by: &mut dyn FnMut(&[u8]),
    tracker_add_chunk: &mut dyn FnMut(&[u8]),
) -> i32 {
    classify(old, new);
    let old_format = old.sub("qFormat").cloned().unwrap_or_default();
    let dimensions = old_format.get_i32s("offset").len() as i32;
    new.sub_mut("qFormat").set_i32("numD", dimensions);
    let mut offset: i32 = 0;
    // offset 列
    offset = (steps.write_floats)(&old_format, dimensions * 4, offset);
    new.sub_mut("qFormat").set_i32("offsetIdx", offset);
    // scale 列
    offset += (steps.write_floats)(&old_format, dimensions * 4, offset);
    new.sub_mut("qFormat").set_i32("scaleIdx", offset);
    // staticDOFs
    offset += (steps.write_generic)(old, offset);
    new.set_i32("staticDOFsIdx", offset);
    // blockIndex
    let block_index_size = (steps.write_generic)(old, offset);
    new.set_i32("blockIndexIdx", offset);
    new.set_i32("blockIndexSize", (block_index_size as u32 >> 2) as i32);
    offset += block_index_size;
    // staticMask
    offset += (steps.write_mask)(old, offset);
    new.set_i32("staticMaskIdx", offset);
    // bitWidth
    offset += (steps.write_bitwidth)(&old_format, dimensions, offset);
    new.sub_mut("qFormat").set_i32("bitWidthIdx", offset);
    // quantizedData
    let quantized_size = (steps.write_quantized)(old, offset);
    new.set_i32("quantizedDataIdx", offset);
    new.set_i32("quantizedDataSize", quantized_size);
    // dataBuffer へコピー
    let mut data = alloc(buffer.len() as i32);
    data.copy_from_slice(buffer);
    new.set_bytes("dataBuffer", data.clone());
    tracker_pointed_by(&data);
    tracker_add_chunk(&data);
    quantized_size
}

/// VA 009284c0 本体: 各子について収集シームで集めた要素が全て対象条件を満たせば
/// out へ追加し、参照処理シームとノード登録（00926830 と同型）を行う。
/// 局所バッファの解放条件（所有フラグ）はシームで通知する。
#[allow(clippy::too_many_arguments)]
pub fn gather_kids(
    kids: &[i64],
    ent_handle: i64,
    gather: &dyn Fn(i64) -> Vec<KidEntry>,
    out: &mut HkArray<i64>,
    grow: &mut dyn FnMut(&mut HkArray<i64>),
    on_adopt: &mut dyn FnMut(i64),
    list: &mut HkArray<i64>,
    node_handle: i64,
    node_registered: &mut bool,
    node_flags: &mut u8,
    node_index: &mut u16,
    free_local: &mut dyn FnMut(),
    local_owned: bool,
) {
    for &k in kids {
        let gathered = gather(k);
        if !crate::b100_gather::kid_qualifies(&gathered, ent_handle) {
            continue;
        }
        out.push_grow(k, grow);
        on_adopt(k);
        *node_flags = (*node_flags & 0xdf) | 0x10;
        if *node_index == 0xffff {
            *node_index = list.size() as u16;
            list.push_grow(node_handle, &mut |a: &mut HkArray<i64>| {
                a.capacity_and_flags += 4;
            });
            *node_registered = true;
        }
    }
    if !local_owned {
        free_local();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn n56_offset_accumulation() {
        let mut old = ReflObj::new();
        old.sub_mut("qFormat").set_i32s("offset", vec![0; 3]);
        let mut new = ReflObj::new();
        let mut steps = N56Steps {
            write_floats: Box::new(|_, bytes, _off| bytes),
            write_generic: Box::new(|_, _| 8),
            write_mask: Box::new(|_, _| 4),
            write_bitwidth: Box::new(|_, _, _| 6),
            write_quantized: Box::new(|_, _| 40),
        };
        let buffer = vec![1u8, 2, 3];
        let mut chunks = 0;
        let size = convert_quantized(
            &old,
            &mut new,
            &mut |_, _| {},
            &mut steps,
            &buffer,
            &mut |n| vec![0u8; n as usize],
            &mut |_| {},
            &mut |_| chunks += 1,
        );
        assert_eq!(size, 40);
        assert_eq!(new.sub("qFormat").unwrap().get_i32("numD"), 3);
        // offset: 12 → scale後 24 → static 32 → block(8) 40 → mask 44 → bitwidth 50
        assert_eq!(new.get_i32("quantizedDataIdx"), 50);
        assert_eq!(new.get_i32("blockIndexSize"), 2);
        assert_eq!(chunks, 1);
        assert_eq!(new.get_bytes("dataBuffer"), vec![1, 2, 3]);
    }
}
