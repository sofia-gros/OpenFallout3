//! MOPP バイトコード仮想機械（浮動小数 AABB 版／平面版／球版）の下書き。
//!
//! 3つの版は中核のディスパッチが共通で、相違はカット判定に使う照会関数と
//! エラー通知先だけであるため、版を引数で切り替える単一のエンジンとして
//! 再現する。衝突照会・ヒット追加・エラー通知は名前つきシームで表し、
//! オフセット計算と分岐順序はトレースどおりに再現する。

/// 整数系の照会パラメータ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AabbQueryInt {
    /// 軸ごとの原点オフセット（x, y, z）。
    pub offset: [i32; 3],
    /// シフト量。
    pub shift: u32,
    /// プリミティブオフセット。
    pub primitive_offset: u32,
    /// プロパティ列（最大4件）。
    pub properties: [u32; 4],
}

/// 浮動小数 AABB（最小・最大の組）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TempAabb {
    /// 最小点。
    pub min: [f32; 3],
    /// 最大点。
    pub max: [f32; 3],
}

/// 仮想機械の版。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AabbVmVariant {
    /// 浮動小数 AABB 版。
    Float,
    /// 平面版（カット判定だけ第2の照会関数を使う）。
    Planes,
    /// 球＋浮動小数 AABB 版。
    Sphere,
}

/// 照会オブジェクト側のシーム。
pub trait MoppQueryObject {
    /// AABB と現在位置に対する衝突照会。真ならヒット。
    fn check_collision(&mut self, aabb: TempAabb, query: &AabbQueryInt, pc: &[u8]) -> bool;
    /// 第2の衝突照会（平面版のカット判定専用）。
    fn check_collision2(&mut self, aabb: TempAabb, query: &AabbQueryInt, pc: &[u8]) -> bool;
    /// 終端ヒットの追加（プリミティブ番号とプロパティ列）。
    fn add_hit(&mut self, primitive: u32, properties: [u32; 4]);
    /// 不明コマンドのエラー通知（版と行番号）。
    fn unknown_command(&mut self, variant: AabbVmVariant, line: u32);
}

/// 3バイト big-endian 読み取り。
fn read24(pc: &[u8], at: usize) -> u32 {
    ((((pc[at] as u32) << 8) + pc[at + 1] as u32) << 8) + pc[at + 2] as u32
}

