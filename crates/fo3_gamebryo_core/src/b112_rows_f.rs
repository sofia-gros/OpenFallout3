//! B112 行グループ F（台帳 G019、追加の短い行）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::Events;

// ---- G019:129 — p の field_08 を (0,0) ペアで初期化し、解放シームを呼ぶ。
pub fn row129_init_pair(events: &mut Events) {
    events.record0("p.field08 = Pair(0,0)");
    events.record0("global_free:p");
}

// ---- G019:177 — 旧 item があれば解放系シーム2つを呼び、新 item を入れて
// true。旧 item が無ければトレース上 return が示されず partial。
pub fn row177_replace_item(
    slot: &mut Option<usize>,
    p: Option<usize>,
    events: &mut Events,
) -> Option<bool> {
    let old = *slot;
    if old.is_some() {
        events.record0("old.release");
        events.record0("global_free:old");
        *slot = p;
        return Some(true);
    }
    None
}

// ---- G019:178 — incoming と item が違えば: 旧 item があればリセットシーム、
// スロットと記録へ incoming を入れ、incoming があれば参照シーム、
// changed なら context 述語で値の付け替え、そうでなければ clear(0)。
// トレースの入れ子が一部省略記法のため partial。
pub fn row178_set_item(
    item: &mut Option<usize>,
    incoming: Option<usize>,
    context_ok: bool,
    incoming_value: i32,
    stored_value: &mut i32,
    events: &mut Events,
) {
    let changed = incoming != *item;
    if changed {
        if item.is_some() {
            events.record0("reset_sub");
        }
        *item = incoming;
        events.record0("record.item = incoming");
    }
    if let Some(inc) = incoming {
        events.record(format!("incoming.addref:{inc},1"));
        if changed {
            if context_ok {
                let v = incoming_value;
                *stored_value = v;
                events.record(format!("incoming.set_value:{v},1"));
            }
        } else {
            events.record0("clear(0)");
        }
    }
}

// ---- G019:71 — actor のフォームが現在のフォームと違えば差し替えと更新、
// actor のリセットシーム、フォーム方針が 2 ならセル適用とプロセス通知、
// 最後に true。フォームが同じなら false。
pub fn row71_change_form(
    actor_form: usize,
    current_form: usize,
    policy_is_two: bool,
    process_present: bool,
    events: &mut Events,
) -> bool {
    if actor_form == current_form {
        return false;
    }
    events.record0("SetForm(form,actor)");
    events.record0("Refresh");
    events.record0("actor.reset");
    if policy_is_two {
        events.record0("actor.apply_to_cell");
        if process_present {
            events.record0("process.notify_form(form)");
            events.record0("Notify(actor,form,0)");
            return true;
        }
    }
    false
}

