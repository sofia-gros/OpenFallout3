//! B075 下書き: MOPP バイトコード仮想機械 (OBB 問い合わせ入口と
//! ロングレイ解釈系) と、その呼び出し側のキャスト準備。
//!
//! 命令コードの数値は原典の命令表どおり。解釈系は命令の読み進め・
//! 分岐・スケール・プロパティ・終端登録までを着地させ、分割面での
//! 子呼び出しの詳細 (早期終了ヒット処理など) はシームに残す。
//! 検証は後段フェーズで行う。

use crate::b075_gsk::Vec4;

pub use crate::b075_mopp_b::op;

/// 整数側クエリ (座標変換と終端オフセット、プロパティ群)。
#[derive(Clone, Debug)]
pub struct MoppQueryInt {
    /// 変換オフセット。
    pub to_b_offset: Vec4,
    /// シフト量。
    pub shift: i32,
    /// 変換スケール。
    pub to_b_scale: f32,
    /// プリミティブオフセット。
    pub primitive_offset: u32,
    /// プロパティ群 (最大 4)。
    pub properties: [u32; 4],
}

impl Default for MoppQueryInt {
    fn default() -> Self {
        Self {
            to_b_offset: Vec4::default(),
            shift: 0,
            to_b_scale: 1.0,
            primitive_offset: 0,
            properties: [0; 4],
        }
    }
}

/// 浮動小数点側クエリ (レイの両端)。
#[derive(Clone, Copy, Debug, Default)]
pub struct MoppQueryFloat {
    /// レイ端点 0。
    pub ray_end0: Vec4,
    /// レイ端点 1。
    pub ray_end1: Vec4,
}

/// 解釈系の外部シーム。
pub trait MoppSeams {
    /// 終端ヒットの登録 (キー再配置済みの値とプロパティ)。
    fn add_hit(&mut self, key: u32, properties: &[u32; 4]);
    /// 色処理の初期化 (初回だけ呼ばれる)。
    fn process_flying_colors(&mut self, n: i32) -> bool;
    /// 分割の子側処理 (左部分レイでの再帰相当)。早期終了した場合は true。
    fn run_split_child(&mut self, query: &MoppQueryInt, pc: usize, fquery: &MoppQueryFloat, chunk_id: i32) -> bool;
    /// 早期終了ヒット率 (1.0 未満で早期終了状態)。
    fn early_out_fraction(&self) -> f32;
}

/// 24 ビット値の読み取り (上位バイト先行)。
fn read24(pc: &[u8]) -> u32 {
    ((pc[0] as u32) << 16) + ((pc[1] as u32) << 8) + pc[2] as u32
}

/// 分割比較の共通部: 両端位置と区間 [lo, hi] から、丸ごと外側なら
/// 進む先 (左オフセット / 右継続) を決め、跨ぐ場合は補間して子を呼ぶ。
/// 戻り値: 次の PC (None は関数終了)。
#[allow(clippy::too_many_arguments)]
fn do_compare<S: MoppSeams>(
    seams: &mut S,
    query: &MoppQueryInt,
    fquery: &mut MoppQueryFloat,
    chunk_id: i32,
    pc_after: usize,
    offset_lb: usize,
    offset_rb: usize,
    position_l: f32,
    position_h: f32,
    offset_l: f32,
    offset_h: f32,
    tdir: i32,
    ray_from: &Vec4,
    ray_to: &Vec4,
    code_offset: &Vec4,
) -> Option<usize> {
    if position_h < offset_l && position_l < offset_l {
        return Some(pc_after + offset_lb);
    }
    let pc = pc_after + offset_rb;
    if position_l > offset_h && position_h > offset_h {
        return Some(pc);
    }
    let la = position_l - offset_h;
    let ha = position_l - offset_l;
    let lb = position_h - offset_h;
    let hb = position_h - offset_l;
    let mut left = *fquery;
    if la < lb {
        if la * lb < 0.0 {
            let ratio = la / (la - lb);
            left.ray_end1 = Vec4::interpolate4(&left.ray_end0, &left.ray_end1, ratio);
        }
        seams.run_split_child(query, pc - offset_rb + offset_lb, &left, chunk_id);
        if ha * hb < 0.0 {
            let ratio = ha / (ha - hb);
            fquery.ray_end0 = Vec4::interpolate4(&fquery.ray_end0, &fquery.ray_end1, ratio);
        }
        let fraction = seams.early_out_fraction();
        if fraction < 1.0 {
            let hitpoint = Vec4::interpolate4(ray_from, ray_to, fraction);
            fquery.ray_end1 = hitpoint
                .sub4(code_offset)
                .mul4(query.to_b_scale)
                .sub4(&query.to_b_offset);
            if tdir < 3
                && [fquery.ray_end1.x, fquery.ray_end1.y, fquery.ray_end1.z][tdir as usize]
                    < offset_l
            {
                return None;
            }
        }
        Some(pc)
    } else {
        if ha * hb < 0.0 {
            let ratio = ha / (ha - hb);
            left.ray_end1 = Vec4::interpolate4(&left.ray_end0, &left.ray_end1, ratio);
        }
        seams.run_split_child(query, pc, &left, chunk_id);
        if la * lb < 0.0 {
            let ratio = la / (la - lb);
            fquery.ray_end0 = Vec4::interpolate4(&fquery.ray_end0, &fquery.ray_end1, ratio);
        }
        let fraction = seams.early_out_fraction();
        if fraction < 1.0 {
            let hitpoint = Vec4::interpolate4(ray_from, ray_to, fraction);
            fquery.ray_end1 = hitpoint
                .sub4(code_offset)
                .mul4(query.to_b_scale)
                .sub4(&query.to_b_offset);
            if tdir < 3
                && [fquery.ray_end1.x, fquery.ray_end1.y, fquery.ray_end1.z][tdir as usize]
                    > offset_h
            {
                return None;
            }
        }
        Some(pc - offset_rb + offset_lb)
    }
}

