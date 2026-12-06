//! b07b: エントリ取得・モデル取得・参照保持・仕上げ更新系の下書き群（4行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b07b.rs

use crate::reatk_b1_420000b::b01::RefCounted;

#[cfg(test)]
#[path = "b07b_tests.rs"]
mod tests;

// ================= 0x0043c570 =================

/// 添字でエントリを引く（0x0043c570）。
///
/// トレース: 添字が個数以上なら null (0)、そうでなければ
/// エントリ列のその位置を返す。
pub fn get_entry_at(entries: &[u32], count: u16, index: u32) -> u32 {
    if index >= count as u32 {
        return 0;
    }
    entries[index as usize]
}

// ================= 0x0042cff0 =================

/// モデルオブジェクト（2 種の参照カウント）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelObj {
    /// 参照カウント +0x0c。
    pub refs0c: i64,
    /// 参照カウント +0x10。
    pub refs10: i64,
}

/// モデル取得の状態（大域フラグ群）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelGetState {
    /// IO スレッド id。
    pub io_thread: u32,
    /// ローダがあるか。
    pub loader_present: bool,
    /// ローダのフラグ +0x04。
    pub loader_flag04: bool,
    /// 大域フラグ A。
    pub flag_a: bool,
    /// 大域フラグ B。
    pub flag_b: bool,
    /// 大域フラグ C。
    pub flag_c: bool,
}

/// モデル取得のシーム群。
pub trait ModelGetSeams {
    /// 名前引きシーム（仮想スロット 0x08）。
    fn lookup(&mut self, name: &str) -> Option<u32>;
    /// 現在スレッド取得シーム。
    fn current_thread(&mut self) -> u32;
    /// 一時停止シーム。
    fn pause(&mut self);
    /// 再開シーム。
    fn resume(&mut self);
    /// フラグ確認シーム。
    fn check_flag(&mut self) -> bool;
    /// ログシーム A（書式は大域文字列のため named seam）。
    fn log_a(&mut self, name: &str);
    /// ログシーム B（書式は大域文字列のため named seam）。
    fn log_b(&mut self, name: &str);
    /// キュータスク実行シーム（生成→2 つの処理→モデル取り出し）。
    fn run_queued_task(&mut self, name: &str) -> u32;
}

/// 名前でモデルを取得する（0x0042cff0）。
///
/// トレース: 名前引きシームが失敗したら: 現在スレッドが IO
/// スレッドと異なれば一時停止シームを呼び paused とする。
/// paused かつローダがあり、そのフラグが立ち、大域フラグ
/// A/B がどちらも偽で確認シームが偽、大域フラグ C が偽なら
/// ログシーム A (名前)。キュータスク実行シームでモデルを得て、
/// paused なら再開シーム。得たモデルの参照 +0x0c はタスク側
/// スマートポインタの破棄で減算される。成功していた場合は
/// 両参照の合計が 0 ならログシーム B (名前)。最後にモデルが
/// あれば参照 +0x10 を増やしてモデルを返す。
pub fn get_model(
    name: &str,
    state: &ModelGetState,
    models: &mut [ModelObj],
    seams: &mut impl ModelGetSeams,
) -> u32 {
    let p;
    match seams.lookup(name) {
        Some(found) => {
            p = found;
            if models[(p - 1) as usize].refs10 + models[(p - 1) as usize].refs0c == 0 {
                seams.log_b(name);
            }
        }
        None => {
            let paused = if seams.current_thread() != state.io_thread {
                seams.pause();
                true
            } else {
                false
            };
            if paused
                && state.loader_present
                && state.loader_flag04
                && !(state.flag_a || state.flag_b)
                && !seams.check_flag()
                && !state.flag_c
            {
                seams.log_a(name);
            }
            let m = seams.run_queued_task(name);
            if paused {
                seams.resume();
            }
            if m != 0 {
                models[(m - 1) as usize].refs0c -= 1;
            }
            p = m;
        }
    }
    if p != 0 {
        models[(p - 1) as usize].refs10 += 1;
    }
    p
}

