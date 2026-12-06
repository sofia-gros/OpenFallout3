//! バッチ19: VA 007619e0（AI 手続きの振り分け）。

/// VA 007619e0 の自己状態。
#[derive(Default)]
pub struct AiState {
    pub location: Option<usize>,
    pub target: Option<usize>,
    pub owned: Option<usize>,
    pub field34: i32,
}

/// VA 007619e0 のヘルパー群（シーム）。
pub struct AiSeams {
    pub cast_actor: Box<dyn FnMut(usize) -> Option<usize>>,
    pub actor_ready: Box<dyn FnMut(usize) -> bool>,
    pub attach: Box<dyn FnMut(usize, i32)>,
    pub get_package: Box<dyn FnMut() -> Option<usize>>,
    pub refresh: Box<dyn FnMut()>,
    pub package_procedure: Box<dyn FnMut(usize) -> i32>,
    pub package_waiting: Box<dyn FnMut(usize) -> bool>,
    pub get_state: Box<dyn FnMut() -> i32>,
    pub table: Box<dyn FnMut(i32, i32) -> i32>,
    pub package_location: Box<dyn FnMut(usize) -> Option<usize>>,
    pub location_ref: Box<dyn FnMut(usize) -> usize>,
    pub has_action: Box<dyn FnMut() -> bool>,
    pub actor_in_combat: Box<dyn FnMut(usize) -> bool>,
    pub actor_combat_package: Box<dyn FnMut(usize) -> Option<usize>>,
    pub evaluate: Box<dyn FnMut(usize, usize) -> bool>,
    pub stop_combat: Box<dyn FnMut(usize)>,
    pub begin: Box<dyn FnMut(usize, i32, i32, i32, i32)>,
    pub package_type_of: Box<dyn FnMut(usize) -> i32>,
    pub process_level: Box<dyn FnMut(usize) -> i32>,
    pub location_is_cell: Box<dyn FnMut(usize) -> bool>,
    pub case_eval_a: Box<dyn FnMut(usize) -> bool>,
    pub process_radiation: Box<dyn FnMut(usize)>,
    pub process_alarm: Box<dyn FnMut(usize)>,
    pub set_state: Box<dyn FnMut(usize, i32)>,
    pub process_notify: Box<dyn FnMut(usize)>,
    pub select_package: Box<dyn FnMut(usize, i32, i32)>,
    pub process_accompany: Box<dyn FnMut(usize)>,
    pub process_use_item_at: Box<dyn FnMut(usize)>,
    pub process_use_weapon: Box<dyn FnMut(usize)>,
    pub find_target: Box<dyn FnMut(usize)>,
    pub target_deleted: Box<dyn FnMut(usize) -> bool>,
    pub info_range_value: Box<dyn FnMut(usize) -> i32>,
    pub package_complete: Box<dyn FnMut(usize, usize, i32) -> bool>,
    pub target_is_actor: Box<dyn FnMut(usize) -> bool>,
    pub configure: Box<dyn FnMut(usize, i32)>,
    pub case_eval_b: Box<dyn FnMut(usize) -> bool>,
    pub case_eval_c: Box<dyn FnMut(usize) -> bool>,
    pub case_eval_d: Box<dyn FnMut(usize) -> bool>,
    pub update_one_hour: Box<dyn FnMut(usize, f32) -> bool>,
    pub process_combat: Box<dyn FnMut(usize)>,
    pub start: Box<dyn FnMut(usize, i32, i32, i32)>,
    pub end: Box<dyn FnMut(usize)>,
    pub actor_inner_value: Box<dyn FnMut(usize) -> i32>,
    pub stop_movement: Box<dyn FnMut(usize)>,
    pub package_has_end: Box<dyn FnMut(usize) -> bool>,
    pub package_end_time_set: Box<dyn FnMut(usize) -> bool>,
    pub set_package: Box<dyn FnMut(usize, usize)>,
    pub calendar_value: Box<dyn FnMut() -> usize>,
    pub clear: Box<dyn FnMut(i32)>,
    pub is_action_done: Box<dyn FnMut() -> bool>,
    pub stop_action: Box<dyn FnMut()>,
    pub info_check_a: Box<dyn FnMut() -> bool>,
    pub info_check_b: Box<dyn FnMut() -> bool>,
    pub update_info: Box<dyn FnMut(usize)>,
    pub clear_info: Box<dyn FnMut()>,
    pub actor_flag_check: Box<dyn FnMut(usize) -> bool>,
    pub pop_owned_item: Box<dyn FnMut() -> Option<Option<usize>>>,
    pub delete_item: Box<dyn FnMut(usize)>,
    pub clear_queue: Box<dyn FnMut()>,
    pub actor_state_check: Box<dyn FnMut(usize) -> bool>,
    pub reset_package_state: Box<dyn FnMut(usize)>,
}

