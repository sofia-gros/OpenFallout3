//! B037 下書き: MOPP 形状クエリ VM（DOP 分割つき）。
//!
//! ジャンプ、スケール済みクエリの構築、プロパティ操作、DOP 分割による
//! 再帰、終端でのヒット追加を扱う。DOP 操作とヒット追加はシーム。

use crate::b037_mopp_vm::MoppQuery;

/// DOP（方向投影）操作のシーム。
pub trait DopSeam {
    /// 上限をずらし旧値を返す。
    fn shift_high(&mut self, axis: usize, value: f32) -> f32;
    /// 下限をずらし旧値を返す。
    fn shift_low(&mut self, axis: usize, value: f32) -> f32;
    /// 両側を切り取り旧範囲を返す。
    fn double_cut(&mut self, axis: usize, min: f32, max: f32) -> (f32, f32);
    /// ヒットを追加する（プリミティブ ID とプロパティ）。
    fn add_hit(&mut self, primitive_id: i32, properties: &[u32; 4]);
    /// 終端エントリ（フラグなし）を追加する。
    fn append_terminal(&mut self);
    /// 追加済み終端エントリを取り消す。
    fn retract_terminal(&mut self);
}

/// クエリ VM の状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueryVmState {
    /// スケール係数。
    pub scale: f32,
    /// 中断フラグ。
    pub abort: bool,
    /// ノード上限（0 は無制限）。
    pub num_nodes: i32,
    /// 現在深さ。
    pub depth: i32,
    /// 選択フラグ（終端取り消し条件）。
    pub flag_b8: bool,
}

