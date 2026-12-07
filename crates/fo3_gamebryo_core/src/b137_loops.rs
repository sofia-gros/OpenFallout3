//! B137 バンドルのループ・走査系下書き。反復回数と順序はトレースどおり。

/// 00bc0e50: 後方コピー。dest の終端位置から後ろ向きに写し、
/// 写し先範囲の開始位置（dest 終端 − 要素数）を返す。
pub fn copy_backward_e50<T: Copy>(first_last: &[T], dest: &mut [T], dest_end: usize) -> usize {
    let count = first_last.len();
    let start = dest_end - count;
    for i in 0..count {
        dest[start + i] = first_last[i];
    }
    start
}

/// 00bc2900: 後方コピー（00bc0e50 と同型の別実体）。
pub fn copy_backward_2900<T: Copy>(first_last: &[T], dest: &mut [T], dest_end: usize) -> usize {
    copy_backward_e50(first_last, dest, dest_end)
}

/// 00bc2130: 範囲への代入ループ（first から last まで順に value を格納）。
pub fn fill_assign_2130<T: Copy>(range: &mut [T], value: T) {
    for slot in range.iter_mut() {
        *slot = value;
    }
}

/// 00bded90: 範囲への代入ループ（00bc2130 と同型の別実体）。
pub fn fill_assign_ded90<T: Copy>(range: &mut [T], value: T) {
    fill_assign_2130(range, value)
}

/// 00bc2930: 構築ループ。count が 0 より大きい間、毎回 construct
/// シームを呼び、count を減らしポインタを進める（ここでは回数で表す）。
pub fn construct_n_2930<T: Copy>(mut count: u32, value: T, construct: &mut impl FnMut(T)) {
    while 0 < count {
        construct(value);
        count -= 1;
    }
}

/// 00bdedc0: 構築ループ（00bc2930 と同型の別実体）。
pub fn construct_n_dedc0<T: Copy>(count: u32, value: T, construct: &mut impl FnMut(T)) {
    construct_n_2930(count, value, construct)
}

/// 00bc0ce0: 値渡しループ。各要素について呼び先シームを呼ぶ。
pub fn fill_call_ce0<T: Copy>(count: usize, value: T, apply: &mut impl FnMut(T)) {
    for _ in 0..count {
        apply(value);
    }
}

/// 00bdff70: 配置コピーループ。元範囲を順に構築シームへ渡し、
/// コピー先の終端位置（開始位置＋要素数）を返す。
pub fn placement_copy_ff70<T: Copy>(first_last: &[T], dest: usize, construct: &mut impl FnMut(T)) -> usize {
    for item in first_last {
        construct(*item);
    }
    dest + first_last.len()
}

/// 00bc2060: 木の最左走査。左子が nil でない間、左子へ進む。
/// nodes は (左子の添字, 左子が nil か) の組。
pub fn leftmost_2060(nodes: &[(usize, bool)], start: usize) -> usize {
    let mut node = start;
    while !nodes[node].1 {
        node = nodes[node].0;
    }
    node
}

/// 00bc2080: リスト走査。次の要素のフラグが立つまで next を辿る。
/// nodes は (次の添字, その要素自身のフラグ) の組。条件は
/// 「次の要素のフラグが立っていない間進む」で、現在位置を返す。
pub fn list_last_2080(nodes: &[(usize, bool)], first: usize) -> usize {
    let mut cur = first;
    while !nodes[nodes[cur].0].1 {
        cur = nodes[cur].0;
    }
    cur
}

/// 00bdfe40: 範囲長。first が無効なら 0、そうでなければ last − first。
pub fn range_len_fe40(first: Option<isize>, first_pos: isize, last_pos: isize) -> isize {
    if first.is_none() {
        return 0;
    }
    let _ = first_pos;
    last_pos - first_pos
}

/// 00bdfea0: バッファの添字アクセス（&(*this)[index]）。
pub fn buffer_at_fea0(buf: &mut [u8], index: usize) -> &mut u8 {
    &mut buf[index]
}

/// 00bc1e30: 先行空白を飛ばし、次の空白区切り語を読み、消費位置を返す。
/// 空白判定は C ロケールの isspace（空白・タブ・改行・垂直タブ・改頁・復帰）。
/// 語の読み取りは sscanf の %s 相当（空白でない連続区間）。
/// 戻り値は (元の先頭からの消費バイト数, 語)。p + strlen(buf) に対応する。
pub fn scan_token_1e30(input: &[u8]) -> (usize, Vec<u8>) {
    fn is_space(b: u8) -> bool {
        matches!(b, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
    }
    let mut p = 0usize;
    while p < input.len() && is_space(input[p]) {
        p += 1;
    }
    let start = p;
    while p < input.len() && !is_space(input[p]) {
        p += 1;
    }
    let word = input[start..p].to_vec();
    (start + word.len(), word)
}
