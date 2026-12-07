//! Module m09: act start (007e5680).
use super::Pt;

#[derive(Default)]
pub struct A5680 {
    pub phase: i32, pub previous_phase: i32, pub active: i32,
    pub m74: f32, pub m98: f32, pub m88: f32, pub m80: f32, pub m84: f32,
    pub mdc: bool, pub m9c: f32, pub me2: bool, pub mde: bool, pub m7c: i32,
    pub m1c: Pt, pub ma0: Pt,
    pub m40: Pt, pub mb0: f32, pub m94: f32, pub me0: bool, pub me1: bool,
    pub m34: Pt, pub m4c: Pt, pub mac: f32, pub mdf: bool,
    pub m14: f32, pub m18: f32, pub mc4: f32, pub mc0: bool, pub mc1: bool,
}
pub struct A5680In {
    pub a1: f32, pub a2: f32,
    pub wp_count: u32, pub wp_flag40: bool, pub last_kind: u32, pub last_f4: bool,
    pub override_m74: f32, pub override_m68: f32,
    pub c_mac_flag: f32, pub c_mac_kind3: f32, pub c_m18: f32, pub c_len_mul: f64,
    pub proc_pos: Pt, pub proc_flag_f8: bool, pub wp_length: f32, pub zero_vec: Pt,
    pub movement_pos: Option<Pt>, pub heading_ok: bool, pub proc_heading: f32,
    pub dir_angle: f32, pub tail_result: i32,
}

// ---- v007e5680: start-of-act update. phase=1, previousPhase 0->3; active
// outside {2,4} resets m74/active/m98. Field resets in canon order. With
// fewer than 2 waypoints: tail seam, me0=false, m34=m4c=process pos,
// phase=result=5. mac: flag40 seam constant, else max(override m74^2, 0.1)
// or the kind-3 seam constant for a kind-3 last waypoint. m14/m18 from
// override m68 (m18=r, m14=r*0.5 after first setting m14=10, m18=seam).
// saved me0 is captured before the 007e4690 seam call. When the near-path
// condition holds, mc0=mc1=true and mc4=count. When the 007e4ac0 seam
// fails, heading picks process heading when len*c_len_mul <= |t.z| else
// the direction angle; when !saved: a1==0 -> heading seam call, else
// SetHeading seam. phase=2; a2>0 -> tail-vtable seam result else 0.
pub fn v007e5680(st: &mut A5680, input: &A5680In, log: &mut Vec<String>) -> i32 {
    st.phase = 1;
    if st.previous_phase == 0 { st.previous_phase = 3; }
    match st.active { 2 | 4 => {}, _ => { st.m74 = 0.0; st.active = 1; st.m98 = 0.0; } }
    st.m1c = input.zero_vec;
    st.m88 = 0.0; st.m80 = 0.0; st.m84 = 0.0;
    st.mdc = false; st.m9c = 0.0; st.me2 = false; st.mde = false; st.m7c = 0;
    st.ma0 = input.zero_vec;
    st.m40 = input.proc_pos;
    st.mb0 = 0.0;
    st.m94 = -1.0;
    if input.wp_count < 2 {
        log.push("tail_reset".into());
        st.me0 = false;
        st.m34 = input.proc_pos;
        st.m4c = input.proc_pos;
        let result = 5;
        st.phase = result;
        return result;
    }
    if input.wp_flag40 {
        st.mac = input.c_mac_flag;
    } else {
        let s = input.override_m74 * input.override_m74;
        st.mac = if (s as f64) > 0.1 { s } else { 0.1 };
        if input.last_kind == 3 { st.mac = input.c_mac_kind3; }
    }
    if input.last_f4 { st.mdf = true; }
    st.m14 = 10.0;
    st.m18 = input.c_m18;
    let r = input.override_m68;
    st.m18 = r;
    st.m14 = r * 0.5;
    let saved2 = st.me0;
    log.push("spline_update".into());
    st.mc4 = 0.0;
    st.mc0 = false;
    st.mc1 = false;
    if !input.proc_flag_f8 && input.wp_length < st.m18 && input.movement_pos.is_none() {
        st.mc0 = true;
        st.mc1 = true;
        st.mc4 = input.wp_count as f32;
    }
    if !input.heading_ok {
        let mut t = match input.movement_pos { Some(p) if !st.me1 => p, _ => st.m34 };
        t = t.sub(input.proc_pos);
        let len = t.len();
        let h = if (len as f64) * input.c_len_mul <= (t.z as f64).abs() {
            input.proc_heading
        } else { input.dir_angle };
        if !saved2 {
            if input.a_zero() { log.push(format!("heading_call:{h}")); }
            else { log.push(format!("set_heading:{h}")); }
        }
    }
    st.phase = 2;
    if input.a2_positive() { return input.tail_result; }
    0
}

// Helper accessors kept tiny: the canon takes (a1, a2) as arguments; they
// are carried on the input struct via these fields' encoding below.
impl A5680In {
    fn a_zero(&self) -> bool { self.a1 == 0.0 }
    fn a2_positive(&self) -> bool { self.a2 > 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> A5680In {
        A5680In { wp_count: 3, wp_flag40: false, last_kind: 0, last_f4: false,
                  override_m74: 0.2, override_m68: 4.0, c_mac_flag: 9.0, c_mac_kind3: 8.0,
                  c_m18: 7.0, c_len_mul: 1.0, proc_pos: Pt::default(), proc_flag_f8: true,
                  wp_length: 100.0, movement_pos: None, heading_ok: true, proc_heading: 0.0,
                  dir_angle: 0.0, tail_result: 3, a1: 1.0, a2: 0.0, zero_vec: Pt::default() }
    }
    #[test]
    fn t_e5680_short() {
        let mut st = A5680::default();
        let mut inp = input(); inp.wp_count = 1;
        let mut log = Vec::new();
        assert_eq!(v007e5680(&mut st, &inp, &mut log), 5);
        assert_eq!(st.phase, 5);
    }
    #[test]
    fn t_e5680_mac() {
        let mut st = A5680::default();
        let mut log = Vec::new();
        v007e5680(&mut st, &input(), &mut log);
        assert_eq!(st.mac, 0.1); // 0.2^2 = 0.04 -> floored to 0.1
        assert_eq!(st.m14, 2.0); // m68 4.0 * 0.5
        assert_eq!(st.m18, 4.0);
    }
}