/// 仮想機械の本体。再帰呼び出しで部分木をたどる。
/// `scale` は整数→浮動小数変換の尺度。
#[allow(unused_assignments)] // オフセット変数はトレースの代入順序を保つため全分岐で初期化する
pub fn run_aabb_vm(
    variant: AabbVmVariant,
    query_in: &AabbQueryInt,
    code: &[u8],
    start_pc: usize,
    initial: TempAabb,
    scale: f32,
    object: &mut impl MoppQueryObject,
) {
    let mut query = *query_in;
    let mut scaled = *query_in;
    let mut use_scaled = false;
    let mut pc = start_pc;
    let mut left = initial;
    loop {
        let command = code[pc];
        let mut offsetl: usize = 0;
        let mut offseth: usize = 0;
        match command {
            0x13..=0x1c => {
                offseth = code[pc + 3] as usize;
                pc += 4;
                let right = left;
                run_aabb_vm(variant, &query, code, pc, right, scale, object);
                pc += offseth;
            }
            0x10..=0x12 | 0x20..=0x22 | 0x23..=0x25 => {
                let tdir = match command {
                    0x10..=0x12 => (command - 0x10) as usize,
                    0x20..=0x22 => (command - 0x20) as usize,
                    _ => (command - 0x23) as usize,
                };
                let mut right = left;
                if command <= 0x12 {
                    offseth = code[pc + 1] as usize;
                    offsetl = code[pc + 2] as usize;
                    left.max[tdir] =
                        (((offseth << query.shift) as i32 + query.offset[tdir]) as f32) * scale;
                    right.min[tdir] =
                        (((offsetl << query.shift) as i32 + query.offset[tdir]) as f32) * scale;
                    offsetl = 0;
                    offseth = code[pc + 3] as usize;
                    pc += 4;
                } else if command <= 0x22 {
                    offsetl = code[pc + 1] as usize;
                    offseth = offsetl + 1;
                    offsetl <<= query.shift;
                    offseth <<= query.shift;
                    offsetl = (offsetl as i32 + query.offset[tdir]) as usize;
                    offseth = (offseth as i32 + query.offset[tdir]) as usize;
                    right.min[tdir] = offsetl as f32 * scale;
                    left.max[tdir] = offseth as f32 * scale;
                    offsetl = 0;
                    offseth = code[pc + 2] as usize;
                    pc += 3;
                } else {
                    offseth = code[pc + 1] as usize;
                    offsetl = code[pc + 2] as usize;
                    left.max[tdir] =
                        (((offseth << query.shift) as i32 + query.offset[tdir]) as f32) * scale;
                    right.min[tdir] =
                        (((offsetl << query.shift) as i32 + query.offset[tdir]) as f32) * scale;
                    offsetl = ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize;
                    offseth = ((code[pc + 5] as usize) << 8) + code[pc + 6] as usize;
                    pc += 7;
                }
                // do_compare: 左右それぞれの後続カット列を読み込む。
                loop {
                    let c = code[pc + offsetl];
                    if !(0x26..=0x2b).contains(&c) {
                        break;
                    }
                    if c >= 0x29 {
                        let t = (c - 0x29) as usize;
                        left.min[t] = read24(code, pc + offsetl + 1) as f32 * scale;
                        left.max[t] = read24(code, pc + offsetl + 4) as f32 * scale;
                        offsetl += 7;
                    } else {
                        let t = (c - 0x26) as usize;
                        left.min[t] = (((code[pc + offsetl + 1] as u32) << query.shift) as i32
                            + query.offset[t])
                            as f32
                            * scale;
                        left.max[t] = (((code[pc + offsetl + 2] as u32) << query.shift) as i32
                            + query.offset[t])
                            as f32
                            * scale;
                        offsetl += 3;
                    }
                }
                loop {
                    let c = code[pc + offseth];
                    if !(0x26..=0x2b).contains(&c) {
                        break;
                    }
                    if c >= 0x29 {
                        let t = (c - 0x29) as usize;
                        right.min[t] = read24(code, pc + offseth + 1) as f32 * scale;
                        right.max[t] = read24(code, pc + offseth + 4) as f32 * scale;
                        offseth += 7;
                    } else {
                        let t = (c - 0x26) as usize;
                        right.min[t] = (((code[pc + offseth + 1] as u32) << query.shift) as i32
                            + query.offset[t])
                            as f32
                            * scale;
                        right.max[t] = (((code[pc + offseth + 2] as u32) << query.shift) as i32
                            + query.offset[t])
                            as f32
                            * scale;
                        offseth += 3;
                    }
                }
                let check_right = object.check_collision(right, &query, &code[pc + offseth..]);
                let check_left = object.check_collision(left, &query, &code[pc + offsetl..]);
                if !check_right {
                    if !check_left {
                        return;
                    }
                    pc += offsetl;
                } else if !check_left {
                    left = right;
                    pc += offseth;
                } else {
                    run_aabb_vm(variant, &query, code, pc + offseth, right, scale, object);
                    pc += offsetl;
                }
            }
            0x26..=0x2b => {
                if command >= 0x29 {
                    let t = (command - 0x29) as usize;
                    left.min[t] = read24(code, pc + 1) as f32 * scale;
                    left.max[t] = read24(code, pc + 4) as f32 * scale;
                    pc += 7;
                } else {
                    let t = (command - 0x26) as usize;
                    left.min[t] = (((code[pc + 1] as u32) << query.shift) as i32
                        + query.offset[t]) as f32
                        * scale;
                    left.max[t] = (((code[pc + 2] as u32) << query.shift) as i32
                        + query.offset[t]) as f32
                        * scale;
                    pc += 3;
                }
                // doCut: 後続がカット列なら判定せず次へ。
                if (0x26..=0x2b).contains(&code[pc]) {
                    continue;
                }
                let hit = if variant == AabbVmVariant::Planes {
                    object.check_collision2(left, &query, &code[pc..])
                } else {
                    object.check_collision(left, &query, &code[pc..])
                };
                if !hit {
                    return;
                }
            }
            0x05 => {
                offsetl = code[pc + 1] as usize;
                pc += 2;
                pc += offsetl;
            }
            0x06 => {
                offseth = code[pc + 1] as usize;
                offsetl = code[pc + 2] as usize;
                pc += 3;
                pc += (offseth << 8) + offsetl;
            }
            0x07 => {
                offseth = code[pc + 1] as usize;
                let offsetm = code[pc + 2] as usize;
                offsetl = code[pc + 3] as usize;
                pc += 4;
                pc += (offseth << 16) + (offsetm << 8) + offsetl;
            }
            0x01..=0x04 => {
                let shift = command as u32;
                scaled.offset[0] = ((code[pc + 1] as u32) << query.shift) as i32 + query.offset[0];
                scaled.offset[1] = ((code[pc + 2] as u32) << query.shift) as i32 + query.offset[1];
                scaled.offset[2] = ((code[pc + 3] as u32) << query.shift) as i32 + query.offset[2];
                scaled.shift = query.shift - shift;
                scaled.properties[0] = query.properties[0];
                scaled.primitive_offset = query.primitive_offset;
                query = scaled;
                use_scaled = true;
                pc += 4;
            }
            0x09 | 0x0a | 0x0b => {
                let offset: u32 = match command {
                    0x09 => code[pc + 1] as u32,
                    0x0a => ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                    _ => {
                        ((code[pc + 1] as u32) << 24)
                            + ((code[pc + 2] as u32) << 16)
                            + ((code[pc + 3] as u32) << 8)
                            + code[pc + 4] as u32
                    }
                };
                if !use_scaled {
                    scaled = query;
                    use_scaled = true;
                }
                if command == 0x0b {
                    scaled.primitive_offset = offset;
                } else {
                    scaled.primitive_offset += offset;
                }
                query = scaled;
                pc += match command {
                    0x09 => 2,
                    0x0a => 3,
                    _ => 5,
                };
            }
            0x00 => return,
            0x50..=0x53 | 0x30..=0x4f => {
                let mut terminal: u32 = match command {
                    0x50 => code[pc + 1] as u32,
                    0x51 => ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                    0x52 => {
                        ((code[pc + 1] as u32) << 16)
                            + ((code[pc + 2] as u32) << 8)
                            + code[pc + 3] as u32
                    }
                    0x53 => {
                        ((code[pc + 1] as u32) << 24)
                            + ((code[pc + 2] as u32) << 16)
                            + ((code[pc + 3] as u32) << 8)
                            + code[pc + 4] as u32
                    }
                    _ => (command - 0x30) as u32,
                };
                terminal += query.primitive_offset;
                object.add_hit(terminal, query.properties);
                return;
            }
            0x60..=0x6b => {
                let (property, value, len): (usize, u32, usize) = match command {
                    0x60..=0x63 => ((command - 0x60) as usize, code[pc + 1] as u32, 2),
                    0x64..=0x67 => (
                        (command - 0x64) as usize,
                        ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                        3,
                    ),
                    _ => (
                        (command - 0x68) as usize,
                        ((code[pc + 1] as u32) << 24)
                            + ((code[pc + 2] as u32) << 16)
                            + ((code[pc + 3] as u32) << 8)
                            + code[pc + 4] as u32,
                        5,
                    ),
                };
                scaled.properties[property] = value;
                pc += len;
                // propertyCopy: プロパティ0だけを現在の照会へ写す。
                let v = scaled.properties[0];
                if !use_scaled {
                    scaled = query;
                    use_scaled = true;
                }
                scaled.properties[0] = v;
                query = scaled;
            }
            _ => {
                object.unknown_command(variant, 0x12d);
            }
        }
    }
}
