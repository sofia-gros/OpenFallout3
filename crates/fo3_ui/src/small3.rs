//! 追加の小規模関数群（ペア再描画、段階ディスパッチ、条件付き委譲）。

use crate::seam::{HighlightTile, TileProps};

/// ペア再描画の共通形（0062cff0 系 / 0062d290 系）。
/// first_id/second_id は固定シンボル定数から解決済みの ID。
/// fallback は未特定の float 定数シーム。
fn pair_refresh<T: HighlightTile>(
    container: Option<&mut T>,
    target: Option<usize>,
    first_id: u32,
    second_id: u32,
    kind: u32,
    src_a: u32,
    src_b: u32,
    fallback: f32,
) {
    if let Some(ctx) = container {
        if let Some(p) = target {
            let c = ctx.child(first_id);
            c.set_pair(kind, p, src_a);
            c.refresh(0);
            let d = ctx.child(second_id);
            d.set_pair(kind, p, src_b);
            d.refresh(0);
        } else {
            ctx.set_f32(first_id, fallback, true);
            ctx.set_f32(second_id, 0.0, true);
        }
    }
}

/// VA 0062cff0: ペア再描画（種別 0x7d0、参照元 0xfa2/0xfb0）。
pub fn pair_refresh_ff0<T: HighlightTile>(ctx: Option<&mut T>, target: Option<usize>, first: u32, second: u32, fallback: f32) {
    pair_refresh(ctx, target, first, second, 0x7d0, 0xfa2, 0xfb0, fallback)
}

/// VA 0062d140: ペア再描画（種別 0x7d0、参照元 0xfa2/0xfb0）。
pub fn pair_refresh_140<T: HighlightTile>(ctx: Option<&mut T>, target: Option<usize>, first: u32, second: u32, fallback: f32) {
    pair_refresh(ctx, target, first, second, 0x7d0, 0xfa2, 0xfb0, fallback)
}

/// VA 0062d290: ペア再描画（種別 2000、参照元 4002/4016）。
pub fn pair_refresh_290<T: HighlightTile>(ctx: Option<&mut T>, target: Option<usize>, first: u32, second: u32, fallback: f32) {
    pair_refresh(ctx, target, first, second, 2000, 4002, 4016, fallback)
}

/// VA 0062d3e0: ペア再描画（種別 2000、参照元 4002/4016）。
pub fn pair_refresh_3e0<T: HighlightTile>(ctx: Option<&mut T>, target: Option<usize>, first: u32, second: u32, fallback: f32) {
    pair_refresh(ctx, target, first, second, 2000, 4002, 4016, fallback)
}

/// VA 0062d530: ペア再描画（種別 2000、参照元 4002/4016）。
pub fn pair_refresh_530<T: HighlightTile>(ctx: Option<&mut T>, target: Option<usize>, first: u32, second: u32, fallback: f32) {
    pair_refresh(ctx, target, first, second, 2000, 4002, 4016, fallback)
}

/// VA 00636d70: ペア再描画（種別 2000、参照元 4002/4016）。
pub fn pair_refresh_d70<T: HighlightTile>(ctx: Option<&mut T>, target: Option<usize>, first: u32, second: u32, fallback: f32) {
    pair_refresh(ctx, target, first, second, 2000, 4002, 4016, fallback)
}

/// VA 00623ce0 の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuCurrent {
    pub tile: usize,
    pub item: usize,
}

/// VA 00623ce0: update が真で item があれば更新シームを呼び、その後に両スロットを零化する。
pub fn menu_reset_current<U: FnMut(usize, usize)>(s: &mut MenuCurrent, update: bool, update_fn: &mut U) {
    if update && s.item != 0 {
        update_fn(s.tile, s.item);
    }
    s.tile = 0;
    s.item = 0;
}

/// VA 006210c0 の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PendingValue {
    pub pending: bool,
    pub value: i32,
}

/// VA 006210c0: 条件が揃えば値を保存して処理シームを呼び、値を復元して pending を下ろす。
pub fn pending_flush<C: FnMut(&mut PendingValue)>(
    s: &mut PendingValue,
    global_present: bool,
    manager_disabled: bool,
    call: &mut C,
) {
    if global_present && s.pending && !manager_disabled {
        let saved = s.value;
        call(s);
        s.value = saved;
        s.pending = false;
    }
}

/// VA 006213f0: ゲートが開いていれば、引数を変換シームに通して入力シームへ渡す。
pub fn gated_input_call<T: FnMut(i32) -> i32, I: FnMut(i32)>(
    present: bool,
    blocked: bool,
    manager_active: bool,
    arg: i32,
    translate: &mut T,
    input_call: &mut I,
) {
    if present && !blocked && !manager_active {
        input_call(translate(arg));
    }
}

