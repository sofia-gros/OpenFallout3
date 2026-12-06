//! 0x006fbf80 (place an actor at a placement, e.g. furniture / marker entry).

#[derive(Clone, Default)]
pub struct Placement {
    pub heading: f32,
    pub mode: u32,
    pub position: [f32; 3],
}

#[derive(Clone, Default)]
pub struct PlaceState {
    pub is_player: bool,
    pub was_enabled: bool,
    pub has_anim: bool,
    pub check_764ea0: bool,
    pub weapon_add30: bool,
    pub weapon_add40: bool,
    pub weapon_offset: [f32; 3],
    pub weapon_4ae130: u32,
    pub accept: bool,
    pub related: Option<u32>,
}

pub trait PlaceSeam {
    fn set_player_flags(&mut self, active: bool, enabled: bool);
    fn set_angle(&mut self, heading: f32);
    fn rotate_offset(&mut self, heading: f32, offset: [f32; 3]) -> [f32; 3];
    fn proc_set_state(&mut self, v: i32);
    fn ref_4e6ea0(&mut self, token: i32, v: i32);
    fn set_position(&mut self, pos: [f32; 3]);
    fn anim_4e6580(&mut self);
    fn anim_45db50(&mut self, channel: i32, v: f32);
    fn player_anim_45db50(&mut self, channel: i32, v: f32);
    fn call_765400(&mut self, v: u32);
    fn proc_update(&mut self, state: i32, reference: u32, token: i32);
    fn proc_accept(&mut self) -> bool;
    fn related_set_state(&mut self, related: u32, a: i32, b: i32);
}

/// 0x006fbf80
pub fn place_actor(
    reference: u32,
    placement: &Placement,
    token: i32,
    mode: bool,
    st: &PlaceState,
    fx: &mut dyn PlaceSeam,
) -> bool {
    if st.is_player {
        fx.set_player_flags(true, true);
    }
    if !st.has_anim || !st.check_764ea0 {
        return false;
    }
    if !st.weapon_add30 && !st.weapon_add40 {
        return false;
    }
    fx.set_angle(placement.heading);
    let offset = fx.rotate_offset(placement.heading, st.weapon_offset);
    fx.proc_set_state(2);
    fx.ref_4e6ea0(token, 1);
    fx.set_position([
        placement.position[0] + offset[0],
        placement.position[1] + offset[1],
        placement.position[2] + offset[2],
    ]);
    fx.anim_4e6580();
    fx.anim_45db50(20, 0.0);
    if st.is_player {
        fx.player_anim_45db50(20, 0.0);
    }
    fx.call_765400(st.weapon_4ae130);
    if mode {
        fx.proc_update(6, reference, token);
        fx.proc_set_state(1);
    } else {
        fx.proc_update(1, reference, token);
    }
    let mut succeeded = false;
    if fx.proc_accept() {
        succeeded = true;
        if mode {
            if let Some(related) = st.related {
                fx.related_set_state(related, 1, 0);
            }
            fx.proc_update(9, reference, token);
        } else {
            fx.proc_update(4, reference, token);
        }
    } else {
        fx.proc_update(0, 0, 127);
    }
    if st.is_player && !st.was_enabled {
        fx.set_player_flags(false, false);
    }
    succeeded
}

/// Recording seam used by the trace tests.
#[derive(Default)]
pub struct PlaceFx {
    pub accept: bool,
    pub log: Vec<String>,
}

impl PlaceSeam for PlaceFx {
    fn set_player_flags(&mut self, active: bool, enabled: bool) { self.log.push(format!("playerflags:{active}:{enabled}")); }
    fn set_angle(&mut self, heading: f32) { self.log.push(format!("setangle:{heading}")); }
    fn rotate_offset(&mut self, _heading: f32, offset: [f32; 3]) -> [f32; 3] { offset }
    fn proc_set_state(&mut self, v: i32) { self.log.push(format!("procstate:{v}")); }
    fn ref_4e6ea0(&mut self, token: i32, v: i32) { self.log.push(format!("ref4e6ea0:{token}:{v}")); }
    fn set_position(&mut self, pos: [f32; 3]) { self.log.push(format!("setpos:{},{},{}", pos[0] as i32, pos[1] as i32, pos[2] as i32)); }
    fn anim_4e6580(&mut self) { self.log.push("anim4e6580".into()); }
    fn anim_45db50(&mut self, channel: i32, v: f32) { self.log.push(format!("anim45db50:{channel}:{v}")); }
    fn player_anim_45db50(&mut self, channel: i32, v: f32) { self.log.push(format!("playeranim45db50:{channel}:{v}")); }
    fn call_765400(&mut self, v: u32) { self.log.push(format!("call765400:{v}")); }
    fn proc_update(&mut self, state: i32, reference: u32, token: i32) { self.log.push(format!("update:{state}:{reference}:{token}")); }
    fn proc_accept(&mut self) -> bool { self.accept }
    fn related_set_state(&mut self, related: u32, a: i32, b: i32) { self.log.push(format!("related:{related}:{a}:{b}")); }
}
