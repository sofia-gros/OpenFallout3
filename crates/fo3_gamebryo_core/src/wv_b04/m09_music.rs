//! Module m09: the per-frame music update at 0x006bf3a0. Order of the
//! trace: enabled check, media lock, target-volume computation (type 9
//! uses a fixed 0.1 when its flag byte is set, else the product of two
//! factor calls; other types use the second factor call alone),
//! position drift resync, the missing-graph recovery, then the fade
//! state machine and the combat/event tail. The critical section is
//! left on every path that acquired it, and on no path that did not.
//! The volume step constant is a double holding the value of 0.09f.

use super::{ev, Events};

const VOLUME_STEP: f64 = 0.09f32 as f64;

#[derive(Default)]
pub struct MusicState {
    /// The enable global checked before the lock is taken.
    pub enabled: bool,
    /// Flags word: bit 0 playing, bit 1 fading-in state, bit 3 fade
    /// scheduled, bit 4 fade active (mask 0x1a gates the event tail).
    pub flags: u32,
    /// Target volume, recomputed at the top of every call.
    pub target_volume: f32,
    /// Working fade volume.
    pub fade_volume: f32,
    /// Currently selected music type.
    pub music_type: i32,
    /// Type stored for the scheduled fade.
    pub fade_type: i32,
    /// Whether the media graph exists.
    pub graph_present: bool,
    /// Whether the media control interface has been queried.
    pub control_present: bool,
    /// Position global, in seconds.
    pub position_value: f64,
    /// Non-zero enables the drift resync (with the two seam flags).
    pub resync_span: u32,
    /// Tick of the last fade reset.
    pub fade_start_tick: u32,
    /// Tick at which the scheduled fade fires.
    pub fade_end_tick: u32,
    /// Identity of the currently loaded music record, when any.
    pub current_record: Option<u32>,
}

pub struct MusicInput {
    pub lock_acquired: bool,
    /// The type-9 flag byte.
    pub type9_flag: bool,
    /// Result of the manager's first factor call (type 9 path).
    pub manager_factor_a: f32,
    /// Result of the cross-file factor call at 0x006c0dc0 (type 9 path).
    pub cross_factor: f32,
    /// Result of the manager's second factor call (other types).
    pub manager_factor_b: f32,
    pub position_flag: bool,
    pub position_present: bool,
    /// Whether reading the current position succeeded (return >= 0).
    pub position_ok: bool,
    /// Position written by that read, in seconds.
    pub position_read: f64,
    /// The manager's elapsed counter (field at +0x14).
    pub elapsed: u32,
    /// Drift tolerance setting value (before the +50).
    pub drift_setting: i32,
    /// Fade-duration setting value (halved with integer division).
    pub fade_setting: i32,
    /// Fade divisor base: the fade fraction divides by this times 0.5.
    pub fade_base: f32,
    /// Successive tick-count reads, in call order.
    pub tick_reads: Vec<u32>,
    /// The player's music record identity and its path length, when a
    /// player with a record exists.
    pub player_music: Option<u32>,
    pub player_music_path_len: usize,
    /// Results of the two name comparisons (death / success), in the
    /// order the original evaluates them.
    pub name_is_death: bool,
    pub name_is_success: bool,
    /// Result of the track-load callee at 0x006becf0 when its return
    /// value is checked.
    pub load_track_result: bool,
    pub combat_manager_present: bool,
    /// Result of the combat-music activity call at 0x007a8580.
    pub combat_active: bool,
    /// Successive media event codes; exhaustion ends the event loop
    /// (the original loops until the call reports no more events).
    pub media_events: Vec<i64>,
    pub events_present: bool,
}

