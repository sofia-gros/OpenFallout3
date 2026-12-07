//! MOPP バイトコード仮想機械（ボックス版）の下書き。
//!
//! 平面集合によるボックス判定とエラー通知は名前つきシームで表し、
//! 状態の局所コピー規則、分割時の左右ボックス構築、終端収集の順序は
//! トレースどおりに再現する。出力列の容量拡張は Vec の push に委ねる
//! （拡張呼び出し自体はトレース上の内部処理）。

/// 仮想機械の状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MoppState {
    /// 軸ごとの原点。
    pub origin: [i32; 3],
    /// シフト量。
    pub shift: u32,
    /// プロパティ列（最大4件）。
    pub properties: [u32; 4],
    /// 終端番号の基底。
    pub terminal_base: u32,
}

/// 浮動小数ボックス（下限・上限）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MoppBox {
    /// 下限。
    pub low: [f32; 3],
    /// 上限。
    pub high: [f32; 3],
}

/// 平面集合シーム。戻り値 2 が「交わりあり」を表す。
pub trait MoppBoxWorld {
    /// ボックスと現在位置に対する平面集合テスト。
    fn test(&mut self, box_: &MoppBox, state: &MoppState, code: &[u8]) -> u32;
    /// 不明コマンドのエラー通知（行番号つき）。
    fn unknown_command(&mut self, line: u32);
}

fn read24(code: &[u8], at: usize) -> u32 {
    ((((code[at] as u32) << 8) + code[at + 1] as u32) << 8) + code[at + 2] as u32
}

fn scaled(code_value: u32, state: &MoppState, axis: usize, scale: f32) -> f32 {
    (((code_value << state.shift) as i32) + state.origin[axis]) as f32 * scale
}

