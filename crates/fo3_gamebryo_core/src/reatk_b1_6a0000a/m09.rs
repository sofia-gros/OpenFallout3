//! Module m09: the audio globals family (poll, volume, playback tick).

use super::{ev, Events};

// Shared audio globals for 0x006be910 / 0x006be9e0 / 0x006bebf0.
#[derive(Default)]
pub struct AudioGlobals {
    pub flags: u32,
    pub counter: i32,
    pub object_present: bool,
    pub current_level: f32,
    pub saved_level: f32,
    pub override_level: f32,
    pub use_override: bool,
    pub output_present: bool,
    pub mute_flag: bool,
    pub code: u16,
    pub clock_present: bool,
    pub player_present: bool,
    pub pending_time: f64,
    pub player_state: i32,
    pub ui_gain: f32,
    pub const_level: f32,
    pub settings_gain: f32,
}

// 0x006be910: poll the audio object. When flag bit value 2 is clear,
// control jumps straight to clearing bit value 4. A zero counter or a
// missing object returns with the flags untouched; otherwise the
// object's slot 0x1c runs and bit value 4 is cleared.
pub fn poll_audio(globals: &mut AudioGlobals, events: &mut Events) {
    if (globals.flags & 2) == 0 {
        globals.flags &= !4;
        return;
    }
    if globals.counter == 0 {
        return;
    }
    if !globals.object_present {
        return;
    }
    ev(events, "method");
    globals.flags &= !4;
}

// 0x006be9e0: set the output volume. The level is clamped to [0,1],
// replaced by the override when its flag is set, stored (and saved
// when requested), scaled by the settings gain, squared, and turned
// into an attenuation through log10 times the scale seam. Output
// requires flag bit 0 and an output; quiet levels (squared < 0.01) or
// the code-9 mute condition send -10000 instead.
pub fn set_volume(
    globals: &mut AudioGlobals,
    mut level: f32,
    save: bool,
    log_scale: f64,
    events: &mut Events,
) {
    if level < 0.0 {
        level = 0.0;
    } else if level > 1.0 {
        level = 1.0;
    }
    if globals.use_override {
        level = globals.override_level;
    }
    if save {
        globals.saved_level = level;
    }
    globals.current_level = level;
    level *= globals.settings_gain;
    level *= level;
    let logarithm = (level as f64).log10();
    let attenuation = (logarithm * log_scale) as i32;
    if (globals.flags & 1) == 1 && globals.output_present {
        if !(level < 0.01) && (!globals.mute_flag || globals.code != 9) {
            ev(events, &format!("set_level:{attenuation}"));
        } else {
            ev(events, "set_level:-10000");
        }
    }
}

// 0x006bebf0: playback tick. All four gates must pass. A positive
// pending time advances the clock and is consumed. The player state
// sets flag bit value 2 when non-negative; flag value 4 updates the
// player. Code 8 replaces the level with the UI gain, code 9 with the
// mute constant when its flag is set. The trailing volume call is
// skipped when bits 8 and 0x10 are both set.
pub fn playback_tick(globals: &mut AudioGlobals, master_enabled: bool, log_scale: f64, events: &mut Events) {
    if !master_enabled
        || (globals.flags & 1) == 0
        || !globals.clock_present
        || !globals.player_present
    {
        return;
    }
    if globals.pending_time > 0.0 {
        ev(events, &format!("advance:{}", globals.pending_time));
        globals.pending_time = 0.0;
    }
    let state = globals.player_state;
    if (globals.flags & 4) == 4 {
        ev(events, "player_update");
    }
    if state >= 0 {
        globals.flags |= 2;
    }
    if globals.code == 8 {
        globals.current_level = globals.ui_gain;
    }
    if globals.code == 9 && globals.mute_flag {
        globals.current_level = globals.const_level;
    }
    if (globals.flags & 1) == 1 {
        if (globals.flags & 8) == 8 && (globals.flags & 0x10) == 0x10 {
            return;
        }
        ev(events, "volume");
        let level = globals.current_level;
        set_volume(globals, level, false, log_scale, events);
    }
}
