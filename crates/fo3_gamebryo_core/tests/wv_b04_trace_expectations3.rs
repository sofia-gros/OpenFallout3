//! Trace expectations for m09 (music tick), derived from the
//! original traces before implementation.

use fo3_gamebryo_core::wv_b04::m09_music::*;
use fo3_gamebryo_core::wv_b04::Events;

// ---------- m09 ----------

fn music_input() -> MusicInput {
    MusicInput {
        lock_acquired: true,
        type9_flag: false,
        manager_factor_a: 0.0,
        cross_factor: 0.0,
        manager_factor_b: 0.8,
        position_flag: false,
        position_present: false,
        position_ok: false,
        position_read: 0.0,
        elapsed: 0,
        drift_setting: 0,
        fade_setting: 40,
        fade_base: 4.0,
        tick_reads: vec![0],
        player_music: None,
        player_music_path_len: 0,
        name_is_death: false,
        name_is_success: false,
        load_track_result: false,
        combat_manager_present: false,
        combat_active: false,
        media_events: vec![],
        events_present: false,
    }
}

fn music_state() -> MusicState {
    MusicState {
        enabled: true,
        graph_present: true,
        control_present: true,
        music_type: 2,
        target_volume: 0.8,
        fade_volume: 0.8,
        ..Default::default()
    }
}

#[test]
fn music_disabled_and_unlocked_do_nothing() {
    // 0x006bf3a0: the enable check precedes the lock; a failed lock
    // returns without a matching leave.
    let mut st = music_state();
    st.enabled = false;
    let mut e: Events = Vec::new();
    music_tick(&mut st, &music_input(), &mut e);
    assert!(e.is_empty());

    let mut st2 = music_state();
    let mut input = music_input();
    input.lock_acquired = false;
    let mut e2: Events = Vec::new();
    music_tick(&mut st2, &input, &mut e2);
    assert_eq!(e2, vec!["try_lock"]);
}

#[test]
fn music_missing_graph_type8_name_match_recovers_to_default() {
    // 0x006bf3a0: without a graph, flags lose bits 0b11; a type-8
    // selection matching the death name becomes type 0, then the
    // default selection runs and the restart fires before leaving.
    let mut st = music_state();
    st.graph_present = false;
    st.music_type = 8;
    st.flags = 3;
    let mut input = music_input();
    input.name_is_death = true;
    input.player_music = Some(42);
    let mut e: Events = Vec::new();
    music_tick(&mut st, &input, &mut e);
    assert_eq!(st.music_type, 0);
    assert_eq!(st.flags, 0);
    assert_eq!(
        e,
        vec![
            "try_lock",
            "vol_factor_b",
            "player_music",
            "name_cmp:death",
            "player_music",
            "select_default:42",
            "restart",
            "leave_lock"
        ]
    );
}

#[test]
fn music_drift_resync_rewrites_position() {
    // 0x006bf3a0: read position 0.5s (500ms) vs expected 900ms gives
    // drift 400 over the limit 50, so the position is rewritten to
    // 0.9 and the global then zeroed.
    let mut st = music_state();
    st.resync_span = 100;
    let mut input = music_input();
    input.position_flag = true;
    input.position_present = true;
    input.position_ok = true;
    input.position_read = 0.5;
    input.elapsed = 1000;
    input.tick_reads = vec![100];
    let mut e: Events = Vec::new();
    music_tick(&mut st, &input, &mut e);
    assert_eq!(st.position_value, 0.0);
    assert_eq!(
        e,
        vec![
            "try_lock",
            "vol_factor_b",
            "get_position",
            "put_position:0.9",
            "player_music",
            "tick",
            "name_cmp:death",
            "select_default:0",
            "restart",
            "stop_reset:2",
            "leave_lock"
        ]
    );
}

#[test]
fn music_scheduled_fade_fires() {
    // 0x006bf3a0: flag bit 3 with now past the end clears bit 3, sets
    // bit 4, re-reads the tick, halves the fade setting (integer
    // division), zeroes the fade volume and loads the stored type.
    let mut st = music_state();
    st.flags = 9;
    st.fade_end_tick = 50;
    st.fade_type = 4;
    st.control_present = false;
    let mut input = music_input();
    input.tick_reads = vec![100, 200];
    let mut e: Events = Vec::new();
    music_tick(&mut st, &input, &mut e);
    assert_eq!(st.flags, 17);
    assert_eq!(st.fade_start_tick, 200);
    assert_eq!(st.fade_end_tick, 220);
    assert_eq!(
        e,
        vec![
            "try_lock",
            "vol_factor_b",
            "player_music",
            "tick",
            "query_control",
            "tick",
            "load_track:4",
            "restart",
            "set_volume:0",
            "leave_lock"
        ]
    );
}

#[test]
fn music_event_completion_releases_media() {
    // 0x006bf3a0: with flags bit 0 and bit 1 set the event loop runs;
    // event code 1 finishes playback and the media is released.
    let mut st = music_state();
    st.flags = 3;
    let mut input = music_input();
    input.events_present = true;
    input.media_events = vec![7, 1];
    let mut e: Events = Vec::new();
    music_tick(&mut st, &input, &mut e);
    assert_eq!(
        e,
        vec![
            "try_lock",
            "vol_factor_b",
            "player_music",
            "tick",
            "get_event:7",
            "free_event:7",
            "get_event:1",
            "free_event:1",
            "release_media",
            "leave_lock"
        ]
    );
}