/// クエリ VM を実行する。分割では左右双方へ再帰し、終端でヒットを追加する。
pub fn run_query<S: DopSeam>(
    seam: &mut S,
    state: &mut QueryVmState,
    query: &MoppQuery,
    code: &[u8],
) {
    let mut query = *query;
    let mut scaled = query;
    let mut pc = 0usize;
    while !state.abort {
        let command = code[pc];
        match command {
            5 => {
                pc += code[pc + 1] as usize + 2;
            }
            6 => {
                pc += ((code[pc + 1] as usize) << 8) + code[pc + 2] as usize + 3;
            }
            7 => {
                pc += (((code[pc + 1] as usize) << 8) + code[pc + 2] as usize) * 256
                    + code[pc + 3] as usize
                    + 4;
            }
            0..=4 => {
                let shift = 16 - query.index;
                // 各成分は (byte << (16-index)) + 元オフセット
                scaled.offset = [
                    ((code[pc + 1] as i32) << shift) + query.offset[0],
                    ((code[pc + 2] as i32) << shift) + query.offset[1],
                    ((code[pc + 3] as i32) << shift) + query.offset[2],
                ];
                scaled.index = query.index + command as i32;
                scaled.properties[0] = query.properties[0];
                scaled.property_count = query.property_count;
                query = scaled;
                pc += 4;
            }
            9 => {
                scaled = query;
                scaled.property_count += code[pc + 1] as u32;
                query = scaled;
                pc += 2;
            }
            0xa => {
                scaled = query;
                scaled.property_count += ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                query = scaled;
                pc += 3;
            }
            0xb => {
                scaled = query;
                scaled.property_count = ((((code[pc + 1] as u32) << 8) + code[pc + 2] as u32)
                    << 8
                    | code[pc + 3] as u32)
                    << 8
                    | code[pc + 4] as u32;
                query = scaled;
                pc += 5;
            }
            0x60..=0x6b => {
                let (slot, value, len) = if command <= 0x63 {
                    ((command - 0x60) as usize, code[pc + 1] as u32, 2)
                } else if command <= 0x67 {
                    (
                        (command - 0x64) as usize,
                        ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                        3,
                    )
                } else {
                    (
                        (command - 0x68) as usize,
                        ((((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8
                            | code[pc + 3] as u32)
                            << 8
                            | code[pc + 4] as u32,
                        5,
                    )
                };
                scaled.properties[slot] = value;
                let property = scaled.properties[0];
                scaled = query;
                scaled.properties[0] = property;
                query = scaled;
                pc += len;
            }
            0x10..=0x1c | 0x20..=0x25 => {
                let (axis, split_min, split_max, offset, right_offset, len) =
                    split_params(&query, command, &code[pc..]);
                let (split_min, split_max) =
                    (split_min * state.scale, split_max * state.scale);
                pc += len;
                do_split(seam, state, &query, code, pc, axis, split_min, split_max, offset, right_offset);
                return;
            }
            0x26..=0x2b => {
                let (axis, split_min, split_max, len) = if command <= 0x28 {
                    let qa = (command - 0x26) as usize;
                    let shift = 16 - query.index;
                    (
                        qa,
                        ((code[pc + 1] as i32) << shift) + query.offset[qa],
                        ((code[pc + 2] as i32) << shift) + query.offset[qa],
                        3,
                    )
                } else {
                    let qa = (command - 0x29) as usize;
                    (qa, read24(&code[pc + 1..]) as i32, read24(&code[pc + 4..]) as i32, 7)
                };
                let split_min = split_min as f32 * state.scale;
                let split_max = split_max as f32 * state.scale;
                let added = state.num_nodes == 0 || state.depth < state.num_nodes;
                let old = if added {
                    seam.append_terminal();
                    (0.0, 0.0)
                } else {
                    seam.double_cut(axis, split_min, split_max)
                };
                pc += len;
                state.depth += 1;
                run_query(seam, state, &query, &code[pc..]);
                state.depth -= 1;
                if added && state.flag_b8 && !state.abort {
                    seam.retract_terminal();
                }
                if !added {
                    seam.double_cut(axis, old.0, old.1);
                }
                return;
            }
            0x50..=0x52 | 0x30..=0x4f => {
                let mut primitive_id = if command <= 0x4f {
                    (command - 0x30) as i32
                } else if command == 0x50 {
                    code[pc + 1] as i32
                } else if command == 0x51 {
                    ((code[pc + 1] as i32) << 8) + code[pc + 2] as i32
                } else {
                    (((code[pc + 1] as i32) << 8) + code[pc + 2] as i32) * 256 + code[pc + 3] as i32
                };
                primitive_id += query.property_count as i32;
                seam.add_hit(primitive_id, &query.properties);
                return;
            }
            _ => return,
        }
        if pc >= code.len() {
            return;
        }
    }
}

/// 24 ビット値の読み取り（3 バイト ビッグエンディアン相当の合成）。
pub fn read24(code: &[u8]) -> u32 {
    (((code[0] as u32) << 8) + code[1] as u32) * 256 + code[2] as u32
}

#[allow(clippy::too_many_arguments)]
fn do_split<S: DopSeam>(
    seam: &mut S,
    state: &mut QueryVmState,
    query: &MoppQuery,
    code: &[u8],
    pc: usize,
    axis: usize,
    split_min: f32,
    split_max: f32,
    offset: usize,
    right_offset: usize,
) {
    let old = seam.shift_high(axis, split_max);
    run_query(seam, state, query, &code[pc + offset..]);
    seam.shift_high(axis, old);
    let old = seam.shift_low(axis, split_min);
    let left_pc = pc + offset - (offset - right_offset);
    run_query(seam, state, query, &code[left_pc..]);
    seam.shift_low(axis, old);
}

/// 分割パラメータの算出: (軸, 下限, 上限, 左オフセット, 右オフセット, 命令長)。
fn split_params(
    query: &MoppQuery,
    command: u8,
    code: &[u8],
) -> (usize, f32, f32, usize, usize, usize) {
    // 呼び出し側で scale を掛ける前の生値で保持するため、ここでは scale=1 相当を返す
    // （実際の scale 乗算は do_split 前段の trace では m_vScale 乗算済み値）
    let shift = 16 - query.index;
    match command {
        0x10..=0x12 => {
            let axis = (command - 0x10) as usize;
            let max = ((code[1] as i32) << shift) + query.offset[axis];
            let min = ((code[2] as i32) << shift) + query.offset[axis];
            (axis, min as f32, max as f32, 0, code[3] as usize, 4)
        }
        0x20..=0x22 => {
            let axis = (command - 0x20) as usize;
            let min = ((code[1] as i32) << shift) + query.offset[axis];
            let max = min + (1 << shift);
            (axis, min as f32, max as f32, 0, code[2] as usize, 3)
        }
        0x23..=0x25 => {
            let axis = (command - 0x23) as usize;
            let off = query.offset[axis];
            let max = ((code[1] as i32) << shift) + off;
            let min = ((code[2] as i32) << shift) + off;
            let offset = ((code[3] as usize) << 8) + code[4] as usize;
            let right = ((code[5] as usize) << 8) + code[6] as usize;
            (axis, min as f32, max as f32, offset, right, 7)
        }
        _ => {
            // 0x13..=0x1c の斜め軸は呼び出し側シーム扱いのため代表値を返す
            ((command - 0x13 + 3) as usize, 0.0, 0.0, 0, code[3] as usize, 4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rec {
        hits: Vec<i32>,
        terminals: i32,
    }
    impl DopSeam for Rec {
        fn shift_high(&mut self, _a: usize, _v: f32) -> f32 {
            0.0
        }
        fn shift_low(&mut self, _a: usize, _v: f32) -> f32 {
            0.0
        }
        fn double_cut(&mut self, _a: usize, _mn: f32, _mx: f32) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn add_hit(&mut self, id: i32, _p: &[u32; 4]) {
            self.hits.push(id);
        }
        fn append_terminal(&mut self) {
            self.terminals += 1;
        }
        fn retract_terminal(&mut self) {
            self.terminals -= 1;
        }
    }

    #[test]
    fn terminal_hit_with_property_count() {
        let mut rec = Rec { hits: vec![], terminals: 0 };
        let mut state = QueryVmState { scale: 1.0, abort: false, num_nodes: 0, depth: 0, flag_b8: false };
        let query = MoppQuery { property_count: 10, ..Default::default() };
        // op 9 (+3), then 0x35 -> id 5 + 13 = 18
        run_query(&mut rec, &mut state, &query, &[9, 3, 0x35]);
        assert_eq!(rec.hits, vec![18]);
    }

    #[test]
    fn read24_literals() {
        assert_eq!(read24(&[1, 2, 3]), 0x010203);
    }
}
