// 0x00788350 player tick (canon tail 1221 lines).
// Head timers, early returns, sneak/move timers and tail idle/grenade state are
// modelled faithfully; the aim/input/movement/activation middle is an ordered
// sequence of named host segments (FIN must expand them in order).
pub trait TickHost {
    fn call(&mut self, name: &str, arg: i32);
    fn segment(&mut self, name: &str); // ordered seam segment of the canon middle
    fn frame_time(&self) -> f32;
    fn minus_one(&self) -> f32 { -1.0 } // canon MinusOne
    fn interval63c(&self) -> f32; // seam reset value for timer63c
    fn idle_time(&self) -> f32; // seam
    fn grenade_threshold(&self) -> f32; // seam
    fn grenade_delay(&self) -> f32; // seam
    fn clamp_min0(&self, v: f32) -> f32 { v.max(0.0) } // canon clamp call at the clamp entry
    fn input_flag(&self, name: &str) -> bool;
}
#[derive(Default)]
pub struct Tick {
    pub flag018: bool, pub flag019: bool,
    pub unk1b4: u32,
    pub unk5dd: bool, pub unk5e0: f32,
    pub unk148: f32, pub unk144: i32,
    pub unk1e8: f32, pub unk1f0: f32, pub unk63c: f32,
    pub unk6e9: bool, pub unk5e4: u32,
    pub sneaking: bool, pub moving: bool, pub unk141: bool,
    pub movement: u16, pub unk5cc: bool,
    pub unk5c8: f32, pub unk5c4: f32, pub unk5c0: f32,
    pub anim_group: u16, pub unk5a8: bool,
    pub ba64: bool, pub ba5b: bool, pub ba6c: f32,
    pub weapon_toggled: bool, pub unk920: f32, pub unk924: f32,
    pub can_throw: bool,
}
pub fn player_tick<H: TickHost>(h: &mut H, t: &mut Tick, elapsed: f32) {
    if t.flag018 {
        h.call("player_set_flag019", t.flag019 as i32);
        t.flag018 = false;
    }
    if t.unk1b4 != 0 { h.call("release1b4", t.unk1b4 as i32); t.unk1b4 = 0; }
    if t.unk5dd && !h.input_flag("g_a0f3") && !h.input_flag("g_a0f1") {
        t.unk5e0 -= elapsed;
        if t.unk5e0 < 0.0 { t.unk5e0 = 0.0; t.unk5dd = false; }
    }
    h.call("clear_global_ba2c", 0);
    h.segment("picked_ref_update");
    h.segment("input_and_anim_prep");
    if t.unk148 > 0.0 { t.unk148 -= h.frame_time(); } else { t.unk144 = 0; }
    h.segment("status_effects");
    h.segment("process_tick_and_physics");
    if t.unk1e8 > 0.0 { t.unk1e8 -= elapsed; } else { t.unk1e8 = h.minus_one(); }
    if t.unk1f0 > 0.0 { t.unk1f0 -= elapsed; } else { t.unk1f0 = h.minus_one(); }
    if t.unk63c <= 0.0 { h.call("periodic_c970", 0); t.unk63c = h.interval63c(); }
    else { t.unk63c -= elapsed; }
    if t.unk6e9 { t.unk6e9 = false; h.call("refresh_3280", 1); }
    if t.unk5e4 != 0 {
        h.call("deferred_ee000", t.unk5e4 as i32);
        t.unk5e4 = 0;
        return; // canon early return #1
    }
    h.segment("process_flags");
    if t.sneaking && t.moving {
        if h.input_flag("sneak_skill_lt3") && t.unk5cc {
            if t.unk5c8 > 1.0 { h.call("vf46c_2a", 0); t.unk5c8 = 0.0; }
            else { t.unk5c8 += elapsed; }
        }
    } else if t.unk141 && t.moving {
        if t.unk5c4 > 1.0 { t.unk5c4 = 0.0; } else { t.unk5c4 += elapsed; }
    } else if (t.movement & 0x200) != 0 && t.moving {
        if t.unk5c0 > 1.0 { t.unk5c0 = 0.0; } else { t.unk5c0 += elapsed; }
    }
    t.anim_group = t.movement & 0xcc00;
    h.segment("aim_update"); // may set the local flag in canon
    if h.input_flag("double_anim_block") {
        h.segment("double_anim_update_and_return");
        return; // canon early return #2
    }
    h.segment("ammo_regen");
    h.segment("attack_state_block"); // contains canon early return #3 (return at tail of block)
    if h.input_flag("attack_block_returned") { return; }
    h.segment("weapon_toggle_and_toggles");
    h.segment("sneak_toggle");
    h.segment("movement_integration"); // camera basis, axes, gamepad, planar move
    h.segment("action_block"); // reload / jump / pipboy chain, contains canon early return #4 path via activation block
    if h.input_flag("activation_block_ran") {
        h.segment("activation_resolution");
    }
    // idle / camera-drift tail (canon, after the ba64 branch point)
    if t.ba64 {
        h.segment("idle_camera_active");
    } else if !t.ba5b {
        if h.input_flag("idle_flag") { t.ba6c = 0.0; } else { t.ba6c += elapsed; }
        if !h.input_flag("idle_blocked") && t.ba6c > h.idle_time() && !h.input_flag("controls_10") {
            h.call("enter_idle", 0);
            t.ba64 = true;
            t.ba5b = true;
        }
    }
    h.segment("tail_updates"); // 0x00788130 call, anim sync, placement, cell-change block, face blend
    if t.weapon_toggled && t.unk920 < h.grenade_threshold() && t.unk924 <= 0.0 && t.can_throw {
        t.unk924 = h.grenade_delay();
    }
    if t.unk924 > 0.0 { t.unk924 = h.clamp_min0(t.unk924 - elapsed); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct M { log: Vec<String>, flags: std::collections::HashMap<String, bool> }
    impl TickHost for M {
        fn call(&mut self, n: &str, a: i32) { self.log.push(format!("{n}:{a}")); }
        fn segment(&mut self, n: &str) { self.log.push(format!("seg:{n}")); }
        fn frame_time(&self) -> f32 { 0.016 }
        fn interval63c(&self) -> f32 { 5.0 }
        fn idle_time(&self) -> f32 { 10.0 }
        fn grenade_threshold(&self) -> f32 { 1.0 }
        fn grenade_delay(&self) -> f32 { 2.0 }
        fn input_flag(&self, n: &str) -> bool { *self.flags.get(n).unwrap_or(&false) }
    }
    #[test]
    fn timer_clamp_and_clear() {
        let mut m = M::default();
        let mut t = Tick { unk5dd: true, unk5e0: 0.1, unk63c: 9.0, ..Default::default() };
        player_tick(&mut m, &mut t, 0.5);
        assert_eq!(t.unk5e0, 0.0);
        assert!(!t.unk5dd);
    }
    #[test]
    fn early_return_skips_sneak_timers() {
        let mut m = M::default();
        let mut t = Tick { unk5e4: 7, sneaking: true, moving: true, unk5cc: true, unk5c8: 0.5, ..Default::default() };
        player_tick(&mut m, &mut t, 0.5);
        assert_eq!(t.unk5e4, 0);
        assert_eq!(t.unk5c8, 0.5); // untouched: returned before sneak block
        assert!(m.log.iter().any(|x| x == "deferred_ee000:7"));
    }
    #[test]
    fn idle_entry() {
        let mut m = M::default();
        let mut t = Tick { ba6c: 9.9, unk63c: 9.0, ..Default::default() };
        player_tick(&mut m, &mut t, 0.5);
        assert!(t.ba64 && t.ba5b);
    }
    #[test]
    fn grenade_delay_set_and_decay() {
        let mut m = M::default();
        let mut t = Tick { weapon_toggled: true, unk920: 0.5, unk924: 0.0, can_throw: true, unk63c: 9.0, ..Default::default() };
        player_tick(&mut m, &mut t, 0.25);
        assert_eq!(t.unk924, 1.75); // set to 2.0 then decayed by elapsed in same tick (canon order)
    }
}