/// VA 007619e0: AI 手続きの評価ループ。割り当てパッケージの手続き種別と状態から
/// 表を引き、ケースごとに処理して再評価フラグを更新する。各反復の終わりに
/// 完了検査（種別 53 の行）を行い、該当すれば後片付けをして戻る場合がある。
/// アクター変換に失敗した場合の末尾呼び出しは原典では未定義動作（対象外）。
pub fn evaluate_ai(state: &mut AiState, object: usize, delta: f32, player: usize, s: &mut AiSeams) {
    if object == 0 {
        return;
    }
    let actor = (s.cast_actor)(object);
    let mut evaluate_again = true;
    if let Some(a) = actor {
        if (s.actor_ready)(a) {
            (s.attach)(a, 0);
            let mut package = (s.get_package)();
            (s.refresh)();
            if let Some(pkg) = package {
                if (s.package_procedure)(pkg) != -1 && !(s.package_waiting)(pkg) {
                    while evaluate_again {
                        let code = (s.table)((s.package_procedure)(pkg), (s.get_state)());
                        match code {
                            0 => {
                                let mut current_location: Option<usize> = None;
                                if let Some(loc) = (s.package_location)(pkg) {
                                    current_location = Some((s.location_ref)(loc));
                                }
                                if state.location.is_some() && !(s.has_action)() {
                                    current_location = state.location;
                                }
                                if (s.actor_in_combat)(a) {
                                    if let Some(cp) = (s.actor_combat_package)(a) {
                                        if !(s.evaluate)(cp, a) {
                                            (s.stop_combat)(a);
                                        }
                                    }
                                }
                                (s.begin)(a, 1, 1, 0x101, 0);
                                let mut again = false;
                                if !(s.actor_in_combat)(a) {
                                    if let Some(cp) = (s.actor_combat_package)(a) {
                                        if (s.package_type_of)(cp) != 6
                                            && (s.evaluate)(cp, a)
                                            && (s.process_level)(a) == 1
                                            && match current_location {
                                                None => true,
                                                Some(cl) => !(s.location_is_cell)(cl),
                                            }
                                        {
                                            again = true;
                                        }
                                    }
                                }
                                evaluate_again = again;
                            }
                            2 => evaluate_again = (s.case_eval_a)(a),
                            47 => evaluate_again = false,
                            39 => {
                                (s.process_radiation)(a);
                                evaluate_again = false;
                            }
                            12 => {
                                (s.process_alarm)(a);
                                evaluate_again = false;
                            }
                            41 => (s.set_state)(a, 2),
                            22 => {
                                (s.stop_combat)(a);
                                (s.set_state)(a, 1);
                            }
                            23 => {
                                (s.set_state)(a, 1);
                                evaluate_again = false;
                            }
                            33 => evaluate_again = false,
                            26 => {
                                (s.process_notify)(a);
                                evaluate_again = false;
                            }
                            35 => {
                                (s.select_package)(a, 1, 0);
                                evaluate_again = false;
                            }
                            27 => {
                                (s.process_accompany)(a);
                                evaluate_again = false;
                            }
                            28 => {
                                (s.process_use_item_at)(a);
                                evaluate_again = false;
                            }
                            50 => {
                                (s.process_use_weapon)(a);
                                evaluate_again = false;
                            }
                            13 => {
                                if state.target.is_none() {
                                    (s.find_target)(a);
                                }
                                match state.target {
                                    None => (s.set_state)(a, 1),
                                    Some(t) => {
                                        if (s.target_deleted)(t) {
                                            (s.set_state)(a, 1);
                                        } else {
                                            let range = if (s.info_range_value)(a) < 1 { 400 } else { 0 };
                                            if (s.package_complete)(pkg, a, range) {
                                                (s.set_state)(a, 1);
                                            }
                                        }
                                    }
                                }
                                evaluate_again = false;
                            }
                            14 => {
                                if state.target.is_none() {
                                    (s.find_target)(a);
                                }
                                if state.target.is_none() {
                                    (s.set_state)(a, 1);
                                }
                                if let Some(t) = state.target {
                                    if (s.target_is_actor)(t)
                                        && t != player
                                        && (s.package_type_of)(pkg) == 2
                                    {
                                        (s.configure)(a, 1);
                                    }
                                }
                                let _ = (s.case_eval_a)(a);
                                let mut again = false;
                                if let Some(cp) = (s.actor_combat_package)(a) {
                                    if (s.package_complete)(cp, a, 0) && (s.process_level)(a) == 1 {
                                        again = true;
                                    }
                                }
                                evaluate_again = again;
                            }
                            1 | 4 => evaluate_again = false,
                            5 => evaluate_again = (s.case_eval_b)(a),
                            6 => {
                                if (s.actor_in_combat)(a) {
                                    (s.stop_combat)(a);
                                }
                                evaluate_again = (s.case_eval_c)(a);
                            }
                            7 => {
                                if (s.actor_in_combat)(a) {
                                    (s.stop_combat)(a);
                                }
                                evaluate_again = (s.case_eval_d)(a);
                            }
                            9 => evaluate_again = (s.update_one_hour)(a, delta),
                            8 => {
                                if (s.actor_in_combat)(a) {
                                    (s.stop_combat)(a);
                                }
                                (s.process_combat)(a);
                                evaluate_again = false;
                            }
                            15 => {
                                if (s.actor_in_combat)(a) {
                                    (s.stop_combat)(a);
                                }
                                (s.start)(a, 0, 1, 0x101);
                                evaluate_again = false;
                            }
                            10 => {
                                if (s.actor_in_combat)(a) {
                                    (s.stop_combat)(a);
                                }
                                (s.end)(a);
                                evaluate_again = false;
                            }
                            18 => {
                                (s.set_state)(a, 1);
                                evaluate_again = false;
                            }
                            53 => evaluate_again = false,
                            _ => evaluate_again = false,
                        }
                        if (s.actor_inner_value)(a) == 1 {
                            if let Some(finished) = (s.get_package)() {
                                if (s.table)((s.package_procedure)(finished), (s.get_state)()) == 53 {
                                    let proc = (s.package_procedure)(finished);
                                    if proc == 0 {
                                        if !(s.evaluate)(finished, a) {
                                            (s.set_state)(a, -1);
                                            return;
                                        }
                                    } else if proc == 3 {
                                        (s.set_state)(a, -1);
                                        return;
                                    } else {
                                        let ty = (s.package_type_of)(finished);
                                        if ty == 3 || ty == 4 {
                                            (s.set_state)(a, -1);
                                            return;
                                        }
                                    }
                                    (s.stop_movement)(a);
                                    if (s.package_has_end)(finished) {
                                        let cal = (s.calendar_value)();
                                        (s.set_package)(finished, cal);
                                    }
                                    if !(s.package_end_time_set)(finished) {
                                        (s.clear)(0);
                                        if (s.has_action)() && !(s.is_action_done)() {
                                            (s.stop_action)();
                                        } else if (s.info_check_a)() {
                                            if (s.info_check_b)() {
                                                (s.update_info)(a);
                                            } else {
                                                (s.clear_info)();
                                            }
                                            if !(s.actor_flag_check)(a) {
                                                (s.stop_movement)(a);
                                            }
                                        }
                                        if let Some(owned) = state.owned.take() {
                                            (s.delete_item)(owned);
                                        }
                                        state.field34 = 0;
                                        loop {
                                            match (s.pop_owned_item)() {
                                                None => break,
                                                Some(item) => {
                                                    if let Some(it) = item {
                                                        (s.delete_item)(it);
                                                    }
                                                }
                                            }
                                        }
                                        state.location = None;
                                        (s.clear_queue)();
                                    }
                                }
                            }
                        }
                        package = (s.get_package)();
                        match package {
                            None => break,
                            Some(p) => package = Some(p),
                        }
                    }
                }
            }
        }
    }
    if let Some(a) = actor {
        if !(s.actor_state_check)(a) {
            (s.reset_package_state)(object);
        }
    }
}
