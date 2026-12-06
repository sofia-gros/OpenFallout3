//! a04: 外部セル取得・全付属・終了処理・ファイル読み込み・名前変換・
//! 地面高さ・リスト整列・屋外更新・キャッシュつき地面データの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a04.rs

#[cfg(test)]
#[path = "a04_tests.rs"]
mod tests;

// ================= 0x0043c690 =================
/// 外部セル取得（0x0043c690）: ワールドが引数に無ければ自身のものを
/// 使い、どちらも無ければ 0。座標が [-0x8000, 0x7fff] の範囲外なら
/// ログ（シーム）を出して 0。検索（シーム）で見つかればそれを返し、
/// 無くて生成禁止でなく生成可なら生成（シーム）、他は 0。
#[allow(clippy::too_many_arguments)]
pub fn exterior_cell(
    world: Option<u32>,
    own_world: Option<u32>,
    x: i32,
    y: i32,
    create: bool,
    no_create: bool,
    lookup: &mut dyn FnMut(i32, i32) -> u32,
    create_cell: &mut dyn FnMut(i32, i32, u32) -> u32,
    log: &mut dyn FnMut(i32, i32),
) -> u32 {
    let ws = match world {
        Some(w) => w,
        None => match own_world {
            Some(w) => w,
            None => return 0,
        },
    };
    if x > 0x7fff || y > 0x7fff || x < -0x8000 || y < -0x8000 {
        log(-0x8000, 0x7fff);
        return 0;
    }
    let cell = lookup(x, y);
    if cell != 0 {
        return cell;
    }
    if !no_create && create {
        return create_cell(x, y, ws);
    }
    0
}

// ================= 0x0042e350 =================
/// 全付属の有効化（0x0042e350）: 20 スロットについてチェック
/// （シーム）が真なら、アイテムで生成（シーム、戻りをスロットへ
/// 書く）と通知（シーム）を順に行う。最後にフラグへ 1 を立て、
/// スロット処理（シーム）を呼ぶ。バイトは (flags>>16) の切り捨て。
#[allow(clippy::too_many_arguments)]
pub fn attach_all(
    slots: &mut [u32; 20],
    flags_byte: &mut u8,
    flags: i64,
    check: &mut dyn FnMut(usize) -> bool,
    item_of: &mut dyn FnMut(usize) -> u32,
    create: &mut dyn FnMut(u32, u8, usize) -> u32,
    notify: &mut dyn FnMut(u32, u8),
    slot_call: &mut dyn FnMut(),
) {
    let byte = (flags >> 16) as u8;
    for i in 0..20usize {
        if check(i) {
            let item = item_of(i);
            slots[i] = create(item, byte, i);
            notify(item, byte);
        }
    }
    *flags_byte |= 1;
    slot_call();
}

// ================= 0x0042e640 =================
/// キュー処理（0x0042e640）: スコープ文脈（呼び出し側シーム前提）の
/// 下で、対象の管理者を読み、数（シーム）を得る。対象があり確認
/// （シーム）が真なら数を 6 にする。最後に大域処理（シーム）を呼ぶ。
/// 管理者は対象の有無より先に読まれるため引数として受け取る。
#[allow(clippy::too_many_arguments)]
pub fn queued_process(
    obj_present: bool,
    obj: u32,
    mgr: u32,
    flags: i64,
    count: &mut dyn FnMut(u32) -> i32,
    check: &mut dyn FnMut(u32) -> bool,
    go: &mut dyn FnMut(u32, u32, u8, i32),
) {
    let mut n = count(mgr);
    if obj_present && check(obj) {
        n = 6;
    }
    go(obj, mgr, (flags >> 16) as u8, n);
}

