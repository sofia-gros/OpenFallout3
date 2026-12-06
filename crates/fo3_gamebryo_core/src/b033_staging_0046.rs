//! B033 ドラフト: 0046 台帳ブロック (アニメグループ割当、アニメ
//! 更新の前段、小物コンストラクタ群、全域単体の後始末)。
//!
//! アニメ更新は部分着地: キュー排出・予約グループ発送・タイマ・
//! アイドル判定までが中核で、移動/セクション更新本体は名前付き
//! シーム `update_sections` として明示する。外部依存はシーム。

use std::collections::VecDeque;

/// アニメグループのスロット表。
#[derive(Clone, Debug)]
pub struct AnimSlotTable {
    /// グループ格納スロット (添字 = スロット番号)
    pub field_9c: [u16; 256],
    /// 値格納スロット A
    pub field_ac: [i32; 256],
    /// 値格納スロット B
    pub field_7c: [i32; 256],
    /// 通知先コンテキスト ID
    pub context: u64,
}

impl Default for AnimSlotTable {
    fn default() -> Self {
        AnimSlotTable {
            field_9c: [0; 256],
            field_ac: [0; 256],
            field_7c: [0; 256],
            context: 0,
        }
    }
}

/// グループをスロットへ割り当てる。スロット未指定 (-1) のときは
/// 種別表 A から解決だけを行い結果 0 を返す。指定時はスロット
/// 0x14→1 / 0x15→4 の読み替えを行い、種別が無効 (0xff) なら 0。
/// 種別 0..=2 では p2==0 で直接格納、p2==1 で消去格納 + 適用 +
/// 通知。種別 3..=9 では適用 + 通知。戻り値は (スロット, 結果)。
#[allow(clippy::too_many_arguments)]
pub fn assign_anim_group(
    table: &mut AnimSlotTable,
    key: i32,
    p2: i32,
    p3: i32,
    p4: i32,
    group_type: &dyn Fn(i32) -> u32,
    type_table_a: &[i32],
    type_table_b: &[i32],
    apply_group: &mut dyn FnMut(i32, i32) -> i32,
    notify: &mut dyn FnMut(u64, i32, i32),
) -> (i32, i32) {
    let idx = group_type(key);
    if p4 == -1 {
        let slot = type_table_a[(idx as usize) * 9];
        return (slot, 0);
    }
    let mut slot = p4;
    let mut result = 0;
    match slot {
        0x14 => slot = 1,
        0x15 => slot = 4,
        _ => {}
    }
    if idx == 0xff {
        return (slot, 0);
    }
    match type_table_b[(idx as usize) * 9] {
        0 | 1 | 2 => match p2 {
            0 => {
                table.field_9c[slot as usize] = key as u16;
                table.field_ac[slot as usize] = p3;
            }
            1 => {
                table.field_9c[slot as usize] = 0xff;
                table.field_7c[slot as usize] = p3;
                result = apply_group(key, p4);
                notify(table.context, 0, 1);
            }
            _ => {}
        },
        3..=9 => {
            result = apply_group(key, p4);
            notify(table.context, 0, 1);
        }
        _ => {}
    }
    (slot, result)
}

/// タイマエントリ。
#[derive(Clone, Copy, Debug)]
pub struct TimedEntry {
    /// エントリ ID
    pub id: u64,
    /// 残り時間
    pub remaining: f32,
}

/// アイドルスロット (シーケンス状態つき)。
#[derive(Clone, Copy, Debug)]
pub struct IdleSlot {
    /// シーケンス ID
    pub sequence: u64,
    /// シーケンス状態 (0/1/その他)
    pub sequence_state: i32,
    /// 終了済みかどうか
    pub finished: bool,
}

/// アニメ更新の状態。
#[derive(Clone, Debug, Default)]
pub struct AnimUpdateState {
    /// 処理済みカウンタ
    pub process_counter: u32,
    /// 処理上限
    pub process_limit: u32,
    /// 保留シーケンスキュー (先頭から処理)
    pub queue: VecDeque<u64>,
    /// 予約グループ (0xff = 無し)
    pub queued_group: u16,
    /// セクション 4 のアクション値
    pub action4: u32,
    /// セクション 4 (武器) の ID
    pub section4: Option<u64>,
    /// タイマ列
    pub timers: Vec<TimedEntry>,
    /// アイドルスロット (2 個)
    pub idles: [Option<IdleSlot>; 2],
}

/// アニメ更新のシーム群。
pub struct AnimUpdateSeams<'a> {
    /// 処理系が利用可能かどうか
    pub processing_available: &'a mut dyn FnMut() -> bool,
    /// キュー項目の事前処理 (第 2 引数は常に false)
    pub process_item: &'a mut dyn FnMut(u64, bool),
    /// キュー項目の更新
    pub item_update: &'a mut dyn FnMut(u64),
    /// 武器のリロード判定 (開始か, ループ中か)
    pub weapon_reload: &'a mut dyn FnMut(u64) -> (bool, bool),
    /// 装着側の発送可否
    pub attached_ready: &'a mut dyn FnMut() -> bool,
    /// 予約グループの通知 (プレイヤー参照時のみ)
    pub notify_pending: &'a mut dyn FnMut(u16),
    /// グループ再生 (引数 = 9, セクション 4)
    pub play_group: &'a mut dyn FnMut(u32, Option<u64>),
    /// タイマエントリの解放
    pub release_entry: &'a mut dyn FnMut(u64),
    /// アイドル終了ログ
    pub idle_log: &'a mut dyn FnMut(u64),
    /// アイドルのリセット
    pub idle_reset: &'a mut dyn FnMut(u64),
    /// 移動/セクション更新本体 (ヘッダがある場合のみ)
    pub update_sections: &'a mut dyn FnMut(&mut AnimUpdateState, f32, f32),
}