/// VA 00621870: グローバルへ書き、管理初期化シームを反転値で呼び、入力スロットへ書く。
pub fn set_global_mode<R: FnMut(bool)>(global: &mut bool, input_slot: &mut bool, a1: bool, refresh: &mut R) {
    *global = a1;
    refresh(!a1);
    *input_slot = a1;
}

/// VA 00639930: 2 項目の文字列特性を読み、入れ替えシームを (a の値, b の値) で呼ぶ。
pub fn swap_string_props<S: FnMut(&str, &str)>(a_value: &str, b_value: &str, swap: &mut S) {
    let r1 = b_value;
    let r2 = a_value;
    swap(r2, r1);
}

/// VA 0063f590 のバッファ列。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BufferSet {
    pub count: usize,
    pub sizes: Vec<usize>,
}

/// VA 0063f590: n 個のバッファを確保し、各バッファへ SetSize(count) 相当を適用する。
pub fn alloc_buffers(n: usize) -> BufferSet {
    let mut s = BufferSet {
        count: n,
        sizes: vec![0; n],
    };
    for i in 0..s.count {
        s.sizes[i] = s.count;
    }
    s
}

/// VA 00636d40: タイルがあれば "_enabled" 特性へ 1.0 を書く。
pub fn tile_enable<T: TileProps>(tile: Option<&mut T>, trait_id: u32) {
    if let Some(t) = tile {
        t.set_f32(trait_id, 1.0, true);
    }
}

/// VA 00632250 の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Node63Values {
    pub f24: f32,
    pub f28: f32,
}

/// VA 00632250: 2 つの参照先タイルから特性値を読み、無ければ定数シームで補う。
/// trait_id は未特定文字列定数から解決済みの ID。
pub fn node63_refresh(
    s: &mut Node63Values,
    a: Option<&mut dyn TileProps>,
    b: Option<&mut dyn TileProps>,
    trait_id: u32,
    fallback: f32,
) {
    s.f24 = match a {
        Some(t) => t.get_f32(0xfac),
        None => fallback,
    };
    s.f28 = match b {
        Some(t) => t.get_f32(trait_id),
        None => fallback,
    };
}

/// VA 00632000: イベント 3/8 のとき、管理値の符号でアクションシームを選ぶ。
pub fn menu_event_action<A: FnMut(i32, i32)>(event: i32, manager_value: f32, action: &mut A) {
    if event == 3 || event == 8 {
        let value = manager_value as i32;
        if value < 0 {
            action(if event == 3 { 2 } else { 7 }, 0);
        } else {
            action(if event == 3 { 4 } else { 9 }, 0);
        }
    }
}

/// VA 00635880: コード 11 かつウィジェット特性が真なら、通知シームとディスパッチシームを呼ぶ。
pub fn owner_handle_588<T: TileProps, A: FnMut(i32), D: FnMut(i32, i32)>(
    widget: &mut T,
    code: i32,
    notify: &mut A,
    dispatch: &mut D,
) -> bool {
    let mut handled = false;
    if code == 11 && widget.get_bool(0xfaf) {
        notify(1);
        dispatch(6, 0);
        handled = true;
    }
    handled
}

/// VA 00639620: メニューが開いていてアクション 10 のとき、制御状態で分岐する。
/// pop_dialog は 00638640 相当シーム、select は選択シーム。
pub fn owner_action_620<P: FnMut(), S: FnMut(i32, i32)>(
    menu_open: bool,
    action: i32,
    control_active: bool,
    value: &mut i32,
    select: &mut S,
    pop_dialog: &mut P,
) -> bool {
    if menu_open && action == 10 {
        if control_active {
            *value = 0;
            select(2, 0);
        } else {
            pop_dialog();
        }
        return true;
    }
    false
}

/// VA 00635100: タイルを引き、メニューがあれば特性設定・再描画・音シームを呼ぶ。
pub fn menu_tile_action<L: FnMut(u32) -> Option<usize>, M: FnMut(usize) -> Option<u8>, S: FnMut(usize, u32, f32, bool), R: FnMut(usize), P: FnMut(i32)>(
    lookup: &mut L,
    menu_of: &mut M,
    set_tile: &mut S,
    refresh_menu: &mut R,
    play: &mut P,
) {
    if let Some(tile) = lookup(0x402) {
        if let Some(data_flags) = menu_of(tile) {
            set_tile(tile, 0x1772, 1.0, true);
            refresh_menu(tile);
            if data_flags & 1 != 0 {
                play(0x19);
            } else {
                play(0x1b);
            }
        }
    }
}