// ---- G019:72 — 種別スイッチ: 対象種別群ではマスク 0x2000000（flag!=0 で
// 0x6000000）と field_1c の AND が非0で field_28<=1 なら true、それ以外 false。
// トレースは break 周りの省略記法を含むため partial。
pub fn row72_kind_mask(kind: u32, flag: u8, field_1c: u32, field_28: u32) -> bool {
    match kind {
        0 | 1 | 6 | 7 | 13 | 14 | 17 => {
            let mut mask = 0x200_0000u32;
            if flag != 0 {
                mask = 0x600_0000;
            }
            if (field_1c & mask) != 0 {
                if field_28 <= 1 {
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

// ---- G019:74 — form 種別が 13 でなければ false。タスクがあり、未処理なら
// 照合シームが真のとき状態=1 にして登録シームで true、処理済み述語が
// 真なら登録シームで true。それ以外は false。
pub fn row74_form_task(
    form_type: i32,
    task: Option<(bool, bool, bool)>, // (state==0, match seam, ready seam)
    events: &mut Events,
) -> bool {
    if form_type != 13 {
        return false;
    }
    if let Some((unprocessed, matches, ready)) = task {
        if unprocessed {
            if matches {
                events.record0("task.state=1");
                events.record0("tasks.push(task.handle)");
                return true;
            }
        } else if ready {
            events.record0("tasks.push(task.handle)");
            return true;
        }
    }
    false
}

// ---- G019:92 — actor が生存し、ref の基底種別が 0x1c のとき:
// owner を引き、owner があれば has=true、2 述語が真なら完了シームと
// owner への登録シーム。戻り値は常に false（トレース確定）。
pub fn row92_ref_predicates(
    actor_alive: bool,
    ref_type: Option<u8>,
    owner: Option<usize>,
    pred_a: bool,
    pred_b: bool,
    events: &mut Events,
) -> bool {
    if actor_alive {
        if ref_type == Some(0x1c) {
            if owner.is_some() {
                let has = true;
                if pred_a && pred_b {
                    events.record0("ref.complete");
                    if has {
                        events.record0("owner.register(ref,true)");
                    }
                }
            }
        }
    }
    false
}

// ---- G019:94 — owner が無ければ Set(target)。保持者があり、その述語が
// 1 未満で target 述語が偽なら Signal(2) と保持者シーム、距離が 200 超なら
// Act して return。query なし or 種別 0x13 なら Signal(1)、
// それ以外の分岐でも Signal(1)（トレース省略記法のため partial）。
pub fn row94_owner_signal(
    owner: Option<usize>,
    held_pred_below_one: bool,
    target_pred: bool,
    distance: f32,
    target_query: bool,
    get_type: i32,
    value: u32,
    events: &mut Events,
) {
    if owner.is_none() {
        events.record0("Set(target)");
    }
    if owner.is_some() {
        if held_pred_below_one && !target_pred {
            events.record0("Signal(target,2)");
            events.record0("held.notify(target)");
            if distance > 200.0 {
                events.record(format!("Act(target,0,{value},1)"));
                return;
            }
            if !target_query || get_type == 0x13 {
                events.record0("Signal(target,1)");
            }
        } else {
            events.record0("Signal(target,1)");
        }
    }
}

// ---- G019:116 — パッケージが無い／その述語が真なら return。
// extra へ適用シーム、p にマーク、instance があり process の target が
// あれば extra の登録シームと sub リセットシーム（partial: 後半の入れ子省略）。
pub fn row116_package_extra(
    package: Option<bool>, // Some(述語結果)
    instance: Option<usize>,
    process_target: bool,
    events: &mut Events,
) {
    let pred = match package {
        None => return,
        Some(p) => p,
    };
    if pred {
        return;
    }
    events.record0("extra.apply(package,state,target,flags)");
    events.record0("p.Mark(0x80000000)");
    if instance.is_some() {
        if process_target {
            events.record0("extra.register(instance)");
            events.record0("sub.reset");
        }
    }
}

// ---- G019:219 — 手続きディスパッチ: proc が無ければ Fail(-1)。
// actor 述語が真で proc の種別が保持値と違えば actor シーム。
// proc 状態 0/1/2 で Run0/Run1/Run2 シームへ分岐。
pub fn row219_run_procedure(
    proc_state: Option<i32>,
    actor_pred: bool,
    proc_kind: i32,
    held_kind: i32,
    events: &mut Events,
) {
    let state = match proc_state {
        None => {
            events.record0("Fail(-1)");
            return;
        }
        Some(s) => s,
    };
    if actor_pred && proc_kind != held_kind {
        events.record0("actor.Do40c");
        return;
    }
    match state {
        0 => events.record0("Run0(actor,proc)"),
        1 => events.record0("Run1(actor,proc)"),
        2 => events.record0("Run2(actor,proc)"),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row72_masks() {
        assert!(row72_kind_mask(0, 0, 0x200_0000, 1));
        assert!(!row72_kind_mask(0, 0, 0x200_0000, 2));
        assert!(row72_kind_mask(13, 1, 0x600_0000, 0));
        assert!(!row72_kind_mask(5, 0, 0x200_0000, 1));
        assert!(!row72_kind_mask(0, 0, 0, 1));
    }

    #[test]
    fn row74_types() {
        let mut ev = Events::new();
        assert!(!row74_form_task(12, None, &mut ev));
        assert!(row74_form_task(13, Some((true, true, false)), &mut ev));
        assert!(!row74_form_task(13, Some((true, false, false)), &mut ev));
        assert!(row74_form_task(13, Some((false, false, true)), &mut ev));
    }

    #[test]
    fn row92_always_false() {
        let mut ev = Events::new();
        assert!(!row92_ref_predicates(true, Some(0x1c), Some(1), true, true, &mut ev));
        assert_eq!(ev.0.len(), 2);
        let mut ev2 = Events::new();
        assert!(!row92_ref_predicates(false, Some(0x1c), Some(1), true, true, &mut ev2));
        assert!(ev2.0.is_empty());
    }

    #[test]
    fn row219_dispatch() {
        let mut ev = Events::new();
        row219_run_procedure(None, false, 0, 0, &mut ev);
        assert_eq!(ev.0, vec!["Fail(-1)".to_string()]);
        let mut ev2 = Events::new();
        row219_run_procedure(Some(2), false, 1, 1, &mut ev2);
        assert_eq!(ev2.0, vec!["Run2(actor,proc)".to_string()]);
    }

    #[test]
    fn row177_replace() {
        let mut ev = Events::new();
        let mut slot = Some(5usize);
        assert_eq!(row177_replace_item(&mut slot, Some(9), &mut ev), Some(true));
        assert_eq!(slot, Some(9));
        let mut empty: Option<usize> = None;
        assert_eq!(row177_replace_item(&mut empty, Some(9), &mut ev), None);
    }
}
