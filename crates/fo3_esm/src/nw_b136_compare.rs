//! 比較述語・転送・乱数・正規化など、シーム分離した行（B136 下書き）。
//! 呼び先や大域定数が同定できない箇所は名前付きシーム（引数）にする。
//! 評価順序と短絡はトレースどおりに保つ。

/// 破片エントリ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebrisEntry {
    pub field_00: i32,
    pub text: String,
    pub field_01: i32,
}

/// 「異なるか」を返す比較: 相手が別型（None）なら true、
/// 件数が違えば true、要素が None 同士でなければ各フィールドを
/// 順に比較し、どれか違えば true、最後まで同じなら false。
pub fn debris_differs(
    mine: &[Option<DebrisEntry>],
    other: Option<&[Option<DebrisEntry>]>,
) -> bool {
    let theirs = match other {
        None => return true,
        Some(t) => t,
    };
    if theirs.len() != mine.len() {
        return true;
    }
    let mut i = 0usize;
    while i < theirs.len() {
        let item_a = &theirs[i];
        let item_b = &mine[i];
        match (item_a, item_b) {
            (None, Some(_)) => return true,
            (Some(_), None) => return true,
            (Some(a), Some(b)) => {
                if a.field_00 != b.field_00 {
                    return true;
                }
                if a.text != b.text {
                    return true;
                }
                if a.field_01 != b.field_01 {
                    return true;
                }
            }
            (None, None) => {}
        }
        i += 1;
    }
    false
}

/// ソート用要素。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SortElem {
    pub elem_type: i32,
    pub text: String,
}

/// 要素比較: 型が大きい方が -1、小さい方が 1、同型なら strcmp 順。
pub fn compare_elems(a: &SortElem, b: &SortElem) -> i32 {
    let atype = a.elem_type;
    let btype = b.elem_type;
    if atype > btype {
        return -1;
    }
    if atype < btype {
        return 1;
    }
    strcmp_bytes(a.text.as_bytes(), b.text.as_bytes())
}

/// strcmp 相当: バイト列を符号なしで比較し、差の符号を返す。
pub fn strcmp_bytes(a: &[u8], b: &[u8]) -> i32 {
    let mut i = 0usize;
    loop {
        let ca = if i < a.len() { a[i] } else { 0 };
        let cb = if i < b.len() { b[i] } else { 0 };
        if ca != cb {
            return ca as i32 - cb as i32;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}

/// 話者アクティベータの差異判定: 別型なら true、基底比較シームが
/// 真なら true、フィールドが違えば true、そうでなければ false。
pub fn activator_differs(
    other: Option<i32>,
    mut base_differs: impl FnMut() -> bool,
    my_field: i32,
) -> bool {
    let other = match other {
        None => return true,
        Some(v) => v,
    };
    if base_differs() {
        return true;
    }
    if my_field != other {
        return true;
    }
    false
}

/// フォーム探査: 型と2つのフラグシーム値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FormProbe {
    pub form_type: u8,
    pub flag_a: bool,
    pub flag_b: bool,
}

/// form があり、型が 0x16 で、両フラグが真なら true。
pub fn form_is_type_with_flag(form: Option<&FormProbe>) -> bool {
    let mut result = false;
    if let Some(f) = form {
        if f.form_type == 0x16 && f.flag_a && f.flag_b {
            result = true;
        }
    }
    result
}

/// 参照→アクタの2段述語: 両段のシーム値が順に真で、
/// 3段目が偽なら true。
pub fn ref_actor_predicate(actor: Option<(bool, bool)>) -> bool {
    let mut result = false;
    if let Some((test_a, test_b)) = actor {
        if test_a && !test_b {
            result = true;
        }
    }
    result
}

/// 追加データのビット 0x80 判定。
pub fn extra_bit_set(owner: Option<u32>) -> bool {
    let mut result = false;
    if let Some(bits) = owner {
        if (bits & 0x80) != 0 {
            result = true;
        }
    }
    result
}

/// 部分コード判定: 相手があればコードを見て、0xfe なら true、
/// 0xff でなければ false、0xff または相手なしなら自フラグを返す。
pub fn part_code_predicate(flags_99: u8, other: Option<u8>) -> bool {
    let flag = (flags_99 >> 1) & 1;
    if let Some(r) = other {
        if r == 0xfe {
            return true;
        }
        if r != 0xff {
            return false;
        }
    }
    flag != 0
}

/// 2倍＋ビット＋4 の計算: result = seam(value)、result += result、
/// result += (field_0c & 1) + 4、0x0C 超なら 0x0C に丸めて返す。
pub fn doubled_plus_bit(field_0c: i32, value: i32, mut seam: impl FnMut(i32) -> i32) -> i32 {
    let mut result = seam(value);
    result += result;
    let bit = field_0c & 1;
    result += bit + 4;
    if 0x0c < result {
        result = 0x0c;
    }
    result
}

/// 引数順を入れ替えて比較シームへ転送する。
pub fn compare_forwarded(value: i32, target: f32, mut compare: impl FnMut(f32, i32) -> i32) -> i32 {
    compare(target, value)
}

/// ID 0x3D のフォームを検索シームで引いて返す。
pub fn lookup_fixed_form<T>(mut lookup: impl FnMut(u32) -> Option<T>) -> Option<T> {
    lookup(0x3d)
}

/// 有効でなければ false、有効なら5引数転送シームの結果を返す。
pub fn conditional_forward(
    enabled: bool,
    args: (u32, u32, u32, u32, u32),
    mut forward: impl FnMut(u32, u32, u32, u32, u32) -> bool,
) -> bool {
    if !enabled {
        return false;
    }
    forward(args.0, args.1, args.2, args.3, args.4)
}

/// レコードの2フィールドを取り出して転送シームへ渡す。
pub fn record_forward<A, B, R>(
    object: A,
    target: &B,
    input: A,
    mut forward: impl FnMut(A, &B, A) -> R,
) -> R {
    forward(object, target, input)
}

/// 2つのシーム呼び出しの合計を u16 で返す（呼び出し順序どおり）。
pub fn sum_two_calls(first: u16, second: u16) -> u16 {
    let mut total = first;
    total = total.wrapping_add(second);
    total
}

/// 添字が 255 なら -1、そうでなければシーム (2, index) の結果。
pub fn indexed_or_minus_one(index: i32, mut seam: impl FnMut(i32, i32) -> i32) -> i32 {
    if index == 255 {
        return -1;
    }
    seam(2, index)
}

