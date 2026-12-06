//! b04c: キュー待ち・名前登録・セルフラグ系の下書き群（3行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b04c.rs

use crate::reatk_b1_420000b::b01::RefCounted;

#[cfg(test)]
#[path = "b04c_tests.rs"]
mod tests;

// ================= 0x00430df0 =================

/// キュー待ちの大域値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PollGlobals {
    /// モードフィールド（6 かどうかで制限が変わる）。
    pub mode40: i32,
    /// レート値。
    pub rate: f32,
}

/// キュー待ちのシーム群。
pub trait PollSeams {
    /// 時刻取得シーム。
    fn now(&mut self) -> i64;
    /// 取得シーム（オブジェクトフラグと out を書き、参照 id を返す）。
    fn fetch(&mut self, flags: &mut u8, out: &mut i32) -> u32;
    /// 参照呼び出しシーム（仮想スロット 0x08 相当）。
    fn call_ref(&mut self, r: u32);
    /// 管理呼び出しシーム（仮想スロット 0x05 相当）。
    fn call_mgr(&mut self, out: i32);
}

/// キューを制限時間まで回す（0x00430df0）。
///
/// トレース: モードが 6 でなければ制限は レート×100000 の整数化、
/// 6 なら レート×5 の整数化（開始時刻はどちらも先に取る）。
/// do-while: 時刻−開始が制限を超えたら打ち切り。out を 0 にして
/// 取得シームを呼び、参照が得られれば参照シーム→管理シーム (out)
/// の順に呼び、参照は反復終わりに DecRef される。オブジェクト
/// フラグのビット 2 が立つまで繰り返し、戻り値はビット 1。
pub fn poll_queue(g: &PollGlobals, objs: &mut [RefCounted], seams: &mut impl PollSeams) -> bool {
    let start = seams.now();
    let limit = if g.mode40 != 6 {
        (g.rate * 100000.0) as i64
    } else {
        (g.rate * 5.0) as i64
    };
    let mut flags = 0u8;
    loop {
        if seams.now() - start > limit {
            break;
        }
        let mut out = 0i32;
        let r = seams.fetch(&mut flags, &mut out);
        if r != 0 {
            seams.call_ref(r);
            seams.call_mgr(out);
            let obj = &mut objs[(r - 1) as usize];
            obj.ref_count -= 1;
            if obj.ref_count == 0 {
                obj.delete_this_calls += 1;
            }
        }
        if flags & 2 != 0 {
            break;
        }
    }
    (flags >> 1) & 1 != 0
}

// ================= 0x004322d0 =================

/// 名前登録のシーム群。
pub trait InsertSeams {
    /// 文字変換シーム（1 バイト）。
    fn map_char(&mut self, c: u8) -> u8;
    /// スレッドデータ引きシーム。
    fn tls_lookup(&mut self) -> Option<u32>;
    /// スレッドデータ生成シーム。
    fn tls_create(&mut self) -> u32;
    /// ハッシュシーム。
    fn hash(&mut self, key: &str) -> u32;
    /// 挿入シーム。
    fn insert(&mut self, hash: u32, key: &str, value: u32, overwrite: u32) -> bool;
}

/// 名前を正規化して値を登録する（0x004322d0）。
///
/// トレース: 名前の各バイトを変換シームで写した小文字化キー
/// （1000 バイトバッファはモデルでは文字列）を作る。スレッド
/// データを引き、無ければ生成シームで得る。ハッシュシーム
/// (キー) を計算し、挿入シームへ (ハッシュ, キー, 値, 上書き)
/// で渡した結果を返す。
pub fn insert_named_value(
    name: &str,
    value: u32,
    overwrite: u32,
    seams: &mut impl InsertSeams,
) -> bool {
    let mut lower = String::with_capacity(name.len());
    for &b in name.as_bytes() {
        lower.push(seams.map_char(b) as char);
    }
    let _data = match seams.tls_lookup() {
        Some(d) => d,
        None => seams.tls_create(),
    };
    let hash = seams.hash(&lower);
    seams.insert(hash, &lower, value, overwrite)
}

// ================= 0x00435550 =================

/// フラグオブジェクト（+0x30 フラグと +0x24 判定値）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagsObj {
    /// フラグ +0x30。
    pub flags30: u32,
    /// 判定値 +0x24。
    pub unk24: i32,
}

/// フラグ用セル（データのエントリ列、kind 添字でフラグ対象 id）。
#[derive(Clone, Debug, PartialEq)]
pub struct FlagCell {
    /// エントリ列（データが無い場合は None）。
    pub entries: Option<Vec<u32>>,
}

