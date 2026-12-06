//! B138 行グループ C（台帳 S015）: サイズ計算の族（内部サイズ関数＋
//! バージョン条件の加算）、述語、単純なフィールド操作の行群。
//! 内部サイズ関数とストリームのバージョン取得はシームとして分離し、
//! 閾値定数と加算量はトレースの定数をそのまま使う。

/// サイズ族共通の形: 内部サイズ + 条件加算。
fn size_with(size_of: &mut dyn FnMut(i32) -> u32, arg: i32, cond: bool, extra: u32) -> u32 {
    let mut size = size_of(arg);
    if cond {
        size += extra;
    }
    size
}

// ---- S015:17 — バージョン >= 0x37 で +4。
pub fn s015_17_size(arg: i32, version: u32, size_of: &mut dyn FnMut(i32) -> u32) -> u32 {
    size_with(size_of, arg, version >= 0x37, 4)
}

// ---- S015:60 — 無条件で +4（u16 戻り）。
pub fn s015_60_size(value: i32, size_of: &mut dyn FnMut(i32) -> u16) -> u16 {
    size_of(value) + 4
}

// ---- S015:195 — 無条件で +1。
pub fn s015_195_size(value: i32, size_of: &mut dyn FnMut(i32) -> u32) -> u32 {
    size_of(value) + 1
}

// ---- S015:223 — 無条件で +0x24。
pub fn s015_223_size(value: i32, size_of: &mut dyn FnMut(i32) -> i32) -> i32 {
    size_of(value) + 0x24
}

// ---- S015:136 — レベル >= 113 で +4。
pub fn s015_136_size(value: i32, level: u32, size_of: &mut dyn FnMut(i32) -> u32) -> u32 {
    size_with(size_of, value, level >= 113, 4)
}

// ---- S015:187 — (内部サイズ + 4) を u16 化し、バージョン >= 64 で +8。
pub fn s015_187_size(arg: i32, version: u32, size_of: &mut dyn FnMut(i32) -> u32) -> u32 {
    let mut size = (size_of(arg) + 4) as u16 as u32;
    if version >= 64 {
        size += 8;
    }
    size
}

// ---- S015:87 — バージョン >= 0x6e で +4。
pub fn s015_87_size(arg: i32, version: u32, size_of: &mut dyn FnMut(i32) -> u32) -> u32 {
    size_with(size_of, arg, version >= 0x6e, 4)
}

// ---- S015:250 — (別系統サイズ + 5) を u16 化し、フィールド4c が 0 なら +0x1c。
pub fn s015_250_size(arg: i32, f4c: i32, size_of: &mut dyn FnMut(i32) -> u32) -> u32 {
    let mut size = (size_of(arg) + 5) as u16 as u32;
    if f4c == 0 {
        size += 0x1c;
    }
    size
}

// ---- S015:75 — バージョン >= 0x2a で +2、子があれば子のサイズを加算。
pub fn s015_75_size(
    arg: i32,
    version: u32,
    child_size: Option<&mut dyn FnMut() -> u32>,
    size_of: &mut dyn FnMut(i32) -> u32,
) -> u32 {
    let mut size = size_of(arg);
    if version >= 0x2a {
        size += 2;
    }
    if let Some(child) = child_size {
        size += child();
    }
    size
}

// ---- S015:273 — バージョン >= 0x72 なら 9、それ以外は 5。
pub fn s015_273_pick(version: u32) -> i32 {
    if version >= 0x72 {
        9
    } else {
        5
    }
}

// ---- S015:212 — サイズ取得 (0, フィールド1c) の結果に +8。
pub fn s015_212_size(f1c: i32, get_size: &mut dyn FnMut(i32, i32) -> u32) -> u32 {
    get_size(0, f1c) + 8
}

// ---- S015:242 — 型が 2 またはフラグ5が真なら 0、それ以外は 1。
pub fn s015_242_code(ty: i32, flag5: &mut dyn FnMut() -> bool) -> i32 {
    if ty == 2 || flag5() {
        return 0;
    }
    1
}

