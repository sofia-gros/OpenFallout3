//! b08: ベクトル比較・テキストリスト複製・モデル id 取得・通知値
//! 準備・追加数再帰・現在セル切替・テクスチャ読み込み・エントリ
//! 取得系の下書き群（8行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b08.rs

use crate::reatk_b1_420000b::b01::heap_context_enter;
use crate::reatk_b1_420000b::chain::Chain;

#[cfg(test)]
#[path = "b08_tests.rs"]
mod tests;

// ================= 0x00432d10 =================

/// 4 成分ベクトルが大域ベクトルと違うか（0x00432d10）。
///
/// トレース: 成分ごとに差を取り絶対値にする。差が 0.001 以下
/// の成分に x:8, y:4, z:2, w:1 のビットを立てたマスクを作り、
/// (mask & 0xe) != 0xe のとき true。つまり w の違いだけでは
/// true にならない。
pub fn vec_differs_from_global(value: [f32; 4], global: [f32; 4]) -> bool {
    let mut mask = 0i32;
    if (value[0] - global[0]).abs() <= 0.001 {
        mask |= 8;
    }
    if (value[1] - global[1]).abs() <= 0.001 {
        mask |= 4;
    }
    if (value[2] - global[2]).abs() <= 0.001 {
        mask |= 2;
    }
    if (value[3] - global[3]).abs() <= 0.001 {
        mask |= 1;
    }
    (mask & 0xe) != 0xe
}

// ================= 0x0042a040 =================

/// テキストリスト（先頭テキストと後続ノード列）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextList {
    /// 先頭テキスト。
    pub text: Option<String>,
    /// 後続ノードのテキスト列（先頭がリストの tail）。
    pub tail: Vec<String>,
}

/// テキストリスト複製のシーム群。
pub trait TextListSeams {
    /// 確保シーム（バイト数）。
    fn alloc(&mut self, bytes: usize);
    /// 文字列複製シーム（確保＋コピー、長さ+1 バイト）。
    fn copy_text(&mut self, text: &str) -> String;
}

/// テキストノード列をリストへ複製する（0x0042a040）。
///
/// トレース: リストが無ければ確保シーム (8 バイト) で作る
/// （text と tail は空）。ノード列を辿り、各テキストを
/// 長さ+1 で複製シームへ渡し、リストに既に text があれば
/// 旧 text を持つ新ノードを確保シーム (8 バイト) で作って
/// tail の先頭へつなぎ（next への 0 代入は直後に上書きされる
/// 死んだ書き込み）、list の text を複製へ差し替える。
pub fn copy_text_list(
    node_texts: &[String],
    list: Option<TextList>,
    seams: &mut impl TextListSeams,
) -> TextList {
    let mut list = match list {
        Some(l) => l,
        None => {
            seams.alloc(8);
            TextList::default()
        }
    };
    for text in node_texts {
        seams.alloc(text.len() + 1);
        let copy = seams.copy_text(text);
        if let Some(old) = list.text.take() {
            seams.alloc(8);
            list.tail.insert(0, old);
        }
        list.text = Some(copy);
    }
    list
}

// ================= 0x00429eb0 =================

/// モデルオブジェクト（id 取得用）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelObj2 {
    /// 参照カウント +0x04。
    pub refs04: i64,
    /// 参照カウント +0x08。
    pub refs08: i64,
    /// id フィールド +0x0c。
    pub field0c: i32,
}

/// モデル id 取得の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelIdState {
    /// IO スレッド id。
    pub io_thread: u32,
    /// ローダがあるか。
    pub loader_present: bool,
    /// ローダのフラグ +0x04。
    pub loader_flag04: bool,
    /// 大域フラグ C。
    pub flag_c: bool,
}

