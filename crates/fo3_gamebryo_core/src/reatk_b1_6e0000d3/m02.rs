//! 0x006e8340 (owner reset sequence).

#[derive(Clone, Default)]
pub struct ResetState {
    pub saved_byte: u8,
    pub flags244: u32,
    pub has_cell: bool,
    /// (has_data, has_parent) for the node fetched with `true`.
    pub node_true: Option<(bool, bool)>,
    /// (has_data, has_parent) for the node fetched with `false`.
    pub node_false: Option<(bool, bool)>,
}

pub trait ResetSeam {
    fn set_byte04(&mut self, v: u8);
    fn timer_1000(&mut self);
    fn call_78c030(&mut self, v: i32);
    fn call_6c0d10(&mut self, v: i32);
    fn cell_remove(&mut self);
    fn detach(&mut self, first: bool);
    fn call_437420(&mut self);
    fn set_unk24(&mut self, v: i32);
    fn set_unk28(&mut self, v: i32);
    fn call_5e8d50(&mut self);
    fn call_6e39c0(&mut self);
    fn call_aaae80(&mut self);
    fn v1cc(&mut self);
    fn call_6d01d0(&mut self);
    fn call_78cf20(&mut self);
    fn call_43bbe0(&mut self);
    fn call_ae6aa0(&mut self);
    fn call_61cfd0(&mut self, v: i32);
    fn call_4391f0(&mut self);
    fn call_619c40(&mut self);
    fn set_state_unk02(&mut self, v: u8);
    fn set_state_unk05(&mut self, v: u8);
    fn set_state_unk04(&mut self, v: u8);
}

/// 0x006e8340
pub fn reset_owner(reset: bool, st: &mut ResetState, fx: &mut dyn ResetSeam) {
    let saved = st.saved_byte;
    fx.set_byte04(0);
    fx.timer_1000();
    let was_clear = st.flags244 & 1 == 0;
    st.flags244 |= 1;
    fx.call_78c030(-1);
    fx.call_6c0d10(0);
    if st.has_cell {
        fx.cell_remove();
    }
    // The two node fetches (with true, then false) read the player's node
    // handles; each detaches only when node, its data and its parent exist.
    for (first, node) in [(true, st.node_true), (false, st.node_false)] {
        if let Some((has_data, has_parent)) = node {
            if has_data && has_parent {
                fx.detach(first);
            }
        }
    }
    fx.call_437420();
    fx.set_unk24(0x7fff_ffff);
    fx.set_unk28(0x7fff_ffff);
    fx.call_5e8d50();
    fx.call_6e39c0();
    fx.call_aaae80();
    fx.v1cc();
    fx.call_6d01d0();
    fx.call_78cf20();
    fx.call_43bbe0();
    fx.call_ae6aa0();
    fx.call_61cfd0(0);
    fx.call_4391f0();
    if reset {
        fx.call_619c40();
    }
    if !was_clear {
        st.flags244 |= 1;
    } else {
        st.flags244 &= !1;
    }
    fx.set_state_unk02(0);
    fx.set_state_unk05(0);
    fx.set_state_unk04(saved);
}

/// Recording seam used by the trace tests.
#[derive(Default)]
pub struct ResetFx {
    pub log: Vec<String>,
}

impl ResetFx {
    fn rec(&mut self, s: String) { self.log.push(s); }
}

impl ResetSeam for ResetFx {
    fn set_byte04(&mut self, v: u8) { self.rec(format!("setbyte04:{v}")); }
    fn timer_1000(&mut self) { self.rec("timer1000".into()); }
    fn call_78c030(&mut self, v: i32) { self.rec(format!("call78c030:{v}")); }
    fn call_6c0d10(&mut self, v: i32) { self.rec(format!("call6c0d10:{v}")); }
    fn cell_remove(&mut self) { self.rec("cellremove".into()); }
    fn detach(&mut self, first: bool) { self.rec(format!("detach:{first}")); }
    fn call_437420(&mut self) { self.rec("call437420".into()); }
    fn set_unk24(&mut self, v: i32) { self.rec(format!("setunk24:{v}")); }
    fn set_unk28(&mut self, v: i32) { self.rec(format!("setunk28:{v}")); }
    fn call_5e8d50(&mut self) { self.rec("call5e8d50".into()); }
    fn call_6e39c0(&mut self) { self.rec("call6e39c0".into()); }
    fn call_aaae80(&mut self) { self.rec("callaaae80".into()); }
    fn v1cc(&mut self) { self.rec("v1cc".into()); }
    fn call_6d01d0(&mut self) { self.rec("call6d01d0".into()); }
    fn call_78cf20(&mut self) { self.rec("call78cf20".into()); }
    fn call_43bbe0(&mut self) { self.rec("call43bbe0".into()); }
    fn call_ae6aa0(&mut self) { self.rec("callae6aa0".into()); }
    fn call_61cfd0(&mut self, v: i32) { self.rec(format!("call61cfd0:{v}")); }
    fn call_4391f0(&mut self) { self.rec("call4391f0".into()); }
    fn call_619c40(&mut self) { self.rec("call619c40".into()); }
    fn set_state_unk02(&mut self, v: u8) { self.rec(format!("setstateunk02:{v}")); }
    fn set_state_unk05(&mut self, v: u8) { self.rec(format!("setstateunk05:{v}")); }
    fn set_state_unk04(&mut self, v: u8) { self.rec(format!("setstateunk04:{v}")); }
}
