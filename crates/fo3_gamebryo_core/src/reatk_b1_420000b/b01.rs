//! b01: 設定リスト・参照カウント・フォーム適用・配置系の下書き群（8行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b01.rs
//!
//! ポインタは u32 の id で表し、0 が null。実体はアリーナ（Vec）の添字+1 が id。
//! 未同定の callee／大域値は named seam（トレイト・クロージャ・記録用 Vec）にする。

use crate::reatk_b1_420000b::chain::{chain_prepend, Chain};

#[cfg(test)]
#[path = "b01_tests.rs"]
mod tests;

/// ヒープ文脈ガードのトレース: 保存→ `id` を設定→ 復元。
/// 呼び出し側は処理の前後で `heap_context_enter` / 復元代入を行う。
pub fn heap_context_enter(ctx: &mut i32, id: i32) -> i32 {
    let saved = *ctx;
    *ctx = id;
    saved
}

// ================= 0x0042b500 =================

/// 設定キー一覧へ一意な設定を追加する（0x0042b500）。
///
/// トレース: ヒープ文脈 9 のガード下で、リストが空でなく一意でなければ
/// 何もせず戻る。一意判定は先頭ノードから全ノードを辿り、キー文字列を
/// 大文字小文字を区別せず比較する（一致したら警告文を記録し false）。
/// 追加はリスト挿入シーム（chain_prepend の head-swap トレース）。
/// 注: item が null のノードのキー読み取りは原典では未定義動作のため
/// 対象外とし、この下書きでは空文字列として比較する。
pub fn add_setting_if_unique(
    settings: &mut Chain,
    keys: &mut Vec<String>,
    new_key: &str,
    heap_ctx: &mut i32,
    log: &mut Vec<String>,
) -> bool {
    let saved = heap_context_enter(heap_ctx, 9);
    let is_empty = settings.items.len() == 1 && settings.items[0] == 0;
    let mut added = false;
    if is_empty || setting_key_is_unique(settings, keys, new_key, log) {
        keys.push(new_key.to_string());
        let id = keys.len() as u32;
        chain_prepend(settings, id);
        added = true;
    }
    *heap_ctx = saved;
    added
}

/// 一意判定の内部トレース（0x0042b500 の IsUnique）。
fn setting_key_is_unique(
    settings: &Chain,
    keys: &[String],
    new_key: &str,
    log: &mut Vec<String>,
) -> bool {
    for &item in &settings.items {
        let existing: &str = if item == 0 {
            ""
        } else {
            &keys[(item - 1) as usize]
        };
        if existing.eq_ignore_ascii_case(new_key) {
            log.push(format!(
                "DEFAULT: Setting key '{new_key}' already used in list.\nSetting keys must be unique.\n"
            ));
            return false;
        }
    }
    true
}

// ================= 0x004391f0 =================

/// 単方向チェーンノード（next のみを保持する破棄対象）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChainNode {
    /// 次ノード id（0 で終端）。
    pub next: u32,
}

/// チェーン全ノードを破棄し、8 つの文字列設定を順に読み込む（0x004391f0）。
///
/// トレース: 先頭から next を先読みしながらノードを破棄（順序を `deleted`
/// に記録するシーム）し、head を 0 にする。続いて 8 設定を固定順に調べ、
/// 値の先頭バイトが 0 でないものだけローダシームへ (値, 1, 1) で渡す
/// （呼び出しを `loads` に記録するシーム）。
pub fn clear_chain_and_load_settings(
    _nodes: &mut Vec<ChainNode>,
    head: &mut u32,
    settings: &[String; 8],
    deleted: &mut Vec<u32>,
    loads: &mut Vec<(String, i32, i32)>,
) {
    let nodes_snapshot: Vec<ChainNode> = _nodes.clone();
    let mut node = *head;
    while node != 0 {
        let next = nodes_snapshot[(node - 1) as usize].next;
        deleted.push(node);
        node = next;
    }
    *head = 0;
    for setting in settings {
        if !setting.is_empty() {
            loads.push((setting.clone(), 1, 1));
        }
    }
}

// ================= 0x004368e0 =================

/// 参照カウント対象（DecRefCount で 0 になったら DeleteThis シーム）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefCounted {
    /// 参照カウント。
    pub ref_count: i64,
    /// DeleteThis シームの呼び出し回数。
    pub delete_this_calls: u32,
}

/// 参照を 1 つ手放す内部トレース（DecRefCount）。
fn dec_ref(objs: &mut [RefCounted], id: u32) {
    if id == 0 {
        return;
    }
    let obj = &mut objs[(id - 1) as usize];
    obj.ref_count -= 1;
    if obj.ref_count == 0 {
        obj.delete_this_calls += 1;
    }
}

/// スマートポインタへの代入トレース（代入演算子の Set 形）。
/// 旧値と異なれば旧値を DecRef し、新値を保持し Incref する。
pub fn ptr_assign(objs: &mut [RefCounted], slot: &mut u32, new_value: u32) {
    if *slot != new_value {
        if *slot != 0 {
            dec_ref(objs, *slot);
        }
        *slot = new_value;
        if *slot != 0 {
            objs[(*slot - 1) as usize].ref_count += 1;
        }
    }
}

/// 4 つの文字列設定を順に読み込み、保持参照を手放す（0x004368e0）。
///
/// トレース: 4 設定を固定順に調べ、空でないものだけ対象シームへ
/// (値, 1, 1) で渡す。その後スマートポインタへ 0 を代入する
/// （ptr_assign のトレースで DecRef が走る）。
pub fn load_settings_and_release(
    settings: &[String; 4],
    held: &mut u32,
    objs: &mut Vec<RefCounted>,
    loads: &mut Vec<(String, i32, i32)>,
) {
    for setting in settings {
        if !setting.is_empty() {
            loads.push((setting.clone(), 1, 1));
        }
    }
    ptr_assign(objs, held, 0);
}

