//! 末尾ステージング領域の計算群。
//!
//! 4 引数構築の委譲、境界保持体の既定値、状態コピーの非整列読み、
//! 名前表の選択、二分探索による近似、部分取り出しの分岐、
//! 複製確保のパターンを記述する。

/// 4 引数で内部構築（シーム）を呼び、第 1 引数をそのまま返す。
pub fn construct_return_first<T>(first: T, call: impl FnOnce()) -> T {
    call();
    first
}

/// 境界保持体の既定値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundHolderDefaults {
    /// 第 1 値（最大値）。
    pub v04: f32,
    /// 第 2 値（最大値）。
    pub v08: f32,
    /// 第 3 値（最大値）。
    pub v0c: f32,
    /// 整数値 0 の群の個数相当。個別フィールドはテストで確認する。
    pub zero_fields: [i32; 4],
    /// 0xffff の単語。
    pub word24: u16,
    /// 0xdeaddead の値。
    pub marker20: u32,
    /// 末尾の単語（0）。
    pub word26: u16,
}

/// 既定値を代入順序どおりに組み立てる。浮動小数 3 値は最大値。
pub fn bound_holder_defaults() -> BoundHolderDefaults {
    BoundHolderDefaults {
        v04: f32::MAX,
        v08: f32::MAX,
        v0c: f32::MAX,
        zero_fields: [0, 0, 0, 0],
        word24: 0xffff,
        marker20: 0xdead_dead,
        word26: 0,
    }
}

/// 状態コピーの結果。非整列位置から読んだ 3 値と、末尾 3 つ組のコピーを表す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyStateResult {
    /// 先頭ポインタ値（シームで得たもの）。
    pub head: usize,
    /// 0 にする 5 フィールドの後に置く値群。
    pub unaligned: [i32; 3],
    /// 3 つ組の第 3 要素（戻り値として返す対象）。
    pub last_triple_third: i32,
}

/// バイト列から非整列の 32 ビット値を読む（オフセット 3、7、11 用）。
fn read_unaligned_i32(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// 状態コピーの中核。先頭値をシームで得て 5 フィールドを 0 にし、
/// 元データのオフセット 3、7、11 から非整列に 3 値を読み、
/// オフセット 15 からの 3 つ組をコピーしてその第 3 要素を返す対象にする。
pub fn copy_state_from(source: &[u8], head: usize) -> CopyStateResult {
    CopyStateResult {
        head,
        unaligned: [
            read_unaligned_i32(source, 3),
            read_unaligned_i32(source, 7),
            read_unaligned_i32(source, 11),
        ],
        // 3 つ組はオフセット 15 から 12 バイト、その第 3 要素。
        last_triple_third: read_unaligned_i32(source, 15 + 8),
    }
}

/// 仮想呼び出しの委譲。先に下位処理（シーム）を実行し、
/// 委譲先があればその結果を返し、無ければ既定値 0 を返す。
/// （原典は委譲先が無い場合に関数の末尾へ落ちる未定義動作のため、
/// その経路は一致対象外として 0 を返す形で記録する。）
pub fn dispatch_with_fallback(
    arg: i32,
    pre: impl FnOnce(i32),
    delegate: Option<&dyn Fn(i32) -> f32>,
) -> f32 {
    pre(arg);
    match delegate {
        Some(f) => f(arg),
        None => 0.0,
    }
}

/// 名前表の選択結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameTable {
    /// 第 1 表。
    First,
    /// 第 2 表。
    Second,
    /// 第 3 表。
    Third,
    /// 真偽文字列。
    Boolean,
}

/// 種別から名前表を選ぶ。1、2、13 は第 1 表、10、11、12 は第 2 表、
/// 18 は第 3 表、それ以外は真偽文字列。
pub fn name_table_for_kind(kind: i32) -> NameTable {
    match kind {
        1 | 2 | 13 => NameTable::First,
        10 | 11 | 12 => NameTable::Second,
        18 => NameTable::Third,
        _ => NameTable::Boolean,
    }
}

