//! B138 行グループ E（台帳 S015）: コンストラクタ／デストラクタ行、
//! ストリーム読み書き行、キャスト行、原典回収した switch 行。
//! テーブル語や RTTI 定数など同定できない定数はシーム引数として分離し、
//! フィールド初期化の順序と値はトレースの定数をそのまま使う。

use crate::b138_seams::Events;

// ---- S015:419 — コンストラクタ行: フィールドを順に初期化し、
// 最後に初期化関数 (a, b) を呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x419 {
    pub f04: i32,
    pub f08: i32,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: bool,
}
pub fn s015_419_ctor(a: i32, b: i32, init: &mut dyn FnMut(i32, i32)) -> S015x419 {
    let obj = S015x419 { f04: 0, f08: 0, f0c: 1.0, f10: 0.0, f14: 0.0, f18: false };
    init(a, b);
    obj
}

// ---- S015:198 — コンストラクタ行: ベース (0, 0.0) の後、フィールドを
// 順に初期化する。値フィールドは単精度の最大値 3.402823466e+38。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct S015x198 {
    pub elapsed: f32,
    pub table: usize,
    pub second: i32,
    pub value: f32,
    pub first: i32,
    pub active: bool,
}
pub fn s015_198_ctor(table_word: usize, base: &mut dyn FnMut(i32, f32)) -> S015x198 {
    base(0, 0.0);
    S015x198 {
        elapsed: 0.0,
        table: table_word,
        second: 0,
        value: 3.402823466e+38,
        first: 0,
        active: false,
    }
}

// ---- S015:343 — シェーダのコンストラクタ行: 先行初期化の後、
// フィールドをトレース順に初期化する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x343 {
    pub f30: i32,
    pub ref68: usize,
    pub value34: f32,
    pub ref48: usize,
    pub value60: f32,
    pub value64: f32,
    pub flag28: bool,
    pub f2c: i32,
    pub flag4c: bool,
}
pub fn s015_343_ctor(first_init: &mut dyn FnMut()) -> S015x343 {
    first_init();
    S015x343 {
        f30: 0,
        ref68: 0,
        value34: 0.0,
        ref48: 0,
        value60: 1.0,
        value64: 1.0,
        flag28: false,
        f2c: 0,
        flag4c: false,
    }
}

// ---- S015:69 — スカラー削除デストラクタ行: テーブル語を戻し、
// 本体破棄を呼び、フラグ bit0 が立てばメモリ解放する。
pub fn s015_69_dtor(
    this_id: usize,
    flags: u32,
    table_word: usize,
    set_table: &mut dyn FnMut(usize) -> usize,
    teardown: &mut dyn FnMut(),
    free: &mut dyn FnMut(usize),
) -> usize {
    let _ = set_table(table_word);
    teardown();
    if (flags & 1) != 0 {
        free(this_id);
    }
    this_id
}

// ---- S015:139 — 同型のデストラクタ行（テーブル語が3つ）。
pub fn s015_139_dtor(
    this_id: usize,
    flags: u32,
    words: (usize, usize, usize),
    set_tables: &mut dyn FnMut((usize, usize, usize)),
    init: &mut dyn FnMut(),
    free: &mut dyn FnMut(usize),
) -> usize {
    set_tables(words);
    init();
    if (flags & 1) != 0 {
        free(this_id);
    }
    this_id
}

// ---- S015:541 — テーブル語を設定し、本体処理と保持スロットの
// 解放系を順に呼ぶ行。
pub fn s015_541_dtor(
    f08: usize,
    table_word: usize,
    set_table: &mut dyn FnMut(usize),
    body: &mut dyn FnMut(),
    release: &mut dyn FnMut(usize),
) {
    set_table(table_word);
    body();
    release(f08);
}

// ---- S015:53 — コンストラクタ行: ベース (術者, アイテム, 効果) の後、
// テーブル語設定、効果からスクリプト取得、不明フィールド 0。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x53 {
    pub table: usize,
    pub script: usize,
    pub unknown: i32,
}
pub fn s015_53_ctor(
    triple: (usize, usize, usize),
    table_word: usize,
    base: &mut dyn FnMut(usize, usize, usize),
    effect_script: &mut dyn FnMut(usize) -> usize,
) -> S015x53 {
    base(triple.0, triple.1, triple.2);
    S015x53 { table: table_word, script: effect_script(triple.2), unknown: 0 }
}