// ================= 0x0042e810 =================

/// 参照オブジェクト（破棄記録つき）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefObj2 {
    /// 参照カウント。
    pub refs: i64,
    /// Destroy シームへ渡された引数の記録。
    pub destroy_calls: Vec<u32>,
}

/// 参照を手放す内部トレース（0 で Destroy(1)）。
fn holder_dec(objs: &mut [RefObj2], id: u32) {
    if id == 0 {
        return;
    }
    let o = &mut objs[(id - 1) as usize];
    o.refs -= 1;
    if o.refs == 0 {
        o.destroy_calls.push(1);
    }
}

/// 参照保持のシーム群。
pub trait StoreSeams {
    /// スレッド別保持先の取得シーム。
    fn get_thing(&mut self) -> u32;
    /// セマフォ解放シーム。
    fn release_semaphore(&mut self);
}

/// 最後の参照として保持する（0x0042e810）。
///
/// トレース: 引数を保持するローカルホルダ（生成で Incref）を
/// 作り、保持先取得シームの保持スロットへ代入する（代入演算子
/// 形: 旧値が異なれば旧値を DecRef し、新値を Incref）。
/// ローカルホルダの破棄で引数を DecRef する。その後セマフォ
/// カウントが 0 なら解放シームを呼びカウントを増やす。
pub fn store_last_ref(
    arg: u32,
    last: &mut u32,
    sem_count: &mut i64,
    objs: &mut [RefObj2],
    seams: &mut impl StoreSeams,
) {
    if arg != 0 {
        objs[(arg - 1) as usize].refs += 1;
    }
    let _thing = seams.get_thing();
    if *last != arg {
        holder_dec(objs, *last);
        *last = arg;
        if arg != 0 {
            objs[(arg - 1) as usize].refs += 1;
        }
    }
    holder_dec(objs, arg);
    if *sem_count == 0 {
        seams.release_semaphore();
        *sem_count += 1;
    }
}

// ================= 0x00437420 =================

/// 仕上げ更新のシーム群。
pub trait FinishSeams {
    /// 保留リスト消去シーム。
    fn clear_pending(&mut self);
    /// レンダラリセットシーム。
    fn renderer_reset(&mut self);
    /// 更新シーム。
    fn update(&mut self, a: bool, b: i32);
    /// 保持判定シーム。
    fn is_kept(&mut self, target: u32) -> bool;
    /// 管理側の除去シーム。
    fn mgr_remove(&mut self, target: u32);
    /// 仕上げシーム。
    fn finish(&mut self, a: bool);
}

/// 更新を仕上げる（0x00437420）。
///
/// トレース: 保留リスト消去シーム。(a が偽か対象がある) かつ
/// 管理側があれば: レンダラリセット、共有オブジェクトがあれば
/// DecRef して 0 にし、要更新フラグを立てる。更新シーム
/// (a, 0)。対象があり a が偽で保持判定シームが偽なら管理側の
/// 除去シーム。仕上げシーム (a)。完了フラグを立てる。a と b が
/// どちらも偽なら対象を 0 にする。
#[allow(clippy::too_many_arguments)]
pub fn finish_update(
    a: bool,
    b: bool,
    target: &mut u32,
    done: &mut bool,
    mgr_present: bool,
    shared: &mut u32,
    needs_refresh: &mut bool,
    objs: &mut [RefCounted],
    seams: &mut impl FinishSeams,
) {
    seams.clear_pending();
    if (!a || *target != 0) && mgr_present {
        seams.renderer_reset();
        if *shared != 0 {
            let s = *shared;
            let o = &mut objs[(s - 1) as usize];
            o.ref_count -= 1;
            if o.ref_count == 0 {
                o.delete_this_calls += 1;
            }
            *shared = 0;
        }
        *needs_refresh = true;
    }
    seams.update(a, 0);
    let t = *target;
    if t != 0 && !a && !seams.is_kept(t) {
        seams.mgr_remove(t);
    }
    seams.finish(a);
    *done = true;
    if !a && !b {
        *target = 0;
    }
}
