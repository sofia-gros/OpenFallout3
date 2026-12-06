//! Module b06: dialogue progression (v007ec020).
//!
//! The branch tree is reproduced with log seams for every call, in body
//! order. Root/topic/response progression is modeled with queues: each
//! next seam call pops the front entry (an entry may itself be empty).

use std::collections::VecDeque;

#[derive(Clone, Default)]
pub struct ActorInfo {
    pub id: u32,
    pub is_actor: bool,
    pub has_voice: bool,
    pub in_dialogue: bool,
    pub special: bool,
}

#[derive(Clone, Default)]
pub struct ResponseState {
    pub object: Option<u32>,
    pub alternate: Option<String>,
    pub v08: i32,
    pub v0c: i32,
    pub flags: u8,
    pub length: i32,
    pub v18: i32,
    pub v1c: i32,
}

#[derive(Clone, Default)]
pub struct TopicState {
    pub actor: Option<ActorInfo>,
    pub responses: VecDeque<Option<ResponseState>>,
    pub form_id: u32,
}

#[derive(Default)]
pub struct Dialogue {
    pub current: Option<u32>,
    pub current_active: bool,
    pub current_has_process: bool,
    pub speaker_id: u32,
    pub speaker_busy: bool,
    pub speaker_has_process: bool,
    pub partner_id: u32,
    pub talking: bool,
    pub root_topics: Option<VecDeque<Option<TopicState>>>,
    pub topic: Option<TopicState>,
    pub response: Option<ResponseState>,
    pub pending: bool,
    pub delay: f32,
    pub response08: i32,
    pub response0c: i32,
    pub secondary: Option<u32>,
    pub secondary_ref_matches: bool,
    pub unkc1: bool,
    pub enable_partner: bool,
    pub check_partner: bool,
    pub voice_gate: bool,
    pub dispatch_ready: bool,
    pub delay_setting: f32,
}

fn root_next(d: &mut Dialogue) -> Option<TopicState> {
    match &mut d.root_topics {
        Some(q) => q.pop_front().unwrap_or(None),
        None => None,
    }
}

fn topic_next(d: &mut Dialogue) -> Option<ResponseState> {
    match &mut d.topic {
        Some(t) => t.responses.pop_front().unwrap_or(None),
        None => None,
    }
}

pub fn v007ec020(d: &mut Dialogue, update: bool, log: &mut Vec<String>) {
    let mut reset = true;
    if (d.current.is_some() && !d.current_active) || d.speaker_busy {
        return;
    }
    if !d.talking {
        if d.topic.is_none() {
            if d.root_topics.is_none() {
                log.push("speaker_finish:1".into());
                log.push("partner_finish:1".into());
                return;
            }
            if d.enable_partner && !d.unkc1 {
                log.push("partner_enable:1".into());
                log.push("partner_set_partner".into());
            }
            log.push("root_begin".into());
            d.topic = root_next(d);
            if d.topic.is_some() {
                log.push("topic_begin".into());
                d.response = topic_next(d);
            } else {
                log.push("speaker_finish:1".into());
                if !d.check_partner {
                    log.push("partner_finish:1".into());
                }
            }
        } else if d.response.is_some() {
            log.push("topic_advance".into());
            d.response = topic_next(d);
        }
        if d.response.is_none() {
            log.push("root_end".into());
            d.topic = root_next(d);
        }
    }
    if d.topic.is_some() {
        if d.response.is_none() {
            log.push("topic_begin".into());
            d.response = topic_next(d);
            if d.response.is_none() {
                let fid = d.topic.as_ref().map(|t| t.form_id).unwrap_or(0);
                log.push(format!("warn:{}", fid));
            }
        }
        if let Some(resp) = d.response.clone() {
            let source = d.topic.as_ref().and_then(|t| t.actor.clone());
            match source {
                Some(actor) if actor.is_actor => {
                    if update {
                        if d.current.is_some() {
                            log.push("current_stop".into());
                            d.current = None;
                        }
                        let mut speak = true;
                        if resp.object.is_some() && d.pending {
                            log.push("queue".into());
                            log.push("schedule:queued".into());
                            d.pending = false;
                            speak = false;
                        }
                        if speak && d.pending {
                            log.push("text_assign".into());
                            if !actor.has_voice
                                && !actor.in_dialogue
                                && d.voice_gate
                                && !actor.special
                            {
                                d.response08 = resp.v08;
                                d.response0c = resp.v0c;
                                log.push("set_response08".into());
                                log.push("topic_set0".into());
                                d.current = Some(actor.id);
                                log.push("speak:a".into());
                                if actor.in_dialogue {
                                    d.talking = true;
                                } else {
                                    log.push("schedule:finished".into());
                                    if d.speaker_id != d.partner_id {
                                        d.delay = d.delay_setting;
                                    }
                                    log.push("actor_inactive".into());
                                }
                                return;
                            } else {
                                if actor.in_dialogue && !actor.special {
                                    return;
                                }
                                if !d.voice_gate {
                                    log.push("topic_set0".into());
                                }
                                d.current = Some(actor.id);
                                log.push("speak:b".into());
                                if let Some(sec) = d.secondary {
                                    if d.secondary_ref_matches {
                                        let target = if d.partner_id == sec {
                                            d.speaker_id
                                        } else {
                                            d.partner_id
                                        };
                                        let _ = target;
                                        d.current = Some(sec);
                                        log.push("speak:secondary".into());
                                    }
                                }
                                log.push("schedule:finished".into());
                                log.push("actor_inactive".into());
                                reset = false;
                                d.current = Some(actor.id);
                                log.push("process_reset".into());
                                d.talking = false;
                                log.push("set_talking:0".into());
                                if d.speaker_id != d.partner_id {
                                    d.delay = 2.0;
                                }
                                log.push("current_refresh".into());
                                log.push("partner_refresh".into());
                            }
                        }
                    }
                    if reset {
                        if d.speaker_has_process {
                            log.push("speaker_update".into());
                        }
                        if Some(d.speaker_id) != d.current
                            && d.current.is_some()
                            && d.current_has_process
                        {
                            log.push("partner_update".into());
                        }
                    }
                }
                Some(source_actor) => {
                    if update {
                        if resp.alternate.is_some() {
                            log.push("copy_path".into());
                            if d.current.is_some() {
                                log.push("current_stop".into());
                                d.current = None;
                            }
                            log.push("text_assign".into());
                            if let Some(sec) = d.secondary {
                                d.current = Some(sec);
                                log.push("speak:secondary2".into());
                                log.push("schedule:finished:secondary".into());
                                log.push("secondary_inactive".into());
                            } else {
                                log.push("build_sound:0x106".into());
                                log.push("sound_range".into());
                                log.push("sound_position".into());
                                log.push("sound_attach".into());
                                log.push("sound_play".into());
                            }
                        }
                        if d.dispatch_ready {
                            log.push("dispatch".into());
                        }
                        if d.delay <= 0.0 && d.partner_id != source_actor.id {
                            d.delay = 10.0;
                        }
                    }
                }
                None => {}
            }
        }
    } else {
        log.push("speaker_finish:1".into());
        if !d.check_partner {
            log.push("partner_finish:1".into());
        }
    }
}