// ---- S015:102 — コンストラクタ行: ベース (first) の後、テーブル語3つと
// value = second を設定して this を返す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x102 {
    pub table: usize,
    pub table260: usize,
    pub table290: usize,
    pub value: i32,
}
pub fn s015_102_ctor(
    first: i32,
    second: i32,
    words: (usize, usize, usize),
    base: &mut dyn FnMut(i32),
) -> S015x102 {
    base(first);
    S015x102 { table: words.0, table260: words.1, table290: words.2, value: second }
}

// ---- S015:9 — コンストラクタ行: ベース (3引数) の後、テーブル語を設定。
pub fn s015_9_ctor(
    args: (i32, i32, i32),
    table_word: usize,
    base: &mut dyn FnMut(i32, i32, i32),
    set_table: &mut dyn FnMut(usize),
) {
    base(args.0, args.1, args.2);
    set_table(table_word);
}

// ---- S015:41 — コンストラクタ行: ベースへ (0, 0, a, c)、テーブル語3つ、
// メンバ初期化 (b) の順。
pub fn s015_41_ctor(
    a: i32,
    b: i32,
    c: i32,
    words: (usize, usize, usize),
    base: &mut dyn FnMut(i32, i32, i32, i32),
    set_tables: &mut dyn FnMut((usize, usize, usize)),
    member_init: &mut dyn FnMut(i32),
) {
    base(0, 0, a, c);
    set_tables(words);
    member_init(b);
}

// ---- S015:33 — コンストラクタ行: ベースへ6引数、その後に初期化呼び出し。
pub fn s015_33_ctor(
    args: (i32, i32, i32, i32),
    p1: (f32, f32, f32),
    p2: (f32, f32, f32),
    base: &mut dyn FnMut((i32, i32, i32, i32), (f32, f32, f32), (f32, f32, f32)),
    init: &mut dyn FnMut(),
) {
    base(args, p1, p2);
    init();
}

// ---- S015:396 — コンストラクタ行: 保持値を volatile 読みし、値2つを
// 0 にし、バリアを挟んで保持フィールドへ書き戻す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x396 {
    pub value20: i32,
    pub value24: i32,
    pub owner1c: usize,
}
pub fn s015_396_ctor(owner: usize, ev: &mut Events) -> S015x396 {
    let o = owner;
    let mut obj = S015x396 { value20: 0, value24: 0, owner1c: 0 };
    ev.record0("barrier");
    obj.owner1c = o;
    obj
}

// ---- ストリーム系の共通シーム: サイズつき読み書きイベント。
pub fn stream_event(ev: &mut Events, op: &str, field: &str, size: usize) {
    ev.record(format!("{op}:{field}:{size}"));
}

// ---- S015:150 — ベース処理の後、フィールド4c を (4, 0) で読む行。
pub fn s015_150_load(ev: &mut Events, base: &mut dyn FnMut(&mut Events), read: &mut dyn FnMut(&mut Events, &str, usize, i32)) {
    base(ev);
    read(ev, "f4c", 4, 0);
}

// ---- S015:173 — ベース処理の後、ストリーム版数 >= 8 なら値を (4) 読む行。
pub fn s015_173_load(ev: &mut Events, version: u32, base: &mut dyn FnMut(&mut Events), read: &mut dyn FnMut(&mut Events, &str, usize)) {
    base(ev);
    if version >= 8 {
        read(ev, "value", 4);
    }
}

// ---- S015:126 — 内部処理の後、版数 >= 0x71 なら値を (4) 書く行。
pub fn s015_126_save(ev: &mut Events, version: u32, inner: &mut dyn FnMut(&mut Events), write: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    if version >= 0x71 {
        write(ev, "value", 4);
    }
}

// ---- S015:134 — ロード処理の後、版数 >= 0x71 なら値を (4) 読む行。
pub fn s015_134_load(ev: &mut Events, version: u32, inner: &mut dyn FnMut(&mut Events), read: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    if version >= 0x71 {
        read(ev, "value", 4);
    }
}

// ---- S015:100 — ロード処理の後、版数 >= 110 ならデータを (4) 読む行。
pub fn s015_100_load(ev: &mut Events, version: u32, inner: &mut dyn FnMut(&mut Events), read: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    if version >= 110 {
        read(ev, "data", 4);
    }
}

// ---- S015:287 — 内部処理の後、セーブ版数 >= 0x6e なら locals を (4) 書く行。
pub fn s015_287_save(ev: &mut Events, version: u32, inner: &mut dyn FnMut(&mut Events), write: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    if version >= 0x6e {
        write(ev, "locals", 4);
    }
}

