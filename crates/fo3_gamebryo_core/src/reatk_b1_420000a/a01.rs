//! a01: 型変換検索・null安全ゲッタ・セルキャッシュ・フラグ切替・
//! シングルトン・生成・大域コピー・後片付け・TLSディスパッチの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a01.rs

#[cfg(test)]
#[path = "a01_tests.rs"]
mod tests;

// ================= 0x0043bc60 =================
/// id から対象型への変換検索（0x0043bc60）。変換はシーム（失敗時 0）。
pub fn cast_lookup(id: u32, resolve: &mut dyn FnMut(u32) -> u32) -> u32 {
    resolve(id)
}

// ================= 0x00432b00 =================
/// バイト値ホルダ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ByteHolder {
    /// 値バイト。
    pub value: u8,
}

/// バイトゲッタ（0x00432b00）: 自身があれば値、無ければ大域フォール
/// バックへ 0 を書いてそれを返す。
pub fn byte_getter(this: Option<&ByteHolder>, fallback: &mut u8) -> u8 {
    if let Some(h) = this {
        return h.value;
    }
    *fallback = 0;
    *fallback
}

// ================= 0x00432b20 =================
/// 浮動値ホルダ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatHolder {
    /// 値。
    pub value: f32,
}

/// 浮動ゲッタ（0x00432b20）: バイト版と同じトレース（0.0 で初期化）。
pub fn float_getter(this: Option<&FloatHolder>, fallback: &mut f32) -> f32 {
    if let Some(h) = this {
        return h.value;
    }
    *fallback = 0.0;
    *fallback
}

// ================= 0x00435750 =================
/// セル取得（0x00435750）: キャッシュがあればそれを返し、座標のどちら
/// かが 0x7fffffff なら 0、そうでなければ座標で検索する。
pub fn cached_cell(cached: u32, x: i32, y: i32, lookup: &mut dyn FnMut(i32, i32) -> u32) -> u32 {
    if cached != 0 {
        return cached;
    }
    if x == 0x7fff_ffff || y == 0x7fff_ffff {
        return 0;
    }
    lookup(x, y)
}

// ================= 0x004371b0 =================
/// 名前取得（0x004371b0）: フラグ bit0 があれば実名、無ければ既定名。
pub fn form_name<'a>(flags: u8, name: &'a str, default_name: &'a str) -> &'a str {
    if flags & 1 != 0 {
        return name;
    }
    default_name
}

// ================= 0x00433540 =================
/// リスト内包判定（0x00433540）: 先頭から走査し一致すれば true。
pub fn list_contains(items: &[u32], value: u32) -> bool {
    for &item in items {
        if item == value {
            return true;
        }
    }
    false
}

// ================= 0x004338f0 =================
/// 子があれば子へ、無ければ他方へ転送（0x004338f0）。
pub fn dispatch_child_or_other(child: u32, child_call: &mut dyn FnMut(u32), other_call: &mut dyn FnMut()) {
    if child != 0 {
        child_call(child);
    } else {
        other_call();
    }
}

// ================= 0x00432cb0 =================
/// エントリ集合。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EntrySet {
    /// +0x60 のマスク。
    pub mask: u32,
}

/// エントリ集合の初期化（0x00432cb0）: 6 エントリを順に初期化（シーム）
/// し、最後にマスクへ 0x3f を書く。
pub fn entry_set_init(set: &mut EntrySet, init: &mut dyn FnMut(usize)) {
    for i in 0..6 {
        init(i);
    }
    set.mask = 0x3f;
}

// ================= 0x00434490 =================
/// 配列保持オブジェクト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArrObj {
    /// +0xa0 の配列。
    pub arr: Vec<i32>,
}

/// 結果配列の要素（0x00434490）: オブジェクトがあれば要素、無ければ 0。
pub fn result_array_value(obj: Option<&ArrObj>, index: usize) -> i32 {
    if let Some(o) = obj {
        return o.arr[index];
    }
    0
}

// ================= 0x00435310 =================
/// 参照数チェック（0x00435310）: ロード（シーム）したオブジェクトの
/// 参照数が extra+2 以下なら解放（シーム）して true、他は false。
pub fn refcount_check(
    load: &mut dyn FnMut() -> Option<(u32, i32)>,
    extra: u32,
    release: &mut dyn FnMut(u32),
) -> bool {
    if let Some((obj, rc)) = load() {
        if (rc as i64) <= (extra as i64) + 2 {
            release(obj);
            return true;
        }
    }
    false
}

// ================= 0x004375a0 =================
/// 切替対象の大域フラグ対。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToggleGlobals {
    /// 入力側フラグ。
    pub flag_a: u8,
    /// 出力側フラグ。
    pub flag_b: u8,
}