// ---- S015:178 — リンクがあればそのフラグ読み >> 16、無ければ 0。
pub fn s015_178_flags(link_read: Option<&mut dyn FnMut() -> u32>) -> u32 {
    if let Some(read) = link_read {
        return read() >> 16;
    }
    0
}

// ---- S015:165 — 状態 0 かつ対象と効果が両方あれば 1、それ以外は 0。
pub fn s015_165_ready(state: i32, has_target: bool, has_effect: bool) -> u8 {
    if state == 0 && has_target && has_effect {
        return 1;
    }
    0
}

// ---- S015:241 — (フィールド08 >> 5) のビット反転の下位1ビット。
pub fn s015_241_bit(f08: u32) -> u8 {
    (!(f08 >> 5) as u8) & 1
}

// ---- S015:186 — 述語: 第1 == 0 かつ第2あり かつ資源あり かつ無効でなく
// かつ資源が番人値でない、の全てを満たすとき真。
pub fn s015_186_pred(first: i32, has_second: bool, resource: usize, disabled: bool, sentinel: usize) -> bool {
    first == 0 && has_second && resource != 0 && !disabled && resource != sentinel
}

// ---- S015:266 — ハンドルがあれば変換し、変換結果の有無を返す。
pub fn s015_266_has(handle: Option<usize>, convert: &mut dyn FnMut(usize) -> usize) -> bool {
    let a = match handle {
        Some(h) => convert(h),
        None => 0,
    };
    a != 0
}

// ---- S015:86 — ソースがあればそのフィールド3c を自分のフィールド0c へ写す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x86 {
    pub f0c: i32,
}
pub fn s015_86_copy(obj: &mut S015x86, source_f3c: Option<i32>) {
    if let Some(v) = source_f3c {
        obj.f0c = v;
    }
}

// ---- S015:176 — 参照があれば (0) で問い合わせて結果を返し、無ければ 0。
pub fn s015_176_query(receiver: Option<&mut dyn FnMut(i32) -> i32>) -> i32 {
    if let Some(r) = receiver {
        return r(0);
    }
    0
}

// ---- S015:156 — 型問い合わせ結果が 0 でないかを返す（アドレス定数は
// 未同定のため問い合わせ自体をシーム化）。
pub fn s015_156_is(object: usize, query: &mut dyn FnMut(usize) -> i32) -> bool {
    query(object) != 0
}

// ---- S015:70 — 値がフィールド28 と一致すれば消して真を返す行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x70 {
    pub f28: i32,
}
pub fn s015_70_clear(obj: &mut S015x70, value: i32) -> bool {
    let mut result = false;
    if value == obj.f28 {
        obj.f28 = 0;
        result = true;
    }
    result
}

// ---- S015:10 — 名前引きで得たインデックスが -1 でなければ記録する行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x10 {
    pub index18: i32,
    pub value1c: i32,
}
pub fn s015_10_store(obj: &mut S015x10, argument: i32, value: i32, find: &mut dyn FnMut(i32) -> i32) -> bool {
    let index = find(argument);
    if index != -1 {
        obj.index18 = index;
        obj.value1c = value;
    }
    index != -1
}

// ---- S015:325 — 期待値と一致すれば値を 0 に戻しリセットを呼ぶ行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x325 {
    pub value: i32,
}
pub fn s015_325_reset(obj: &mut S015x325, expected: i32, reset: &mut dyn FnMut(i32)) -> bool {
    let mut changed = false;
    if expected == obj.value {
        obj.value = 0;
        changed = true;
        reset(1);
    }
    changed
}

// ---- S015:37 — 出力ポインタがあれば既定値を書き、常に真を返す行。
pub fn s015_37_defaults(scale: Option<&mut f32>, offset: Option<&mut i32>) -> bool {
    if let Some(s) = scale {
        *s = 1.0;
    }
    if let Some(o) = offset {
        *o = 0;
    }
    true
}

// ---- S015:39 — 型が 0x10 で、内側フラグの bit2 が立ち bit1 が立たなければ 1。
pub fn s015_39_pred(ty: i32, inner_flags: u32) -> i32 {
    if ty == 0x10 {
        let f = inner_flags;
        if ((f >> 2) & 1) != 0 && ((f >> 1) & 1) == 0 {
            return 1;
        }
    }
    0
}