/// 真偽文字列。0 でなければ "True"、0 なら "False"。
pub fn boolean_name(value: i32) -> &'static str {
    if value != 0 { "True" } else { "False" }
}

/// 2 項目の保存・読み込みの順序。先に第 1 項目、次に第 2 項目。
pub const SAVE_LOAD_FIELD_ORDER: &[&str] = &["field_0c", "field_10"];

/// 範囲保持体の既定値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeHolderDefaults {
    /// 単語（1）。
    pub word06: u16,
    /// バイト（先に 0、後に 3 へ上書き）。
    pub byte08: u8,
    /// 下限（-1000000）。
    pub float0c: f32,
    /// 上限（1000000）。
    pub float10: f32,
    /// 値 14（0）。
    pub float14: f32,
    /// 値 18（0）。
    pub float18: f32,
}

/// 既定値を代入順序どおりに組み立てる。バイトは 0 の後に 3 で上書きされる。
pub fn range_holder_defaults() -> RangeHolderDefaults {
    let mut d = RangeHolderDefaults {
        word06: 1,
        byte08: 0,
        float0c: -1_000_000.0,
        float10: 1_000_000.0,
        float14: 0.0,
        float18: 0.0,
    };
    d.byte08 = 3;
    d
}

/// 近似探索。二分探索を 23 回まで繰り返し、各成分へ同じ候補値を加えた
/// 4 成分を丸め（シーム）、第 1 成分の丸め結果が 11 未満なら上限を、
/// そうでなければ下限を候補値へ更新する。回数が尽きたらその時点で止まる。
/// 最後に `(下限 + 上限) * 係数 - 引算値` を返す。
#[allow(clippy::too_many_arguments)]
pub fn approximate_by_bisection(
    high_initial: f64,
    low_initial: f64,
    factor: f64,
    subtract: f64,
    base: [f64; 4],
    round_lane: impl Fn(f64) -> i64,
) -> f32 {
    let mut high = high_initial;
    let mut low = low_initial;
    let mut count: i32 = 23;
    loop {
        let f = (low + high) * factor;
        let p = [base[0] + f, base[1] + f, base[2] + f, base[3] + f];
        let rounded_x = round_lane(p[0]);
        let _ = (round_lane(p[1]), round_lane(p[2]), round_lane(p[3]));
        if (rounded_x as u64) < 11 {
            high = f;
            count -= 1;
            if count == 0 { break; }
        } else {
            low = f;
            count -= 1;
            if count == 0 { break; }
        }
    }
    ((low + high) * factor - subtract) as f32
}

/// 部分取り出しレコードのレイアウト定数。
pub const POP_RECORD_SIZE: usize = 0x80;
/// 種別フィールドのオフセット。
pub const POP_RECORD_TYPE_OFFSET: usize = 0x00;
/// 個数共用体のオフセット。
pub const POP_RECORD_COUNT_OFFSET: usize = 0x10;
/// 上限共用体のオフセット。
pub const POP_RECORD_LIMIT_OFFSET: usize = 0x14;

/// 部分取り出しの対象レコード（計算に使うフィールドのみ）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopRecord {
    /// 種別。
    pub record_type: u16,
    /// 第 2 単語。
    pub word02: u16,
    /// 表引きで得る値。
    pub field04: i32,
    /// 個数・オフセット・ノード添字の共用体（数値として保持）。
    pub count10: i32,
    /// ノード 10 の次添字。
    pub node10_next: Option<usize>,
    /// 上限共用体。
    pub limit14: u32,
    /// 単語 14。
    pub word14: u16,
    /// 単語 16。
    pub word16: u16,
    /// 単語 18。
    pub word18: u16,
    /// 単語 1a。
    pub word1a: u16,
    /// ノード 1c の次添字。
    pub node1c_next: Option<usize>,
    /// ノード 1c のフラグ。
    pub node1c_flag: i32,
    /// 単語 24。
    pub word24: u16,
    /// 単語 26。
    pub word26: u16,
    /// 値 30（種別 13 で進める対象）。
    pub value30: i32,
}

