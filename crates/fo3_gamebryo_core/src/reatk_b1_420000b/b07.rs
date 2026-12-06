//! b07: 子状態配送・セル一括更新・資産読み込み・ガード生成・
//! エントリ取得・モデル取得・参照保持・仕上げ更新系の下書き群（8行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b07.rs


#[cfg(test)]
#[path = "b07_tests.rs"]
mod tests;

// ================= 0x00433870 =================

/// 子の状態フィールド。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChildState {
    /// 状態（0 なら何もしない）。
    pub state: i32,
}

/// 子へ状態を配送する（0x00433870）。
///
/// トレース: 子の状態が非 0 の場合のみ配送する。入力があり
/// フラグビット 0 が立てば、ビット 7 (0x80) で値 2 か 1 を、
/// ビット 0 が無ければ値 3 を、入力自体が無ければ値 3 を
/// 設定シームへ渡す。子が null の入力は原典では未定義動作の
/// ため対象外。
pub fn dispatch_child_state(
    child: &mut ChildState,
    child_id: u32,
    input_flags: Option<i8>,
    set_state: &mut impl FnMut(u32, i32),
) {
    if child.state != 0 {
        let value = match input_flags {
            Some(f) => {
                if f & 1 != 0 {
                    if (f as u8) & 0x80 != 0 {
                        2
                    } else {
                        1
                    }
                } else {
                    3
                }
            }
            None => 3,
        };
        set_state(child_id, value);
    }
}

// ================= 0x004346d0 =================

/// 格子セルの状態バイト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridCellState {
    /// 状態バイト +0x26。
    pub state26: u8,
}

/// セル一括更新のシーム群。
pub trait CellFlagSeams {
    /// センチネル前半シーム（flag で 2 種を切り替える）。
    fn sent_first(&mut self, flag: bool);
    /// センチネル後半シーム（引数 0）。
    fn sent_second(&mut self, flag: bool);
    /// 格子セル引きシーム。
    fn grid_cell(&mut self, x: u32, y: u32) -> u32;
    /// セル有効化シーム（引数 0）。
    fn cell_on(&mut self, cell: u32);
    /// セル無効化シーム（引数 0）。
    fn cell_off(&mut self, cell: u32);
    /// 格子配置シーム（フィールド値, x, y）。
    fn grid_place(&mut self, a: i32, x: u32, y: u32);
    /// 管理呼び出しシーム。
    fn mgr_call(&mut self);
    /// フラグ通知シーム。
    fn notify_flag(&mut self, v: bool);
    /// ノード更新シーム（時刻 0.0、他フィールド全て偽の更新データ）。
    fn node_update(&mut self, t: f32);
}

/// フラグで全セルを一括更新する（0x004346d0）。
///
/// トレース: 管理大域が無ければ戻る。センチネルがあれば flag に
/// 応じた前半シーム。格子を x 外側・y 内側に全走査し、flag が真
/// なら状態 6 のセルに有効化シーム、偽なら状態 3 のセルに格子
/// 配置シーム (自分のフィールド, x, y) →無効化シームの順。
/// センチネルを読み直して後半シーム。flag が偽なら管理シーム。
/// ノードの子があればそのフラグビット 0 を flag に応じて立て／
/// 落とし、通知シームへ !flag を渡す。最後にノード更新シーム
/// (時刻 0.0)。
#[allow(clippy::too_many_arguments)]
pub fn update_cells_flag(
    flag: bool,
    mgr_present: bool,
    field0c: i32,
    sentinel: u32,
    cells: &[GridCellState],
    grid_size: u32,
    node_child: u32,
    child_flags: &mut i32,
    seams: &mut impl CellFlagSeams,
) {
    if !mgr_present {
        return;
    }
    if sentinel != 0 {
        seams.sent_first(flag);
    }
    for x in 0..grid_size {
        for y in 0..grid_size {
            let cell = seams.grid_cell(x, y);
            if flag {
                if cell != 0 && cells[(cell - 1) as usize].state26 == 6 {
                    seams.cell_on(cell);
                }
            } else if cell != 0 && cells[(cell - 1) as usize].state26 == 3 {
                seams.grid_place(field0c, x, y);
                seams.cell_off(cell);
            }
        }
    }
    if sentinel != 0 {
        seams.sent_second(flag);
    }
    if !flag {
        seams.mgr_call();
    }
    if node_child != 0 {
        if flag {
            *child_flags |= 1;
        } else {
            *child_flags &= !1;
        }
        seams.notify_flag(!flag);
    }
    seams.node_update(0.0);
}

// ================= 0x0042c500 =================

/// 資産オブジェクト。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssetObj {
    /// 参照カウント。
    pub refs: i64,
    /// 種別値（型が null なら None → 0 として扱う）。
    pub kind: Option<i32>,
    /// Release の呼び出し回数。
    pub release_calls: u32,
}

/// 資産を手放す内部トレース（Release: 減算して 0 で DeleteThis）。
fn asset_release(assets: &mut [AssetObj], id: u32) {
    if id == 0 {
        return;
    }
    let a = &mut assets[(id - 1) as usize];
    a.refs -= 1;
    a.release_calls += 1;
}