// ---- S015:228 — フィールド4c が -1 なら別経路で問い合わせる行。
pub struct S015x228 {
    pub f4c: i32,
    pub f48: i32,
}
pub fn s015_228_query(
    obj: &S015x228,
    query_alt: &mut dyn FnMut(i32) -> i32,
    query_main: &mut dyn FnMut(i32, i32) -> i32,
) -> i32 {
    let value = obj.f4c;
    if value == -1 {
        return query_alt(obj.f48);
    }
    query_main(value, 0)
}

// ---- S015:44 — 内部判定が真なら状態リセット (1) を呼ぶ行。
pub fn s015_44_dispatch(value: usize, inner: &mut dyn FnMut(usize) -> bool, reset: &mut dyn FnMut(i32)) -> bool {
    let result = inner(value);
    if result {
        reset(1);
    }
    result
}

// ---- S015:103 — 有効化し、reset 指定時のみリセット関数 (0.0) を呼ぶ行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x103 {
    pub active: bool,
}
pub fn s015_103_activate(obj: &mut S015x103, reset: bool, reset_fn: &mut dyn FnMut(f32)) {
    obj.active = true;
    if reset {
        reset_fn(0.0);
    }
}

// ---- S015:225 — 引数を保持し、型コード 0x18/0x1a のときフラグ 0x100 を立てる行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x225 {
    pub f3c: usize,
    pub f18: u32,
}
pub fn s015_225_store(obj: &mut S015x225, arg: Option<(usize, u32)>) {
    obj.f3c = arg.map(|a| a.0).unwrap_or(0);
    if let Some((_, code)) = arg {
        if code == 0x18 || code == 0x1a {
            obj.f18 |= 0x100;
        }
    }
}

// ---- S015:305 — フィールド18 の bit7 またはフィールド44 非零で適用を呼ぶ行。
pub fn s015_305_maybe(f18: u32, f44: i32, apply: &mut dyn FnMut(f32, bool)) {
    let bit = (f18 >> 7) as u8;
    if (bit & 1) != 0 || f44 != 0 {
        apply(0.0, true);
    }
}

// ---- S015:474 — 経過を加算し、持ち主が有効な間だけ真を返す行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x474 {
    pub elapsed: f32,
    pub threshold: f32,
    pub triggered: bool,
}
pub fn s015_474_tick(obj: &mut S015x474, delta: f32, owner_state: Option<(bool, bool)>) -> bool {
    obj.elapsed += delta;
    if let Some((active, blocked)) = owner_state {
        if active && !blocked {
            if obj.elapsed > obj.threshold {
                obj.triggered = true;
            }
            return true;
        }
    }
    false
}

// ---- S015:76 — 3成分へ定数 0.1428767293691635 を掛ける行（倍精度→単精度）。
pub fn s015_76_scale(dst: &mut crate::b138_seams::Vec3f, src: &crate::b138_seams::Vec3f) {
    dst.x = (src.x as f64 * 0.1428767293691635) as f32;
    dst.y = (src.y as f64 * 0.1428767293691635) as f32;
    dst.z = (src.z as f64 * 0.1428767293691635) as f32;
}

// ---- S015:436 — 乱数ベクトルの3成分へ定数 6.999040126800537 を掛けて書く行。
pub fn s015_436_write(result: &mut [f32; 3], next_vec: &mut dyn FnMut() -> crate::b138_seams::Vec3f) {
    let v = next_vec();
    result[0] = v.x * 6.999040126800537;
    result[1] = v.y * 6.999040126800537;
    result[2] = v.z * 6.999040126800537;
}

// ---- S015:211 — 保持オブジェクトの3成分へ同定数を掛けて出力へ書く行。
pub fn s015_211_write(out: &mut crate::b138_seams::Vec3f, src: Option<&crate::b138_seams::Vec3f>) {
    if let Some(p) = src {
        out.x = p.x * 6.999040126800537;
        out.y = p.y * 6.999040126800537;
        out.z = p.z * 6.999040126800537;
    }
}