// ================= 0x00434350 =================
/// セル有効化（0x00434350）: 選択セルがあればそれだけを有効化
/// （シーム）して戻る。無ければ全セルを走査し、存在するセルを
/// 順に有効化する。
pub fn activate_cells(
    selected: Option<u32>,
    dimension: u32,
    lookup: &mut dyn FnMut(u32, u32) -> u32,
    activate: &mut dyn FnMut(u32),
) {
    if let Some(cell) = selected {
        activate(cell);
        return;
    }
    for row in 0..dimension {
        for col in 0..dimension {
            let current = lookup(row, col);
            if current != 0 {
                activate(current);
            }
        }
    }
}

// ================= 0x00434d40 =================
/// 終了処理の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShutdownState {
    /// 大域プレイヤー id。
    pub player: u32,
    /// 大域参照 id。
    pub refr: u32,
    /// 大域フラグ。
    pub flag: u8,
}

/// 終了処理（0x00434d40）: プレイヤーがいれば、子の第 3 スロット
/// （シーム）を呼び、参照があれば減数（シーム）して 0 なら第 2
/// スロット（シーム）を呼び、参照を 0 にする。最後にフラグへ 1。
pub fn shutdown(
    st: &mut ShutdownState,
    call_v2: &mut dyn FnMut(),
    dec: &mut dyn FnMut(u32) -> bool,
    call_v1: &mut dyn FnMut(),
) {
    if st.player != 0 {
        call_v2();
        if st.refr != 0 {
            let r = st.refr;
            if dec(r) {
                call_v1();
            }
            st.refr = 0;
        }
        st.flag = 1;
    }
}

// ================= スコープハンドル (0x0042ca20) =================
/// 7 引数版スコープハンドル経由の呼び出し（0x0042ca20）。トレースは
/// a02 のスコープハンドルと同一。
pub fn scoped_handle7(
    args: (i32, i32, i32, i32, i32, i32, i32),
    fill: &mut dyn FnMut((i32, i32, i32, i32, i32, i32, i32)) -> u32,
    dec: &mut dyn FnMut(u32) -> i32,
    delete: &mut dyn FnMut(u32),
) {
    let obj = fill(args);
    if obj != 0 && dec(obj) == 0 {
        delete(obj);
    }
}

// ================= 0x0042fa20 =================
/// 所有者処理（0x0042fa20）: 先に解決（シーム）し、有効でモードが
/// 6 でなければ、子がいればその数を増やし、管理者へ委ねる（シーム）。
pub fn process_owner(
    active: bool,
    mode: i32,
    child_count: Option<&mut i32>,
    resolve: &mut dyn FnMut(),
    manager: &mut dyn FnMut(),
) {
    resolve();
    if active && mode != 6 {
        if let Some(count) = child_count {
            *count += 1;
        }
        manager();
    }
}

// ================= 0x00432e30 =================
/// マスクチェック（0x00432e30）: レコードがあればその +0x10 と
/// マスクの AND が非ゼロか、無ければ false。
pub fn mask_check(record_mask: Option<u32>, mask: u32) -> bool {
    if let Some(m) = record_mask {
        return (m & mask) != 0;
    }
    false
}

// ================= 0x0043bbe0 =================
/// ストリーム走査（0x0043bbe0）: 先頭（シーム）から辿り、各要素で
/// 検索（シーム）し、結果があればその +0x34 の bit7 が立つときだけ
/// 処理（シーム）する。次要素（シーム）へ進み、0 で終わる。
pub fn stream_iter(
    first: &mut dyn FnMut() -> u32,
    find: &mut dyn FnMut(u32) -> u32,
    field34: &mut dyn FnMut(u32) -> u32,
    process: &mut dyn FnMut(u32),
    next: &mut dyn FnMut(u32) -> u32,
) {
    let mut i = first();
    while i != 0 {
        let result = find(i);
        if result != 0 {
            let val = field34(result);
            if ((val >> 7) & 1) != 0 {
                process(result);
            }
        }
        i = next(i);
    }
}

// ================= スマート代入 (0x004345e0) =================
// スマートポインタ代入（0x004345e0）: トレースは a02::smart_assign
// と同一のため、そちらを正とする（フィールド位置のみ異なる）。

