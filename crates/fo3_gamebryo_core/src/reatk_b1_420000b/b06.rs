//! b06: タスク実行・配送・保存書込・セル配置系の下書き群（4行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b06.rs
use crate::reatk_b1_420000b::chain::Chain;

#[cfg(test)]
#[path = "b06_tests.rs"]
mod tests;

// ================= 0x0042c3c0 =================

/// タスクオブジェクト。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskObj {
    /// 参照カウント。
    pub ref_count: i64,
    /// 状態。
    pub state: i64,
    /// フラグ 64 ビット（レベルはビット 16 バイト）。
    pub flags10: i64,
    /// フラグバイト列 +0x34。
    pub flag_bits: u8,
    /// delete シームの呼び出し回数。
    pub delete_this_calls: u32,
}

/// 状態遷移の内部トレース（比較交換: 現在値が from のときだけ to へ）。
fn change_state(tasks: &mut [TaskObj], id: u32, from: i64, to: i64) -> bool {
    let t = &mut tasks[(id - 1) as usize];
    if t.state == from {
        t.state = to;
        true
    } else {
        false
    }
}

/// 参照を手放す内部トレース（0 になったら delete シーム）。
fn task_dec_ref(tasks: &mut [TaskObj], id: u32) {
    if id == 0 {
        return;
    }
    let t = &mut tasks[(id - 1) as usize];
    t.ref_count -= 1;
    if t.ref_count == 0 {
        t.delete_this_calls += 1;
    }
}

/// タスクまわりのシーム群。
pub trait TaskSeams {
    /// 値設定シーム。
    fn set_value(&mut self, task: u32, value: i32);
    /// レベル設定シーム（仮想スロット 0x1c）。
    fn set_level(&mut self, task: u32, level: i32);
    /// 管理側通知シーム。
    fn mgr_notify(&mut self);
}

/// タスクをレベルつきで実行する（0x0042c3c0）。
///
/// トレース: キーでタスク引く（アリーナ引きで表す named seam）。
/// ローカルスマートポインタが参照を保持する（終了時に DecRef）。
/// タスクがあれば状態を読み、3 未満かつ状態→2 の遷移が成功したら:
/// フラグビット 1 が立ちスレッドフラグが偽ならビットを落とす。
/// 値が非 0 なら値設定シーム。2→元の状態への遷移が成功したら、
/// タスクのレベルバイトが引数レベルより大きければレベル設定
/// シーム、そうでなければ管理通知シームを呼び、true を返す。
/// それ以外は false。
pub fn run_task_with_level(
    key: u32,
    level: i32,
    value: i32,
    thread_flag: bool,
    tasks: &mut [TaskObj],
    seams: &mut impl TaskSeams,
) -> bool {
    let obj = if key >= 1 && (key as usize) <= tasks.len() { key } else { 0 };
    let mut result = false;
    if obj != 0 {
        tasks[(obj - 1) as usize].ref_count += 1; // ローカル Ptr の Incref
        let state = tasks[(obj - 1) as usize].state;
        if state < 3 && change_state(tasks, obj, state, 2) {
            if tasks[(obj - 1) as usize].flag_bits & 2 != 0 && !thread_flag {
                tasks[(obj - 1) as usize].flag_bits &= !2;
            }
            if value != 0 {
                seams.set_value(obj, value);
            }
            if change_state(tasks, obj, 2, state) {
                let task_level = ((tasks[(obj - 1) as usize].flags10 >> 16) as u8) as i32;
                if task_level > level {
                    seams.set_level(obj, level);
                } else {
                    seams.mgr_notify();
                }
                result = true;
            }
        }
        task_dec_ref(tasks, obj);
    }
    result
}

// ================= 0x0042f5f0 =================

/// 配送タスク。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DispatchTask {
    /// 参照カウント。
    pub ref_count: i64,
    /// id（ビット 16 バイトがテーブル添字）。
    pub id: i64,
    /// delete シームの呼び出し回数。
    pub delete_this_calls: u32,
}

/// テーブルエントリ（プールへの参照）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DispatchEntry {
    /// プール id。
    pub pool: u32,
}

/// プール（TLS 添字を保持）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DispatchPool {
    /// TLS 添字。
    pub tls_index: u32,
}

/// 配送のシーム群。
pub trait DispatchSeams {
    /// TLS 取得シーム。
    fn tls_get(&mut self, index: u32) -> u32;
    /// プールからのデータ生成シーム。
    fn pool_create(&mut self, pool: u32, entry: u32) -> u32;
    /// データへの追加シーム（タスクの参照を増やす）。
    fn data_add(&mut self, data: u32, task: u32);
    /// テーブル呼び出しシーム。
    fn table_call(&mut self);
}

