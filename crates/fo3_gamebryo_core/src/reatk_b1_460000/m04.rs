//! m04: 0x0047ce10, 0x0046c070, 0x0046c5e0, 0x00472200, 0x00477f60,
//! 0x0047b180, 0x00465160, 0x00470480, 0x004766a0, 0x00471550 の下書き。
use std::fmt::Write as _;

/// 有効化 seam を持つオブジェクト（0x0047ce10 用）。
pub trait EnableObject {
    /// 有効化 seam。
    fn set_enabled(&mut self, enabled: bool);
}

/// 連結節点（0x0047ce10 用）。
pub struct EnableNode {
    /// 保持オブジェクト。
    pub object: Option<Box<dyn EnableObject>>,
    /// 次節点の添字。
    pub next: Option<usize>,
}

/// 0x0047ce10: 節点とそのオブジェクトがある間、先に次節点へ進んでから
/// オブジェクトを有効化(true)し破棄する。
pub fn enable_and_delete_all(nodes: &mut [EnableNode], head: Option<usize>) {
    let mut current = head;
    while let Some(idx) = current {
        if nodes[idx].object.is_none() {
            break;
        }
        let mut object = nodes[idx].object.take();
        current = nodes[idx].next;
        if let Some(obj) = &mut object {
            obj.set_enabled(true);
        }
        drop(object);
    }
}

/// 0x0046c070: 2つのグローバル seam 変数を 0 に戻してから、2つの seam を順に呼ぶ。
pub fn reset_and_run(
    global_a: &mut i32,
    global_b: &mut i32,
    first: &mut dyn FnMut(),
    second: &mut dyn FnMut(),
) {
    *global_a = 0;
    *global_b = 0;
    first();
    second();
}

/// 3成分ベクトル（0x0046c5e0 用）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Vec3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

/// 0x0046c5e0: 基底初期化 seam を呼び、vtable トークン seam の値を設定し、
/// 2つのベクトルをコピーする構築。
pub struct VecPairObject {
    /// vtable トークン（未同定アドレスの named seam）。
    pub vtable: usize,
    /// 1つ目のベクトル。
    pub first: Vec3,
    /// 2つ目のベクトル。
    pub second: Vec3,
}

impl VecPairObject {
    /// 原典の構築順: 基底初期化、vtable 設定、first コピー、second コピー。
    pub fn new(
        first: &Vec3,
        second: &Vec3,
        base_init: &mut dyn FnMut(),
        vtable_token: &mut dyn FnMut() -> usize,
    ) -> Self {
        base_init();
        let vtable = vtable_token();
        Self { vtable, first: *first, second: *second }
    }
}

/// テーブル要素（0x00472200 用）。
#[derive(Default, Clone, Copy)]
pub struct Entry4 {
    /// フィールド群。
    pub fields: [i32; 4],
}

/// 0x00472200: 16要素のテーブルから index 番目の要素を seam へ渡す。
/// 原典は index の範囲検査をしない（範囲外は未定義動作・記録のみ）。
pub fn apply_entry(entries: &mut [Entry4; 16], index: usize, seam: &mut dyn FnMut(&mut Entry4)) {
    seam(&mut entries[index]);
}

/// 0x00477f60: 差ベクトル (a-b) を組み立て、判定 seam へ渡した結果を返す。
pub fn sphere_test(a: &Vec3, b: &Vec3, r: f32, seam: &mut dyn FnMut(&Vec3, f32) -> i32) -> i32 {
    let d = Vec3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z };
    seam(&d, r)
}

/// 0x0047b180: 3つの float のビットパターンを符号なし整数フィールドへ格納する。
pub struct BitFields {
    /// x のビット。
    pub x: u32,
    /// y のビット。
    pub y: u32,
    /// z のビット。
    pub z: u32,
}

impl BitFields {
    /// 原典は volatile な局所コピーを経由するが、ビット値は同一。
    pub fn set(&mut self, a: f32, b: f32, c: f32) {
        self.x = a.to_bits();
        self.y = b.to_bits();
        self.z = c.to_bits();
    }
}

/// 0x00465160: 基底初期化 seam、vtable トークン seam の後に
/// value1c=0、value20=-1、flags18=0x4180 を代入する構築。
pub struct FlaggedObject {
    /// vtable トークン（named seam）。
    pub vtable: usize,
    /// フラグ。
    pub flags18: u16,
    /// value1c。
    pub value1c: i32,
    /// value20。
    pub value20: i32,
}

impl FlaggedObject {
    /// 原典の構築順どおりに初期化する。
    pub fn new(base_init: &mut dyn FnMut(), vtable_token: &mut dyn FnMut() -> usize) -> Self {
        base_init();
        let vtable = vtable_token();
        Self { vtable, flags18: 0x4180, value1c: 0, value20: -1 }
    }
}

/// 呼び出し対象 seam（0x00470480 用）。
pub trait TripleTarget {
    /// 3引数呼び出し seam。
    fn call3(&mut self, a: i32, b: i32, c: i32);
}

/// 対象と値のペア（0x00470480 用）。
pub struct TargetPair {
    /// 対象（無ければ None）。
    pub target: Option<Box<dyn TripleTarget>>,
    /// 保持値。
    pub value: i32,
}

/// 0x00470480: 対象があれば (a, b, pair.value) で呼ぶ。
pub fn call_pair_target(a: i32, b: i32, pair: &mut TargetPair) {
    if let Some(target) = &mut pair.target {
        target.call3(a, b, pair.value);
    }
}

/// 0x004766a0: ユーザ名 seam が成功したら、引数を出力 seam へ流し、
/// "Computer Name: <name>" を組み立てて出力 seam へ流す。
pub fn report_user_name(
    arg: &str,
    get_user_name: &mut dyn FnMut(&mut [u8; 260], &mut u32) -> bool,
    name_buffer: &mut [u8; 260],
    print: &mut dyn FnMut(&str),
) {
    let mut size: u32 = 260;
    if get_user_name(name_buffer, &mut size) {
        print(arg);
        let nul = name_buffer.iter().position(|&b| b == 0).unwrap_or(260);
        let name = String::from_utf8_lossy(&name_buffer[..nul]).into_owned();
        let mut text = String::new();
        let _ = write!(text, "Computer Name: {name}");
        print(&text);
    }
}

/// 0x00471550: 初期化 seam へ 0x101 を渡し、3フィールドへ同じ値を代入する。
pub struct TripleFloat {
    /// フィールド1。
    pub f10: f32,
    /// フィールド2。
    pub f14: f32,
    /// フィールド3。
    pub f18: f32,
}

impl TripleFloat {
    /// 原典の順序どおりに初期化 seam の後で代入する。
    pub fn apply(&mut self, value: f32, init: &mut dyn FnMut(i32)) {
        init(0x101);
        self.f10 = value;
        self.f14 = value;
        self.f18 = value;
    }
}
