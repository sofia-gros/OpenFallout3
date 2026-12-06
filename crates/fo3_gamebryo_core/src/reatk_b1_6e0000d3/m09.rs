//! 0x006fd620 (guard / engagement decision chain).

#[derive(Clone, Default)]
pub struct GuardState {
    pub field08: u32,
    pub has_f8: bool,
    pub field_fc: u32,
}

pub trait GuardSeam {
    fn timer_617c50(&mut self) -> f32;
    fn proc_v138(&mut self) -> Option<u32>;
    fn b_7998f0(&mut self, b: u32) -> bool;
    fn v266(&mut self, target: Option<u32>);
    fn b_unkc0(&mut self, b: u32) -> Option<u32>;
    fn b_798820(&mut self, b: u32, e: u32) -> bool;
    fn v263(&mut self) -> Option<u32>;
    fn is_player(&mut self, e: u32) -> bool;
    fn player_field5dc_bit0(&mut self) -> bool;
    fn e_v139(&mut self, e: u32) -> bool;
    fn e_v186(&mut self, e: u32) -> bool;
    fn e_field08(&mut self, e: u32) -> u32;
    fn e_field_fc(&mut self, e: u32) -> u32;
    fn player_6f7640(&mut self, e: u32) -> i32;
    fn player_76b780(&mut self, e: u32);
    fn b_799540(&mut self, b: u32) -> bool;
    fn proc_v401(&mut self);
    fn proc_v394(&mut self, e: Option<u32>);
    fn check_7650b0(&mut self) -> bool;
    fn b_79b040(&mut self, b: u32);
    fn b_79b4f0(&mut self, b: u32);
}

/// 0x006fd620
pub fn run_guard(this_id: u32, st: &GuardState, fx: &mut dyn GuardSeam) {
    let _ = this_id;
    if fx.timer_617c50() > 0.0 {
        return;
    }
    if (st.field08 >> 21) as u8 & 1 != 0 {
        return;
    }
    if !st.has_f8 {
        return;
    }
    let mut b = match fx.proc_v138() {
        None => return,
        Some(b) => b,
    };
    if fx.b_7998f0(b) {
        fx.v266(None);
        return;
    }
    let mut e = fx.b_unkc0(b);
    if let Some(ev) = e {
        if !fx.b_798820(b, ev) {
            fx.v266(Some(ev));
            b = match fx.v263() {
                None => return,
                Some(b) => b,
            };
            e = fx.b_unkc0(b);
        }
    }
    if st.field_fc == 5 {
        return;
    }
    if let Some(ev) = e {
        if fx.is_player(ev) && fx.player_field5dc_bit0() {
            return;
        }
    }
    if let Some(ev) = e {
        let f08 = fx.e_field08(ev);
        if (fx.e_v139(ev) && !fx.e_v186(ev))
            || (f08 >> 11) as u8 & 1 != 0
            || (f08 >> 5) as u8 & 1 != 0
            || fx.e_field_fc(ev) == 3
        {
            fx.v266(Some(ev));
            return;
        }
    }
    if let Some(ev) = e {
        if fx.is_player(ev) && fx.player_6f7640(ev) > 0 {
            fx.player_76b780(ev);
        }
    }
    if fx.b_799540(b) {
        fx.proc_v401();
    } else {
        fx.proc_v394(e);
    }
    if !fx.check_7650b0() {
        fx.b_79b040(b);
    } else {
        fx.b_79b4f0(b);
    }
}

/// Recording seam used by the trace tests.
#[derive(Default)]
pub struct GuardFx {
    pub timer: f32,
    pub b: Option<u32>,
    pub b_busy: bool,
    pub b_flag: bool,
    pub global_ok: bool,
    pub log: Vec<String>,
}

impl GuardSeam for GuardFx {
    fn timer_617c50(&mut self) -> f32 { self.timer }
    fn proc_v138(&mut self) -> Option<u32> { self.b }
    fn b_7998f0(&mut self, _b: u32) -> bool { self.b_busy }
    fn v266(&mut self, target: Option<u32>) {
        self.log.push(match target { None => "v266:none".into(), Some(e) => format!("v266:{e}") });
    }
    fn b_unkc0(&mut self, _b: u32) -> Option<u32> { None }
    fn b_798820(&mut self, _b: u32, _e: u32) -> bool { true }
    fn v263(&mut self) -> Option<u32> { None }
    fn is_player(&mut self, _e: u32) -> bool { false }
    fn player_field5dc_bit0(&mut self) -> bool { false }
    fn e_v139(&mut self, _e: u32) -> bool { false }
    fn e_v186(&mut self, _e: u32) -> bool { false }
    fn e_field08(&mut self, _e: u32) -> u32 { 0 }
    fn e_field_fc(&mut self, _e: u32) -> u32 { 0 }
    fn player_6f7640(&mut self, _e: u32) -> i32 { 0 }
    fn player_76b780(&mut self, _e: u32) {}
    fn b_799540(&mut self, _b: u32) -> bool { self.b_flag }
    fn proc_v401(&mut self) { self.log.push("v401".into()); }
    fn proc_v394(&mut self, e: Option<u32>) {
        self.log.push(match e { None => "v394:none".into(), Some(v) => format!("v394:{v}") });
    }
    fn check_7650b0(&mut self) -> bool { self.global_ok }
    fn b_79b040(&mut self, _b: u32) { self.log.push("b79b040".into()); }
    fn b_79b4f0(&mut self, _b: u32) { self.log.push("b79b4f0".into()); }
}
