//! 006ff2a0: refresh process animation groups.
//! Trace (per animation): sequence-match tracking for slots 0,1,2,3,7;
//! group0 reset only when != idle group; slot1 reset unconditional; slot2
//! reset only when its type is outside 0xab..=0xad; slots 3,7 reset
//! unconditional; empty slot0 refilled with the idle group.

pub struct Anim {
    pub seq: [Option<u32>; 8],
    pub groups: [u16; 8],
}

/// Returns the sequence-match flag. `log` records resets in trace order.
pub fn process_anim(
    anim: &mut Anim,
    animation: Option<u32>,
    idle_group: u16,
    type_of: impl Fn(u16) -> i32,
    log: &mut Vec<String>,
) -> bool {
    let mut sequence = false;
    if animation.is_some() && animation == anim.seq[0] { sequence = true; }
    if anim.groups[0] != idle_group { log.push("reset0".into()); }
    if animation.is_some() && animation == anim.seq[1] { sequence = true; }
    log.push("reset1".into());
    let ty = type_of(anim.groups[2]);
    if ty < 0xab || ty > 0xad {
        if animation.is_some() && animation == anim.seq[2] { sequence = true; }
        log.push("reset2".into());
    }
    if animation.is_some() && animation == anim.seq[3] { sequence = true; }
    log.push("reset3".into());
    if animation.is_some() && animation == anim.seq[7] { sequence = true; }
    log.push("reset7".into());
    if anim.seq[0].is_none() { log.push("set_idle0".into()); }
    sequence
}

pub struct RefreshIn {
    pub unk85: bool,
    pub current_sequence: Option<u32>,
    pub process_anim: Option<Anim>,
    pub is_player: bool,
    pub player_anim: Option<Anim>,
    pub idle_group: u16,
}

/// Full 006ff2a0 body; returns the ordered operation log.
pub fn refresh_animations(inp: &RefreshIn, type_of: impl Fn(u16) -> i32 + Copy) -> Vec<String> {
    let mut log = Vec::new();
    if inp.unk85 {
        return log;
    }
    let mut sequence = false;
    if let Some(mut anim) = inp.process_anim.clone() {
        sequence = process_anim(&mut anim, inp.current_sequence, inp.idle_group, type_of, &mut log);
    }
    if sequence {
        log.push("dispatch_action".into());
    }
    if inp.is_player {
        if let Some(mut anim) = inp.player_anim.clone() {
            // Player branch: same resets, no sequence tracking / dispatch.
            let mut scratch = Vec::new();
            process_anim(&mut anim, None, inp.idle_group, type_of, &mut scratch);
            log.extend(scratch);
        }
    }
    log
}

impl Clone for Anim {
    fn clone(&self) -> Self { Anim { seq: self.seq, groups: self.groups } }
}