/// 部分取り出し。先に全体を出力へコピーし（呼び出し側で実施済みとして
/// ここでは表引き値だけを書き込む）、種別ごとに元を進めて戻り値を決める。
/// 種別 12 は専用処理（シーム）へ委ねる。
pub fn pop_part(
    src: &mut PopRecord,
    dst: &mut PopRecord,
    table_value: i32,
    type12_handler: impl FnOnce(&mut PopRecord) -> i32,
) -> i32 {
    dst.field04 = table_value;
    match src.record_type {
        0 => {
            let n = src.count10;
            if n <= 1 { return 0; }
            src.word02 += 1;
            src.count10 = n - 1;
            dst.count10 = 1;
            1
        }
        1 => {
            let step: u16 = 0x80;
            if src.word16 <= step { return 0; }
            src.word16 -= step;
            src.word14 += step;
            dst.word16 = step;
            1
        }
        4 | 10 => {
            if src.node10_next.is_none() { return 0; }
            src.node10_next = src.node10_next;
            1
        }
        12 => type12_handler(dst),
        11 => {
            let step: u16 = 0x80;
            if src.word24 > step {
                src.word24 -= step;
                src.word26 += step;
                dst.word24 = step;
                return 1;
            }
            if src.count10 == 0 { return 0; }
            src.record_type = 0x0a;
            1
        }
        7 | 9 => {
            let next = src.count10 as u32 + 0x4000;
            if next >= src.limit14 { return 0; }
            src.count10 = next as i32;
            dst.limit14 = next;
            1
        }
        8 => {
            if src.node1c_flag != 0 { return 0; }
            src.node1c_next = src.node1c_next;
            1
        }
        3 | 6 | 14 => 0,
        13 => {
            let a = src.word18;
            let c = src.word1a;
            if a <= c { return 0; }
            src.word14 += 1;
            src.word18 = a - c;
            src.value30 += c as i32;
            dst.word18 = c;
            1
        }
        15 => {
            let a = src.word18;
            let c = src.word1a;
            if a <= c { return 0; }
            src.word14 += 1;
            src.word18 = a - c;
            dst.word18 = c;
            1
        }
        _ => 0,
    }
}

/// 複製確保パターン。確保サイズ、書くサイズ値、コピー元オフセット、
/// コピー先オフセット、コピー長を表す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClonePattern {
    /// 確保サイズ。
    pub alloc_size: usize,
    /// 先頭へ書くサイズ値。
    pub size_word: usize,
    /// コピー元オフセット。
    pub src_offset: usize,
    /// コピー先オフセット。
    pub dst_offset: usize,
    /// コピー長。
    pub copy_len: usize,
}

/// 複製パターン 1：0xb0 確保、オフセット 0x10 から 0x9c バイト。
pub const CLONE_PATTERN_A: ClonePattern = ClonePattern {
    alloc_size: 0xb0, size_word: 0xb0, src_offset: 0x10, dst_offset: 0x10, copy_len: 0x9c,
};
/// 複製パターン 2：0x140 確保、オフセット 0x10 から 0x130 バイト。
pub const CLONE_PATTERN_B: ClonePattern = ClonePattern {
    alloc_size: 0x140, size_word: 0x140, src_offset: 0x10, dst_offset: 0x10, copy_len: 0x130,
};
/// 複製パターン 3：0x160 確保、オフセット 0x10 から 0x124 バイト。
pub const CLONE_PATTERN_C: ClonePattern = ClonePattern {
    alloc_size: 0x160, size_word: 0x160, src_offset: 0x10, dst_offset: 0x10, copy_len: 0x124,
};

/// 遅延生成の確認。保持値が無ければ生成が必要で、戻り値は常に 0xb0。
pub fn lazy_context_size(existing: bool, create: impl FnOnce()) -> u32 {
    if !existing {
        create();
    }
    0xb0
}

/// ポインタがあれば識別値を書き込む。無ければ何もしない。
pub fn assign_tag_if_present(slot: Option<&mut usize>, tag: usize) {
    if let Some(p) = slot {
        *p = tag;
    }
}
