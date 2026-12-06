//! バッチ22: VA 007641c0（パッケージ手続きの実行）。

/// VA 007641c0 の自己状態。
#[derive(Default)]
pub struct PackageRunState {
    pub started: bool,
    pub ended: bool,
    pub running: bool,
    pub changed: bool,
    pub entry_data: Option<usize>,
    pub flag_target: Option<usize>,
}

/// VA 007641c0 のヘルパー群（シーム）。
pub struct PackageSeams {
    pub is_actor: Box<dyn FnMut(usize) -> bool>,
    pub hour: Box<dyn FnMut() -> f32>,
    pub evaluate: Box<dyn FnMut(usize, i32) -> bool>,
    pub clear_package: Box<dyn FnMut(usize)>,
    pub actor_reset_a: Box<dyn FnMut(usize)>,
    pub reset_package: Box<dyn FnMut(usize, i32)>,
    pub get_package: Box<dyn FnMut() -> Option<usize>>,
    pub package_type: Box<dyn FnMut(usize) -> i32>,
    pub package_done: Box<dyn FnMut(usize) -> bool>,
    pub prepare: Box<dyn FnMut()>,
    pub package_target: Box<dyn FnMut(usize) -> Option<usize>>,
    pub target_ref: Box<dyn FnMut(usize) -> usize>,
    pub process_target_ref: Box<dyn FnMut(usize) -> Option<usize>>,
    pub is_at_location: Box<dyn FnMut(usize, usize) -> bool>,
    pub actor_flag: Box<dyn FnMut(usize) -> bool>,
    pub package_radius: Box<dyn FnMut(usize, usize) -> f32>,
    pub package_proc_type: Box<dyn FnMut(usize) -> i32>,
    pub actor_move_call: Box<dyn FnMut(usize, usize, usize, usize, f32, i32)>,
    pub package_dest_a: Box<dyn FnMut(usize, usize) -> usize>,
    pub package_dest_b: Box<dyn FnMut(usize, usize) -> usize>,
    pub package_dest_c: Box<dyn FnMut(usize, usize) -> usize>,
    pub process_level: Box<dyn FnMut(usize) -> i32>,
    pub package_check_a: Box<dyn FnMut(usize) -> bool>,
    pub range_call: Box<dyn FnMut(usize, [f32; 3], f32, i32, usize)>,
    pub actor_cell: Box<dyn FnMut(usize) -> usize>,
    pub actor_location: Box<dyn FnMut(usize) -> [f32; 3]>,
    pub package_check_b: Box<dyn FnMut(usize) -> bool>,
    pub target_base_is: Box<dyn FnMut(usize, usize) -> bool>,
    pub target_kind_is_3: Box<dyn FnMut(usize) -> bool>,
    pub target_angle_z: Box<dyn FnMut(usize) -> f32>,
    pub actor_angle_z: Box<dyn FnMut(usize) -> f32>,
    pub set_heading: Box<dyn FnMut(usize, f32)>,
    pub finish: Box<dyn FnMut(usize, i32)>,
    pub procedure: Box<dyn FnMut(i32, usize, i32)>,
    pub actor_call_0: Box<dyn FnMut(usize, i32)>,
    pub package_schedule: Box<dyn FnMut(usize) -> Option<usize>>,
    pub is_target_at_location: Box<dyn FnMut(usize, usize, usize) -> bool>,
    pub find_target: Box<dyn FnMut(usize)>,
    pub start_follow: Box<dyn FnMut(usize, usize, i32)>,
    pub start_wander: Box<dyn FnMut(usize)>,
    pub start_sit: Box<dyn FnMut(usize, i32, i32, i32)>,
    pub start_sleep: Box<dyn FnMut(usize, i32, i32, i32)>,
    pub current_actor: Box<dyn FnMut() -> Option<usize>>,
    pub actor_name: Box<dyn FnMut(usize) -> String>,
    pub proc_name: Box<dyn FnMut(i32) -> String>,
    pub log_message: Box<dyn FnMut(String)>,
    pub target_disabled: Box<dyn FnMut(usize) -> bool>,
    pub player_check_a: Box<dyn FnMut(usize) -> bool>,
    pub player_value: Box<dyn FnMut() -> f32>,
    pub setting_value: Box<dyn FnMut() -> f32>,
    pub package_reset_target: Box<dyn FnMut(usize, i32)>,
    pub package_data_value: Box<dyn FnMut(usize) -> i32>,
    pub actor_distance: Box<dyn FnMut(usize, usize) -> f32>,
    pub actor_cell_interior: Box<dyn FnMut(usize) -> Option<bool>>,
    pub setting_interior: Box<dyn FnMut() -> f32>,
    pub setting_exterior: Box<dyn FnMut() -> f32>,
    pub actor_inner_value: Box<dyn FnMut(usize) -> i32>,
    pub table: Box<dyn FnMut(i32, i32) -> i32>,
    pub procedure_index: Box<dyn FnMut() -> i32>,
    pub begin_end: Box<dyn FnMut(usize, usize)>,
    pub end_package: Box<dyn FnMut(usize, usize)>,
    pub package_has_flag: Box<dyn FnMut(usize) -> bool>,
    pub set_package_state: Box<dyn FnMut(usize, usize, usize)>,
    pub calendar_value: Box<dyn FnMut() -> usize>,
    pub package_has_info: Box<dyn FnMut(usize) -> bool>,
    pub delete_entry: Box<dyn FnMut(usize)>,
    pub pop_item: Box<dyn FnMut() -> Option<Option<usize>>>,
    pub delete_item: Box<dyn FnMut(usize)>,
    pub package_end_time: Box<dyn FnMut(usize) -> i32>,
    pub actor_state_check: Box<dyn FnMut(usize) -> bool>,
    pub actor_process_update: Box<dyn FnMut(usize)>,
    pub special_base: usize,
    pub player: usize,
}

