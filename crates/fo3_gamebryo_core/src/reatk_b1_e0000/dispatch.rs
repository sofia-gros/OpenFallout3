//! 委譲・間接呼び出し系の下書き群。未同定の callee は seam クロージャ。

/// 0x004e8ab0: 対象があれば (a, b) をそのまま委譲し、無ければ 0。
pub fn forward2(target: Option<&dyn Fn(i32, i32) -> i32>, a: i32, b: i32) -> i32 {
    let mut r = 0;
    if let Some(t) = target {
        r = t(a, b);
    }
    r
}

/// 0x004f5730 の形: 対象があればその仮想スロット呼び出し結果、無ければ 0。
pub fn call_or_zero(target: Option<&dyn Fn() -> i32>) -> i32 {
    if let Some(t) = target {
        return t();
    }
    0
}

/// 0x004e7b60: エントリがあればその値フィールド、無ければ 0。
/// (エントリのレイアウトは seam 側で解決し、値だけを受け取る。)
pub fn entry_value(entry: Option<i32>) -> i32 {
    let mut result = 0;
    if let Some(v) = entry {
        result = v;
    }
    result
}

/// 0x004e8650: まず lookup seam で対象を引き、引けなければ None。
/// 引けたら、その対象への適用 seam の結果を返す。
/// 適用 seam へは引いた対象ハンドルを渡す (原典の引数は seam の捕捉側で保持)。
pub fn chain_apply(
    lookup: Option<&dyn Fn() -> Option<i32>>,
    apply: &dyn Fn(i32) -> i32,
    _arg: i32,
) -> Option<i32> {
    let mut result = None;
    if let Some(l) = lookup {
        if let Some(r) = l() {
            result = Some(apply(r));
        }
    }
    result
}

/// 0x004ec0f0: ベース取得 seam が無を返せば 0、
/// あればベースからバイトずらし 0xc のワード (seam 解決済み) を返す。
pub fn base_slot_word(word: Option<u32>) -> u32 {
    match word {
        Some(w) => w,
        None => 0,
    }
}

/// 0x004e7760: フィールド値が2つの大域値 (seam) のどちらかと一致すれば
/// サブオブジェクト呼び出し seam の結果、そうでなければ 0。
pub fn id_match_call(field: i32, global_a: i32, global_b: i32, sub: &dyn Fn() -> i32) -> i32 {
    if field == global_a || field == global_b {
        return sub();
    }
    0
}

/// 0x004e9260: 変換 seam が無を返せば 0。長さフィールドが 0xffff なら
/// 文字列長 (strlen seam 解決済み)、そうでなければ長さフィールドそのもの。
pub fn text_length(view: Option<(u16, usize)>) -> usize {
    match view {
        Some((length, strlen)) => {
            if length == 0xffff {
                strlen
            } else {
                length as usize
            }
        }
        None => 0,
    }
}

/// 0x004e8d80: 検索 seam でデータが引け、その active フラグが立っていれば true。
/// (検索キーの大域文字列は seam 側で保持する。)
pub fn search_active(data: Option<bool>) -> bool {
    if let Some(active) = data {
        if active {
            return true;
        }
    }
    false
}
