//! Group 7: dialogue sound playback (0x004f5b60) and change-flag
//! application (0x004f73e0).

#[derive(Default)]
pub struct DialogueState {
    pub response_present: bool,
    pub info_present: bool,
    pub info2_present: bool,
    pub voice_path: Option<String>,
    pub audio_result: i32,
    pub form_present: bool,
    pub form_is_type16: bool,
    pub talking_pred: bool,
    pub slot_node_present: bool,
    pub lip_exists: bool,
    pub lip_present: bool,
    pub listener_present: bool,
}

/// 0x004f5b60: play a dialogue response. The response/info bookkeeping
/// runs first; the talking-activator check may set flag 0x80000. With a
/// voice path, the lip file is optionally loaded and freed (a6), and the
/// audio flags select among 0x101/0x102/0x105/0x106 by (a4||no node) and
/// a5, ORed with the activator flag. Positional setup follows when a
/// node exists and a4 is false. Without a voice path the direct callback
/// fires when info exists. Returns the audio handle seam (0 default).
pub fn play_dialogue(s: &mut DialogueState, a4: bool, a5: bool, a6: bool, log: &mut Vec<String>) -> i32 {
    let mut result = 0;
    log.push("get_response".to_string());
    log.push("list_add_topic".to_string());
    log.push("slot48".to_string());
    let mut flags: u32 = 0;
    if s.form_is_type16 && s.form_present && !s.talking_pred {
        flags = 0x80000;
    }
    if s.response_present {
        log.push("list_add_info".to_string());
        log.push("slot48".to_string());
        if s.info_present {
            log.push("info_call1".to_string());
            log.push("info_call2".to_string());
        }
        log.push("resp_dispose".to_string());
        if s.info2_present {
            if s.voice_path.is_some() {
                log.push("copy_buf".to_string());
                if a6 {
                    log.push("make_str".to_string());
                    if s.lip_exists && s.lip_present {
                        log.push("lip_load".to_string());
                        log.push("lip_free".to_string());
                    }
                }
                let add: u32 = if a4 || !s.slot_node_present {
                    if a5 { 0x101 } else { 0x105 }
                } else if a5 {
                    0x102
                } else {
                    0x106
                };
                result = s.audio_result;
                log.push(format!("play:{}", flags | add));
                if !a4 && s.slot_node_present {
                    log.push("set_pos".to_string());
                    log.push("set_params".to_string());
                    log.push("set_node".to_string());
                }
                log.push("handle_call:0".to_string());
                log.push("handle_regcb".to_string());
            } else if s.info_present {
                log.push("callback_direct".to_string());
            }
            if s.listener_present {
                log.push("notify_text".to_string());
            }
        }
    }
    result
}

#[derive(Default)]
pub struct ChangeState {
    pub is_actor: bool,
    pub is_creature: bool,
    pub base_pred: bool,
    pub base_present: bool,
    pub base_type: u8,
    pub form_flags: u32,
    pub extra_has8: bool,
    pub global_ac: i32,
    pub global_48: i32,
    pub is_dead: bool,
}

/// 0x004f73e0: apply change flags. Order and gates follow the canon
/// trace exactly, including the three repeated global_48 checks and the
/// bit11/bit5/bit23 decision for base types 0x15/0x0d/0x1c.
pub fn apply_change_flags(s: &mut ChangeState, flags: u32, log: &mut Vec<String>) {
    log.push(format!("base_call:{}", flags));
    if !s.is_actor && flags & 0x200000 != 0 {
        log.push("call_454050:0".to_string());
    }
    if flags & 0x10000000 != 0 && !s.is_actor {
        log.push("call_e9c50".to_string());
    }
    if s.is_actor {
        log.push("extra_178f0".to_string());
    }
    if flags & 0x20 != 0 {
        if s.is_actor && s.is_creature {
            log.push("call_ed800".to_string());
        }
        log.push("call_f2ef0:0".to_string());
    }
    if s.base_pred {
        if flags & 0x400000 != 0 && s.global_ac == 0 {
            if s.extra_has8 {
                log.push("extra_remove8".to_string());
            } else {
                log.push("extra_add8".to_string());
            }
        }
        if s.global_48 == 0 {
            log.push(format!("call_44dc70:{}", s.extra_has8));
        }
    }
    if s.global_48 == 0 && s.is_dead {
        log.push("call_eef20:0".to_string());
    }
    if s.global_48 == 0 && s.base_present {
        let t = s.base_type;
        if t == 0x15 || t == 0x0d || t == 0x1c {
            let bit11 = (s.form_flags >> 11) & 1 != 0;
            let bit05 = (s.form_flags >> 5) & 1 != 0;
            let bit23 = (s.form_flags >> 23) & 1 != 0;
            let take = bit11 || bit05 || (t == 0x1c && bit23);
            if take {
                log.push("call_f5f00:0".to_string());
            }
        }
    }
}