/// VA 00624040: 最良タイル探索シームの結果でフォーカスシームを呼び、状態を更新する。
/// find_best: (優先度スロット, なし) -> タイルハンドル。focus: フォーカスシーム。
pub fn focus_best<F: FnMut(&mut i32) -> usize, C: FnMut(usize, i32, bool), T: TileProps>(
    tile: &mut T,
    state_flags: &mut u32,
    active: &mut bool,
    pad_present: bool,
    blocked: bool,
    mode: i32,
    find_best: &mut F,
    focus: &mut C,
) {
    let mut value: i32 = -2147483647 - 1;
    let text = find_best(&mut value);
    if text != 0 {
        focus(text, 0xfc3, true);
        if !pad_present || blocked || mode != 0 {
            *state_flags |= 1;
            tile.set_f32(0xfa3, 0.0, true);
        }
        *active = false;
    } else {
        focus(0, 0xfc3, true);
    }
}

/// VA 00639990: 状態 1/6 のとき、管理値の符号でアクションシームを選ぶ。
pub fn menu_state_action<A: FnMut(i32, i32)>(state: i32, ui_value: f32, action: &mut A) {
    if state == 1 || state == 6 {
        let v = ui_value as i32;
        let state = state - 1;
        if v < 0 {
            action(if state != 0 { 5 } else { 0 }, 0);
            return;
        }
        action(if state != 0 { 7 } else { 2 }, 0);
    }
}

/// VA 00635ac0: 特性 ID が有効で対象が特性を持てば 1。
pub fn query_trait<T: TileProps>(trait_id: u32, object: Option<&mut T>) -> i32 {
    if trait_id != 0 {
        if let Some(o) = object {
            if o.get_bool(trait_id) {
                return 1;
            }
        }
    }
    0
}

/// VA 00631f90: タイル比較。a/b は特性の真偽、l/r は文字列特性、compare は比較シーム。
pub fn tile_compare<C: FnMut(&str, &str) -> i32>(
    a: bool,
    b: bool,
    l: &str,
    r: &str,
    compare: &mut C,
) -> i32 {
    if a {
        if !b {
            return -1;
        }
    } else if b {
        return 1;
    }
    compare(l, r)
}

/// VA 0062af10 の管理シーム束。
pub struct PanelSeams<'a> {
    pub poll: &'a mut dyn FnMut(),
    pub panel: &'a mut dyn FnMut(i32),
    pub manager_enabled: &'a mut dyn FnMut() -> bool,
    pub manager_mode: &'a mut dyn FnMut(i32) -> i32,
    pub clear: &'a mut dyn FnMut(),
}

/// VA 0062af10: 状態機械。state 0 でパネル(1)＋true、state 1 で条件により分岐、それ以外は clear＋false。
pub fn panel_state_machine(state: i32, seams: &mut PanelSeams) -> bool {
    (seams.poll)();
    if state == 0 {
        (seams.panel)(1);
        return true;
    }
    if state == 1 && (seams.manager_enabled)() {
        if (seams.manager_mode)(0) == 3 && (seams.manager_mode)(1) == 0 {
            (seams.panel)(2);
            return false;
        }
        (seams.clear)();
        return false;
    }
    (seams.clear)();
    false
}

/// VA 00629b00 の管理オブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ManagerStub {
    pub flag_a: bool,
    pub flag_b: bool,
}

/// VA 00629b00: 段階ディスパッチ。パッド判定シームでグローバルを更新し、
/// 管理オブジェクトが無ければ生成シームで作り、段階 1/2 の初期化シームを呼ぶ。
pub fn ui_stage_dispatch<C: FnMut() -> bool, N: FnMut() -> ManagerStub, S1: FnMut(&mut ManagerStub, bool), S2: FnMut(&mut ManagerStub)>(
    stage: u32,
    initial: bool,
    pad_connected: &mut bool,
    manager: &mut Option<ManagerStub>,
    pad_check: &mut C,
    create: &mut N,
    stage1: &mut S1,
    stage2: &mut S2,
) {
    *pad_connected = pad_check();
    if manager.is_none() {
        *manager = Some(create());
    }
    let m = manager.as_mut().unwrap();
    if stage == 1 {
        stage1(m, initial);
    } else if stage == 2 {
        stage2(m);
    }
    m.flag_a = false;
    m.flag_b = false;
}

/// VA 00625a40: 名前文字列を初期化シームで作り、小文字化して登録シームへ渡す。
pub fn name_register<I: FnMut(&str) -> String, R: FnMut(&str, i32)>(
    text: &str,
    value: i32,
    init: &mut I,
    register: &mut R,
) {
    let mut name = init(text);
    name.make_ascii_lowercase();
    register(&name, value);
}