/// フラグ切替（0x004375a0）: b = (flag_a==0) を flag_a へ書き、管理
/// オブジェクトのフラグ bit0 があればその子対象、無ければ既定対象を
/// 選び、対象があればそのバイトへ !b を書く。最後に flag_b = !b。
pub fn toggle_flag(
    g: &mut ToggleGlobals,
    manager: Option<(u8, u32)>,
    default_target: u32,
    set_byte: &mut dyn FnMut(u32, bool),
) {
    let b = g.flag_a == 0;
    g.flag_a = b as u8;
    let target = match manager {
        Some((flags, sub)) if flags & 1 != 0 => sub,
        _ => default_target,
    };
    if target != 0 {
        set_byte(target, !b);
    }
    g.flag_b = (!b) as u8;
}

// ================= 0x00432f70 =================
/// シングルトン取得（0x00432f70）: スロットがあればそれ、無ければ
/// 生成（シーム）して返す。本体はスロットへ書き戻さない（トレースどおり）。
pub fn singleton_get(slot: &mut u32, create: &mut dyn FnMut() -> u32) -> u32 {
    if *slot != 0 {
        return *slot;
    }
    create()
}

// ================= 0x004336a0 =================
/// グリッド内包判定（0x004336a0）: 全セルを走査し一致すれば true。
pub fn grid_contains(cells: &[u32], wanted: u32) -> bool {
    for &c in cells {
        if c == wanted {
            return true;
        }
    }
    false
}

// ================= 0x0043be50 =================
/// フォーム生成（0x0043be50）: フォームがあり型が 0x33 のときだけ進む。
/// ワールドがあれば位置からセルを引き直し（座標は float→int 変換後に
/// >>12）、セルがあれば生成（シーム、固定引数は全て 0）する。
pub fn spawn_form(
    form_type: Option<u8>,
    has_world: bool,
    position: [f32; 3],
    angle: [f32; 2],
    mut cell: u32,
    world_lookup: &mut dyn FnMut(i32, i32) -> u32,
    create: &mut dyn FnMut(u32, [f32; 3], f32, f32) -> u32,
) -> u32 {
    let mut result = 0u32;
    if let Some(t) = form_type {
        if t == 0x33 {
            if has_world {
                let x = position[0] as i32;
                let y = position[1] as i32;
                cell = world_lookup(x >> 12, y >> 12);
            }
            if cell != 0 {
                result = create(cell, position, angle[0], angle[1]);
            }
        }
    }
    result
}

// ================= 0x00432fe0 =================
/// 大域浮動ソース。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatGlobals {
    /// 第 1 ソース。
    pub a: f32,
    /// 第 2 ソース。
    pub b: f32,
    /// 第 3 ソース（5 箇所へ複写される）。
    pub c: f32,
}

/// 大域浮動コピー（0x00432fe0）: out = [a, b, c, c, c, c, c] の順で書く。
pub fn copy_globals(src: &FloatGlobals, out: &mut [f32; 7]) {
    out[0] = src.a;
    out[1] = src.b;
    let v = src.c;
    out[2] = v;
    out[3] = v;
    out[4] = v;
    out[5] = v;
    out[6] = v;
}

/// バイトゲッタの所有者ラッパは byte_getter 本体と同じ。
/// 浮動ゲッタの所有者ラッパは float_getter 本体と同じ。

// ================= 0x0042f3c0 =================
/// エントリ後片付け（0x0042f3c0）: 各エントリのアイテムがあれば、その
/// カウントが 0 になるまで処理（シーム）を繰り返してから解放する。
/// 全エントリ後にエントリ配列を解放し、インデックスを解放する。
#[allow(clippy::too_many_arguments)]
pub fn cleanup_entries(
    items: &[u32],
    count_of: &mut dyn FnMut(u32) -> u32,
    process: &mut dyn FnMut(u32),
    free: &mut dyn FnMut(u32),
    entries_token: u32,
    index: u32,
    release_index: &mut dyn FnMut(u32),
) {
    for &item in items {
        if item != 0 {
            while count_of(item) != 0 {
                process(item);
            }
            free(item);
        }
    }
    free(entries_token);
    release_index(index);
}

// ================= 0x004338d0 =================
/// フラグ消去つき転送（0x004338d0）: 先に大域フラグへ 0 を書き、子が
/// あれば子へ、無ければ他方へ転送する。
pub fn clear_flag_dispatch(flag: &mut i32, child: u32, child_call: &mut dyn FnMut(u32), other_call: &mut dyn FnMut()) {
    *flag = 0;
    if child != 0 {
        child_call(child);
    } else {
        other_call();
    }
}

// ================= 0x00430fa0 =================
/// TLS コンテキスト経由ディスパッチ（0x00430fa0）: コンテキストを取得
/// （無ければ生成）し、(first, first, second) でディスパッチ（シーム）
/// した結果を後処理（シーム）へ渡す。
pub fn tls_dispatch(
    get: &mut dyn FnMut() -> u32,
    create: &mut dyn FnMut() -> u32,
    dispatch: &mut dyn FnMut(u32, u32, u32, u32) -> u32,
    finish: &mut dyn FnMut(u32, u32),
    first: u32,
    second: u32,
) {
    let mut ctx = get();
    if ctx == 0 {
        ctx = create();
    }
    let result = dispatch(ctx, first, first, second);
    finish(ctx, result);
}