/// タスクをスレッド別データへ配送する（0x0042f5f0）。
///
/// トレース: ローカルスマートポインタがタスクの参照を保持する
/// （終了時に DecRef）。タスク id のビット 16 バイトでテーブル
/// エントリを引き、そのプールの TLS 添字でデータを取得し、
/// 無ければプール生成シームで作る。データ追加シーム→テーブル呼び出しシームの順。
pub fn dispatch_task(
    task_id: u32,
    task: &mut DispatchTask,
    entries: &[DispatchEntry],
    pools: &[DispatchPool],
    seams: &mut impl DispatchSeams,
) {
    task.ref_count += 1;
    let index = ((task.id >> 16) as u8) as usize;
    let entry_id = index as u32 + 1;
    let pool = entries[index].pool;
    let tls = pools[(pool - 1) as usize].tls_index;
    let mut data = seams.tls_get(tls);
    if data == 0 {
        data = seams.pool_create(pool, entry_id);
    }
    seams.data_add(data, task_id);
    task.ref_count += 1; // data_add 内の Incref（Ptr 受け渡し）
    seams.table_call();
    task.ref_count -= 1;
    if task.ref_count == 0 {
        task.delete_this_calls += 1;
    }
}

// ================= 0x004362b0 =================

/// 保存項目（所有者と値）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaveItem {
    /// 所有者 id（0 が null）。
    pub owner: u32,
    /// 値 +0x04（2 バイトで書く）。
    pub m4: i16,
}

/// 保存所有者（id 値）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaveOwner {
    /// id 値。
    pub mc: i32,
}

/// デバッグレコード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecInfo {
    /// フォーム id。
    pub id: u32,
    /// レコード +5 のフラグ値。
    pub flags_at_5: i32,
}

/// 保存書込のシーム群（pos は書込済みバイト数のモデル）。
pub trait WriteSeams {
    /// ブロック有無シーム。
    fn has_block(&mut self) -> bool;
    /// 書込シーム A。
    fn write_a(&mut self, bytes: &[u8], pos: &mut i64);
    /// 書込シーム B（項目 id 用）。
    fn write_b(&mut self, bytes: &[u8], pos: &mut i64);
    /// フォーム名取得シーム。
    fn form_name(&mut self, id: u32) -> String;
    /// デバッグログシーム（書式文字列は未同定の大域のため引数列で表す）。
    fn debug_log(&mut self, delta: i64, id: u32, name: String, flags: i32);
    /// サイズ後書きシーム（位置と 2 バイト値）。
    fn patch_size(&mut self, at: i64, size: i16);
}

/// 保存ブロックを書き出す（0x004362b0）。
///
/// トレース: ブロック有無シームが真ならタグ 0x424c4f4b を
/// 書込 A (4 バイト) し、現在位置を控えてサイズ placeholder を
/// 書込 A (2 バイト)。チェーンのデータ非 null 個数を書込 A
/// (4 バイト) し、各項目について所有者 id（無ければ 0）を
/// 書込 B (4 バイト)、項目値を書込 A (2 バイト) の順に書く。
/// バージョンが 0x32 以上なら時刻値を書込 A (4 バイト)。
/// デバッグフラグとレコードがあればデバッグログシームへ
/// (書込量, id, 名前, フラグ) を渡す。最後にブロック有無を
/// 再度調べ、真なら控えた位置へ (現在位置−控えた位置) を
/// 2 バイトで後書きする。
#[allow(clippy::too_many_arguments)]
pub fn write_save_block(
    chain: &Chain,
    items: &[SaveItem],
    owners: &[SaveOwner],
    version_flag: u8,
    time_value: f32,
    debug_flag: bool,
    rec: Option<&RecInfo>,
    pos: &mut i64,
    seams: &mut impl WriteSeams,
) {
    let start = *pos;
    let mut mark: Option<i64> = None;
    if seams.has_block() {
        seams.write_a(&0x424c4f4bu32.to_le_bytes(), pos);
        mark = Some(*pos);
        seams.write_a(&0i16.to_le_bytes(), pos);
    }
    let mut count = 0u32;
    for &data in &chain.items {
        if data != 0 {
            count += 1;
        }
    }
    seams.write_a(&count.to_le_bytes(), pos);
    for &data in &chain.items {
        if data != 0 {
            let item = &items[(data - 1) as usize];
            let id = if item.owner != 0 {
                owners[(item.owner - 1) as usize].mc
            } else {
                0
            };
            seams.write_b(&id.to_le_bytes(), pos);
            seams.write_a(&item.m4.to_le_bytes(), pos);
        }
    }
    if version_flag >= 0x32 {
        seams.write_a(&time_value.to_le_bytes(), pos);
    }
    if debug_flag {
        if let Some(r) = rec {
            let name = seams.form_name(r.id);
            seams.debug_log(*pos - start, r.id, name, r.flags_at_5);
        }
    }
    if seams.has_block() {
        if let Some(m) = mark {
            let size = (*pos - m) as i16;
            seams.patch_size(m, size);
        }
    }
}

