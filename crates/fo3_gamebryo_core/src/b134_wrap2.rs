//! B134 バンドルのラッパー・生成系の続き（b134_wrap の追加分）。

/// 色プロパティ等価（00aa0b70 / 00ab0cf0 の共通形）:
/// 基底等価が true のときだけ主色を代入し、副色を &= で重ねる。
pub fn color_property_eq<T: PartialEq>(
    base_equal: bool,
    mine: &[T; 2],
    other: &[T; 2],
) -> bool {
    let mut equal = base_equal;
    if equal {
        equal = mine[0] == other[0];
        equal &= mine[1] == other[1];
    }
    equal
}

/// データ等価（00aaa9a0 / 00ab8ea0 の共通形）:
/// 基底等価が true のとき、値が等しければ 1、違えば 0 に書き換える。
pub fn data_value_eq(base_equal: bool, mine: i32, other: i32) -> i32 {
    let mut equal = base_equal as i32;
    if base_equal {
        equal = if mine == other { 1 } else { 0 };
    }
    equal
}

/// 00ab5f70: 基底等価かつ値等価なら 1、それ以外は 0。
pub fn data_value_eq_flag(base_equal: bool, mine: i32, other: i32) -> i32 {
    if base_equal && other == mine {
        1
    } else {
        0
    }
}

/// 00aad6b0: 基底等価が true のとき、位置 3 成分と補助値の等価を & で重ねる。
pub fn pos_property_eq(
    base_equal: bool,
    mine_pos: [f32; 3],
    other_pos: [f32; 3],
    mine_extra: i32,
    other_extra: i32,
) -> bool {
    let mut r = base_equal;
    if r {
        r = mine_pos[0] == other_pos[0] && mine_pos[1] == other_pos[1] && mine_pos[2] == other_pos[2];
        let t = mine_extra;
        r &= t == other_extra;
    }
    r
}

/// 00aaf880: 資源があり、その値取得が真なら true。
pub fn resource_ready(has_resource: bool, value_ready: bool) -> bool {
    if has_resource && value_ready {
        return true;
    }
    false
}

/// 00aa6770: ファイルを開くシームが成功したら保存シームを呼び、結果を返す。
pub fn load_then_save(open_ok: bool, save: &mut dyn FnMut() -> bool) -> bool {
    let mut ok = false;
    if open_ok {
        ok = save();
    }
    ok
}

/// 00ab8e80: 最終位置リセットの委譲。
pub fn reset_last_position(reset: &mut dyn FnMut()) {
    reset();
}

/// 00ab8e50: フィールドへ格納してから基底リセットを呼ぶ。
pub struct StoreThenReset {
    pub f54: u32,
}

pub fn store_then_reset(s: &mut StoreThenReset, arg: u32, reset: &mut dyn FnMut()) {
    s.f54 = arg;
    reset();
}

/// 00ab8e60: 基底リセット→外部呼び出しの順。
pub fn reset_then_external(reset: &mut dyn FnMut(), external: &mut dyn FnMut()) {
    reset();
    external();
}

/// 00aa50d0: 更新呼び出し→グループ消去の順。
pub fn update_then_clear(update: &mut dyn FnMut(), clear: &mut dyn FnMut()) {
    update();
    clear();
}

/// 00aa6910: 基底初期化→4 フィールドを 0→基底後処理の順。
#[derive(Default)]
pub struct FourZero {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
}

pub fn init_four_zero(s: &mut FourZero, pre: &mut dyn FnMut(), post: &mut dyn FnMut()) {
    pre();
    s.a = 0;
    s.b = 0;
    s.c = 0;
    s.d = 0;
    post();
}

/// 00aaa070: アイテム消去シームの後にフラグへ 0x800 を立てる。
pub struct ClearThenFlag {
    pub flags: u32,
}

pub fn clear_then_flag(s: &mut ClearThenFlag, clear: &mut dyn FnMut()) {
    clear();
    s.flags |= 0x800;
}

/// 00aa5370: 基底生成の後に追加カウント 2 つを 0 にする。
#[derive(Default)]
pub struct ExtraCounts {
    pub extra_count: i32,
    pub extra_capacity: i32,
}

pub fn make_extra_counts() -> ExtraCounts {
    ExtraCounts { extra_count: 0, extra_capacity: 0 }
}

/// 生成＋初期化シーム＋フィールド写しの共通形（00aa7150 / 00aab1c0 など）。
pub struct CloneMade {
    pub value: i32,
    pub flags: i32,
}

pub fn make_with_init(
    init: &mut dyn FnMut(&mut CloneMade, i32),
    arg: i32,
    value: i32,
    flags: i32,
) -> CloneMade {
    let mut obj = CloneMade { value: 0, flags: 0 };
    init(&mut obj, arg);
    obj.value = value;
    obj.flags = flags;
    obj
}

/// 00ab7ed0 のラベル整形: 値で分岐する接尾辞を選んで「label = SUFFIX」を作る。
/// トレースの switch は 0..2 のみで default が無い（それ以外は未初期化バッファが返るため、
/// ここでは空文字列を返し、部分実装として STATUS に記録する）。
pub fn array_type_label(label: &str, value: u32) -> String {
    let suffix = match value {
        0 => "AT_VERTICES",
        1 => "AT_SPECIFICOBJS",
        2 => "AT_NODES",
        _ => return String::new(),
    };
    format!("{} = {}", label, suffix)
}

/// 00aa2ba0: 値を 0x10000 倍し、対象オブジェクトの語（マスク済み）と合成して
/// 低位・高位に分けて委譲先シームへ渡す。
pub fn compose_and_delegate(
    obj_word: i64,
    value: i32,
    delegate: &dyn Fn(i32, i32) -> i32,
) -> i32 {
    let total = (value as i64 as u64).wrapping_mul(0x10000)
        .wrapping_add((obj_word as u64) & 0xffffffffff00ffff);
    delegate(total as i32, (total >> 32) as i32)
}