/// 二重切断の共通部: 区間外なら終了、内側なら両端を区間で切り取る。
/// 戻り値 false は関数終了。
fn do_cut(fquery: &mut MoppQueryFloat, tdir: usize, offset_l: f32, offset_h: f32) -> bool {
    let position_l = fquery.ray_end0.get(tdir);
    let position_h = fquery.ray_end1.get(tdir);
    let sign: usize;
    if position_l < position_h {
        if position_h < offset_l || position_l > offset_h {
            return false;
        }
        sign = 0;
    } else {
        if position_l < offset_l || position_h > offset_h {
            return false;
        }
        sign = 1;
    }
    let ray_start = fquery.ray_end0;
    let ray_end = fquery.ray_end1;
    let r0 = position_l - offset_h;
    let r1 = position_h - offset_h;
    if r0 * r1 < 0.0 {
        let ratio = r0 / (r0 - r1);
        let cut = Vec4::interpolate4(&ray_start, &ray_end, ratio);
        if sign == 0 {
            fquery.ray_end1 = cut;
        } else {
            fquery.ray_end0 = cut;
        }
    }
    let l0 = position_l - offset_l;
    let l1 = position_h - offset_l;
    if l0 * l1 < 0.0 {
        let ratio = l0 / (l0 - l1);
        let cut = Vec4::interpolate4(&ray_start, &ray_end, ratio);
        if sign == 0 {
            fquery.ray_end0 = cut;
        } else {
            fquery.ray_end1 = cut;
        }
    }
    true
}

