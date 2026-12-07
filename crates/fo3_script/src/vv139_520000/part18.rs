//! Part 18: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x00532b80 (canon 43921-44393): is an animation playing. The group
// (default 255) is extracted (failure -> false) and the result zeroed
// before the reference check. With a reference: when it has an
// animation (getter evaluated twice), group 255 scans all 8 slots for
// an active one (no early break), else the group table's section
// check decides. Without an animation, the scene chain (3D, scene,
// manager field, manager getter) yields a controller: group 255
// scans its sequences for a non-null sequence with a state, else the
// named lookup (group table name) decides the same way. The debug
// print (thread flag) closes.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn is_animation_playing(
    extract: &mut dyn FnMut(&mut i32) -> bool,
    reference: Option<usize>,
    animation_of: &mut dyn FnMut(usize) -> Option<usize>,
    slot_active: &mut dyn FnMut(usize, i32) -> bool,
    group_section: &mut dyn FnMut(i32) -> usize,
    section_playing: &mut dyn FnMut(usize, usize) -> bool,
    scene_chain: &mut dyn FnMut(usize) -> Option<usize>,
    sequences: &mut dyn FnMut(usize) -> Vec<Option<usize>>,
    sequence_state: &mut dyn FnMut(usize) -> bool,
    group_name: &mut dyn FnMut(i32) -> String,
    find_sequence: &mut dyn FnMut(usize, &str) -> Option<usize>,
    print_enabled: bool,
    print_line: &mut dyn FnMut(&str, f64),
    result: &mut f64,
) -> bool {
    let mut group = 255i32;
    if !extract(&mut group) {
        return false;
    }
    *result = 0.0;
    if let Some(reference_id) = reference {
        if let Some(animation) = animation_of(reference_id) {
            let animation = animation_of(reference_id).expect("checked above");
            if group == 255 {
                for i in 0..8 {
                    if slot_active(animation, i) {
                        *result = 1.0;
                    }
                }
            } else {
                let section = group_section(group);
                if section_playing(animation, section) {
                    *result = 1.0;
                }
            }
        } else if let Some(controller) = scene_chain(reference_id) {
            if group == 255 {
                for sequence in sequences(controller) {
                    if let Some(sequence_id) = sequence {
                        if sequence_state(sequence_id) {
                            *result = 1.0;
                        }
                    }
                }
            } else {
                let name = group_name(group);
                if let Some(sequence) = find_sequence(controller, &name) {
                    if sequence_state(sequence) {
                        *result = 1.0;
                    }
                }
            }
        }
        if print_enabled {
            print_line("IsAnimPlaying -> %1.0f", *result);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Shared dialogue-response sequence used by both Say bodies: the
// response's four calls in canon order, the topic extra-data apply,
// the response apply and the manager submit.
// ---------------------------------------------------------------------------

pub fn run_dialogue_response(
    response: usize,
    call_a: &mut dyn FnMut(usize),
    call_b: &mut dyn FnMut(usize),
    call_c: &mut dyn FnMut(usize, bool),
    topic_apply: &mut dyn FnMut(usize, usize, i32),
    topic: usize,
    actor: usize,
    call_d: &mut dyn FnMut(usize),
    submit: &mut dyn FnMut(usize),
) {
    call_a(response);
    call_b(response);
    call_c(response, false);
    call_c(response, true);
    topic_apply(topic, actor, 0x40000);
    call_d(response);
    submit(response);
}

// ---------------------------------------------------------------------------
// 0x00534210 (canon 42099-42885): say a topic. The result starts at
// 0.0. Topic, three options and a base are extracted (failure ->
// false); the flags derive from the options (option3 != 0, option1 >
// 0, option4 > 0). The actor is cast, the global limit is saved and
// set to 0x7fffffff. A missing topic jumps to the restore. With an
// actor: a missing process jumps to the restore. Normal speech resets
// the dialogue (speech time takes the float constant -1.0f — the
// binary loads the float at file offset 0x9b22b8, LE bytes
// 00 00 80 bf), then the saved-value shuffle or, when the actor check
// passes and option3 is set, the topic is set on the subject, the
// response fetched, its info applied, speech started and the sound
// call made — returning true WITHOUT restoring the limit, exactly as
// in canon. The player-state / dialogue-state / mode-6 condition runs
// the shared response sequence and restores; otherwise speech goes
// through the process and restores. Special speech applies the topic,
// resets the speech flag and restores. Without an actor: with a
// subject and a base, a temporary actor (0x3b) is built and speaks,
// releasing afterwards with restore; with neither, a subject voice
// (own or associated) speaks directly, falling through to the
// restore.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn say_topic(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32, &mut Option<usize>, &mut i32, &mut i32) -> bool,
    subject: Option<usize>,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    limit: &mut i32,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    use_special_speech: &mut dyn FnMut(usize, i32) -> bool,
    set_speech_time: &mut dyn FnMut(usize, f32),
    reset_dialogue: &mut dyn FnMut(usize, i32),
    after_dialogue_reset: &mut dyn FnMut(usize),
    actor_check: &mut dyn FnMut(usize) -> bool,
    get_dialogue_value: &mut dyn FnMut(usize, i32) -> i32,
    clear_dialogue_value: &mut dyn FnMut(usize, i32),
    set_dialogue_value: &mut dyn FnMut(usize, i32),
    update_dialogue: &mut dyn FnMut(usize),
    set_topic: &mut dyn FnMut(usize, usize),
    get_response: &mut dyn FnMut(usize, usize, bool, bool, bool, bool) -> Option<usize>,
    response_info: &mut dyn FnMut(usize) -> usize,
    apply_info: &mut dyn FnMut(usize, usize),
    start_speech: &mut dyn FnMut(usize, usize, usize, bool, bool, bool, bool) -> usize,
    sound_call: &mut dyn FnMut(usize, usize, u32),
    form_id: &mut dyn FnMut(usize) -> u32,
    player_state: &mut dyn FnMut() -> bool,
    dialogue_state: &mut dyn FnMut(usize) -> bool,
    actor_mode_check: &mut dyn FnMut(usize) -> bool,
    actor_mode: &mut dyn FnMut(usize) -> i32,
    response_call_a: &mut dyn FnMut(usize),
    response_call_b: &mut dyn FnMut(usize),
    response_call_c: &mut dyn FnMut(usize, bool),
    topic_apply: &mut dyn FnMut(usize, usize, i32),
    response_call_d: &mut dyn FnMut(usize),
    submit_response: &mut dyn FnMut(usize),
    speak_through_process: &mut dyn FnMut(usize, usize, usize, bool, i32, bool, bool),
    reset_speech_flag: &mut dyn FnMut(usize, i32),
    make_temporary: &mut dyn FnMut(i32, i32) -> usize,
    temporary_init: &mut dyn FnMut(usize),
    temporary_set_base: &mut dyn FnMut(usize, usize),
    temporary_set_position: &mut dyn FnMut(usize, [f32; 3]),
    speech_scene: &mut dyn FnMut(usize) -> [f32; 3],
    release_temporary: &mut dyn FnMut(usize, i32),
    subject_voice: &mut dyn FnMut(usize) -> bool,
    can_use_associated: &mut dyn FnMut(usize) -> bool,
    associated_voice: &mut dyn FnMut(usize) -> bool,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let mut topic: Option<usize> = None;
    let mut option1 = 0i32;
    let mut actor_base: Option<usize> = None;
    let mut option3 = 0i32;
    let mut option4 = 0i32;
    if !extract(&mut topic, &mut option1, &mut actor_base, &mut option3, &mut option4) {
        return false;
    }
    let first_flag = option1 > 0;
    let third_flag = option3 != 0;
    let fourth_flag = option4 > 0;
    let actor = subject.and_then(|s| cast_actor(s));
    let previous = *limit;
    *limit = 0x7fff_ffff;
    let topic_id = match topic {
        Some(t) => t,
        None => {
            *limit = previous;
            return true;
        }
    };
    if let Some(actor_id) = actor {
        let subject_id = subject.expect("actor implies subject");
        if process_of(actor_id).is_none() {
            *limit = previous;
            return true;
        }
        if !use_special_speech(actor_id, 1) {
            let process = process_of(actor_id).expect("checked above");
            set_speech_time(actor_id, -1.0);
            reset_dialogue(process, 0);
            let process = process_of(actor_id).expect("checked above");
            after_dialogue_reset(process);
            if !actor_check(actor_id) {
                let process = process_of(actor_id).expect("checked above");
                let saved = get_dialogue_value(process, 2);
                let process = process_of(actor_id).expect("checked above");
                clear_dialogue_value(process, 0);
                let process = process_of(actor_id).expect("checked above");
                set_dialogue_value(process, saved);
                let process = process_of(actor_id).expect("checked above");
                update_dialogue(process);
            } else if option3 != 0 {
                set_topic(subject_id, topic_id);
                if let Some(response) = get_response(topic_id, actor_id, false, false, false, false) {
                    let info = response_info(response);
                    apply_info(subject_id, info);
                }
                let sound = start_speech(actor_id, topic_id, actor_id, third_flag, fourth_flag, false, false);
                let id = form_id(subject_id);
                sound_call(sound, 0, id);
                // Canon returns here without restoring the limit.
                return true;
            }
            let process = process_of(actor_id).expect("checked above");
            if player_state() || dialogue_state(process) || (actor_mode_check(actor_id) && actor_mode(actor_id) == 6) {
                let response = get_response(topic_id, actor_id, false, false, false, true);
                match response {
                    Some(response_id) => {
                        run_dialogue_response(
                            response_id,
                            response_call_a,
                            response_call_b,
                            response_call_c,
                            topic_apply,
                            topic_id,
                            actor_id,
                            response_call_d,
                            submit_response,
                        );
                        *limit = previous;
                        return true;
                    }
                    None => {
                        *limit = previous;
                        return true;
                    }
                }
            }
            let process = process_of(actor_id).expect("checked above");
            speak_through_process(process, actor_id, topic_id, first_flag, 0, true, true);
            *limit = previous;
            return true;
        } else {
            if process_of(actor_id).is_none() {
                *limit = previous;
                return true;
            }
            topic_apply(topic_id, actor_id, 0x40000);
            let process = process_of(actor_id).expect("checked above");
            reset_speech_flag(process, 0);
            *limit = previous;
            return true;
        }
    }
    if let (Some(subject_id), Some(base_id)) = (subject, actor_base) {
        let temporary = make_temporary(0x3b, 0);
        temporary_init(temporary);
        temporary_set_base(temporary, base_id);
        let scene = speech_scene(subject_id);
        temporary_set_position(temporary, scene);
        set_topic(subject_id, topic_id);
        if let Some(response) = get_response(topic_id, temporary, false, false, false, false) {
            let info = response_info(response);
            apply_info(subject_id, info);
        }
        let sound = start_speech(temporary, topic_id, temporary, third_flag, fourth_flag, false, false);
        let id = form_id(subject_id);
        sound_call(sound, 0, id);
        release_temporary(temporary, 1);
        *limit = previous;
        return true;
    }
    if let Some(subject_id) = subject {
        if subject_voice(subject_id) || (can_use_associated(subject_id) && associated_voice(subject_id)) {
            set_topic(subject_id, topic_id);
            if let Some(response) = get_response(topic_id, subject_id, false, false, false, false) {
                let info = response_info(response);
                apply_info(subject_id, info);
            }
            let sound = start_speech(subject_id, topic_id, 0, third_flag, fourth_flag, false, false);
            let id = form_id(subject_id);
            sound_call(sound, 0, id);
        }
    }
    *limit = previous;
    true
}

// ---------------------------------------------------------------------------
// 0x00534660 (canon 48252-48957): say a topic to a target. The result
// starts at 0.0. Target, topic and two options are extracted
// (failure -> false); the first flag is option1 > 0. The limit is
// saved and set to 0x7fffffff. When the subject (dereferenced
// unconditionally) is an actor and a target exists: the subject call
// runs; with both processes and normal speech, the dialogue resets
// and updates, the value shuffle runs when the subject check fails
// (target values only when option2 is 0, including the target's last
// speaker), and either the speak-through path (subject's last speaker
// set first) or the shared response sequence runs by the negated
// player/dialogue/mode condition. Otherwise the voice path speaks
// from the subject. The limit restores at the end.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn say_topic_to(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut Option<usize>, &mut i32, &mut i32) -> bool,
    subject: Option<usize>,
    is_actor: &mut dyn FnMut(usize) -> bool,
    subject_call: &mut dyn FnMut(usize),
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    use_special_speech: &mut dyn FnMut(usize, i32) -> bool,
    reset_dialogue: &mut dyn FnMut(usize, i32),
    update_dialogue: &mut dyn FnMut(usize),
    subject_check: &mut dyn FnMut(usize) -> bool,
    clear_dialogue_value: &mut dyn FnMut(usize, i32),
    set_dialogue_value_ref: &mut dyn FnMut(usize, usize),
    set_last_speaker: &mut dyn FnMut(usize, usize),
    player_state: &mut dyn FnMut() -> bool,
    dialogue_state: &mut dyn FnMut(usize) -> bool,
    subject_mode_check: &mut dyn FnMut(usize) -> bool,
    subject_mode: &mut dyn FnMut(usize) -> i32,
    speak_through_process: &mut dyn FnMut(usize, usize, usize, bool, i32, bool, bool),
    get_response: &mut dyn FnMut(usize, usize, usize, bool, bool, bool) -> Option<usize>,
    response_call_a: &mut dyn FnMut(usize),
    response_call_b: &mut dyn FnMut(usize),
    response_call_c: &mut dyn FnMut(usize, bool),
    topic_apply: &mut dyn FnMut(usize, usize, i32),
    response_call_d: &mut dyn FnMut(usize),
    submit_response: &mut dyn FnMut(usize),
    limit: &mut i32,
    subject_voice: &mut dyn FnMut(usize) -> bool,
    can_use_associated: &mut dyn FnMut(usize) -> bool,
    associated_voice: &mut dyn FnMut(usize) -> bool,
    set_topic: &mut dyn FnMut(usize, usize),
    get_response_subject: &mut dyn FnMut(usize, usize, i32, bool, bool, bool) -> Option<usize>,
    response_info: &mut dyn FnMut(usize) -> usize,
    apply_info: &mut dyn FnMut(usize, usize),
    start_speech: &mut dyn FnMut(usize, usize, Option<usize>, bool, bool, bool, bool) -> usize,
    sound_call: &mut dyn FnMut(usize, usize, u32),
    form_id: &mut dyn FnMut(usize) -> u32,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let mut target: Option<usize> = None;
    let mut topic: Option<usize> = None;
    let mut option1 = 0i32;
    let mut option2 = 0i32;
    if !extract(&mut target, &mut topic, &mut option1, &mut option2) {
        return false;
    }
    let first_flag = option1 > 0;
    let previous = *limit;
    *limit = 0x7fff_ffff;
    let subject_id = subject.expect("canon dereferences the subject");
    if is_actor(subject_id) && target.is_some() {
        let target_id = target.expect("checked above");
        subject_call(subject_id);
        let subject_process = process_of(subject_id);
        if let Some(process) = subject_process {
            if !use_special_speech(subject_id, 1) && process_of(target_id).is_some() {
                reset_dialogue(process, 0);
                update_dialogue(process);
                if !subject_check(subject_id) {
                    if option2 == 0 {
                        let target_process = process_of(target_id).expect("checked above");
                        clear_dialogue_value(target_process, 0);
                        let target_process = process_of(target_id).expect("checked above");
                        set_dialogue_value_ref(target_process, subject_id);
                        set_last_speaker(target_id, subject_id);
                    }
                    clear_dialogue_value(process, 0);
                    set_dialogue_value_ref(process, target_id);
                }
                if !player_state()
                    && !dialogue_state(process)
                    && (!subject_mode_check(subject_id) || subject_mode(subject_id) != 6)
                {
                    set_last_speaker(subject_id, target_id);
                    let topic_id = topic.expect("canon dereferences the topic");
                    speak_through_process(process, subject_id, topic_id, first_flag, 0, true, true);
                } else {
                    let topic_id = topic.expect("canon dereferences the topic");
                    if let Some(response) =
                        get_response(topic_id, subject_id, target_id, false, false, true)
                    {
                        run_dialogue_response(
                            response,
                            response_call_a,
                            response_call_b,
                            response_call_c,
                            topic_apply,
                            topic_id,
                            subject_id,
                            response_call_d,
                            submit_response,
                        );
                    }
                }
            }
        }
    } else if subject_voice(subject_id)
        || (can_use_associated(subject_id) && associated_voice(subject_id))
    {
        let topic_id = topic.expect("canon dereferences the topic");
        set_topic(subject_id, topic_id);
        if let Some(response) = get_response_subject(topic_id, subject_id, 0, false, false, false) {
            let info = response_info(response);
            apply_info(subject_id, info);
        }
        let sound = start_speech(subject_id, topic_id, target, false, false, false, false);
        let id = form_id(subject_id);
        sound_call(sound, 0, id);
    }
    *limit = previous;
    true
}
