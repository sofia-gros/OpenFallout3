//! MOPP バイトコード仮想機械（全プリミティブ走査版）の下書き。
//!
//! コード列を走査して終端プリミティブを収集する。状態の局所コピー規則と
//! プロパティ書き込みの規則、コマンドごとの読み進め量はトレースどおり。
//! エラー通知は名前つきシームで表す。出力列の容量拡張は Vec の push に委ねる。

/// 走査状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FindAllState {
    /// プリミティブオフセット。
    pub primitive_offset: u32,
    /// プロパティ列（最大4件）。
    pub properties: [u32; 4],
}

/// エラー通知シーム。
pub trait FindAllWorld {
    /// 不明コマンドのエラー通知（行番号つき）。
    fn unknown_command(&mut self, line: u32);
}

/// 全走査の本体。終端に到達したら収集して終わる（トレース末尾の append が
/// 関数の終端にあたる）。コマンド 0 で即座に終わる。
pub fn run_find_all(
    state_in: &FindAllState,
    code: &[u8],
    output: &mut Vec<u32>,
    world: &mut impl FindAllWorld,
) {
    let mut state = *state_in;
    let mut local = *state_in;
    let mut use_local = false;
    let mut pc: usize = 0;
    loop {
        let command = code[pc];
        match command {
            0 => return,
            1..=4 | 0x10..=0x1c => {
                pc += 4;
            }
            0x23..=0x25 => {
                pc += ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize + 7;
            }
            0x29..=0x2b => {
                pc += 7;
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
            9 | 10 | 11 => {
                let offset: u32 = match command {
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
                if command == 11 {
                    local.primitive_offset = offset;
                } else {
                    local.primitive_offset += offset;
                }
                state = local;
                pc += match command {
                    9 => 2,
                    10 => 3,
                    _ => 5,
                };
            }
            0x20..=0x22 | 0x26..=0x28 => {
                pc += 3;
            }
            0x60..=0x6b => {
                let (index, value, len): (usize, u32, usize) = match command {
                    0x60..=0x63 => ((command - 0x60) as usize, code[pc + 1] as u32, 2),
                    0x64..=0x67 => (
                        (command - 0x64) as usize,
                        ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                        3,
                    ),
                    _ => (
                        (command - 0x68) as usize,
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
                let mut primitive: u32 = match command {
                    0x50 => code[pc + 1] as u32,
                    0x51 => ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                    0x52 => {
                        (((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8
                            | code[pc + 3] as u32
                    }
                    0x53 => {
                        ((code[pc + 1] as u32) << 24)
                            + ((code[pc + 2] as u32) << 16)
                            + ((code[pc + 3] as u32) << 8)
                            + code[pc + 4] as u32
                    }
                    _ => (command - 0x30) as u32,
                };
                primitive += state.primitive_offset;
                output.push(primitive);
                return;
            }
            _ => {
                world.unknown_command(305);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Silent;
    impl FindAllWorld for Silent {
        fn unknown_command(&mut self, _l: u32) {}
    }

    #[test]
    fn skips_and_collects() {
        let state = FindAllState::default();
        let mut out = Vec::new();
        // 0x10 系は4バイト読み飛ばし、0x09 で +3、終端 0x50 で 9 を収集。
        run_find_all(&state, &[0x10, 0, 0, 0, 9, 3, 0x50, 9], &mut out, &mut Silent);
        assert_eq!(out, vec![12]);
    }

    #[test]
    fn small_terminal() {
        let state = FindAllState {
            primitive_offset: 7,
            properties: [0; 4],
        };
        let mut out = Vec::new();
        run_find_all(&state, &[0x33], &mut out, &mut Silent);
        assert_eq!(out, vec![10]);
    }
}