/// 資産読み込みのシーム群。
pub trait AssetLoadSeams {
    /// パスから資産を引くシーム。
    fn lookup_asset(&mut self, path: &str) -> u32;
    /// 読み込み済みタスク生成シーム。
    fn create_loaded_task(&mut self, asset: u32, priority: i32) -> u32;
    /// エントリタスク生成シーム。
    fn create_entry_task(&mut self, entry: u32, priority: i32) -> u32;
    /// パスタスク生成シーム。
    fn create_path_task(&mut self, path: &str, priority: i32) -> u32;
    /// タスクへの所有者設定シーム。
    fn task_set_owner(&mut self, task: u32, owner: u32);
    /// タスクへのパス設定シーム。
    fn task_set_path(&mut self, task: u32, path: &str);
    /// タスク仮想スロット 0x28 シーム。
    fn task_v28(&mut self, task: u32);
    /// タスク仮想スロット 0x20 シーム。
    fn task_v20(&mut self, task: u32);
    /// パス修整シーム。
    fn fix_path(&mut self, path: &str) -> String;
    /// エントリ検索シーム（キー生成を含む）。
    fn find_entry(&mut self, fixed: &str) -> u32;
    /// エントリ実行シーム（別行 0x0042c3c0 への呼び出し）。
    fn run_entry(&mut self, entry: u32, priority: i32, owner: u32) -> bool;
}

/// パスで資産を読み込む（0x0042c500）。
///
/// トレース: パス引きシームで資産を得る（ローカルスマート
/// ポインタが保持し、全ての出口で Release される）。資産が
/// あり、種別（型が null なら 0）が 3 でないか TLS フラグが
/// 立っていれば: 所有者があれば読み込み済みタスクを生成し
/// 所有者設定→仮想 0x28 の順で呼んで true、無ければ false。
/// それ以外はパス修整シーム→エントリ検索シームへ進み、
/// エントリがあり実行シームが true なら true。エントリが
/// あればエントリタスク生成＋パス設定シーム、無ければパス
/// タスク生成をし、所有者設定→仮想 0x20 の順で呼んで true。
/// タスク側スマートポインタの参照増減はシーム側に含める。
#[allow(clippy::too_many_arguments)]
pub fn load_asset_by_path(
    path: &str,
    priority: i32,
    owner: u32,
    tls_flag: u8,
    assets: &mut [AssetObj],
    seams: &mut impl AssetLoadSeams,
) -> bool {
    let asset = seams.lookup_asset(path);
    if asset != 0 {
        let kind = assets[(asset - 1) as usize].kind.unwrap_or(0);
        if kind != 3 || tls_flag != 0 {
            if owner != 0 {
                let task = seams.create_loaded_task(asset, priority);
                seams.task_set_owner(task, owner);
                seams.task_v28(task);
                asset_release(assets, asset);
                return true;
            }
            asset_release(assets, asset);
            return false;
        }
    }
    let fixed = seams.fix_path(path);
    let entry = seams.find_entry(&fixed);
    if entry != 0 && seams.run_entry(entry, priority, owner) {
        asset_release(assets, asset);
        return true;
    }
    let task = if entry != 0 {
        let t = seams.create_entry_task(entry, priority);
        seams.task_set_path(t, &fixed);
        t
    } else {
        seams.create_path_task(path, priority)
    };
    seams.task_set_owner(task, owner);
    seams.task_v20(task);
    asset_release(assets, asset);
    true
}

// ================= 0x0043b7f0 =================

/// 配送オブジェクト（シングルトン）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DispatchObj {
    /// フィールド +0x108。
    pub field108: i32,
    /// フィールド +0x04。
    pub field04: u8,
    /// フィールド +0x10c。
    pub field10c: i32,
    /// フィールド +0x110。
    pub field110: i32,
    /// Notify シームの記録（渡された this の id 列）。
    pub notify_calls: Vec<u32>,
}

/// ガードオブジェクト（基底コンストラクタの結果）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuardObj {
    /// フィールド +0x04（第 2 引数）。
    pub field_a: i32,
    /// フィールド +0x08（第 1 引数）。
    pub field_b: i32,
}

/// ガードを構築する（0x0043b7f0）。
///
/// トレース: 基底コンストラクタで +0x08 へ第 1 引数、+0x04 へ
/// 第 2 引数を書く。シングルトンが無ければ配送オブジェクトを
/// 生成する（その基底コンストラクタは +0x108, +0x04, +0x10c,
/// +0x110 を 0 にする）。シングルトンの Notify シームへ自分を
/// 渡す。
pub fn construct_guard(a: i32, b: i32, self_id: u32, singleton: &mut Option<DispatchObj>) -> GuardObj {
    let guard = GuardObj { field_a: b, field_b: a };
    if singleton.is_none() {
        *singleton = Some(DispatchObj::default());
    }
    singleton.as_mut().unwrap().notify_calls.push(self_id);
    guard
}