// ================= 0x00438ae0 =================

/// 配置セル情報。
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceCellInfo {
    /// フラグバイト（ビット 0 が MRU 側、ビット 1 が追加判定）。
    pub flags: u8,
    /// 追加判定バイト +0x50。
    pub unk50: u8,
    /// セル名。
    pub name: String,
    /// 格子 x（取得 callee の結果）。
    pub grid_x: i32,
    /// 格子 y（取得 callee の結果）。
    pub grid_y: i32,
    /// フォーム id。
    pub form_id: u32,
}

/// セル配置のシーム群。
pub trait PlaceCellSeams {
    /// ワールドからセルを引くシーム。
    fn world_cell(&mut self, cx: i32, cy: i32) -> u32;
    /// セル生成シーム。
    fn create_cell(&mut self, cx: i32, cy: i32, world: u32, flag: bool) -> u32;
    /// ワールドへの登録シーム。
    fn world_add(&mut self, cell: u32);
    /// セルフラグ設定シーム。
    fn cell_set_flag(&mut self, cell: u32, flag: bool);
    /// 格子占有確認シーム。
    fn grid_has(&mut self, gx: i32, gy: i32) -> bool;
    /// MRU 側追加シーム（別行 0x00433570）。
    fn add_cell_mru(&mut self, cell: u32);
    /// 挿入側追加シーム（別行 0x00434ff0）。
    fn add_cell_insert(&mut self, cell: u32);
    /// メッセージ整形シーム（書式は大域文字列のため named seam）。
    fn format_msg(&mut self, name: &str, x: i32, y: i32, form_id: u32) -> String;
    /// 格子への配置シーム。
    fn grid_set(&mut self, gx: i32, gy: i32, cell: u32);
    /// 格子配置の後処理シーム。
    fn grid_place(&mut self, gx: i32, gy: i32);
    /// 地形チェックシーム。
    fn land_check(&mut self, cell: u32, flag: bool) -> bool;
    /// 地形リセットシーム。
    fn land_reset(&mut self, cell: u32, a: i32, b: i32);
    /// 地形範囲取得シーム。
    fn land_extents(&mut self, cell: u32) -> (f32, f32);
    /// セル高さ取得シーム。
    fn cell_height(&mut self, cell: u32) -> f32;
    /// 追加呼び出しシーム。
    fn extra_call(&mut self, cell: u32);
    /// 地域適用シーム。
    fn land_apply_region(&mut self, cell: u32, region: bool);
}

/// セルを格子へ配置する（0x00438ae0）。
///
/// トレース: ワールドが無ければ戻る。ワールドからセルを引き、
/// 無ければ生成 (world, true) →登録→フラグ設定の順。格子が
/// 既に占有されていれば、セルフラグビット 0 で MRU 側／挿入側
/// の追加シームを呼んで戻る。そうでなければメッセージ整形
/// シーム（結果は本体でも使われない）、格子配置シーム、後処理
/// シーム、地形チェックが偽なら地形リセット (0, 0)、範囲 x が
/// セル高さ未満かどうかでセルフラグビット 1 を書き換え、大域
/// フラグが立ちビット 1 があり +0x50 が 0 なら追加シーム、
/// 最後に地域適用シーム。
#[allow(clippy::too_many_arguments)]
pub fn place_cell(
    gx: i32,
    gy: i32,
    cx: i32,
    cy: i32,
    world: u32,
    region: bool,
    global_flag: bool,
    cells: &mut [PlaceCellInfo],
    seams: &mut impl PlaceCellSeams,
) {
    if world == 0 {
        return;
    }
    let mut cell = seams.world_cell(cx, cy);
    if cell == 0 {
        cell = seams.create_cell(cx, cy, world, true);
        seams.world_add(cell);
        seams.cell_set_flag(cell, true);
    }
    if seams.grid_has(gx, gy) {
        if cells[(cell - 1) as usize].flags & 1 != 0 {
            seams.add_cell_mru(cell);
        } else {
            seams.add_cell_insert(cell);
        }
        return;
    }
    {
        let info = &cells[(cell - 1) as usize];
        let _msg = seams.format_msg(&info.name.clone(), info.grid_x, info.grid_y, info.form_id);
    }
    seams.grid_set(gx, gy, cell);
    seams.grid_place(gx, gy);
    if !seams.land_check(cell, true) {
        seams.land_reset(cell, 0, 0);
    }
    let extents = seams.land_extents(cell);
    let height = seams.cell_height(cell);
    if extents.0 < height {
        cells[(cell - 1) as usize].flags |= 2;
    } else {
        cells[(cell - 1) as usize].flags &= !2;
    }
    if global_flag && cells[(cell - 1) as usize].flags & 2 != 0 && cells[(cell - 1) as usize].unk50 == 0 {
        seams.extra_call(cell);
    }
    seams.land_apply_region(cell, region);
}

