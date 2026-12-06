//! ステージングブロック前半の下書き群（ストリーム初期化・ベクトル演算・マスク表・バイト散布など）。

/// ストリーム基底を持つオブジェクトの初期化シーム。
pub trait StreamBaseSeam {
    /// 基底ストリームを構築する。
    fn construct_base(&mut self);
}

/// オフセット 0x5c4 / 0x5c8 に揮発性 int を持つストリームオブジェクトのモデル。
pub struct StreamObjectModel {
    /// 基底構築済みかどうか。
    pub base_constructed: bool,
    /// オフセット 0x5c4 の揮発性 int。
    pub volatile_at_5c4: i32,
    /// オフセット 0x5c8 の揮発性 int。
    pub volatile_at_5c8: i32,
}

impl StreamObjectModel {
    /// 基底を構築し、次に 0x5c8、続いて 0x5c4 の順で 0 を書き込む（部分着地：基底構築はシーム）。
    pub fn construct<S: StreamBaseSeam>(seam: &mut S) -> Self {
        seam.construct_base();
        let mut obj = StreamObjectModel { base_constructed: true, volatile_at_5c4: 99, volatile_at_5c8: 99 };
        let zero = 0i32;
        obj.volatile_at_5c8 = zero;
        obj.volatile_at_5c4 = zero;
        obj
    }
}

/// 3 成分 float ベクトル。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3Fields {
    /// 成分 0（オフセット 0x00）。
    pub m_00: f32,
    /// 成分 1（オフセット 0x04）。
    pub m_04: f32,
    /// 成分 2（オフセット 0x08）。
    pub m_08: f32,
}

impl Vec3Fields {
    /// 他オブジェクトの 3 成分を自分へ加算する。
    pub fn add_other(&mut self, other: &Vec3Fields) {
        self.m_00 = other.m_00 + self.m_00;
        self.m_04 = other.m_04 + self.m_04;
        self.m_08 = other.m_08 + self.m_08;
    }
    /// float 配列の先頭 3 要素を自分から減算する。
    pub fn subtract_array(&mut self, other: &[f32; 3]) {
        self.m_00 -= other[0];
        self.m_04 -= other[1];
        self.m_08 -= other[2];
    }
    /// 3 成分へ倍率を掛ける（その場で書き換える）。
    pub fn scale_in_place(&mut self, scale: f32) {
        self.m_00 = self.m_00 * scale;
        self.m_04 = self.m_04 * scale;
        self.m_08 = self.m_08 * scale;
    }
}

/// 容量ワードと揮発性バイトを持つ初期化対象のモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct CapacityObjectModel {
    /// オフセット 0x00。
    pub m_00: f32,
    /// オフセット 0x04。
    pub m_04: f32,
    /// オフセット 0x08 の揮発性バイト。
    pub m_08: u8,
    /// オフセット 0x0c。
    pub m_0c: f32,
    /// オフセット 0x10。
    pub m_10: f32,
    /// オフセット 0x14（ビットパターンで初期化される）。
    pub m_14: f32,
    /// オフセット 0x20 以降 0x3c までの float 群。
    pub tail: [f32; 8],
}

impl Default for CapacityObjectModel {
    /// トレース順に初期化する：0x14 へ符号ビットのみのビットパターン、0x0c/0x10/0x00/0x04 へ 0、
    /// 揮発性バイト 0x08 へ 2、末尾 float 群へ 0.0。
    fn default() -> Self {
        let mut o = CapacityObjectModel { m_00: 1.0, m_04: 1.0, m_08: 0, m_0c: 1.0, m_10: 1.0, m_14: 1.0, tail: [1.0; 8] };
        o.m_14 = f32::from_bits(0x8000_0000);
        o.m_0c = f32::from_bits(0);
        o.m_10 = f32::from_bits(0);
        o.m_00 = f32::from_bits(0);
        o.m_04 = f32::from_bits(0);
        o.m_08 = 2;
        for v in o.tail.iter_mut() { *v = 0.0; }
        o
    }
}

/// 8 成分 float のコピー構築。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Float8 {
    /// 連続する 8 成分。
    pub values: [f32; 8],
}

impl Float8 {
    /// 元配列の 8 要素を順にコピーする。
    pub fn from_source(src: &[f32; 8]) -> Self {
        let mut out = Float8 { values: [0.0; 8] };
        for i in 0..8 { out.values[i] = src[i]; }
        out
    }
}

/// 所有ペイロード解放のシーム。
pub trait PayloadSeam {
    /// ペイロード自身の解放処理。
    fn release_payload(&mut self, payload_id: usize);
    /// アロケータ経由の解放。
    fn allocator_free(&mut self, payload_id: usize);
}