pub fn music_tick(state: &mut MusicState, input: &MusicInput, events: &mut Events) {
    if !state.enabled {
        return;
    }
    ev(events, "try_lock");
    if !input.lock_acquired {
        return;
    }
    if state.music_type == 9 {
        if input.type9_flag {
            state.target_volume = 0.1;
        } else {
            ev(events, "vol_factor_a");
            ev(events, "vol_cross_factor");
            state.target_volume = input.manager_factor_a * input.cross_factor;
        }
    } else {
        ev(events, "vol_factor_b");
        state.target_volume = input.manager_factor_b;
    }
    if state.resync_span != 0 && input.position_flag && input.position_present {
        ev(events, "get_position");
        if input.position_ok {
            state.position_value = input.position_read;
            let current = (state.position_value * 1000.0) as u32;
            let expected = input.elapsed.wrapping_sub(state.resync_span);
            let mut limit = input.drift_setting + 50;
            if limit <= 50 {
                limit = 50;
            }
            let mut drift: i32 = 0;
            if current > expected {
                drift = -((current - expected) as i32);
            } else if current < expected {
                drift = (expected - current) as i32;
            }
            if drift > limit || drift < -limit {
                state.position_value = expected as f64 / 1000.0;
                ev(events, &format!("put_position:{}", state.position_value));
                state.position_value = 0.0;
            }
        }
    }
    ev(events, "player_music");
    let music = input.player_music;
    if !state.graph_present {
        state.flags &= !3;
        if state.music_type == 8 {
            ev(events, "name_cmp:death");
            let matched = input.name_is_death || {
                ev(events, "name_cmp:success");
                input.name_is_success
            };
            if matched {
                ev(events, "player_music");
                state.music_type = 0;
            }
        }
        if state.music_type == 8 {
            ev(events, "load_track:8");
            if input.load_track_result {
                ev(events, "restart");
            }
        } else {
            if state.music_type != 5 {
                ev(events, &format!("select_default:{}", music.unwrap_or(0)));
            } else {
                ev(events, "load_track:5");
            }
            ev(events, "restart");
        }
        ev(events, "leave_lock");
        return;
    }
    let mut ticks = input.tick_reads.iter();
    let mut now = ticks.next().copied().unwrap_or(0);
    ev(events, "tick");
    let mut fade = (now.wrapping_sub(state.fade_start_tick)) as f32 / (input.fade_base * 0.5);
    if fade < 0.0 {
        fade = 0.0;
    } else if fade > 1.0 {
        fade = 1.0;
    }
    if !state.control_present {
        ev(events, "query_control");
        state.control_present = true;
    }
    if state.flags & 8 != 0 {
        if now > state.fade_end_tick {
            state.flags = (state.flags & !8) | 16;
            now = ticks.next().copied().unwrap_or(0);
            ev(events, "tick");
            state.fade_start_tick = now;
            state.fade_end_tick = now.wrapping_add((input.fade_setting / 2) as u32);
            state.fade_volume = 0.0;
            ev(events, &format!("load_track:{}", state.fade_type));
            ev(events, "restart");
        } else if state.flags & 1 != 0 {
            state.fade_volume = state.target_volume - fade;
        } else {
            state.flags &= !8;
        }
        ev(events, &format!("set_volume:{}", state.fade_volume));
    } else if state.flags & 1 != 0 && state.flags & 16 != 0 {
        fade = state.fade_volume - state.target_volume;
        if fade.abs() <= 0.09 {
            state.flags &= !16;
            state.fade_start_tick = 0;
            state.fade_end_tick = 0;
            state.fade_volume = state.target_volume;
        } else if state.target_volume > state.fade_volume {
            state.fade_volume = (state.fade_volume as f64 + VOLUME_STEP) as f32;
        } else {
            state.fade_volume = (state.fade_volume as f64 - VOLUME_STEP) as f32;
        }
        ev(events, &format!("set_volume:{}", state.fade_volume));
    } else if state.flags & 1 == 0 && state.music_type != 3 {
        ev(events, "name_cmp:death");
        if input.name_is_death {
            state.music_type = 0;
        }
        if state.music_type != 5 {
            ev(events, &format!("select_default:{}", music.unwrap_or(0)));
            ev(events, "restart");
        } else {
            ev(events, "load_track:5");
            ev(events, "restart");
        }
    } else if state.fade_volume != state.target_volume {
        fade = state.target_volume - state.fade_volume;
        if fade.abs() < 0.09 {
            state.fade_volume = state.target_volume;
        } else if state.target_volume > state.fade_volume {
            state.fade_volume = (state.fade_volume as f64 + VOLUME_STEP) as f32;
        } else {
            state.fade_volume = (state.fade_volume as f64 - VOLUME_STEP) as f32;
        }
        ev(events, &format!("set_volume:{}", state.fade_volume));
    } else if state.music_type == 3 && music.is_some() && input.player_music_path_len > 0 {
        state.music_type = 0;
    }
    if state.flags & 0x1a == 0 {
        ev(events, &format!("stop_reset:{}", state.music_type));
    } else {
        let mut finished = false;
        if state.flags & 1 != 0 && input.events_present {
            for code in &input.media_events {
                ev(events, &format!("get_event:{code}"));
                if *code == 1 || *code == 2 || *code == 3 {
                    finished = true;
                }
                ev(events, &format!("free_event:{code}"));
            }
        }
        if finished {
            ev(events, "release_media");
        } else {
            let same_music = music == state.current_record && state.music_type == 5;
            let mut skip_tail = false;
            if state.music_type == 5 && !input.combat_manager_present {
                skip_tail = true;
            }
            if !skip_tail {
                if state.music_type == 5 {
                    ev(events, "combat_check");
                    if !input.combat_active && !same_music {
                        ev(events, "load_track:6");
                        if input.load_track_result {
                            ev(events, "restart");
                        } else {
                            ev(events, "stop_reset:65535");
                        }
                    }
                } else if state.music_type != 9 && state.music_type != 8 {
                    if input.combat_manager_present {
                        ev(events, "combat_check");
                        if input.combat_active {
                            ev(events, "stop_reset:5");
                        }
                    }
                }
                if state.music_type == 6 && state.flags & 2 == 0 {
                    ev(events, "stop_reset:65535");
                }
            }
        }
    }
    ev(events, "leave_lock");
}
