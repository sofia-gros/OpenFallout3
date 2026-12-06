//! 小規模レコード生成・関数表割当て・オフセット適応の下書き。

/// 生成レコード（0x18バイト確保分）: 4つの0と2つの8で初期化する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TwinRecord {
    /// フィールドa
    pub a: i32,
    /// フィールドb
    pub b: i32,
    /// フィールドc
    pub c: i32,
    /// フィールドd
    pub d: i32,
    /// フィールドe（8初期化）
    pub e: i32,
    /// フィールドf（8初期化）
    pub f: i32,
}

impl TwinRecord {
    /// 確保成功時の初期値。
    pub fn new() -> Self {
        Self { a: 0, b: 0, c: 0, d: 0, e: 8, f: 8 }
    }
}

impl Default for TwinRecord {
    fn default() -> Self {
        Self::new()
    }
}

/// 確保結果をグローバルへ格納する形: 成功なら初期化済みレコード、失敗なら None。
pub fn allocate_twin_record(allocated: bool) -> Option<TwinRecord> {
    if allocated {
        Some(TwinRecord::new())
    } else {
        None
    }
}

/// 関数表の1セルへ書く7つの関数識別子。
pub type FnId = usize;

/// 関数表群へセル [a][b] へ第1バリアントの7関数を割り当てる。
/// 識別子は呼出し側が渡す（表の実体は名前つきシーム）。
pub fn assign_table_variant_one<F: Copy>(tables: &mut [&mut Vec<Vec<F>>], a: usize, b: usize, fns: [F; 7]) {
    for (i, t) in tables.iter_mut().enumerate() {
        t[a][b] = fns[i];
    }
}

/// 関数表群へセル [a][b] へ第2バリアントの7関数を割り当てる。
pub fn assign_table_variant_two<F: Copy>(tables: &mut [&mut Vec<Vec<F>>], a: usize, b: usize, fns: [F; 7]) {
    assign_table_variant_one(tables, a, b, fns);
}

/// オフセット適応（-8 ずれ）: 内側呼出しへ b/c の第1cフィールドを渡し、
/// 入力 a をそのまま返す。
pub fn adapt_offset_minus8<A: Clone, X, R>(
    a: A,
    b_field: X,
    c_field: X,
    inner: impl FnOnce(A, X, X) -> R,
) -> A {
    let _ = inner(a.clone(), b_field, c_field);
    a
}

/// オフセット適応（-0x14 ずれ）: 内側呼出しへ b/c の単一フィールドを渡し、
/// 入力 a をそのまま返す。
pub fn adapt_offset_minus20<A: Clone, X, R>(
    a: A,
    b_field: X,
    c_field: X,
    inner: impl FnOnce(A, X, X) -> R,
) -> A {
    let _ = inner(a.clone(), b_field, c_field);
    a
}

/// 適応先のthisずれ量（第1系統）。
pub fn adapter_shift_first() -> isize {
    -8
}

/// 適応先のthisずれ量（第2系統）。
pub fn adapter_shift_second() -> isize {
    -0x14
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn record_init() {
        let r = allocate_twin_record(true).unwrap();
        assert_eq!((r.a, r.b, r.c, r.d, r.e, r.f), (0, 0, 0, 0, 8, 8));
        assert_eq!(allocate_twin_record(false), None);
    }
    #[test]
    fn tables_assign() {
        let mut t1 = vec![vec![0usize; 3]; 3];
        let mut t2 = vec![vec![0usize; 3]; 3];
        {
            let mut tables: Vec<&mut Vec<Vec<usize>>> = vec![&mut t1, &mut t2];
            // 7表必要なところを2表で代表確認（割当て順序の検証）
            let mut rest: Vec<Vec<Vec<usize>>> = (0..5).map(|_| vec![vec![0usize; 3]; 3]).collect();
            for r in rest.iter_mut() {
                tables.push(r);
            }
            assign_table_variant_one(&mut tables, 1, 2, [10, 11, 12, 13, 14, 15, 16]);
        }
        assert_eq!(t1[1][2], 10);
        assert_eq!(t2[1][2], 11);
    }
    #[test]
    fn adapters_return_a() {
        let out = adapt_offset_minus8(42, 1, 2, |a, x, y| a + x + y);
        assert_eq!(out, 42);
        let out = adapt_offset_minus20("hi", 1, 2, |a, _, _| a.len());
        assert_eq!(out, "hi");
        assert_eq!(adapter_shift_first(), -8);
        assert_eq!(adapter_shift_second(), -20);
    }
}