/// 子スロットを固定数持つノードの再帰解体モデル。
pub struct TerrainNode {
    /// ペイロード識別子（0 は無し）。
    pub payload: usize,
    /// ペイロードを所有するか。
    pub owns_payload: bool,
    /// 子スロット群。
    pub children: Vec<Option<Box<TerrainNode>>>,
}

impl TerrainNode {
    /// 所有ペイロードを解放して null 化し、その後全子スロットへ再帰する（do-while 構造：残数で回す）。
    pub fn teardown<S: PayloadSeam>(&mut self, seam: &mut S) {
        let owned = self.payload;
        if owned != 0 && self.owns_payload {
            seam.release_payload(owned);
            seam.allocator_free(owned);
            self.payload = 0;
        }
        let mut remaining = self.children.len();
        let mut cursor = 0usize;
        loop {
            if let Some(child) = &mut self.children[cursor] {
                child.teardown(seam);
            }
            cursor += 1;
            remaining -= 1;
            if remaining == 0 { break; }
        }
    }
}

/// 角度判定のシーム群。
pub trait AngleSeams {
    /// 原点ベクトル（先頭 3 成分を使う）を返す。
    fn origin(&self) -> [f32; 3];
    /// 角度計算。
    fn angle_of(&self, x: f32, y: f32, z: f32) -> f32;
    /// 角度と距離区分から最終判定を行う。
    fn decide(&self, angle: f32, d: i32) -> bool;
}

/// 点 (x, y, z) を原点で引き、角度を求めて判定へ渡す。
pub fn angular_test<S: AngleSeams>(seams: &S, pt: [f32; 3], d: i32) -> bool {
    let v = seams.origin();
    let a = pt[1] - v[1];
    let b = pt[2] - v[2];
    let arr = [pt[0] - v[0], a, b];
    let ang = seams.angle_of(arr[0], arr[1], arr[2]);
    seams.decide(ang, d)
}

/// int 5 個を 0 で初期化するレコード。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FiveInts {
    /// 5 個の int。
    pub values: [i32; 5],
}

impl FiveInts {
    /// 全て 0 で構築する。
    pub fn new_zeroed() -> Self { FiveInts { values: [0; 5] } }
}

/// 内部オブジェクト初期化のシーム。
pub trait InnerInitSeam {
    /// 内部オブジェクト（オフセット 0x08）を初期化する。
    fn init_inner(&mut self);
}

/// vtable 値・フラグ・内部オブジェクトを持つ初期化対象。
pub struct VtableObjectModel {
    /// オフセット 0x00 の vtable 値。
    pub vtable_value: u32,
    /// オフセット 0x06 のバイト。
    pub flag_at_06: u8,
}

impl VtableObjectModel {
    /// flag へ 1、vtable 値へトレース由来の定数、内部初期化シームの順で初期化する（部分着地）。
    pub fn construct<S: InnerInitSeam>(seam: &mut S) -> Self {
        let mut o = VtableObjectModel { vtable_value: 0, flag_at_06: 0 };
        o.flag_at_06 = 1;
        o.vtable_value = 0x010e_c1fc;
        seam.init_inner();
        o
    }
}

/// 4 成分ベクトル（0 初期化対象）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec4Fields {
    /// 4 成分。
    pub values: [f32; 4],
}

/// モーターオブジェクト初期化のシーム。
pub trait MotorBaseSeam {
    /// 基底初期化呼び出し（引数 0, 0）。
    fn base_init(&mut self, a: i32, b: i32);
}

/// モーターオブジェクトのモデル。
pub struct MotorObjectModel {
    /// オフセット 0x20 のベクトル。
    pub vector20: Vec4Fields,
    /// オフセット 0x30 のベクトル。
    pub vector30: Vec4Fields,
    /// オフセット 0x40。
    pub value40: f32,
    /// オフセット 0x44。
    pub value44: f32,
    /// vtable 値。
    pub vtable_value: u32,
}

impl MotorObjectModel {
    /// 基底初期化、value40/value44 の 0 化、vtable 設定、2 ベクトルの 0 化の順（部分着地：基底はシーム）。
    pub fn construct<S: MotorBaseSeam>(seam: &mut S) -> Self {
        seam.base_init(0, 0);
        let mut o = MotorObjectModel { vector20: Vec4Fields { values: [9.0; 4] }, vector30: Vec4Fields { values: [9.0; 4] }, value40: 9.0, value44: 9.0, vtable_value: 0 };
        o.value40 = 0.0;
        o.value44 = 0.0;
        o.vtable_value = 0x010e_6834;
        o.vector20 = Vec4Fields::default();
        o.vector30 = Vec4Fields::default();
        o
    }
}

