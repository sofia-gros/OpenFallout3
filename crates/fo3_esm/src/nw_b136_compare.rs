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

/// 非 null アイテム数（正典の件数数え上げと同じ）。
fn count_items(list: &[Option<DebrisEntry>]) -> usize {
    let mut count = 0usize;
    for node in list {
        if node.is_some() {
            count += 1;
        }
    }
    count
}

/// 「異なるか」を返す比較: 相手が別型（None）なら true、
/// 非 null アイテム数（件数数え上げ）が違えば true、そうでなければ
/// 相手側リストの長さで走査を駆動し、各要素を順に比較して
/// どれか違えば true、最後まで同じなら false。
/// 自リスト末尾の余分な null ノードは結果に影響しない。
/// 相手側が残っているのに自リストが尽きた位置の要素は、
/// 正典では終端側の読みになるため None として扱う。
pub fn debris_differs(
    mine: &[Option<DebrisEntry>],
    other: Option<&[Option<DebrisEntry>]>,
) -> bool {
    let theirs = match other {
        None => return true,
        Some(t) => t,
    };
    if count_items(theirs) != count_items(mine) {
        return true;
    }
    let mut i = 0usize;
    while i < theirs.len() {
        let item_a = &theirs[i];
        let item_b: &Option<DebrisEntry> = if i < mine.len() { &mine[i] } else { &None };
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
/// （2フラグ版は隣接行専用: 第2条件は別関数の呼出結果シーム。）
pub fn form_is_type_with_flag(form: Option<&FormProbe>) -> bool {
    let mut result = false;
    if let Some(f) = form {
        if f.form_type == 0x16 && f.flag_a && f.flag_b {
            result = true;
        }
    }
    result
}

/// 単一フラグ版: form があり、型が 0x16 で、フラグ bit17
/// （`flag_a` がその値）だけが真なら true。第2条件は存在しない。
pub fn form_is_type_with_single_flag(form: Option<&FormProbe>) -> bool {
    let mut result = false;
    if let Some(f) = form {
        if f.form_type == 0x16 && f.flag_a {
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

/// 武器本体の比較データ。パート比較と基底比較は仮想呼出のため、
/// その結果をシーム値として保持する（評価は呼出側が正典順に行う）。
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponBodyData {
    /// 基底比較シームの結果（真なら異なる）。
    pub base_differs: bool,
    /// パート +0x18c の比較シーム結果。
    pub part_18c_differs: bool,
    /// パート +0x1bc の比較シーム結果。
    pub part_1bc_differs: bool,
    /// パート +0x1a4 の比較シーム結果。
    pub part_1a4_differs: bool,
    pub field_1d4: i32,
    pub field_1f8: i32,
    pub field_1fc: i32,
    /// 名前文字列（None は null データ）。
    pub name: Option<String>,
    /// +0x0f4 から 0x88 バイトのブロック（バイト比較対象）。
    pub block_0f4: [u8; 0x88],
    /// +0x17c から 0x10 バイトのブロック（バイト比較対象）。
    pub block_17c: [u8; 0x10],
    pub field_1d8: i32,
    pub field_1dc: i32,
    pub field_1e0: i32,
    pub field_1e4: i32,
    pub field_1e8: i32,
    pub field_1ec: i32,
    pub field_1f0: i32,
    pub field_1f4: i32,
    pub field_208: i32,
}

impl Default for WeaponBodyData {
    fn default() -> Self {
        WeaponBodyData {
            base_differs: false,
            part_18c_differs: false,
            part_1bc_differs: false,
            part_1a4_differs: false,
            field_1d4: 0,
            field_1f8: 0,
            field_1fc: 0,
            name: None,
            block_0f4: [0; 0x88],
            block_17c: [0; 0x10],
            field_1d8: 0,
            field_1dc: 0,
            field_1e0: 0,
            field_1e4: 0,
            field_1e8: 0,
            field_1ec: 0,
            field_1f0: 0,
            field_1f4: 0,
            field_208: 0,
        }
    }
}

/// 名前比較: 両方 null なら 0、自分のデータが null なら -1、
/// 相手のデータが null なら 1、それ以外は大文字小文字を
/// 区別しない文字列比較の符号を返す。
pub fn bs_string_compare(mine: Option<&str>, other: Option<&str>) -> i32 {
    match (mine, other) {
        (None, None) => 0,
        (None, Some(_)) => -1,
        (Some(_), None) => 1,
        (Some(a), Some(b)) => {
            let ab = a.as_bytes();
            let bb = b.as_bytes();
            let mut i = 0usize;
            loop {
                let ca = if i < ab.len() { ab[i] } else { 0 };
                let cb = if i < bb.len() { bb[i] } else { 0 };
                let la = ca.to_ascii_lowercase();
                let lb = cb.to_ascii_lowercase();
                if la != lb {
                    return la as i32 - lb as i32;
                }
                if ca == 0 {
                    return 0;
                }
                i += 1;
            }
        }
    }
}

/// 武器本体の「異なるか」比較チェーン（forceinline 本体そのもの）。
/// 型キャスト結果が null なら true。続いて基底比較、パート比較
/// （18c、1bc、1a4 の順）、フィールド 1d4・1f8・1fc、名前比較、
/// ブロック 0f4（0x88 バイト）と 17c（0x10 バイト）のバイト比較、
/// フィールド 1d8・1dc・1e0・1e4・1e8・1ec・1f0・1f4 の順に判定し、
/// 最後に 208 の不一致を返す。
pub fn body_forward(mine: &WeaponBodyData, other: Option<&WeaponBodyData>) -> bool {
    let other = match other {
        None => return true,
        Some(o) => o,
    };
    if mine.base_differs {
        return true;
    }
    if mine.part_18c_differs {
        return true;
    }
    if mine.part_1bc_differs {
        return true;
    }
    if mine.part_1a4_differs {
        return true;
    }
    if mine.field_1d4 != other.field_1d4 {
        return true;
    }
    if mine.field_1f8 != other.field_1f8 {
        return true;
    }
    if mine.field_1fc != other.field_1fc {
        return true;
    }
    if bs_string_compare(mine.name.as_deref(), other.name.as_deref()) != 0 {
        return true;
    }
    if mine.block_0f4 != other.block_0f4 {
        return true;
    }
    if mine.block_17c != other.block_17c {
        return true;
    }
    if mine.field_1d8 != other.field_1d8 {
        return true;
    }
    if mine.field_1dc != other.field_1dc {
        return true;
    }
    if mine.field_1e0 != other.field_1e0 {
        return true;
    }
    if mine.field_1e4 != other.field_1e4 {
        return true;
    }
    if mine.field_1e8 != other.field_1e8 {
        return true;
    }
    if mine.field_1ec != other.field_1ec {
        return true;
    }
    if mine.field_1f0 != other.field_1f0 {
        return true;
    }
    if mine.field_1f4 != other.field_1f4 {
        return true;
    }
    mine.field_208 != other.field_208
}