/// モデル id 取得のシーム群。
pub trait ModelIdSeams {
    /// 名前引きシーム（仮想スロット 0x08）。
    fn lookup(&mut self, name: &str) -> Option<u32>;
    /// 現在スレッド取得シーム。
    fn current_thread(&mut self) -> u32;
    /// 一時停止シーム。
    fn pause(&mut self);
    /// 再開シーム。
    fn resume(&mut self);
    /// ローダ確認シーム。
    fn loader_check(&mut self) -> bool;
    /// フラグ確認シーム。
    fn check_flag(&mut self) -> bool;
    /// ログシーム A（書式は大域文字列のため named seam）。
    fn log_a(&mut self, name: &str);
    /// ログシーム B（書式は大域文字列のため named seam）。
    fn log_b(&mut self, name: &str);
    /// キュータスク実行シーム（フラグバイトを整えてから実行）。
    fn run_queued_task(&mut self, name: &str, a2: i32, a3: bool, flags: u8) -> u32;
}

/// 名前でモデルの id を取得する（0x00429eb0）。
///
/// トレース: 名前引きが失敗したら: IO スレッドでなければ一時
/// 停止。paused かつローダがありフラグが立ち、quiet でなく、
/// ローダ確認・フラグ確認が偽で大域フラグ C が偽ならログ A。
/// タスクを (名前, 0, a2, a3, false) で作り、フラグバイトへ
/// a5 なら 0x20 を立て、そうでなければ落とし、常に 0x10 を
/// 立てて 2 つの処理シーム（実行シームに集約）を回し、paused
/// なら再開。モデルを取り出し、タスク側参照は破棄で +0x04 を
/// 減算。成功していた場合は両参照の合計が 0 ならログ B。
/// モデルがあれば no_ref でない場合に +0x08 を増やし、
/// モデルの id フィールドを返す。無ければ 0。
#[allow(clippy::too_many_arguments)]
pub fn get_model_id(
    name: &str,
    a2: i32,
    a3: bool,
    quiet: bool,
    a5: bool,
    no_ref: bool,
    state: &ModelIdState,
    models: &mut [ModelObj2],
    seams: &mut impl ModelIdSeams,
) -> i32 {
    let p;
    match seams.lookup(name) {
        Some(found) => {
            p = found;
            if models[(p - 1) as usize].refs08 + models[(p - 1) as usize].refs04 == 0 {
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
                && !quiet
                && !seams.loader_check()
                && !seams.check_flag()
                && !state.flag_c
            {
                seams.log_a(name);
            }
            let mut flags: u8 = 0;
            if a5 {
                flags |= 0x20;
            } else {
                flags &= !0x20;
            }
            flags |= 0x10;
            let m = seams.run_queued_task(name, a2, a3, flags);
            if paused {
                seams.resume();
            }
            if m != 0 {
                models[(m - 1) as usize].refs04 -= 1;
            }
            p = m;
        }
    }
    if p != 0 {
        if !no_ref {
            models[(p - 1) as usize].refs08 += 1;
        }
        return models[(p - 1) as usize].field0c;
    }
    0
}

// ================= 0x00437b60 =================

/// 通知値を準備する（0x00437b60）。
///
/// トレース: 保持値が 0 の場合のみ動く。TLS 文脈を 7 にする
/// スコープ下（終了時に復元）で、値生成シーム (引数 5) の結果を
/// 保持スロットへ割り当てる。プレイヤーの項目チェーンを辿り
/// （末尾の空ノードで打ち切り、項目があれば）各項目のリスナへ
/// 通知シーム (5, 保持値) を呼び、相手方があればそのリスナへも
/// 同じ通知をする。
pub fn ensure_notification_value(
    queued: &mut u32,
    chain: &Chain,
    other_present: bool,
    tls: &mut i32,
    create_value: &mut impl FnMut(i32) -> u32,
    notify: &mut impl FnMut(u32, i32, u32),
    notify_other: &mut impl FnMut(i32, u32),
) {
    if *queued == 0 {
        let saved = heap_context_enter(tls, 7);
        let value = create_value(5);
        *queued = value;
        let mut idx = 0usize;
        loop {
            if chain.is_terminal_empty(idx) || idx >= chain.items.len() {
                break;
            }
            let item = chain.items[idx];
            if item != 0 {
                notify(item, 5, *queued);
            }
            idx += 1;
        }
        if other_present {
            notify_other(5, *queued);
        }
        *tls = saved;
    }
}

