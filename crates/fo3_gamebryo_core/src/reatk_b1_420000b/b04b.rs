//! b04b: 時刻進行・一回限り更新系の下書き群（2行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b04b.rs

use crate::reatk_b1_420000b::chain::Chain;

#[cfg(test)]
#[path = "b04b_tests.rs"]
mod tests;

// ================= 0x00437290 =================

/// 時刻進行の大域状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TickGlobals {
    /// 蓄積時刻。
    pub time_acc: f32,
    /// モード値。
    pub mode: i32,
    /// ロック初期化済みか（フラグビット 0）。
    pub lock_inited: bool,
    /// レート値 A。
    pub rate_a: f32,
    /// レート値 B。
    pub rate_b: f32,
}

/// 時刻進行の所有者。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TickOwner {
    /// シーン id（0 が null）。
    pub scene: u32,
    /// 時計 id。
    pub clock: u32,
    /// 焦点座標 (x, y)。
    pub focus: (f32, f32),
}

/// 時刻進行のシーム群。
pub trait TickSeams {
    /// 位置設定シーム A。
    fn set_pos_a(&mut self, x: f32, y: f32);
    /// 位置設定シーム B。
    fn set_pos_b(&mut self, x: f32, y: f32);
    /// ロック初期化シーム。
    fn lock_init(&mut self);
    /// 終了時登録シーム。
    fn register_exit(&mut self);
    /// ロック取得シーム。
    fn lock_enter(&mut self);
    /// ロック解放シーム。
    fn lock_leave(&mut self);
    /// シーン進行シーム。
    fn scene_advance(&mut self, scene: u32, t: f32, flag: i32);
    /// 時計進行シーム。
    fn clock_advance(&mut self, clock: u32, t: f32);
    /// 移動シーム。
    fn mover(&mut self);
    /// シングルトン進行シーム。
    fn singleton_tick(&mut self);
    /// フラグ確認シーム。
    fn check_flag(&mut self) -> bool;
    /// 焦点進行シーム。
    fn focus_advance(&mut self, delta: f32);
    /// 後処理シーム（別行 0x004334a0）。
    fn post(&mut self);
    /// 空シーム。
    fn sky(&mut self);
}

/// ロックの内部トレース（初回のみ初期化＋終了登録、モード 1 では入退しない）。
fn tick_lock(g: &mut TickGlobals, enter: bool, seams: &mut impl TickSeams) {
    if !g.lock_inited {
        g.lock_inited = true;
        seams.lock_init();
        seams.register_exit();
    }
    if g.mode != 1 {
        if enter {
            seams.lock_enter();
        } else {
            seams.lock_leave();
        }
    }
}

/// 時刻を進行させる（0x00437290）。
///
/// トレース: シーンがあれば位置設定 A/B へ (0, 0)、無ければ焦点
/// 座標を渡す。蓄積時刻へ delta を足し、ロック下でシーン進行
/// (蓄積時刻, 0) か時計進行 (蓄積時刻) を呼ぶ。モードが 1 より
/// 大きければ移動シーム。シングルトン進行シーム。モードが 1 なら
/// フラグ確認シームの結果で delta を レートA×レートB に置き換え
/// （偽なら元の delta）焦点進行シームを呼び、さらに後処理シーム。
/// 最後に空シームを呼ぶ。
pub fn tick_scene(delta: f32, owner: &TickOwner, g: &mut TickGlobals, seams: &mut impl TickSeams) {
    let scene = owner.scene;
    if scene != 0 {
        seams.set_pos_a(0.0, 0.0);
        seams.set_pos_b(0.0, 0.0);
    } else {
        let (x, y) = owner.focus;
        seams.set_pos_a(x, y);
        seams.set_pos_b(x, y);
    }
    g.time_acc += delta;
    tick_lock(g, true, seams);
    if scene != 0 {
        seams.scene_advance(scene, g.time_acc, 0);
    } else {
        seams.clock_advance(owner.clock, g.time_acc);
    }
    tick_lock(g, false, seams);
    if g.mode > 1 {
        seams.mover();
    }
    seams.singleton_tick();
    if g.mode == 1 {
        let new_delta = if seams.check_flag() {
            g.rate_a * g.rate_b
        } else {
            delta
        };
        seams.focus_advance(new_delta);
    }
    if g.mode == 1 {
        seams.post();
    }
    seams.sky();
}

// ================= 0x00435140 =================

/// 項目のフラグ（ビット 0 が処理対象）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemFlag {
    /// フラグバイト +0x3c。
    pub flags3c: u8,
}

/// 格子セルの種別。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridCell {
    /// セル種別。
    pub cell_type: u8,
}

/// 一回限り更新の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OnceState {
    /// 実行中フラグ（大域）。
    pub busy: bool,
    /// 現在セル id（0 が null）。
    pub current: u32,
}

/// 一回限り更新のシーム群。
pub trait OnceSeams {
    /// 準備確認シーム。
    fn check_ready(&mut self) -> bool;
    /// 項目呼び出しシーム。
    fn item_call(&mut self, item: u32);
    /// セル更新シーム（結果で走査を止める）。
    fn cell_update(&mut self, cell: u32, a: bool, b: bool) -> bool;
    /// 格子セル引きシーム。
    fn grid_cell(&mut self, x: u32, y: u32) -> u32;
    /// 更新シーム。
    fn updater(&mut self);
}

/// 大域の一回限り更新（0x00435140）。
///
/// トレース: 実行中フラグが立っていれば戻り、準備確認シームが偽
/// でも戻る。フラグを立て、項目チェーンを（次を先読みしながら）
/// 辿り、項目がありフラグビット 0 が立つものだけ項目シームを呼ぶ。
/// 現在セルがあればそれを更新シームへ (false, false) で渡し
/// （結果は破棄）、無ければ格子を全走査して種別 6 のセルだけ
/// 更新し、真が返った時点で走査を打ち切る。最後に更新シームを
/// 呼び、実行中フラグを下ろす。
pub fn update_global_once(
    state: &mut OnceState,
    chain: &Chain,
    items: &[ItemFlag],
    cells: &[GridCell],
    grid_size: u32,
    seams: &mut impl OnceSeams,
) {
    if state.busy {
        return;
    }
    if !seams.check_ready() {
        return;
    }
    state.busy = true;
    for &item in &chain.items {
        if item != 0 && items[(item - 1) as usize].flags3c & 1 != 0 {
            seams.item_call(item);
        }
    }
    if state.current != 0 {
        let _ = seams.cell_update(state.current, false, false);
    } else {
        'scan: for x in 0..grid_size {
            for y in 0..grid_size {
                let cell = seams.grid_cell(x, y);
                if cell != 0 && cells[(cell - 1) as usize].cell_type == 6 {
                    if seams.cell_update(cell, false, false) {
                        break 'scan;
                    }
                }
            }
        }
    }
    seams.updater();
    state.busy = false;
}