/// ボックス版仮想機械の本体。
/// 終端に到達するか、テストで外れるか、不明でない限りコードを読み進める。
pub fn run_box_vm(
    state_in: &MoppState,
    code_in: &[u8],
    start: usize,
    box_: &mut MoppBox,
    scale: f32,
    output: &mut Vec<u32>,
    world: &mut impl MoppBoxWorld,
) {
    let mut state = *state_in;
    let mut local = *state_in;
    let mut use_local = false;
    let code = code_in;
    let mut pc = start;
    loop {
        let opcode = code[pc];
        match opcode {
            0 => return,
            0x13..=0x1c => {
                let second_offset = code[pc + 3] as usize;
                let mut other = *box_;
                pc += 4;
                run_box_vm(&state, code, pc, &mut other, scale, output, world);
                pc += second_offset;
            }
            0x10..=0x12 | 0x20..=0x22 | 0x23..=0x25 => {
                let axis = match opcode {
                    0x10..=0x12 => (opcode - 0x10) as usize,
                    0x20..=0x22 => (opcode - 0x20) as usize,
                    _ => (opcode - 0x23) as usize,
                };
                let mut other = *box_;
                let (mut first_offset, mut second_offset): (usize, usize);
                if opcode <= 0x12 {
                    first_offset = code[pc + 2] as usize;
                    box_.high[axis] = scaled(code[pc + 1] as u32, &state, axis, scale);
                    other.low[axis] = scaled(first_offset as u32, &state, axis, scale);
                    first_offset = 0;
                    second_offset = code[pc + 3] as usize;
                    pc += 4;
                } else if opcode <= 0x22 {
                    second_offset = code[pc + 1] as usize + 1;
                    other.low[axis] = scaled(code[pc + 1] as u32, &state, axis, scale);
                    box_.high[axis] = scaled(second_offset as u32, &state, axis, scale);
                    first_offset = 0;
                    second_offset = code[pc + 2] as usize;
                    pc += 3;
                } else {
                    first_offset = code[pc + 2] as usize;
                    box_.high[axis] = scaled(code[pc + 1] as u32, &state, axis, scale);
                    other.low[axis] = scaled(first_offset as u32, &state, axis, scale);
                    first_offset = ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize;
                    second_offset = ((code[pc + 5] as usize) << 8) + code[pc + 6] as usize;
                    pc += 7;
                }
                // split: 左右それぞれの後続カット列をボックスへ読み込む。
                loop {
                    let op = code[pc + first_offset];
                    if !(0x26..=0x2b).contains(&op) {
                        break;
                    }
                    if op >= 0x29 {
                        let t = (op - 0x29) as usize;
                        box_.low[t] = read24(code, pc + first_offset + 1) as f32 * scale;
                        box_.high[t] = read24(code, pc + first_offset + 4) as f32 * scale;
                        first_offset += 7;
                    } else {
                        let t = (op - 0x26) as usize;
                        box_.low[t] = scaled(code[pc + first_offset + 1] as u32, &state, t, scale);
                        box_.high[t] = scaled(code[pc + first_offset + 2] as u32, &state, t, scale);
                        first_offset += 3;
                    }
                }
                loop {
                    let op = code[pc + second_offset];
                    if !(0x26..=0x2b).contains(&op) {
                        break;
                    }
                    if op >= 0x29 {
                        let t = (op - 0x29) as usize;
                        other.low[t] = read24(code, pc + second_offset + 1) as f32 * scale;
                        other.high[t] = read24(code, pc + second_offset + 4) as f32 * scale;
                        second_offset += 7;
                    } else {
                        let t = (op - 0x26) as usize;
                        other.low[t] = scaled(code[pc + second_offset + 1] as u32, &state, t, scale);
                        other.high[t] =
                            scaled(code[pc + second_offset + 2] as u32, &state, t, scale);
                        second_offset += 3;
                    }
                }
                let second_result = world.test(&other, &state, &code[pc + second_offset..]);
                let first_result = world.test(box_, &state, &code[pc + first_offset..]);
                if second_result != 2 {
                    if first_result != 2 {
                        return;
                    }
                    pc += first_offset;
                } else if first_result != 2 {
                    *box_ = other;
                    pc += second_offset;
                } else {
                    run_box_vm(&state, code, pc + second_offset, &mut other, scale, output, world);
                    pc += first_offset;
                }
            }
            0x26..=0x2b => {
                if opcode >= 0x29 {
                    let t = (opcode - 0x29) as usize;
                    box_.low[t] = read24(code, pc + 1) as f32 * scale;
                    box_.high[t] = read24(code, pc + 4) as f32 * scale;
                    pc += 7;
                } else {
                    let t = (opcode - 0x26) as usize;
                    box_.low[t] = scaled(code[pc + 1] as u32, &state, t, scale);
                    box_.high[t] = scaled(code[pc + 2] as u32, &state, t, scale);
                    pc += 3;
                }
                // clip: 後続がカット列ならテストせず読み進める。
                if (0x26..=0x2b).contains(&code[pc]) {
                    continue;
                }
                let result = world.test(box_, &state, &code[pc..]);
                if result != 2 {
                    return;
                }
            }
            5 => {
                pc += code[pc + 1] as usize + 2;
            }
            6 => {
                pc += ((code[pc + 1] as usize) << 8) + code[pc + 2] as usize + 3;
            }
            7 => {
                pc += ((((code[pc + 1] as usize) << 8) + code[pc + 2] as usize) << 8)
                    + code[pc + 3] as usize
                    + 4;
            }
            1..=4 => {
                local.origin[0] = ((code[pc + 1] as u32) << state.shift) as i32 + state.origin[0];
                local.origin[1] = ((code[pc + 2] as u32) << state.shift) as i32 + state.origin[1];
                local.origin[2] = ((code[pc + 3] as u32) << state.shift) as i32 + state.origin[2];
                local.shift = state.shift - opcode as u32;
                local.properties[0] = state.properties[0];
                local.terminal_base = state.terminal_base;
                state = local;
                use_local = true;
                pc += 4;
            }
            9 | 10 | 11 => {
                let value: u32 = match opcode {
                    9 => code[pc + 1] as u32,
                    10 => ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                    _ => {
                        ((((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8
                            | code[pc + 3] as u32)
                            << 8
                            | code[pc + 4] as u32
                    }
                };
                if !use_local {
                    local = state;
                    use_local = true;
                }
                if opcode == 11 {
                    local.terminal_base = value;
                } else {
                    local.terminal_base += value;
                }
                state = local;
                pc += match opcode {
                    9 => 2,
                    10 => 3,
                    _ => 5,
                };
            }
            0x60..=0x6b => {
                let (index, value, len): (usize, u32, usize) = match opcode {
                    0x60..=0x63 => ((opcode - 0x60) as usize, code[pc + 1] as u32, 2),
                    0x64..=0x67 => (
                        (opcode - 0x64) as usize,
                        ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                        3,
                    ),
                    _ => (
                        (opcode - 0x68) as usize,
                        ((((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8
                            | code[pc + 3] as u32)
                            << 8
                            | code[pc + 4] as u32,
                        5,
                    ),
                };
                local.properties[index] = value;
                pc += len;
                // property: プロパティ0だけを現在の状態へ写す。
                let property_value = local.properties[0];
                if !use_local {
                    local = state;
                    use_local = true;
                }
                local.properties[0] = property_value;
                state = local;
            }
            0x50..=0x53 | 0x30..=0x4f => {
                let mut terminal_id: u32 = match opcode {
                    0x50 => code[pc + 1] as u32,
                    0x51 => ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                    0x52 => {
                        (((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8
                            | code[pc + 3] as u32
                    }
                    0x53 => {
                        ((((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8
                            | code[pc + 3] as u32)
                            << 8
                            | code[pc + 4] as u32
                    }
                    _ => (opcode - 0x30) as u32,
                };
                terminal_id += state.terminal_base;
                output.push(terminal_id);
                return;
            }
            _ => {
                world.unknown_command(301);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct AlwaysHit;
    impl MoppBoxWorld for AlwaysHit {
        fn test(&mut self, _b: &MoppBox, _s: &MoppState, _c: &[u8]) -> u32 {
            2
        }
        fn unknown_command(&mut self, _l: u32) {}
    }

    #[test]
    fn terminal_with_base_offset() {
        let state = MoppState {
            terminal_base: 40,
            ..Default::default()
        };
        let mut box_ = MoppBox::default();
        let mut out = Vec::new();
        // 0x09 で基底 +5、0x51 で終端 0x0102。
        run_box_vm(&state, &[9, 5, 0x51, 1, 2], 0, &mut box_, 1.0, &mut out, &mut AlwaysHit);
        assert_eq!(out, vec![45 + 0x102]);
    }

    #[test]
    fn cut_scales_box() {
        let state = MoppState::default();
        let mut box_ = MoppBox::default();
        let mut out = Vec::new();
        // 0x26 カット（軸0: 3..9、尺度2）→ 終端 0x30。
        run_box_vm(&state, &[0x26, 3, 9, 0x30], 0, &mut box_, 2.0, &mut out, &mut AlwaysHit);
        assert_eq!(box_.low[0], 6.0);
        assert_eq!(box_.high[0], 18.0);
        assert_eq!(out, vec![0]);
    }
}