/// セルフラグ更新の状態。
#[derive(Clone, Debug, PartialEq)]
pub struct CellFlagsState {
    /// 主セル id。
    pub main: u32,
    /// セル列。
    pub cells: Vec<u32>,
    /// その他セル列。
    pub others: Vec<u32>,
    /// アクティブなフラグ対象 id。
    pub active: u32,
    /// 自分の id（戻り値用）。
    pub self_id: u32,
}

/// セルフラグ更新のシーム群。
pub trait CellFlagsSeams {
    /// 通知シーム（セル, 有効化か, kind）。
    fn notify(&mut self, cell: u32, enabled: bool, kind: i32);
    /// フラグ対象の生成シーム（アリーナへ追加し id を返す）。
    fn create_flags(&mut self, flags: &mut Vec<FlagsObj>) -> u32;
    /// 格子セル引きシーム。
    fn grid_lookup(&mut self, i: u32, j: u32) -> u32;
}

/// セル単位のフラグ更新（update の内部トレース、通知つき）。
fn cell_flag_update(
    cell: u32,
    kind: i32,
    disable: bool,
    cells: &[FlagCell],
    flags: &mut [FlagsObj],
    seams: &mut impl CellFlagsSeams,
) {
    if kind <= 8 {
        if let Some(entries) = &cells[(cell - 1) as usize].entries {
            let p = entries[kind as usize];
            if p != 0 {
                if !disable {
                    flags[(p - 1) as usize].flags30 |= 1;
                } else {
                    flags[(p - 1) as usize].flags30 &= !1;
                }
            }
        }
        seams.notify(cell, !disable, kind);
    }
}

/// セル単位のフラグ処理（process 形の内部トレース、通知なし）。
fn cell_flag_process(
    cell: u32,
    kind: i32,
    disable: bool,
    cells: &[FlagCell],
    flags: &mut [FlagsObj],
) {
    if matches!(kind, 0 | 1 | 2 | 3 | 4 | 5 | 7 | 8) {
        if let Some(entries) = &cells[(cell - 1) as usize].entries {
            let p = entries[kind as usize];
            if p != 0 {
                if !disable {
                    flags[(p - 1) as usize].flags30 |= 1;
                } else {
                    flags[(p - 1) as usize].flags30 &= !1;
                }
            }
        }
    }
}

/// セルフラグを一括更新する（0x00435550）。
///
/// トレース: 先に大域マスクへ kind ビットを立てる／落とす。
/// kind が 11 なら: アクティブ対象が無いか、その +0x24 に
/// ビット 1 が無ければ新規生成シームの対象へフラグを書いて
/// その id を返し、使える場合はアクティブ id を返す。
/// それ以外: 件数は grid なら 0、そうでなければ大域件数。
/// i = -1（主セル）から件数まで update 形（通知つき）で処理。
/// grid でなければその他列を大域件数ぶん process 形で処理して
/// 自分の id を返し、grid なら格子を全走査して process 形で
/// 処理し格子サイズを返す。kind が負の入力でのマスクシフトは
/// 原典では未定義動作のため対象外（この下書きではビット操作を
/// 省く）。
#[allow(clippy::too_many_arguments)]
pub fn update_cell_flags(
    kind: i32,
    disable: bool,
    grid: bool,
    state: &CellFlagsState,
    cells: &mut [FlagCell],
    flags: &mut Vec<FlagsObj>,
    mask: &mut u32,
    count_global: i32,
    others_len: u32,
    grid_size: u32,
    seams: &mut impl CellFlagsSeams,
) -> u32 {
    if kind >= 0 {
        if !disable {
            *mask |= 1u32 << kind;
        } else {
            *mask &= !(1u32 << kind);
        }
    }
    if kind == 11 {
        let active = state.active;
        if active == 0 || flags[(active - 1) as usize].unk24 & 2 == 0 {
            let p = seams.create_flags(flags);
            if !disable {
                flags[(p - 1) as usize].flags30 |= 1;
            } else {
                flags[(p - 1) as usize].flags30 &= !1;
            }
            return p;
        }
        return active;
    }
    let count = if grid { 0 } else { count_global };
    let mut i = -1i32;
    while i < count {
        let c = if i == -1 { state.main } else { state.cells[i as usize] };
        if c != 0 && kind >= 0 {
            cell_flag_update(c, kind, disable, cells, flags, seams);
        }
        i += 1;
    }
    if !grid {
        let mut j = 0u32;
        while j < others_len {
            let c = state.others[j as usize];
            if c != 0 {
                cell_flag_process(c, kind, disable, cells, flags);
            }
            j += 1;
        }
        state.self_id
    } else {
        for i2 in 0..grid_size {
            for j2 in 0..grid_size {
                let c = seams.grid_lookup(i2, j2);
                if c != 0 {
                    cell_flag_process(c, kind, disable, cells, flags);
                }
            }
        }
        grid_size
    }
}
