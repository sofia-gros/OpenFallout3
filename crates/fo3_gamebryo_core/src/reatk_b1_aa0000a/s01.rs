//! s01: 0x00aa6560〜0x00aadeb0 帯その1（16件）。

/// 0x00aa6560: テーブル差替後、スレッドを止めてハンドルを順に閉じる。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThreadCleanup {
    pub table: u32,
    pub thread: u32,
    pub handle10: u32,
    pub handle1c: u32,
}

impl ThreadCleanup {
    pub fn shutdown(
        &mut self,
        table_id: u32,
        suspend: &mut dyn FnMut(u32),
        close: &mut dyn FnMut(u32),
    ) {
        self.table = table_id;
        suspend(self.thread);
        close(self.thread);
        close(self.handle1c);
        close(self.handle10);
    }
}

/// 0x00ab4be0: ハンドル経由で自分とリンク先を読み、結果オブジェクトへ書き込む。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinkOwner {
    pub id: u32,
    pub linked: u32,
}

impl LinkOwner {
    pub fn duplicate(
        &mut self,
        handle: u32,
        reader: u32,
        prep: &mut dyn FnMut(u32),
        read_object: &mut dyn FnMut(u32, u32) -> u32,
        write_linked: &mut dyn FnMut(u32, u32),
    ) {
        prep(handle);
        let result = read_object(reader, self.id);
        let value = read_object(reader, self.linked);
        write_linked(result, value);
    }
}

/// 0x00ab7ac0: 既定構築オブジェクトを生成して返す。
pub fn create_default_object(construct: &mut dyn FnMut() -> u32) -> u32 {
    construct()
}

/// 0x00aaa9d0: in=(0, arg1*100, 0) を回転行列（要素は seam の sin/cos）で変換し大域へ格納する値。
pub fn rotate_to_global(arg1: f32, arg2: f32, sin_cos: &mut dyn FnMut(f32) -> (f32, f32)) -> [f32; 3] {
    let input = [0.0f32, arg1 * 100.0, 0.0f32];
    let (sn, cs) = sin_cos(arg2);
    // 行列要素: [0][0]=cs, [0][1]=sn, [1][0]=-sn, [1][1]=cs, [2][2]=1, 他 0
    let r_x = cs * input[0] + (-sn) * input[1] + 0.0 * input[2];
    let r_y = sn * input[0] + cs * input[1] + 0.0 * input[2];
    let r_z = 0.0 * input[0] + 0.0 * input[1] + 1.0 * input[2];
    [r_x, r_y, r_z]
}

/// 0x00aaaa60: 複製。生成直後は kind=4000, strength=1.0。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModifierClone {
    pub kind: u32,
    pub strength: f32,
}

impl ModifierClone {
    pub fn clone_modifier(&self, base_clone: &mut dyn FnMut(&mut ModifierClone)) -> ModifierClone {
        let mut out = ModifierClone { kind: 4000, strength: 1.0 };
        base_clone(&mut out);
        out.strength = self.strength;
        out
    }
}

/// 0x00ab5650: スカラー削除デストラクタ。テーブル書替→基底→(param&1) なら解放 (size 0xd4)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalarDtor {
    pub table: u32,
}

impl ScalarDtor {
    pub fn destroy(
        &mut self,
        table_id: u32,
        self_id: u32,
        param: u8,
        base: &mut dyn FnMut(),
        free: &mut dyn FnMut(u32, u32),
    ) -> u32 {
        self.table = table_id;
        base();
        if param & 1 != 0 {
            free(self_id, 0xd4);
        }
        self_id
    }
}

/// 0x00ab5f10: 基底のみの素オブジェクト生成。
pub fn create_plain_object(construct: &mut dyn FnMut() -> u32) -> u32 {
    construct()
}

/// 0x00ab6d10: 基底ロード→メンバ2件ロード→4バイト読み（読みバイト数を返す）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StreamLoad {
    pub value: f32,
}

