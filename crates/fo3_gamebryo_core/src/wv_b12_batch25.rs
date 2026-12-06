//! バッチ25: 会話パッケージの終了処理、会話の開始（対話）、会話状態の処理。

/// VA 00766f20 の参加者見え方。
#[derive(Clone, Copy)]
pub struct DialogueActor {
    pub token: usize,
    pub process: Option<usize>,
    pub is_actor_kind: bool,
    pub sub_object: Option<usize>,
    pub check_value: bool,
}

/// VA 00766f20: 会話の後処理。プロセスが無ければ何もしない。会話パッケージが
/// 現在なら参加者双方の後処理と対象の登録解除を行い、そうでなければ
/// 対象を取り直して自己へ設定する。
#[allow(clippy::too_many_arguments)]
pub fn end_dialogue_package(
    process: Option<usize>,
    self_field: &mut f32,
    mut stream_busy: impl FnMut() -> bool,
    mut process_reset_target: impl FnMut(usize, i32),
    mut process_current_package: impl FnMut(usize) -> Option<(usize, i32)>,
    mut cast_dialogue: impl FnMut(usize) -> Option<usize>,
    mut package_handle_valid: impl FnMut(usize) -> bool,
    mut package_flush: impl FnMut(usize),
    mut package_first: impl FnMut(usize) -> Option<DialogueActor>,
    mut package_second: impl FnMut(usize) -> Option<DialogueActor>,
    mut actor_notify: impl FnMut(usize),
    mut process_set_flag: impl FnMut(usize, i32),
    mut actor_set_field: impl FnMut(usize),
    mut process_set_partner: impl FnMut(usize, usize),
    mut actor_set_value: impl FnMut(usize),
    mut process_clear_value: impl FnMut(usize, i32),
    mut sub_object_call: impl FnMut(usize, i32, i32),
    mut process_reset_extra: impl FnMut(usize, i32),
    mut actor_process_value: impl FnMut(usize) -> Option<usize>,
    mut actor_self_call: impl FnMut(usize),
    mut process_set_self: impl FnMut(usize, usize),
    mut actor_check: impl FnMut(DialogueActor) -> bool,
    mut scene_flag: impl FnMut() -> bool,
    mut process_attach_self: impl FnMut(usize, usize, i32),
    mut target_holder: impl FnMut(usize) -> Option<(usize, usize)>,
    mut holder_clear: impl FnMut(usize),
    mut manager_register: impl FnMut(usize, i32),
    mut manager_unregister: impl FnMut(usize),
    mut stream_release: impl FnMut(usize),
    mut package_close: impl FnMut(usize, i32),
    mut process_query_target: impl FnMut(usize) -> usize,
) {
    let proc = match process {
        None => return,
        Some(p) => p,
    };
    if stream_busy() {
        return;
    }
    process_reset_target(proc, 0);
    let current = process_current_package(proc);
    if let Some((pkg, ty)) = current {
        if ty == 0x1c {
            let dpkg = match cast_dialogue(pkg) {
                None => return,
                Some(d) => d,
            };
            if package_handle_valid(dpkg) {
                package_flush(dpkg);
            }
            let a = package_first(dpkg);
            let b = package_second(dpkg);
            for side in [a, b] {
                if let Some(actor) = side {
                    if actor.is_actor_kind {
                        actor_notify(actor.token);
                    }
                    if let Some(ap) = actor.process {
                        process_set_flag(ap, 1);
                    }
                    actor_set_field(actor.token);
                }
            }
            if let (Some(aa), Some(bb)) = (a, b) {
                if let Some(ap) = aa.process {
                    process_set_partner(ap, bb.token);
                }
                if let Some(bp) = bb.process {
                    process_set_partner(bp, aa.token);
                }
                actor_set_value(aa.token);
                actor_set_value(bb.token);
                if let Some(ap) = aa.process {
                    process_clear_value(ap, 0);
                }
                if let Some(bp) = bb.process {
                    process_clear_value(bp, 0);
                }
            }
            for side in [a, b] {
                if let Some(actor) = side {
                    if let Some(o) = actor.sub_object {
                        sub_object_call(o, 1, 0);
                    }
                }
            }
            for side in [a, b] {
                if let Some(actor) = side {
                    if actor.process.is_some() {
                        process_reset_extra(actor.process.unwrap(), 0);
                    }
                }
            }
            if let Some(bb) = b {
                actor_self_call(bb.token);
            }
            if let Some(aa) = a {
                actor_self_call(aa.token);
            }
            if let Some(aa) = a {
                if let Some(ap) = aa.process {
                    process_set_self(ap, aa.token);
                    if aa.is_actor_kind && actor_process_value(ap).is_none() && !scene_flag() {
                        process_attach_self(ap, aa.token, 1);
                    }
                }
            }
            if let Some(bb) = b {
                if actor_check(bb) {
                    if let Some(bp) = bb.process {
                        process_set_self(bp, bb.token);
                        if !scene_flag() && bb.is_actor_kind {
                            process_attach_self(bp, bb.token, 1);
                        }
                    }
                }
            }
            if let Some((holder, inner)) = target_holder(dpkg) {
                holder_clear(inner);
                holder_clear(inner);
                manager_register(holder, 0);
                manager_unregister(holder);
            }
            if stream_busy() {
                stream_release(dpkg);
            } else {
                package_close(dpkg, 1);
            }
            return;
        }
    }
    let r = process_query_target(proc);
    process_set_flag(proc, 1);
    process_set_partner(proc, r);
    *self_field = 1.0;
}

