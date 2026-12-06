//! 呼び出し・コピー・リスト処理の下書き（呼び先はシーム）。

/// 比較: 変換できなければ真、データが異なれば真、比較シームが真なら真、それ以外は偽。
pub fn va004c0050<T: PartialEq>(this_data: &T, other: Option<&T>, compare_form: impl Fn(&T) -> bool) -> bool {
    let other_template = match other {
        None => return true,
        Some(o) => o,
    };
    if this_data != other_template {
        return true;
    }
    if compare_form(other_template) {
        return true;
    }
    false
}

/// コピー: 変換シームで得られた相手が居れば、データ複写シーム→基底コピーシームの順に呼ぶ。
pub fn va004c0000(
    other: i32,
    cast: impl Fn(i32) -> Option<i32>,
    copy_data: impl Fn(i32),
    base_copy: impl Fn(i32),
) {
    if let Some(o) = cast(other) {
        copy_data(o);
        base_copy(other);
    }
}

/// ノード種別振り分け: 0x41 なら b 側、0x39 なら a 側へ割り当てる。
pub fn va004c0d50(node: Option<(i32, i32)>) -> (bool, Option<i32>, Option<i32>) {
    let (id, kind) = match node {
        None => return (false, None, None),
        Some(v) => v,
    };
    if kind == 0x41 {
        return (true, None, Some(id));
    }
    if kind == 0x39 {
        return (true, Some(id), None);
    }
    (false, None, None)
}

/// 単一呼び出しシームへ 0 を渡すだけの行。
pub fn va004c3910(call: impl Fn(i32)) {
    call(0);
}

/// null なら 0、居れば仮想呼び出しシームの結果を返す。
pub fn va004c8ee0(p: Option<impl Fn() -> i32>) -> i32 {
    if let Some(f) = p {
        return f();
    }
    0
}

/// 自分が null 相当（シーム真）なら仮想呼び出し、無ければ 0。
pub fn va004d31f0(has_this: bool, vcall: impl Fn() -> u32) -> u32 {
    if has_this {
        return vcall();
    }
    0
}

/// 文字列が空でなければ名前設定シームを呼び、常時 true を返す。
pub fn va004d3b70(text: &str, set_name: impl Fn(&str)) -> bool {
    if !text.is_empty() {
        set_name(text);
    }
    true
}

/// リスト照会シームの結果が 0 でないかを真偽化する。
pub fn va004d3b60(query: impl Fn(i32) -> i32) -> bool {
    query(9) != 0
}

/// 部材が非零かを返す。
pub fn va004d3ee0(member: i32) -> bool {
    member != 0
}

/// 未有効なら有効化し、値と状態を初期化する。
pub fn va004d3ef0(active: &mut u8, value: &mut f32, status: &mut u8) {
    if *active == 0 {
        *active = 1;
        *value = 0.0f32;
        *status = 0;
    }
}

/// 書式シームへ固定容量 0x800 と値を渡し、常時 true を返す（書式文字列はシーム側）。
pub fn va004c0fa0(format: impl Fn(u32, i32, i32), first: i32, second: i32) -> bool {
    format(0x800, first, second);
    true
}

/// 書式シームへ容量 0x800 と3値を渡す。
pub fn va004c1e70(format: impl Fn(u32, i32, i32, i32), v20: i32, v24: i32, v0c: i32) {
    format(0x800, v20, v24, v0c);
}

/// 書式シームへ容量 0x800 と5値を渡す。
pub fn va004c1eb0(format: impl Fn(u32, i32, i32, i32, i32, i32), v20: i32, v24: i32, v28: i32, v2c: i32, v0c: i32) {
    format(0x800, v20, v24, v28, v2c, v0c);
}

/// 書式シームへ容量 0x800 を渡す（引数なし版）。
pub fn va004c1ef0(format: impl Fn(u32)) {
    format(0x800);
}

/// マップ全バケットを走査して各ノードを解放シームへ渡し、件数を 0 にする。
pub fn va004d4330(buckets: &mut [Vec<i32>], count: &mut u32, release: impl Fn(i32)) {
    for i in 0..buckets.len() {
        let nodes = std::mem::take(&mut buckets[i]);
        for node in nodes {
            release(node);
        }
    }
    *count = 0;
}

/// 4つの参照を順に解放シームへ渡し（参照カウント 0 の時のみ削除シーム）、各欄を空にする。
pub fn va004d43f0(refs: &mut [Option<i32>; 4], dec_ref: impl Fn(i32) -> i32, delete: impl Fn(i32)) {
    for i in 0..4 {
        if let Some(p) = refs[i] {
            if dec_ref(p) == 0 {
                delete(p);
            }
            refs[i] = None;
        }
    }
}

/// 対象が居れば管理シームへ自分を登録する。
pub fn va004c18c0(manager: Option<impl Fn(i32)>, this_id: i32) {
    if let Some(m) = manager {
        m(this_id);
    }
}

/// 前任者が居ればその評価シーム、無ければ偽。
pub fn va004c1da0(prev: Option<impl Fn(f32) -> bool>, start_time: f32) -> bool {
    if let Some(p) = prev {
        return p(start_time);
    }
    false
}

/// 大域ポインタが居れば削除シームを呼び、欄を空にする。
pub fn va004c1d70(slot: &mut Option<i32>, delete: impl Fn(i32)) {
    if let Some(p) = *slot {
        delete(p);
        *slot = None;
    }
}

/// 大域ポインタが無ければ生成シーム (2, 37, 12) で作って格納する。
pub fn va004c1cf0(slot: &mut Option<i32>, create: impl Fn(i32, i32, i32) -> i32) {
    if slot.is_none() {
        *slot = Some(create(2, 37, 12));
    }
}

/// フラグが立ち対象が居れば対象の仮想呼び出しシームを呼ぶ。
pub fn va004c92a0(flag: bool, base: impl Fn(bool), target: Option<impl Fn(i32)>) {
    base(flag);
    if flag {
        if let Some(t) = target {
            t(1);
        }
    }
}

/// アイテムがあり種別シームが一致すれば検査シームを呼ぶ。
pub fn va004c93c0(item: Option<i32>, item_kind: Option<i32>, expected_kind: i32, check: impl Fn(i32, &mut bool)) -> bool {
    let mut result = false;
    if let Some(it) = item {
        if item_kind == Some(expected_kind) {
            check(it, &mut result);
        }
    }
    result
}

/// 対象差し替え時の参照付け替え（旧値解放→格納→新値取得の順）。
pub fn va004ca500(current: &mut Option<i32>, value: Option<i32>, release: impl Fn(i32), add_ref: impl Fn(i32)) {
    if *current != value {
        if let Some(old) = *current {
            release(old);
        }
        *current = value;
        if let Some(v) = value {
            add_ref(v);
        }
    }
}

/// ロックシームで囲んで値を読む。
pub fn va004d62c0(value: i32, lock: impl Fn(), unlock: impl Fn()) -> i32 {
    lock();
    let v = value;
    unlock();
    v
}

/// 引数をそのまま転送するだけの行。
pub fn va004d8b00(value: i32, forward: impl Fn(i32)) {
    forward(value);
}

/// エントリを無効化してから保管シームへ渡す。
pub fn va004d8f90(entry: &mut (bool, i32), store: impl Fn(i32)) {
    entry.0 = false;
    store(entry.1);
}

/// 部材初期化シームへ (12, 定数シーム値) を渡す。
pub fn va004d8f70(init: impl Fn(i32, i32), constant: i32) {
    init(12, constant);
}
