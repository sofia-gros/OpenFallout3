//! B137 バンドル（原典ブロック 00bc0000 台）の初期化・ストア系下書き。
//! 各関数は台帳トレースの代入順序そのままで実装する。同定できない
//! 大域値・呼び先は名前付きシーム（引数・クロージャ）として分離した。

/// 00bc0880: 境界データ初期化。代入順は 0x3c, 0x38, 0x28。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoundsData137 {
    pub field_0x3c: i32,
    pub field_0x38: i32,
    pub field_0x28: i32,
}

/// 00bc0880 の本体。
pub fn bounds_data_init() -> BoundsData137 {
    let mut s = BoundsData137::default();
    s.field_0x3c = 15;
    s.field_0x38 = 0;
    s.field_0x28 = 0;
    s
}

/// 00bc0c80: パラメータ初期化。オフセット 0x30..0x50 の 9 値。
pub fn params_init() -> [f32; 9] {
    [0.5, 1.0, 0.0, 0.12, 0.12, 0.0, 10.0, 10.0, 0.0]
}

/// 00bc5c90: 設定初期化。代入順は 0x1c, 0x24, 0x20, 0x30, 0x28, 0x2c。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Config137 {
    pub field_0x1c: f32,
    pub field_0x24: i32,
    pub field_0x20: f32,
    pub field_0x30: i32,
    pub field_0x28: f32,
    pub field_0x2c: f32,
}

/// 00bc5c90 の本体。
pub fn config_init() -> Config137 {
    let mut s = Config137::default();
    s.field_0x1c = 1100.0;
    s.field_0x24 = 1200;
    s.field_0x20 = 100.0;
    s.field_0x30 = 444;
    s.field_0x28 = 50.0;
    s.field_0x2c = 0.0;
    s
}

/// 00bc4990: 最小値を最大値定数、最大値をその負値で初期化する。
pub fn bounds_minmax_init() -> ([f32; 3], [f32; 3]) {
    ([f32::MAX; 3], [-f32::MAX; 3])
}

/// 00bc5af0: 値集合の初期化（a=0.5, b=0.5, 残り 0）。
pub fn values_5af0_init() -> [f32; 7] {
    [0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0]
}

/// 00bc6580 の状態。代入順は first, 0, second, 0, 0, third, value。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct State6580 {
    pub first: f32,
    pub unk04: i32,
    pub second: f32,
    pub unk08: i32,
    pub unk0c: i32,
    pub third: f32,
    pub value: usize,
}

/// 00bc6580 の本体。
pub fn state_6580_init(input: usize, a: f32, b: f32, c: f32) -> State6580 {
    let mut s = State6580::default();
    s.first = a;
    s.unk04 = 0;
    s.second = b;
    s.unk08 = 0;
    s.unk0c = 0;
    s.third = c;
    s.value = input;
    s
}

/// 00bc6f60 の結果。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Result6f60 {
    pub value: f32,
    pub kind: i32,
}

/// 00bc6f60 の本体。
pub fn result_6f60_init() -> Result6f60 {
    Result6f60 { value: 0.0, kind: 4 }
}

/// 00bc7000 の状態。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct State7000 {
    pub value: f32,
    pub flags: i32,
}

/// 00bc7000 の本体。
pub fn state_7000_init() -> State7000 {
    State7000 { value: 0.0, flags: 0 }
}

/// 00bc7020 の出力。代入順は extra, value。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Out7020 {
    pub extra: i32,
    pub value: f32,
}

/// 00bc7020 の本体。
pub fn out_7020_init() -> Out7020 {
    let mut s = Out7020::default();
    s.extra = 0;
    s.value = 1.0;
    s
}

/// 00bc8760 のスタブ状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stub8760 {
    pub unk08: i32,
    pub unk0c: i32,
}

/// 00bc8760 の本体。
pub fn stub_8760_init() -> Stub8760 {
    Stub8760 { unk08: 0, unk0c: 0 }
}

/// 00bd0960 のクリア後状態。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cleared0960 {
    pub unk000: i32,
    pub unk004: f32,
    pub unk008: f32,
    pub unk00c: i32,
    pub unk010: i32,
    pub unk014: i32,
}

/// 00bd0960 の本体（全フィールドを 0 / 0.0 にする）。
pub fn cleared_0960() -> Cleared0960 {
    Cleared0960::default()
}

/// 00bd07f0 の初期化後状態。float 系 4 件と int 系 6 件が全て 0。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Obj07f0 {
    pub floats: [f32; 4],
    pub ints: [i32; 6],
}

/// 00bd07f0 の本体。
pub fn obj_07f0_init() -> Obj07f0 {
    Obj07f0::default()
}

/// 00bcceb0 の初期化後状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ObjCeb0 {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: i32,
    pub rest: [i32; 6],
}

/// 00bcceb0 の本体。代入順は 0x0c=0, 0x00, 0x04, 0x08, 0x10..=0x20 を 0。
pub fn obj_ceb0_init() -> ObjCeb0 {
    let mut s = ObjCeb0::default();
    s.unk0c = 0;
    s.unk00 = 0x415342;
    s.unk04 = 0x68;
    s.unk08 = 0x24;
    s.rest = [0; 6];
    s
}