/// VA 00767220: 会話の開始（対話形）。条件を満たせば話者を取り直し、会話を作り、
/// 終端処理と停止の後、開始できれば場所パッケージを組み立てて設定する。
#[allow(clippy::too_many_arguments)]
pub fn start_dialogue(
    self_token: usize,
    player: usize,
    target: Option<usize>,
    target_kind: i32,
    target_blocked: bool,
    talking: bool,
    args: (i32, i32, i32, i32, bool, usize, i32, i32), // (a,b,c,d,refresh,topic,e,f)
    self_kind: i32,
    mut process_of: impl FnMut(usize) -> Option<(usize, i32, Option<usize>)>,
    mut get_speaker: impl FnMut(usize) -> (usize, i32),
    mut create_conversation: impl FnMut(usize, usize, usize) -> usize,
    mut finalize_tail: impl FnMut(),
    mut process_stop: impl FnMut(usize),
    mut conversation_ready: impl FnMut(usize) -> bool,
    mut process_set_self: impl FnMut(usize, usize),
    mut process_clear: impl FnMut(usize, bool),
    mut process_clear_high: impl FnMut(usize, usize),
    mut create_location: impl FnMut(usize, usize, Option<usize>, i32) -> usize,
    mut location_set_topic: impl FnMut(usize, usize),
    mut location_set_context: impl FnMut(usize, usize),
    mut location_init: impl FnMut(usize, i32),
    mut location_flags: impl FnMut(usize),
    mut create_package: impl FnMut() -> usize,
    mut package_init: impl FnMut(usize, Option<usize>),
    mut location_attach_package: impl FnMut(usize, usize),
    mut delete_temp: impl FnMut(usize),
    mut create_destination: impl FnMut() -> usize,
    mut location_attach_destination: impl FnMut(usize, usize),
    mut location_set_priority: impl FnMut(usize, i32),
    mut location_target_call_a: impl FnMut(usize, i32),
    mut location_target_call_b: impl FnMut(usize, Option<usize>),
    mut location_target_range: impl FnMut(usize, i32),
    mut process_reset: impl FnMut(usize),
    mut set_dialogue: impl FnMut(usize, bool, bool),
    mut process_refresh: impl FnMut(usize, usize, i32),
) -> bool {
    let (owner_process, owner_state, context_package) = match process_of(self_token) {
        Some(v) => v,
        None => return false,
    };
    if owner_state != 0 || target_blocked {
        return false;
    }
    let target = match target {
        None => return false,
        Some(t) => t,
    };
    if target_kind != 0 && target_kind != 4 && target_kind != 9 {
        return false;
    }
    let mut conversation = self_token;
    let mut previous = 0;
    if talking {
        let (sp, prev) = get_speaker(target);
        conversation = sp;
        previous = prev;
    }
    let mut speaker: Option<usize> = None;
    if target != player {
        speaker = Some(create_conversation(conversation, target, args.5));
    }
    finalize_tail();
    process_stop(owner_process);
    let can_start = target == player || speaker.map(|s| conversation_ready(s)).unwrap_or(false);
    if can_start {
        process_set_self(owner_process, self_token);
        process_clear(owner_process, true);
        process_clear_high(owner_process, target);
        if let Some((tp, _, _)) = process_of(target) {
            process_clear(tp, true);
            process_clear_high(tp, self_token);
        }
        let location = create_location(speaker.unwrap_or(0), self_token, Some(target), previous);
        location_set_topic(location, args.5);
        if let Some(ctx) = context_package {
            location_set_context(location, ctx);
        }
        location_init(location, 28);
        location_flags(location);
        let package = create_package();
        package_init(package, Some(target));
        location_attach_package(location, package);
        delete_temp(package);
        let destination = create_destination();
        location_attach_destination(location, destination);
        delete_temp(destination);
        location_set_priority(location, 10);
        location_target_call_a(location, 0);
        location_target_call_b(location, Some(target));
        if self_kind == 4 {
            location_target_range(location, 200);
        } else {
            location_target_range(location, 90);
        }
        process_reset(owner_process);
        set_dialogue(location, false, true);
        if args.4 {
            process_refresh(owner_process, self_token, 1);
        }
        return true;
    }
    false
}

