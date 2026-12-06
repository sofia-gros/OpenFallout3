//! B111 比較・集計部: 比較子とリスト集計の下書き（日本語 doc）。

/// VA 0065d3b0: 特殊値ペア (128,255) なら 1、(255,128) なら -1、
/// 他は第 2 キーの大小で -1 / 1 / 0。
pub fn b111_0065d3b0_compare(a_key: f32, b_key: f32, a_fac: f32, b_fac: f32) -> i32 {
    if a_key == 128.0 && b_key == 255.0 {
        1
    } else if a_key == 255.0 && b_key == 128.0 {
        -1
    } else if a_fac < b_fac {
        -1
    } else if a_fac > b_fac {
        1
    } else {
        0
    }
}

/// VA 006550f0: タイルキーが小さい方を 1、大きい方を -1 とし、
/// 同点なら rank の小さい方を -1、大きい方を 1、最後は文字列比較シーム。
pub fn b111_006550f0_compare(
    a_key: f32,
    b_key: f32,
    a_rank: i32,
    b_rank: i32,
    name_cmp: &mut dyn FnMut() -> i32,
) -> i32 {
    if a_key < b_key {
        1
    } else if a_key > b_key {
        -1
    } else if a_rank < b_rank {
        -1
    } else if a_rank > b_rank {
        1
    } else {
        name_cmp()
    }
}

/// 集計パターン（0065f450 / 00655890 / 0065f630 / 0065f810 / 0065f9f0）:
/// ノード列を先頭から辿り値があるノードを数え、最後にタイル値を
/// 符号なしへ変換したものを引く。走査順と回数はトレースどおり。
pub fn b111_count_minus_prop(values: &[bool], prop_value: f32) -> u32 {
    let mut count: u32 = 0;
    for v in values {
        if *v {
            count += 1;
        }
    }
    count.wrapping_sub(prop_value as u32)
}

/// VA 006557c0: data が無いノードで走査を打ち切り、判定シームが
/// 真の data の個数を返す。this が無ければ 0。
pub fn b111_006557c0_count_accepted(
    present: bool,
    nodes: &[Option<bool>],
) -> u32 {
    if !present {
        return 0;
    }
    let mut count: u32 = 0;
    for n in nodes {
        match n {
            None => break,
            Some(accepted) => {
                if *accepted {
                    count += 1;
                }
            }
        }
    }
    count
}