/// ロングレイ仮想機械の実行。
/// 命令を読み、分割・切断・ジャンプ・スケール・終端・プロパティを
/// 処理し、復帰命令か区間外で終わる。再配置マスクは呼び出し側が
/// コード先頭バイトから決めて渡す。
#[allow(clippy::too_many_arguments)]
pub fn run_long_ray_vm<S: MoppSeams>(
    seams: &mut S,
    code: &[u8],
    query_in: &MoppQueryInt,
    fquery_in: &MoppQueryFloat,
    start_pc: usize,
    chunk_id_in: i32,
    reindexing_mask: u32,
    ito_f_scale: f32,
    ray_from: &Vec4,
    ray_to: &Vec4,
    code_offset: &Vec4,
    flying_colors_done: &mut bool,
) {
    if !*flying_colors_done {
        *flying_colors_done = seams.process_flying_colors(4);
        if !*flying_colors_done {
            return;
        }
    }
    let query_owned = query_in.clone();
    let mut scaled_query: Option<MoppQueryInt> = None;
    let mut fquery = *fquery_in;
    let mut pc = start_pc;
    let mut chunk_id = chunk_id_in;
    loop {
        let command = code[pc];
        let mut tdir: i32 = 999;
        match command {
            op::SPLIT_YZ..=op::SPLIT_XMYMZ if command >= op::SPLIT_YZ => {
                // 2 軸和・3 軸和の分割: 係数 2 (2軸) / 3 (3軸)、負軸は -255 / -510 のずらし。
                // 軸組は (x,y,z の符号) で表す。0 は不使用。
                let signs: [(f32, f32, f32); 10] = [
                    (0.0, 1.0, 1.0), (0.0, 1.0, -1.0), (1.0, 0.0, 1.0), (1.0, 0.0, -1.0),
                    (1.0, 1.0, 0.0), (1.0, -1.0, 0.0), (1.0, 1.0, 1.0), (1.0, 1.0, -1.0),
                    (1.0, -1.0, 1.0), (1.0, -1.0, -1.0),
                ];
                let idx = (command - op::SPLIT_YZ) as usize;
                let (factor, shift) = if idx < 6 {
                    (2.0, if idx % 2 == 1 { -255.0 } else { 0.0 })
                } else if idx == 9 {
                    (3.0, -510.0)
                } else {
                    (3.0, if idx == 6 { 0.0 } else { -255.0 })
                };
                let sg = signs[idx];
                let axes = [(0usize, sg.0), (1usize, sg.1), (2usize, sg.2)];
                let offset_h = code[pc + 1] as f32 * factor + shift;
                let offset_l = code[pc + 2] as f32 * factor + shift;
                let position_l: f32 = axes.iter().map(|(a, s)| fquery.ray_end0.get(*a) * s).sum();
                let position_h: f32 = axes.iter().map(|(a, s)| fquery.ray_end1.get(*a) * s).sum();
                let q = scaled_query.as_ref().unwrap_or(&query_owned);
                match do_compare(seams, q, &mut fquery, chunk_id, pc + 4, 0, code[pc + 3] as usize, position_l, position_h, offset_l, offset_h, tdir, ray_from, ray_to, code_offset) {
                    Some(next) => pc = next,
                    None => return,
                }
            }
            op::SINGLE_SPLIT_X..=0x25 => {
                let is_single = command < op::SPLIT_JUMP_X;
                tdir = (command - if is_single { op::SINGLE_SPLIT_X } else { op::SPLIT_JUMP_X }) as i32;
                let (offset_l, offset_h, offset_lb, offset_rb, next_pc);
                if is_single {
                    offset_l = code[pc + 1] as f32;
                    offset_h = offset_l + 1.0;
                    next_pc = pc + 3;
                    offset_lb = 0;
                    offset_rb = code[pc + 2] as usize;
                } else {
                    offset_h = code[pc + 1] as f32;
                    offset_l = code[pc + 2] as f32;
                    offset_lb = ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize;
                    next_pc = pc + 7;
                    offset_rb = ((code[pc + 5] as usize) << 8) + code[pc + 6] as usize;
                }
                let position_l = fquery.ray_end0.get(tdir as usize);
                let position_h = fquery.ray_end1.get(tdir as usize);
                let q = scaled_query.as_ref().unwrap_or(&query_owned);
                match do_compare(seams, q, &mut fquery, chunk_id, next_pc, offset_lb, offset_rb, position_l, position_h, offset_l, offset_h, tdir, ray_from, ray_to, code_offset) {
                    Some(next) => pc = next,
                    None => return,
                }
            }
            op::SPLIT_X..=0x12 => {
                tdir = (command - op::SPLIT_X) as i32;
                let offset_h = code[pc + 1] as f32;
                let offset_l = code[pc + 2] as f32;
                let position_l = fquery.ray_end0.get(tdir as usize);
                let position_h = fquery.ray_end1.get(tdir as usize);
                let q = scaled_query.as_ref().unwrap_or(&query_owned);
                match do_compare(seams, q, &mut fquery, chunk_id, pc + 4, 0, code[pc + 3] as usize, position_l, position_h, offset_l, offset_h, tdir, ray_from, ray_to, code_offset) {
                    Some(next) => pc = next,
                    None => return,
                }
            }
            op::DOUBLE_CUT24_X..=0x2B => {
                tdir = (command - op::DOUBLE_CUT24_X) as i32;
                let q = scaled_query.as_ref().unwrap_or(&query_owned);
                let mut offset_l = read24(&code[pc + 1..]) as f32 * ito_f_scale;
                let mut offset_h = read24(&code[pc + 4..]) as f32 * ito_f_scale;
                offset_l *= q.to_b_scale;
                offset_h *= q.to_b_scale;
                offset_l -= q.to_b_offset.get(tdir as usize);
                offset_h -= q.to_b_offset.get(tdir as usize);
                pc += 7;
                if !do_cut(&mut fquery, tdir as usize, offset_l, offset_h) {
                    return;
                }
            }
            op::DOUBLE_CUT_X..=0x28 => {
                tdir = (command - op::DOUBLE_CUT_X) as i32;
                let offset_l = code[pc + 1] as f32;
                let offset_h = code[pc + 2] as f32;
                pc += 3;
                if !do_cut(&mut fquery, tdir as usize, offset_l, offset_h) {
                    return;
                }
            }
            op::JUMP8 => {
                let offset = code[pc + 1] as usize;
                pc += 2 + offset;
            }
            op::JUMP16 => {
                let offset = ((code[pc + 1] as usize) << 8) + code[pc + 2] as usize;
                pc += 3 + offset;
            }
            op::JUMP24 => {
                let offset = ((code[pc + 1] as usize) << 16)
                    + ((code[pc + 2] as usize) << 8)
                    + code[pc + 3] as usize;
                pc += 4 + offset;
            }
            op::JUMP_CHUNK => {
                chunk_id = ((code[pc + 1] as i32) << 8) | code[pc + 2] as i32;
                pc = chunk_id as usize * 512;
            }
            op::DATA_OFFSET => {
                pc += 5;
            }
            1..=4 => {
                let shift = command as i32;
                let extra = Vec4::new(code[pc + 1] as f32, code[pc + 2] as f32, code[pc + 3] as f32, 0.0);
                let f = (1 << shift) as f32;
                fquery.ray_end0 = fquery.ray_end0.sub4(&extra).mul4(f);
                fquery.ray_end1 = fquery.ray_end1.sub4(&extra).mul4(f);
                let base = scaled_query.take().unwrap_or_else(|| query_owned.clone());
                let mut sq = base;
                sq.to_b_offset = sq.to_b_offset.add4(&extra).mul4(f);
                sq.shift += shift;
                sq.to_b_scale *= f;
                scaled_query = Some(sq);
                pc += 4;
            }
            op::RETURN => return,
            op::TERM8 | op::TERM16 | op::TERM24 | op::TERM32 => {
                let offset = match command {
                    op::TERM8 => code[pc + 1] as u32,
                    op::TERM16 => ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                    op::TERM24 => {
                        ((code[pc + 1] as u32) << 16)
                            + ((code[pc + 2] as u32) << 8)
                            + code[pc + 3] as u32
                    }
                    _ => {
                        ((code[pc + 1] as u32) << 24)
                            + ((code[pc + 2] as u32) << 16)
                            + ((code[pc + 3] as u32) << 8)
                            + code[pc + 4] as u32
                    }
                };
                let q = scaled_query.as_ref().unwrap_or(&query_owned);
                let key = (((chunk_id << 8) as u32) & reindexing_mask) | (offset + q.primitive_offset);
                let props = q.properties;
                seams.add_hit(key, &props);
                return;
            }
            op::TERM4_0..=0x4F => {
                let offset = (command - op::TERM4_0) as u32;
                let q = scaled_query.as_ref().unwrap_or(&query_owned);
                let key = (((chunk_id << 8) as u32) & reindexing_mask) | (offset + q.primitive_offset);
                let props = q.properties;
                seams.add_hit(key, &props);
                return;
            }
            op::TERM_REOFFSET8 | op::TERM_REOFFSET16 | op::TERM_REOFFSET32 => {
                let (offset, len) = match command {
                    op::TERM_REOFFSET8 => (code[pc + 1] as u32, 2),
                    op::TERM_REOFFSET16 => {
                        (((code[pc + 1] as u32) << 8) + code[pc + 2] as u32, 3)
                    }
                    _ => (
                        ((code[pc + 1] as u32) << 24)
                            + ((code[pc + 2] as u32) << 16)
                            + ((code[pc + 3] as u32) << 8)
                            + code[pc + 4] as u32,
                        5,
                    ),
                };
                let mut sq = scaled_query.take().unwrap_or_else(|| query_owned.clone());
                if command == op::TERM_REOFFSET32 {
                    sq.primitive_offset = offset;
                } else {
                    sq.primitive_offset += offset;
                }
                scaled_query = Some(sq);
                pc += len;
            }
            op::PROPERTY8_0..=0x63 => {
                let property = (command - op::PROPERTY8_0) as usize;
                let value = code[pc + 1] as u32;
                let mut sq = scaled_query.take().unwrap_or_else(|| query_owned.clone());
                sq.properties[property] = value;
                scaled_query = Some(sq);
                pc += 2;
            }
            op::PROPERTY16_0..=0x67 => {
                let property = (command - op::PROPERTY16_0) as usize;
                let value = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                let mut sq = scaled_query.take().unwrap_or_else(|| query_owned.clone());
                sq.properties[property] = value;
                scaled_query = Some(sq);
                pc += 3;
            }
            op::PROPERTY32_0..=0x6B => {
                let property = (command - op::PROPERTY32_0) as usize;
                let value = ((code[pc + 1] as u32) << 24)
                    + ((code[pc + 2] as u32) << 16)
                    + ((code[pc + 3] as u32) << 8)
                    + code[pc + 4] as u32;
                let mut sq = scaled_query.take().unwrap_or_else(|| query_owned.clone());
                sq.properties[property] = value;
                scaled_query = Some(sq);
                pc += 5;
            }
            _ => return,
        }
    }
}

