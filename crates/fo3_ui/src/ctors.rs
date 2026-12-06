//! コンストラクタ群とシングルトン生成系。

/// 登録リストのシームモデル: 現在の登録者と、旧登録者を包むノード列。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Registry {
    pub current: Option<usize>,
    /// 旧登録者を保持するノード列（先頭が最新）。
    pub nodes: Vec<usize>,
}

/// 登録の共通形: 旧登録者がいればそれを包むノードを積み、自分を現在の登録者にする。
fn register(registry: &mut Registry, self_id: usize) {
    if let Some(prev) = registry.current {
        registry.nodes.insert(0, prev);
    }
    registry.current = Some(self_id);
}

/// メニュー基底系コンストラクタの共通フィールド初期化値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuBaseFields {
    pub f28: f32,
    pub f24: f32,
    pub f14: usize,
    pub f20: f32,
    pub f10: usize,
    pub f0c: usize,
    pub f18: usize,
    pub f1c: usize,
    pub f2c: i32,
    pub table: usize,
}

/// 基底フィールドの初期化（代入順はトレースどおり）。table は 0 のままの系統と
/// テーブル定数を入れる系統があるため引数で受ける。
fn menu_base_init(table: usize) -> MenuBaseFields {
    let mut f = MenuBaseFields::default();
    f.f28 = 0.0;
    if table != 0 {
        f.table = table;
    }
    f.f24 = 0.0;
    f.f14 = 0;
    f.f20 = 0.0;
    f.f10 = 0;
    f.f0c = 0;
    f.f18 = 0;
    f.f1c = 0;
    f.f2c = 1;
    f
}

/// VA 0062e200: 基底初期化＋登録。
pub fn ctor_e200(registry: &mut Registry, self_id: usize) -> MenuBaseFields {
    let f = menu_base_init(0);
    register(registry, self_id);
    f
}

/// VA 0062e6f0: 基底初期化＋登録。
pub fn ctor_e6f0(registry: &mut Registry, self_id: usize) -> MenuBaseFields {
    let f = menu_base_init(0);
    register(registry, self_id);
    f
}

/// VA 0062ef70: 基底初期化＋登録（登録判定は旧登録者の data 有無で事前解決済み）。
pub fn ctor_ef70(registry: &mut Registry, self_id: usize) -> MenuBaseFields {
    let f = menu_base_init(0);
    register(registry, self_id);
    f
}

/// VA 00637190: 基底初期化＋登録。
pub fn ctor_7190(registry: &mut Registry, self_id: usize) -> MenuBaseFields {
    let f = menu_base_init(0);
    register(registry, self_id);
    f
}

/// VA 0062f5e0: テーブル定数を設定する基底初期化＋登録。table_const はテーブル定数シーム。
pub fn ctor_f5e0(registry: &mut Registry, self_id: usize, table_const: usize) -> MenuBaseFields {
    let f = menu_base_init(table_const);
    register(registry, self_id);
    f
}

/// VA 0063d7e0: テーブル定数を設定する基底初期化＋登録。table_const はテーブル定数シーム。
pub fn ctor_d7e0(registry: &mut Registry, self_id: usize, table_const: usize) -> MenuBaseFields {
    let f = menu_base_init(table_const);
    register(registry, self_id);
    f
}

/// VA 00632da0: 基底初期化＋登録。
pub fn ctor_2da0(registry: &mut Registry, self_id: usize) -> MenuBaseFields {
    let f = menu_base_init(0);
    register(registry, self_id);
    f
}

/// VA 0062eb30 (StatList) のフィールド。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StatListFields {
    pub table: usize,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub f0c: usize,
    pub f10: usize,
    pub f14: usize,
    pub f18: usize,
    pub f1c: usize,
    pub flags: i32,
}

/// VA 0062eb30: テーブル定数シームを受けて初期化＋登録。
pub fn ctor_eb30(registry: &mut Registry, self_id: usize, table_const: usize) -> StatListFields {
    let mut f = StatListFields::default();
    f.table = table_const;
    f.x = 0.0;
    f.y = 0.0;
    f.z = 0.0;
    f.f0c = 0;
    f.f10 = 0;
    f.f14 = 0;
    f.f18 = 0;
    f.f1c = 0;
    f.flags = 1;
    register(registry, self_id);
    f
}

/// VA 00625550 のフィールド（初期化順に保持）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InitFields550 {
    pub f00: i32,
    pub f04: i32,
    pub f06: i32,
    pub f08: i32,
    pub f0c: i32,
    pub f0e: i32,
    pub f21: i32,
    pub f10: i32,
    pub f20: i32,
    pub f14: i32,
    pub f1c: i32,
    pub f18: i32,
}

