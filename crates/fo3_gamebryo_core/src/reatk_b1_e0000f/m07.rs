//! 0x004f9c50: set up a reference's animation after its 3D loads.
//! Trace notes: the 0x004e8150 seam runs first with a null animation,
//! before the root/deleted early returns. Types 42/43 first validate
//! the model name against "Skeleton" (8-char case-insensitive compare
//! after the last backslash). In the switch, type 40 falls through into
//! the default controller block; types 42 (NPC) and 43 (creature) build
//! a fresh animation, re-fetch the 3D, run the 0x004f8e60 seam, and
//! initialise; a lost root there logs and returns. The tail attaches
//! the animation, lets a low-level process equip, flags the time
//! controller, and restores a saved animation time if one exists.

#[derive(Clone, Copy)]
pub struct Seq {
    pub not_looping: bool,
    pub end: f32,
}

pub struct AnimState {
    pub has_root: bool,
    pub deleted: bool,
    pub base_type: u8,
    pub is_actor: bool,
    pub has_biped: bool,
    pub model: String,
    pub name: String,
    pub race_present: bool,
    pub type40_check: bool,
    pub has_controllers: bool,
    pub manager: bool,
    pub cumulative: bool,
    pub base_check: bool,
    pub extra_open: bool,
    pub global_flag2: bool,
    pub old_open: bool,
    pub changed: bool,
    pub activated_result: bool,
    pub seq: Option<Seq>,
    pub seq2: Option<Seq>,
    pub seq0: Option<Seq>,
    pub root_after: bool,
    pub anim_init: bool,
    pub scale_positive: bool,
    pub models_present: bool,
    pub model_path: String,
    pub process_level: Option<u32>,
    pub anim_unk08: bool,
    pub controller: bool,
    pub saved: Option<f32>,
    pub events: Vec<String>,
}

fn update_event(time: f32, b4: u8) -> String {
    format!("update_root:{}:{}", time, b4)
}

fn default_block(s: &mut AnimState) {
    if s.has_controllers {
        if s.manager {
            s.events.push("set_flag_10000000".to_string());
            if s.cumulative {
                s.events.push("log_cumulative".to_string());
            }
            let mut activated = false;
            if s.base_check {
                let mut open = s.extra_open;
                if !s.global_flag2 {
                    let changed = s.changed;
                    open = s.old_open != changed;
                }
                activated = s.activated_result;
                if activated {
                    s.events.push("activate".to_string());
                }
            }
            if s.seq.is_some() || s.seq2.is_some() {
                let mut end = 0.0f32;
                if let Some(q) = s.seq {
                    if !q.not_looping {
                        s.events.push("play_seq".to_string());
                        s.events.push("seq_offset".to_string());
                        end = q.end;
                    } else {
                        s.events.push("log_idle".to_string());
                    }
                }
                if let Some(q) = s.seq2 {
                    s.events.push("play_seq2".to_string());
                    s.events.push("seq_offset".to_string());
                    end = q.end;
                }
                s.events.push(update_event(end, 1));
            } else {
                if !activated {
                    s.events.push("mgr_flag8_on".to_string());
                    s.events.push("mgr_play0".to_string());
                    if let Some(q) = s.seq0 {
                        s.events.push("play_seq0".to_string());
                        s.events.push("seq_offset".to_string());
                        s.events.push(update_event(q.end, 1));
                    }
                }
                s.events.push("mgr_play0".to_string());
                s.events.push("mgr_flag8_off".to_string());
            }
        } else {
            s.events.push(update_event(0.0, 0));
        }
    } else {
        s.events.push(update_event(0.0, 0));
    }
}

fn creature_or_npc(s: &mut AnimState, npc: bool) {
    if npc {
        if !s.has_biped {
            return;
        }
        s.events.push("biped_reset".to_string());
    }
    s.events.push("create_anim".to_string());
    if !s.root_after {
        s.events.push("log_cleared".to_string());
        // early return in the canon: signalled by the marker event;
        // the caller checks it below via root_after.
        return;
    }
    s.events.push("replace_model_call".to_string());
    s.events.push("anim_path".to_string());
    if !s.anim_init {
        s.events.push("log_bad_init".to_string());
    }
    if s.scale_positive && s.models_present {
        if s.model_path.rfind('\\').is_some() {
            s.events.push("anim_extra_dir".to_string());
        }
    }
    if !npc {
        s.events.push("npc_finalize".to_string());
    }
}

pub fn set_animation(s: &mut AnimState) {
    s.events.push("call_8150".to_string());
    if !s.has_root {
        return;
    }
    if s.deleted {
        return;
    }
    let mut animation = false;
    if s.base_type == 42 || s.base_type == 43 {
        if let Some(p) = s.model.rfind('\\') {
            let tail = &s.model[p + 1..];
            if tail.len() < 8 || !tail[..8].eq_ignore_ascii_case("Skeleton") {
                s.events.push("log_skeleton".to_string());
            }
        }
        if s.is_actor {
            s.race_present = true;
        }
    }
    match s.base_type {
        43 => {
            creature_or_npc(s, false);
            if !s.root_after {
                return;
            }
            animation = true;
        }
        42 => {
            creature_or_npc(s, true);
            if !s.has_biped {
                // fell out of the case with no animation
            } else if !s.root_after {
                return;
            } else {
                animation = true;
            }
        }
        t => {
            if t == 40 && s.type40_check {
                s.events.push("set_lights".to_string());
            }
            default_block(s);
        }
    }
    if animation {
        s.events.push("anim_attach".to_string());
    }
    if s.is_actor {
        if let Some(level) = s.process_level {
            if level <= 1 {
                s.events.push("proc_set_item".to_string());
                if animation && s.anim_unk08 {
                    s.events.push("proc_set_anim".to_string());
                }
                if !s.global_flag2 {
                    s.events.push("proc_state".to_string());
                    s.events.push("proc_equip".to_string());
                }
            }
        }
        if s.controller {
            s.events.push("controller_flag40".to_string());
        }
    }
    if let Some(t) = s.saved {
        if animation {
            s.events.push(format!("update_saved:{}", t));
            s.events.push("extra_clear_saved".to_string());
        }
    }
}