/// オフセット 0x30 にフラグバイト、0x34 に int 32 個の表を持つマスク対象。
#[derive(Debug, Clone, PartialEq)]
pub struct BitMaskFlags {
    /// オフセット 0x30 のバイト。
    pub flag_byte: u8,
    /// オフセット 0x34 から始まる 32 エントリ表。
    pub table: [i32; 32],
}

impl BitMaskFlags {
    /// 両マスク 0 ならフラグバイトへ 1 を書いて戻る。それ以外は 32 ビット走査し、
    /// a のビット i があれば表[i] へ b を OR、b のビット i があれば表[i] へ a を OR する。
    pub fn set_bit_mask_flags(&mut self, a: i32, b: i32) {
        if a == 0 && b == 0 {
            self.flag_byte = 1;
            return;
        }
        for i in 0..32 {
            if a & (1i32 << i) != 0 { self.table[i as usize] |= b; }
            if b & (1i32 << i) != 0 { self.table[i as usize] |= a; }
        }
    }
    /// 両マスク 0 ならフラグバイトへ 0 を書いて戻る。それ以外は 32 ビット走査し、
    /// a のビット i があれば表[i] から b のビットを消し、b のビット i があれば a のビットを消す。
    pub fn clear_flags(&mut self, a: i32, b: i32) {
        if a == 0 && b == 0 {
            self.flag_byte = 0;
            return;
        }
        for i in 0..32 {
            if a & (1i32 << i) != 0 { self.table[i as usize] &= !b; }
            if b & (1i32 << i) != 0 { self.table[i as usize] &= !a; }
        }
    }
}

/// ソースデータからのコピー構築元。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SourceDataModel {
    /// 内容数。
    pub content_count: u8,
    /// 先頭ノード識別子。
    pub head_node: usize,
    /// 第 2 整数。
    pub second_integer: i32,
    /// 以後のフィールド群。
    pub rest: [i32; 5],
}

/// コピー構築されるオブジェクト（vtable 値は構築中に 3 回切り替わる）。
#[derive(Debug, Clone, PartialEq)]
pub struct CopiedObjectModel {
    /// vtable 値の変遷履歴（代入順の記録）。
    pub vtable_history: Vec<u32>,
    /// フラグ。
    pub flags: i32,
    /// 内容数。
    pub content_count: u8,
    /// 先頭ノード識別子。
    pub head_node: usize,
    /// 第 2 整数。
    pub second_integer: i32,
    /// 以後のフィールド群。
    pub rest: [i32; 5],
}

impl CopiedObjectModel {
    /// トレース順：vtable 初期値、flags=1、内容数を読み、vtable を中間値へ、残りをコピーし、最後に vtable を最終値へ（部分着地：vtable 実体は値モデル）。
    pub fn from_source(source: &SourceDataModel) -> Self {
        let mut o = CopiedObjectModel { vtable_history: vec![0x010c_b76c], flags: 1, content_count: 0, head_node: 0, second_integer: 0, rest: [0; 5] };
        let state = source.content_count;
        o.vtable_history.push(0x010c_b780);
        o.content_count = state;
        o.head_node = source.head_node;
        o.second_integer = source.second_integer;
        o.vtable_history.push(0x010e_83b4);
        o.rest = source.rest;
        o
    }
}

/// word の低バイトを 0 にしてから val を OR するバイト書込ヘルパー。
pub fn store_byte_into_word(word: &mut u32, val: u8) {
    // 低バイトを 0 にする代入の後に val を OR する（2 段階の副作用を 1 式に畳んでも結果は同一）。
    *word = (*word & !0xff) | (val as u32);
}

/// セル詰めヘルパーのセル。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PackCell {
    /// 低バイト部の元値。
    pub b0: u32,
    /// 詰め結果。
    pub cell: u32,
}

/// value を 8 ビット左シフトし、セルの低バイトと OR して格納し、シフト結果を返す。
pub fn pack_cell(cell: &mut PackCell, value: i32) -> u32 {
    let shifted = (value as u32) << 8;
    cell.cell = cell.b0 | shifted;
    shifted
}

/// 参照バイトの収集と消去：各エントリについて対象バイトを読み、エントリ低バイトへ移し、元を 0 にする。
pub fn clear_referenced_bytes(entries: &mut [u32], base: &mut [u8]) {
    for entry in entries.iter_mut() {
        let idx = (*entry >> 8) as usize;
        let value = base[idx];
        *entry = (*entry & !0xff) | value as u32;
        base[idx] = 0;
    }
}

/// バイト散布：各エントリの低バイトを、エントリ >> 8 の位置へ書く。
pub fn scatter_bytes(entries: &[u32], dst: &mut [u8]) {
    for v in entries {
        let b = (*v & 0xff) as u8;
        dst[(*v >> 8) as usize] = b;
    }
}