/// VA 00767660 の自己状態。
#[derive(Default)]
pub struct DialogueState {
    pub state: i32,
    pub said: bool,
    pub spoken: bool,
    pub was_playing: bool,
    pub first_timer: f32,
}

/// VA 00767660: 会話状態の処理。状態 0/1/3 でそれぞれ終了処理・値設定・
/// 音声と字幕の処理を行い、最後に状態を -1 へ戻す。
#[allow(clippy::too_many_arguments)]
pub fn process_dialogue_state(
    state: &mut DialogueState,
    self_token: usize,
    player: usize,
    mut extra_info: impl FnMut() -> Option<usize>,
    mut extra_owner: impl FnMut() -> usize,
    mut self_clear: impl FnMut(i32),
    mut extra_clear: impl FnMut(),
    mut info_done: impl FnMut(usize) -> bool,
    mut info_finish: impl FnMut(usize, i32),
    mut begin_end: impl FnMut(usize, i32),
    mut process_call_a: impl FnMut(i32),
    mut player_call: impl FnMut(),
    mut get_package: impl FnMut() -> Option<usize>,
    mut package_type: impl FnMut(usize) -> i32,
    mut package_flag: impl FnMut(usize) -> Option<usize>,
    mut flag_set_found: impl FnMut(usize),
    mut package_set_value: impl FnMut(usize, f32),
    mut package_node: impl FnMut(usize) -> Option<usize>,
    mut node_call: impl FnMut(usize, i32),
    mut distance_to_player: impl FnMut() -> f32,
    mut is_player: impl FnMut() -> bool,
    mut player_in_dialogue: impl FnMut() -> bool,
    mut get_topic: impl FnMut(i32) -> Option<usize>,
    mut process_has_response: impl FnMut() -> bool,
    mut extra_owner_b: impl FnMut() -> usize,
    mut get_response: impl FnMut() -> Option<usize>,
    mut is_actor: impl FnMut() -> bool,
    mut sound_flag: impl FnMut() -> bool,
    mut sound_type: impl FnMut() -> i32,
    mut volume: impl FnMut() -> i32,
    mut actor_value: impl FnMut(i32) -> f32,
    mut topic_call_a: impl FnMut(usize, f32, i32),
    mut sound_id: impl FnMut(i32) -> i32,
    mut topic_call_b: impl FnMut(usize, i32, f32),
    mut topic_call_c: impl FnMut(usize),
    mut response_line: impl FnMut(usize) -> Option<usize>,
    mut line_text: impl FnMut(usize) -> Option<String>,
    mut subtitle_flag: impl FnMut() -> bool,
    mut subtitle_flag_b: impl FnMut() -> bool,
    mut use_formatted_subtitle: impl FnMut() -> bool,
    mut name_of: impl FnMut() -> String,
    mut show_subtitle: impl FnMut(String),
    mut process_call_b: impl FnMut(i32),
    mut get_current_package: impl FnMut() -> Option<usize>,
    mut dialogue_between: impl FnMut(usize, usize, usize),
    mut package_first: impl FnMut(usize) -> usize,
    mut package_second: impl FnMut(usize) -> usize,
    mut is_own_dialogue: impl FnMut(usize) -> bool,
    mut global_flag: impl FnMut() -> bool,
    mut topic_info_text: impl FnMut(usize) -> Option<String>,
    value_said_not_spoken: f32,
    value_not_said_spoken: f32,
) {
    if state.state == 0 && extra_info().is_some() {
        let conversation = extra_info();
        let owner = extra_owner();
        self_clear(0);
        extra_clear();
        if let Some(c) = conversation {
            if !info_done(c) {
                info_finish(c, 1);
            }
        }
        begin_end(owner, 0x40000);
        if !state.said {
            state.first_timer = 1.0;
        }
        process_call_a(0);
        state.was_playing = true;
        state.spoken = true;
        player_call();
    } else if state.state == 1 {
        let current = get_package();
        let mut dialogue: Option<usize> = None;
        if let Some(p) = current {
            if package_type(p) == 0x1c {
                dialogue = Some(p);
            }
        }
        if let Some(d) = dialogue {
            if let Some(flag) = package_flag(d) {
                flag_set_found(flag);
            }
            let value = if state.said {
                if state.spoken { 0.3 } else { value_said_not_spoken }
            } else if state.spoken {
                value_not_said_spoken
            } else {
                2.0
            };
            package_set_value(d, value);
            if let Some(node) = package_node(d) {
                node_call(node, 1);
            }
        }
        state.was_playing = true;
    }
    if state.state == 3 {
        let sound_type_v = sound_type();
        let volume_v = volume();
        let is_player_tmp = is_player();
        let mut topic: Option<usize> = None;
        if distance_to_player() < 8192.0
            && (!is_player_tmp || (is_player_tmp && player_in_dialogue()))
        {
            topic = get_topic(0);
        }
        let play_topic = |topic: Option<usize>,
                          sound_type_v: i32,
                          volume_v: i32,
                          sound_flag: &mut dyn FnMut() -> bool,
                          actor_value: &mut dyn FnMut(i32) -> f32,
                          topic_call_a: &mut dyn FnMut(usize, f32, i32),
                          sound_id: &mut dyn FnMut(i32) -> i32,
                          topic_call_b: &mut dyn FnMut(usize, i32, f32),
                          topic_call_c: &mut dyn FnMut(usize)| {
            if let Some(t) = topic {
                if sound_flag() {
                    if sound_type_v == 0 {
                        topic_call_a(t, actor_value(4), 1);
                    } else {
                        let sound = sound_id(sound_type_v);
                        let vol = volume_v as f32 / 100.0;
                        topic_call_b(t, sound, vol);
                    }
                } else {
                    topic_call_c(t);
                }
            }
        };
        if process_has_response() {
            let _owner = extra_owner_b();
            let response = get_response();
            if topic.is_some() && is_actor() {
                play_topic(topic, sound_type_v, volume_v, &mut sound_flag, &mut actor_value,
                    &mut topic_call_a, &mut sound_id, &mut topic_call_b, &mut topic_call_c);
            }
            if let Some(resp) = response {
                if let Some(line) = response_line(resp) {
                    if subtitle_flag() {
                        if let Some(text) = line_text(line) {
                            let formatted = if use_formatted_subtitle() {
                                format!("'{}' :{}", name_of(), text)
                            } else {
                                text
                            };
                            show_subtitle(formatted);
                        }
                    }
                }
                process_call_b(0);
            }
        } else {
            let current = get_package();
            let process_current = get_current_package();
            let mut dialogue: Option<usize> = None;
            if let Some(p) = current {
                if package_type(p) == 0x1c {
                    dialogue = Some(p);
                }
            }
            if dialogue.is_none() {
                if let Some(p) = process_current {
                    if package_type(p) == 0x1c {
                        dialogue = Some(p);
                    }
                }
            }
            if topic.is_some() && is_actor() {
                play_topic(topic, sound_type_v, volume_v, &mut sound_flag, &mut actor_value,
                    &mut topic_call_a, &mut sound_id, &mut topic_call_b, &mut topic_call_c);
            }
            if let Some(d) = dialogue {
                dialogue_between(package_first(d), package_second(d), d);
                if is_own_dialogue(d) || global_flag() {
                    if let Some(text) = topic_info_text(d) {
                        if subtitle_flag_b() {
                            show_subtitle(text);
                        }
                    }
                }
            }
        }
    }
    state.state = -1;
}