// ---- S015:275 — 内部処理の後、バイトフィールドを (1) 書く行。
pub fn s015_275_save(ev: &mut Events, inner: &mut dyn FnMut(&mut Events), write: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    write(ev, "b", 1);
}

// ---- S015:306 — 内部処理の後、値を (4) 書く行。
pub fn s015_306_save(ev: &mut Events, inner: &mut dyn FnMut(&mut Events), write: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    write(ev, "value", 4);
}

// ---- S015:177 — ロード処理の後、値を (1) 読む行。
pub fn s015_177_load(ev: &mut Events, inner: &mut dyn FnMut(&mut Events), read: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    read(ev, "value", 1);
}

// ---- S015:292 — 外部呼び出しの後、フィールド4c を (4) 書く行。
pub fn s015_292_save(ev: &mut Events, arg: i32, ext: &mut dyn FnMut(&mut Events, i32), write: &mut dyn FnMut(&mut Events, &str, usize)) {
    ext(ev, arg);
    write(ev, "f4c", 4);
}

// ---- S015:312 — セーブ行: 内部処理の後 (4, 4, 12, 16) の順に書く。
pub fn s015_312_save(ev: &mut Events, inner: &mut dyn FnMut(&mut Events), write: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    write(ev, "a", 4);
    write(ev, "b", 4);
    write(ev, "c", 12);
    write(ev, "d", 16);
}

// ---- S015:316 — ロード行: 内部処理の後 (4, 4, 12, 16) の順に読む。
pub fn s015_316_load(ev: &mut Events, inner: &mut dyn FnMut(&mut Events), read: &mut dyn FnMut(&mut Events, &str, usize)) {
    inner(ev);
    read(ev, "a", 4);
    read(ev, "b", 4);
    read(ev, "c", 12);
    read(ev, "d", 16);
}

// ---- S015:255 — ストリーム読み行: ベースの後 (4,0), (1,0), 名称読みの順。
pub fn s015_255_load(
    ev: &mut Events,
    base: &mut dyn FnMut(&mut Events),
    read: &mut dyn FnMut(&mut Events, &str, usize, i32),
    read_name: &mut dyn FnMut(&mut Events, i32),
) {
    base(ev);
    read(ev, "x", 4, 0);
    read(ev, "y", 1, 0);
    read_name(ev, 0);
}

// ---- S015:81 — ファイル読み行: ベースの後 (4), (1), フォーム読みの順。
pub fn s015_81_load(
    ev: &mut Events,
    base: &mut dyn FnMut(&mut Events),
    read: &mut dyn FnMut(&mut Events, &str, usize),
    read_form: &mut dyn FnMut(&mut Events, &str),
) {
    base(ev);
    read(ev, "value", 4);
    read(ev, "flag", 1);
    read_form(ev, "form");
}

// ---- S015:147 — ロード行: 内部処理の後 (4) 読み、その値を保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x147 {
    pub value: u32,
}
pub fn s015_147_load(obj: &mut S015x147, ev: &mut Events, inner: &mut dyn FnMut(&mut Events), read: &mut dyn FnMut(&mut Events) -> u32) {
    inner(ev);
    let v = read(ev);
    obj.value = v;
}

// ---- S015:8 — ベース処理の後、保持値があれば解決結果で置き換える行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x8 {
    pub value48: usize,
}
pub fn s015_8_update(obj: &mut S015x8, arg: usize, base: &mut dyn FnMut(usize), resolve: &mut dyn FnMut(usize) -> usize) {
    base(arg);
    let value = obj.value48;
    if value != 0 {
        obj.value48 = resolve(value);
    }
}

// ---- S015:256 — 書き出し行: 内部処理、追加データから値を取り、(4) 書く。
pub fn s015_256_save(
    ev: &mut Events,
    extra_value: Option<i32>,
    inner: &mut dyn FnMut(&mut Events),
    write: &mut dyn FnMut(&mut Events, i32, usize),
) {
    inner(ev);
    let mut value = 0i32;
    if let Some(v) = extra_value {
        value = v;
    }
    write(ev, value, 4);
}

// ---- S015:257 — 書き出し行: 内部処理の後、このオブジェクト+0x4c の
// バイトを (1) 書く。
pub fn s015_257_save(ev: &mut Events, value: i32, inner: &mut dyn FnMut(&mut Events, i32), write: &mut dyn FnMut(&mut Events, usize, usize)) {
    inner(ev, value);
    write(ev, 0x4c, 1);
}