/// VA 00625550: 全フィールド初期化。
pub fn ctor_5550() -> InitFields550 {
    let mut f = InitFields550::default();
    f.f00 = 0;
    f.f04 = 0;
    f.f06 = 0;
    f.f08 = 0;
    f.f0c = 0;
    f.f0e = 0;
    f.f21 = 0;
    f.f10 = 0;
    f.f20 = 0;
    f.f14 = -1;
    f.f1c = 0;
    f.f18 = 1;
    f
}

/// VA 00625b80 の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CtorB80 {
    pub scale: i32,
    pub flag: bool,
}

/// VA 00625b80: scale=1、リスト clear シーム、flag=false。
pub fn ctor_5b80<C: FnMut()>(clear: &mut C) -> CtorB80 {
    let mut s = CtorB80::default();
    s.scale = 1;
    clear();
    s.flag = false;
    s
}

/// VA 0062d680: 関数ポインタフィールドに 0062cce0 を持つ初期化。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CtorD680 {
    pub f00: usize,
    pub f04: usize,
    pub f08: usize,
    pub pred: fn(&crate::small::ObjCcE0) -> i32,
}

/// VA 0062d680 本体。
pub fn ctor_d680() -> CtorD680 {
    CtorD680 {
        f00: 0,
        f04: 0,
        f08: 0,
        pred: crate::small::pred_cce0,
    }
}

/// VA 0062dca0 の状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CtorDca0 {
    pub block28: [u8; 12],
    pub f58: usize,
}

/// VA 0062dca0: ブロック零化、グローバルコレクション clear シーム、f58=0。
pub fn ctor_dca0<C: FnMut()>(clear: &mut C) -> CtorDca0 {
    let mut s = CtorDca0::default();
    s.block28 = [0; 12];
    clear();
    s.f58 = 0;
    s
}

/// VA 00630b00 の状態。tiles の要素数は未特定のため引数で受ける。
#[derive(Clone, Debug, PartialEq)]
pub struct CtorB00 {
    pub tiles: Vec<usize>,
    pub current: usize,
    pub selected: i32,
    pub count: i32,
    pub scroll: f32,
    pub decals_enabled: bool,
    pub target: usize,
}

/// VA 00630b00 本体。
pub fn ctor_0b00(tile_count: usize) -> CtorB00 {
    CtorB00 {
        tiles: vec![0; tile_count],
        current: 0,
        selected: 0,
        count: 1,
        scroll: 0.0,
        decals_enabled: true,
        target: 0,
    }
}

/// VA 006311b0 の状態。blk のバイト数は未特定のため引数で受ける。
#[derive(Clone, Debug, PartialEq)]
pub struct Ctor11b0 {
    pub blk: Vec<u8>,
    pub f64: i32,
    pub f21d: i32,
    pub f21c: i32,
}

/// VA 006311b0 本体。
pub fn ctor_11b0(blk_len: usize) -> Ctor11b0 {
    Ctor11b0 {
        blk: vec![0; blk_len],
        f64: 0,
        f21d: 0,
        f21c: 0,
    }
}

/// VA 00631500 の状態。tiles の要素数は未特定のため引数で受ける。
#[derive(Clone, Debug, PartialEq)]
pub struct Ctor1500 {
    pub tiles: Vec<usize>,
    pub flag_f0: bool,
    pub flag_fc: bool,
    pub value100: i32,
}

/// VA 00631500 本体。
pub fn ctor_1500(tile_count: usize) -> Ctor1500 {
    Ctor1500 {
        tiles: vec![0; tile_count],
        flag_f0: false,
        flag_fc: false,
        value100: 0,
    }
}

/// VA 006376f0 (Entry) の状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntryFields {
    pub name_init_calls: i32,
    pub f08: i32,
    pub f0c: i32,
    pub f10: i32,
    pub f14: i32,
    pub f18: i32,
    pub enabled: bool,
}

/// VA 006376f0: 名前文字列の初期化シーム（空文字列定数で初期化）を先に呼び、値を格納する。
pub fn ctor_76f0<N: FnMut()>(a: i32, b: i32, c: i32, d: i32, flag: bool, name_init: &mut N) -> EntryFields {
    name_init();
    EntryFields {
        name_init_calls: 1,
        f08: a,
        f0c: b,
        f10: c,
        f14: d,
        f18: 0,
        enabled: flag,
    }
}

/// VA 00637e00: 文字列スロットへの3段シーム呼び出し（初期化、代入、確定）。
pub fn ctor_7e00<I: FnMut(), A: FnMut(&str, i32), F: FnMut()>(
    text: &str, init: &mut I, assign: &mut A, finish: &mut F,
) {
    init();
    assign(text, 0);
    finish();
}
