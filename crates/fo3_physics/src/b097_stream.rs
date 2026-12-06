//! ストリーム書き込み系（コマンド列＋ベクトル列への追記と統計更新）。
use crate::b097_vec4::V4;

/// 参照カウント対象の最小モデル。
#[derive(Clone, Copy, Debug, Default)]
pub struct RefObj {
    pub size: i32,
    pub refs: i32,
}

/// 009e0120 の書き込み先モデル。
#[derive(Default)]
pub struct Writer120 {
    pub commands: Vec<i32>,
    pub shape_vectors: Vec<V4>,
    pub shape_cap_flags: u32,
    pub tracked: Vec<RefObj>,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: i32,
}

/// VA 009e0120: コマンド 0xe と flag を追加し、追跡数から作ったベクトルを形状列へ追加、統計を更新して旧要素数を返す。
/// 容量不足時の拡張はシーム `grow`（要素サイズ 16）。
pub fn f009e0120(w: &mut Writer120, flag: bool, object: RefObj, grow: &mut dyn FnMut(&mut Writer120)) -> i32 {
    w.commands.push(0xe);
    w.commands.push(flag as i32);
    let index = w.shape_vectors.len() as i32;
    let v = V4::new(w.tracked.len() as f32, 0.0, 0.0, 0.0);
    let mut obj = object;
    if obj.size != 0 {
        obj.refs += 1;
    }
    if w.shape_vectors.len() as u32 == (w.shape_cap_flags & 0x3fff_ffff) {
        grow(w);
    }
    w.shape_vectors.push(V4::new(v.x, 0.0, 0.0, 0.0));
    w.tracked.push(obj);
    w.unk04 += 0x40;
    w.unk08 += 1;
    w.unk0c += 3;
    index
}

/// 009e0240 の保持モデル。
#[derive(Default)]
pub struct Holder240 {
    pub ints: Vec<i32>,
    pub vecs: Vec<V4>,
    pub ptrs: Vec<i32>,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: i32,
}

/// VA 009e0240: コマンド 0xf と引数を追加し、ポインタ数由来ベクトルを追加、統計更新して旧ベクトル数を返す。
pub fn f009e0240(h: &mut Holder240, a1: u8, a2: &mut RefObj, a2_id: i32) -> i32 {
    h.ints.push(0xf);
    h.ints.push(a1 as i32);
    let vx = h.ptrs.len() as f32;
    let idx = h.vecs.len() as i32;
    if a2.size != 0 {
        a2.refs += 1;
    }
    h.vecs.push(V4::new(vx, 0.0, 0.0, 0.0));
    h.ptrs.push(a2_id);
    h.unk04 += 0x50;
    h.unk08 += 1;
    h.unk0c += 3;
    idx
}

/// 009e0360 の保持モデル。
#[derive(Default)]
pub struct Storage360 {
    pub commands: Vec<u32>,
    pub points: Vec<V4>,
    pub bytes: i32,
    pub count: i32,
    pub headers: i32,
}

/// VA 009e0360: コマンド 20 と tag を追加し、点を追記、統計更新して旧点数を返す。
pub fn f009e0360(s: &mut Storage360, tag: u8, value: f32) -> i32 {
    s.commands.push(20);
    s.commands.push(tag as u32);
    let index = s.points.len() as i32;
    s.points.push(V4::new(value, 0.0, 0.0, 0.0));
    s.bytes += 48;
    s.count += 1;
    s.headers += 2;
    index
}

/// 009e0500 の保持モデル。
#[derive(Default)]
pub struct Writer500 {
    pub count: i32,
    pub ops: Vec<i32>,
    pub vectors: Vec<V4>,
}

/// VA 009e0500: カウントを先に増やし、命令 0x16 を追加、ベクトル追加前の要素数を返す。
pub fn f009e0500(w: &mut Writer500, value: f32) -> i32 {
    w.count += 1;
    w.ops.push(0x16);
    let result = w.vectors.len() as i32;
    w.vectors.push(V4::new(value, 0.0, 0.0, 0.0));
    result
}

/// 009e0590 の保持モデル。
#[derive(Default)]
pub struct Writer590 {
    pub ops: Vec<i32>,
    pub args: Vec<i32>,
}

/// VA 009e0590: 命令 0x18、引数 a、命令 b の順に積む。
pub fn f009e0590(w: &mut Writer590, a: i32, b: i32) {
    w.ops.push(0x18);
    w.args.push(a);
    w.ops.push(b);
}