/// アニメデータの毎フレーム更新 (前段)。処理系が利用可能なら
/// 上限までキューを排出し、そうでなければ予約グループを発送
/// する (リロードループ中の武器は発送せず予約を保持)。続いて
/// タイマを減算して期限切れを解放し、アイドルを判定する。
/// ヘッダが無ければここで戻り、あれば残りの更新をシームへ渡す。
#[allow(clippy::too_many_arguments)]
pub fn anim_data_update(
    state: &mut AnimUpdateState,
    slots: &mut AnimSlotTable,
    group_type: &dyn Fn(i32) -> u32,
    type_table_a: &[i32],
    type_table_b: &[i32],
    apply_group: &mut dyn FnMut(i32, i32) -> i32,
    notify: &mut dyn FnMut(u64, i32, i32),
    is_player_ref: bool,
    header_present: bool,
    delta: f32,
    requested_time: f32,
    seams: &mut AnimUpdateSeams,
) {
    if (seams.processing_available)() {
        let mut more = true;
        while more {
            if state.process_counter >= state.process_limit {
                break;
            }
            let item = *state.queue.front().unwrap_or(&0);
            (seams.process_item)(item, false);
            (seams.item_update)(item);
            state.queue.pop_front();
            if (seams.processing_available)() {
                state.process_counter += 1;
            } else {
                more = false;
            }
        }
    } else if state.queued_group != 0xff {
        let mut dispatch = true;
        match state.action4 {
            1 | 2 => {
                if let Some(weapon) = state.section4 {
                    let (is_start, is_loop) = (seams.weapon_reload)(weapon);
                    if !is_start && is_loop {
                        dispatch = false;
                    }
                }
                if dispatch && (seams.attached_ready)() {
                    assign_anim_group(
                        slots,
                        state.queued_group as i32,
                        1,
                        -1,
                        -1,
                        group_type,
                        type_table_a,
                        type_table_b,
                        apply_group,
                        notify,
                    );
                    if is_player_ref {
                        (seams.notify_pending)(state.queued_group);
                    }
                    (seams.play_group)(9, state.section4);
                }
                if dispatch {
                    state.queued_group = 0xff;
                }
            }
            3 => {
                if (seams.attached_ready)() {
                    assign_anim_group(
                        slots,
                        state.queued_group as i32,
                        1,
                        -1,
                        -1,
                        group_type,
                        type_table_a,
                        type_table_b,
                        apply_group,
                        notify,
                    );
                    if is_player_ref {
                        (seams.notify_pending)(state.queued_group);
                    }
                    (seams.play_group)(9, state.section4);
                }
                state.queued_group = 0xff;
            }
            _ => {
                state.queued_group = 0xff;
            }
        }
    }
    let mut i = 0;
    while i < state.timers.len() {
        state.timers[i].remaining -= delta;
        if state.timers[i].remaining <= 0.0 {
            let entry = state.timers.remove(i);
            (seams.release_entry)(entry.id);
        } else {
            i += 1;
        }
    }
    for slot in state.idles.iter_mut() {
        if let Some(idle) = *slot {
            if idle.sequence_state == 1 {
                (seams.idle_log)(idle.sequence);
                *slot = None;
            } else if idle.sequence_state == 0 || idle.finished {
                (seams.idle_reset)(idle.sequence);
            }
        }
    }
    if !header_present {
        return;
    }
    (seams.update_sections)(state, delta, requested_time);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign_group_direct_store() {
        let mut table = AnimSlotTable::default();
        let mut a = vec![0i32; 90];
        let mut b = vec![0i32; 90];
        a[9] = 5; // idx 1 -> slot candidate
        b[9] = 1; // idx 1 -> type 1
        let (slot, result) = assign_anim_group(
            &mut table,
            0x1234,
            0,
            77,
            3,
            &|_| 1,
            &a,
            &b,
            &mut |_, _| 0,
            &mut |_, _, _| {},
        );
        assert_eq!(slot, 3);
        assert_eq!(result, 0);
        assert_eq!(table.field_9c[3], 0x1234);
        assert_eq!(table.field_ac[3], 77);
        // unassigned: resolve slot from table A only
        let (slot, _) = assign_anim_group(
            &mut table,
            7,
            1,
            -1,
            -1,
            &|_| 1,
            &a,
            &b,
            &mut |_, _| 0,
            &mut |_, _, _| {},
        );
        assert_eq!(slot, 5);
        // slot remap 0x14 -> 1
        let (slot, _) = assign_anim_group(
            &mut table,
            7,
            0,
            1,
            0x14,
            &|_| 1,
            &a,
            &b,
            &mut |_, _| 0,
            &mut |_, _, _| {},
        );
        assert_eq!(slot, 1);
        let _ = &mut b;
    }

}