impl StreamLoad {
    pub fn load(
        &mut self,
        base: &mut dyn FnMut(),
        member_load: &mut dyn FnMut(),
        read: &mut dyn FnMut(&mut f32) -> u32,
    ) -> u32 {
        base();
        member_load();
        member_load();
        read(&mut self.value)
    }
}

/// 0x00aa48b0: stage=4→仮想スロット→stage=5→仕上げ呼び。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StageTask {
    pub stage: i32,
}

impl StageTask {
    pub fn run(&mut self, slot: &mut dyn FnMut(), finish: &mut dyn FnMut()) {
        self.stage = 4;
        slot();
        self.stage = 5;
        finish();
    }
}

/// 0x00aae920: オブジェクトがあり、そのテーブルが期待値と一致する時だけ対チェックを行う。
pub fn type_gate(
    object: Option<u32>,
    expected_table: u32,
    table_of: &mut dyn FnMut(u32) -> u32,
    pair_check: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    let mut result = false;
    if let Some(obj) = object {
        if table_of(obj) == expected_table {
            result = pair_check(obj, obj);
        }
    }
    result
}

/// 0x00ab6be0: 更新可能オブジェクトの生成。
pub fn create_update_object(construct: &mut dyn FnMut() -> u32) -> u32 {
    construct()
}

/// 0x00ab9fe0: 要素列の等価判定（相手なし→false、件数差→false、要素差→false）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemList {
    pub items: Vec<u32>,
}

impl ItemList {
    pub fn equals(&self, other: Option<&ItemList>) -> bool {
        let other = match other {
            None => return false,
            Some(o) => o,
        };
        if self.items.len() != other.items.len() {
            return false;
        }
        let n = self.items.len();
        let mut i = 0;
        while i < n {
            if self.items[i] != other.items[i] {
                return false;
            }
            i += 1;
        }
        true
    }
}

/// 0x00aab2c0: flags&1 が立っていれば何もせず戻る。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlaggedCall {
    pub flags: u32,
}

impl FlaggedCall {
    pub fn call(&mut self, a: i32, b: i32, inner: &mut dyn FnMut(i32, i32)) {
        if self.flags & 1 != 0 {
            return;
        }
        inner(a, b);
    }
}

/// 0x00aad1b0: 点群ビルダ構築。順序は原典の初期化順そのまま。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointsBuilder {
    pub count: i32,
    pub points_id: u32,
    pub convex: u32,
    pub unk28: u32,
    pub first: u32,
    pub second: u32,
    pub position: [f32; 3],
}

impl PointsBuilder {
    pub fn new(
        points_count: i32,
        points_id: u32,
        global_position: [f32; 3],
        measure: &mut dyn FnMut() -> f32,
        build_points: &mut dyn FnMut(),
        finish: &mut dyn FnMut(),
    ) -> PointsBuilder {
        let mut b = PointsBuilder {
            count: points_count,
            points_id,
            convex: 0,
            unk28: 0,
            first: 0,
            second: 0,
            position: global_position,
        };
        if measure() >= 0.0 {
            build_points();
        }
        finish();
        b
    }
}

/// 0x00ab6440 の生成物: 浮動小数12件は生成時に全て 0.0。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatObj {
    pub values: [f32; 12],
}

impl Default for FloatObj {
    fn default() -> Self {
        FloatObj { values: [0.0; 12] }
    }
}

/// 0x00ab6440: 生成→初期化 seam へ引数を渡す。
pub fn create_float_object(argument: i32, init: &mut dyn FnMut(&mut FloatObj, i32)) -> FloatObj {
    let mut obj = FloatObj::default();
    init(&mut obj, argument);
    obj
}

/// 0x00aadeb0: 部分コピー。0xfc と 0x100 のフィールドだけを写す（0x104 は写さない）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BigObj {
    pub field_fc: i32,
    pub field_100: i32,
    pub field_104: i32,
}

impl BigObj {
    pub fn copy_partial(&self, make: &mut dyn FnMut() -> BigObj) -> BigObj {
        let mut copy = make();
        copy.field_fc = self.field_fc;
        copy.field_100 = self.field_100;
        copy
    }
}