/// 00bcf660 の音声状態。muted は大域値シーム。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sound137 {
    pub playing: bool,
    pub muted: bool,
    pub looping: bool,
    pub unk0c: bool,
    pub zeros: [i32; 7],
}

/// 00bcf660 の本体。
pub fn sound_init(muted_global: bool) -> Sound137 {
    let mut s = Sound137::default();
    s.playing = false;
    s.muted = muted_global;
    s.looping = false;
    s.zeros = [0; 7];
    s.unk0c = false;
    s
}

/// 00bd1340 のレコード。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Record1340 {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: i32,
    pub ref10: usize,
    pub unk14: f32,
    pub unk18: f32,
    pub unk1c: f32,
}

/// 00bd1340 の本体（引数を順に格納）。
pub fn record_1340_init(a: i32, b: i32, c: i32, d: i32, x_ptr: usize, f1: f32, f2: f32, f3: f32) -> Record1340 {
    Record1340 { unk00: a, unk04: b, unk08: c, unk0c: d, ref10: x_ptr, unk14: f1, unk18: f2, unk1c: f3 }
}

/// 00bd1590 のジョブ。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Job1590 {
    pub a1: i32,
    pub a2: i32,
    pub a3: i32,
    pub a4: i32,
    pub ptr: usize,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// 00bd1590 の本体。
pub fn job_1590_init(na1: i32, na2: i32, na3: i32, na4: i32, p: usize, v: [f32; 3]) -> Job1590 {
    Job1590 { a1: na1, a2: na2, a3: na3, a4: na4, ptr: p, x: v[0], y: v[1], z: v[2] }
}

/// 00bce1a0 の所有者。最後の代入で unk00 が呼び先シームの結果になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Owner1a0 {
    pub unk00: usize,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: u8,
}

/// 00bce1a0 の本体。make は未同定の呼び先シーム。
pub fn owner_1a0_init(make: impl Fn(i32) -> usize, first: i32, second: i32, third: i32, fourth: u8) -> Owner1a0 {
    let mut s = Owner1a0::default();
    s.unk04 = second;
    s.unk08 = third;
    s.unk00 = 0;
    s.unk0c = fourth;
    s.unk00 = make(first);
    s
}

/// 00bc5370 の本体。トレースで確認できる代入は位置の格納のみ
/// （他の引数は基底側の処理で、トレースに現れない）。
pub fn billboard_5370_init(pos: [f32; 3]) -> [f32; 3] {
    pos
}

/// 00bc4ac0 の対象。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pv4ac0 {
    pub v: usize,
    pub z: i32,
}

/// 00bc4ac0 の本体。v には呼び先アドレスのシーム値を格納する。
pub fn pv_4ac0_init(p: &mut Pv4ac0, vtable_value: usize) {
    p.v = vtable_value;
    p.z = 0;
}

/// 00bc4ae0 のペア。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pair4ae0 {
    pub value: usize,
    pub extra: i32,
}

/// 00bc4ae0 の本体。value は大域定数のシーム。
pub fn pair_4ae0_init(global_value: usize) -> Pair4ae0 {
    Pair4ae0 { value: global_value, extra: 0 }
}

/// 00bd7720 / 00bd7760 の状態。timestamp は時刻取得のシーム。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct State7720 {
    pub value: i32,
    pub interval: i32,
    pub timestamp: u32,
}

/// 00bd7720 の本体。
pub fn state_7720_init(tick: impl Fn() -> u32) -> State7720 {
    let mut s = State7720::default();
    s.value = 0;
    s.interval = 600000;
    s.timestamp = tick();
    s
}

/// 00bd7760 の本体（時刻源が大域関数シームである点だけが 7720 と異なる）。
pub fn state_7760_init(tick_global: impl Fn() -> u32) -> State7720 {
    state_7720_init(tick_global)
}

/// 00bd8140 の格納結果。代入順は第2引数配列から 0x4c..0x54、
/// 第1引数配列から 0x58..0x60。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stores8140 {
    pub unk4c: i32,
    pub unk50: i32,
    pub unk54: i32,
    pub unk58: i32,
    pub unk5c: i32,
    pub unk60: i32,
}

/// 00bd8140 の本体。
pub fn stores_8140(param_2: [i32; 3], param_3: [i32; 3]) -> Stores8140 {
    let mut s = Stores8140::default();
    s.unk4c = param_3[0];
    s.unk50 = param_3[1];
    s.unk54 = param_3[2];
    s.unk58 = param_2[0];
    s.unk5c = param_2[1];
    s.unk60 = param_2[2];
    s
}

/// 00bd0c00 の本体（レコードへ 2 値を格納）。
pub fn record_0c00_store(record: &mut [i32; 2], a2: i32, a3: i32) {
    record[0] = a2;
    record[1] = a3;
}

/// 00bd14f0 の本体（ポインタ値の単一格納）。
pub fn pointer_14f0_store(slot: &mut usize, value: usize) {
    *slot = value;
}

/// 00bd0550 の保存結果。volatile 読みは引数として受け取る。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Saved0550 {
    pub ratio: f32,
    pub value: u32,
}

/// 00bd0550 の本体。
pub fn saved_0550(first: f32, second: u32) -> Saved0550 {
    let saved = second;
    Saved0550 { ratio: first, value: saved }
}