/// VA 007641c0: パッケージ手続きの実行。評価が通れば旧パッケージを片付け、
/// 表で引いた手続きコードごとに処理し、完了コード (0x35) の行では終了処理を行う。
pub fn run_package(state: &mut PackageRunState, reference: usize, s: &mut PackageSeams) {
    if reference == 0 {
        return;
    }
    let actor = if (s.is_actor)(reference) { Some(reference) } else { None };
    let _hour = (s.hour)();
    if let Some(a) = actor {
        if (s.evaluate)(a, 0) {
            (s.clear_package)(a);
            (s.actor_reset_a)(a);
            (s.reset_package)(a, 0);
        }
        let mut package = (s.get_package)();
        if let Some(pkg) = package {
            if (s.package_type)(pkg) != -1 && !(s.package_done)(pkg) {
                (s.prepare)();
                let info = (s.package_target)(pkg);
                let code = (s.table)((s.package_type)(pkg), (s.procedure_index)());
                match code {
                    0 => {
                        let mut target_ref: Option<usize> = None;
                        if let Some(i) = info {
                            target_ref = Some((s.target_ref)(i));
                        }
                        if target_ref.is_none() || target_ref == Some(0) {
                            target_ref = (s.process_target_ref)(a);
                        }
                        let target_ref = target_ref.unwrap_or(0);
                        if !(s.is_at_location)(pkg, a) && (s.actor_flag)(a) {
                            let mut radius = (s.package_radius)(pkg, a);
                            if (s.package_proc_type)(pkg) == 5 {
                                radius = 0.0;
                            }
                            (s.actor_move_call)(a,
                                (s.package_dest_a)(pkg, a),
                                (s.package_dest_b)(pkg, a),
                                (s.package_dest_c)(pkg, a),
                                radius, 0);
                        }
                        if (s.process_level)(a) == 2 && (s.is_at_location)(pkg, a) {
                            if !state.started {
                                if (s.package_check_a)(pkg) {
                                    (s.range_call)((s.actor_cell)(a), (s.actor_location)(a), 5000.0, 0, a);
                                }
                                state.started = true;
                            }
                            if (s.package_check_b)(pkg) {
                                (s.range_call)((s.actor_cell)(a), (s.actor_location)(a), 5000.0, 1, a);
                            }
                            if (target_ref != 0 && (s.target_base_is)(target_ref, s.special_base))
                                || (info.is_some() && (s.target_kind_is_3)(info.unwrap()))
                            {
                                let heading = if target_ref != 0 {
                                    (s.target_angle_z)(target_ref)
                                } else {
                                    (s.actor_angle_z)(a)
                                };
                                (s.set_heading)(a, heading);
                            }
                            (s.finish)(a, 1);
                        }
                    }
                    28 => (s.procedure)(28, a, 0),
                    50 => (s.procedure)(50, a, 0),
                    33 => (s.procedure)(33, a, 0),
                    12 => (s.actor_call_0)(a, 0),
                    49 => {
                        let mut target: Option<usize> = None;
                        if let Some(ft) = state.flag_target {
                            if (s.is_actor)(ft) {
                                target = Some(ft);
                            }
                        }
                        if let Some(t) = target {
                            if (s.package_schedule)(pkg).is_none()
                                || (s.is_target_at_location)(pkg, t, a)
                            {
                                (s.procedure)(5, a, 1);
                            }
                        }
                    }
                    39 => (s.procedure)(39, a, 0),
                    17 => {
                        if state.flag_target.is_none() {
                            (s.find_target)(a);
                        }
                        if let Some(ft) = state.flag_target {
                            if ft != s.player {
                                (s.start_follow)(a, pkg, 1);
                            }
                        }
                        (s.finish)(a, 1);
                    }
                    41 => (s.finish)(a, 2),
                    26 => (s.procedure)(26, a, 0),
                    10 => (s.start_wander)(a),
                    38 => (s.procedure)(38, a, 0),
                    34 => (s.procedure)(34, a, 0),
                    27 => (s.procedure)(27, a, 0),
                    30 => (s.procedure)(30, a, 0),
                    14 => (s.procedure)(5, a, 0),
                    3 => (s.procedure)(3, a, 0),
                    8 => (s.procedure)(8, a, 0),
                    15 => (s.start_sit)(a, 0, 1, 0x101),
                    2 => (s.procedure)(5, a, 1),
                    1 => {
                        if (s.package_type)(pkg) == 0x1a {
                            (s.finish)(a, -1);
                        }
                    }
                    4 => {
                        if (s.current_actor)() == Some(a) {
                            let msg = format!("{} is sleeping with {}",
                                (s.actor_name)(a), (s.proc_name)((s.package_proc_type)(pkg)));
                            (s.log_message)(msg);
                        }
                    }
                    5 => {
                        if (s.current_actor)() == Some(a) {
                            let msg = format!("{} is eating with {}",
                                (s.actor_name)(a), (s.proc_name)((s.package_proc_type)(pkg)));
                            (s.log_message)(msg);
                        }
                    }
                    6 => (s.start_sleep)(a, 1, 0x101, 0),
                    42 => (s.procedure)(42, a, 0),
                    51 => (s.procedure)(51, a, 0),
                    13 => {
                        if state.flag_target.is_none() {
                            (s.find_target)(a);
                        }
                        match state.flag_target {
                            None => (s.finish)(a, 1),
                            Some(ft) => {
                                if (s.target_disabled)(ft) {
                                    (s.finish)(a, 1);
                                } else if (s.package_done)(pkg) {
                                    if !(s.player_check_a)(a) && (s.player_value)() < (s.setting_value)() {
                                        (s.package_reset_target)(pkg, 0);
                                    }
                                } else if (s.package_proc_type)(pkg) != 0x1c && !(s.package_done)(pkg) {
                                    if (s.package_proc_type)(pkg) == 1 {
                                        let limit = (s.package_data_value)(pkg) as f32;
                                        if (s.actor_distance)(a, ft) <= limit {
                                            (s.finish)(a, 1);
                                        }
                                    } else {
                                        let mut distance = 0.0f32;
                                        let mut max_distance = (s.package_data_value)(pkg);
                                        if max_distance <= 0 {
                                            max_distance = 200;
                                        }
                                        let _ = max_distance;
                                        if distance == 0.0 {
                                            if let Some(interior) = (s.actor_cell_interior)(a) {
                                                if interior {
                                                    distance = (s.setting_interior)();
                                                }
                                            }
                                        }
                                        if distance == 0.0 {
                                            distance = (s.setting_exterior)();
                                        }
                                        if (s.actor_distance)(a, ft) <= distance / 2.0 {
                                            (s.finish)(a, 1);
                                        }
                                    }
                                } else {
                                    (s.finish)(a, 1);
                                }
                            }
                        }
                    }
                    7 => (s.procedure)(7, a, 0),
                    44 => (s.procedure)(44, a, 0),
                    47 => (s.procedure)(47, a, 0),
                    _ => {}
                }
                if (s.actor_inner_value)(a) == 2 {
                    if let Some(pkg2) = (s.get_package)() {
                        if (s.table)((s.package_type)(pkg2), (s.procedure_index)()) == 0x35 {
                            if !state.ended {
                                (s.begin_end)(pkg2, a);
                                (s.end_package)(a, pkg2);
                                state.ended = true;
                            }
                            state.running = false;
                            if let Some(pkg3) = (s.get_package)() {
                                if (s.package_type)(pkg3) == 0 && !(s.is_at_location)(pkg3, a) {
                                    (s.finish)(a, -1);
                                    return;
                                }
                            }
                            if let Some(pkg3) = (s.get_package)() {
                                if (s.package_has_flag)(pkg3) {
                                    let cal = (s.calendar_value)();
                                    (s.set_package_state)(a, pkg3, cal);
                                }
                            }
                            if let Some(pkg3) = (s.get_package)() {
                                if (s.package_has_info)(pkg3) {
                                    (s.actor_call_0)(a, 0);
                                }
                            }
                            if (s.current_actor)() == Some(a) {
                                if let Some(pkg3) = (s.get_package)() {
                                    let msg = format!("{} is done with {}",
                                        (s.actor_name)(a), (s.proc_name)((s.package_proc_type)(pkg3)));
                                    (s.log_message)(msg);
                                }
                            }
                            if let Some(entry) = state.entry_data.take() {
                                (s.delete_entry)(entry);
                            }
                            loop {
                                match (s.pop_item)() {
                                    None => break,
                                    Some(item) => {
                                        if let Some(it) = item {
                                            (s.delete_item)(it);
                                        }
                                    }
                                }
                            }
                            if let Some(pkg3) = (s.get_package)() {
                                if (s.package_end_time)(pkg3) == 0 {
                                    let old = pkg3;
                                    (s.evaluate)(a, 1);
                                    package = (s.get_package)();
                                    if Some(old) != package {
                                        state.changed = false;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if !(s.actor_state_check)(a) {
            (s.actor_process_update)(reference);
        }
    } else {
        (s.actor_process_update)(reference);
    }
}
