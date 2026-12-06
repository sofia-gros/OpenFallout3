//! Agent/conversion registration functions. Callee identities are canon VA ids (u32).
//! The registry sink is a seam trait: canon calls the dispatcher register method
//! (two channels exist in canon: the B30 channel and the C10/CB0 channels, kept distinct).
pub type FnId = u32;
pub const NOOP_DESTROY: FnId = 0x00a3_ab70;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conversion { pub convert: FnId, pub create: FnId, pub copy: FnId, pub destroy: FnId, pub enabled: bool, pub supported: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AgentEntry { pub create: FnId, pub penetrations: FnId, pub closest: FnId, pub linear_cast: FnId, pub flipped: bool, pub predictive: bool }
pub trait Registry {
    fn register_b30(&mut self, e: &Conversion, a: i32, b: i32);
    fn register_agent_b30(&mut self, e: &AgentEntry, a: i32, b: i32);
    fn register_agent_c10(&mut self, e: &AgentEntry, a: i32, b: i32);
    fn register_agent_cb0(&mut self, e: &AgentEntry, a: i32, b: i32);
}
/// Seam: the canon first-phase filler that populates an entry before the first register call.
pub trait EntryFiller { fn fill_first(&mut self, e: &mut AgentEntry); }
fn conv(convert: FnId, create: FnId, copy: FnId, destroy: FnId, en: bool, sup: bool) -> Conversion { Conversion { convert, create, copy, destroy, enabled: en, supported: sup } }
/// ledger-G029:215 block: (1,23) enabled/supported, then (23,1) disabled/supported.
pub fn f_009c00e0<R: Registry>(r: &mut R) {
    let mut e = conv(0x009c_0090, 0x009c_0170, 0x009c_01b0, 0x009c_1960, true, true);
    r.register_b30(&e, 1, 23);
    e = conv(0x009c_0050, 0x009b_fd60, 0x009b_f990, NOOP_DESTROY, false, true);
    r.register_b30(&e, 23, 1);
}
/// (4,20) en=true sup=false, then (20,4) both false.
pub fn f_009c18d0<R: Registry>(r: &mut R) {
    let mut e = conv(0x009c_09c0, 0x009c_1aa0, 0x009c_1f90, 0x009c_1960, true, false);
    r.register_b30(&e, 4, 20);
    e = conv(0x009c_0910, 0x009c_0d40, 0x009c_14a0, NOOP_DESTROY, false, false);
    r.register_b30(&e, 20, 4);
}
/// (5,2) en=true sup=false, then (2,5) both false.
pub fn f_009c6bf0<R: Registry>(r: &mut R) {
    let mut e = conv(0x009c_5bb0, 0x009c_6cc0, 0x009c_6d40, 0x009c_1960, true, false);
    r.register_b30(&e, 5, 2);
    e = conv(0x009c_5bf0, 0x009c_5c30, 0x009c_6780, NOOP_DESTROY, false, false);
    r.register_b30(&e, 2, 5);
}
/// (-1,8) en/sup true, then (8,-1) en=false sup=true.
pub fn f_009d1fd0<R: Registry>(r: &mut R) {
    let mut e = conv(0x009d_1f80, 0x009b_e600, 0x009b_e640, 0x009b_e680, true, true);
    r.register_b30(&e, -1, 8);
    e = conv(0x009d_1f40, 0x009d_1aa0, 0x009d_1620, 0x009d_1840, false, true);
    r.register_b30(&e, 8, -1);
}
/// (-1,20) en/sup true, then (20,-1) en=false sup=true.
pub fn f_009d2e40<R: Registry>(r: &mut R) {
    let mut e = conv(0x009d_2df0, 0x009d_2ed0, 0x009d_2f10, 0x009d_2f50, true, true);
    r.register_b30(&e, -1, 20);
    e = conv(0x009d_2db0, 0x009d_29b0, 0x009d_23c0, 0x009d_26b0, false, true);
    r.register_b30(&e, 20, -1);
}
/// (-1,26) en/sup true, then (26,-1) en=false sup=true.
pub fn f_009d40d0<R: Registry>(r: &mut R) {
    let mut e = conv(0x009d_4080, 0x009d_4160, 0x009d_41a0, 0x009d_41e0, true, true);
    r.register_b30(&e, -1, 26);
    e = conv(0x009d_35d0, 0x009d_3f20, 0x009d_3c40, 0x009d_3950, false, true);
    r.register_b30(&e, 26, -1);
}
fn second_entry_2a70() -> AgentEntry { AgentEntry { create: 0x009c_2a70, penetrations: 0x009c_3cc0, closest: 0x009c_3590, linear_cast: NOOP_DESTROY, flipped: false, predictive: false } }
/// 009c4060: flags zeroed, first filler (seam), register B30 (4,6); flags re-zeroed,
/// canon second filler (2a70/3cc0/3590/noop), register B30 (6,4).
pub fn f_009c4060<R: Registry, F: EntryFiller>(r: &mut R, filler: &mut F) {
    let mut e = AgentEntry { create: 0, penetrations: 0, closest: 0, linear_cast: 0, flipped: false, predictive: false };
    filler.fill_first(&mut e); r.register_agent_b30(&e, 4, 6);
    let mut e2 = second_entry_2a70(); e2.flipped = false; e2.predictive = false;
    r.register_agent_b30(&e2, 6, 4);
}
/// 009c40c0: same trace as 009c4060 but on the C10 channel.
pub fn f_009c40c0<R: Registry, F: EntryFiller>(r: &mut R, filler: &mut F) {
    let mut e = AgentEntry { create: 0, penetrations: 0, closest: 0, linear_cast: 0, flipped: false, predictive: false };
    filler.fill_first(&mut e); r.register_agent_c10(&e, 4, 6);
    let e2 = second_entry_2a70(); r.register_agent_c10(&e2, 6, 4);
}
fn second_entry_6ee0() -> AgentEntry { AgentEntry { create: 0x009c_6ee0, penetrations: 0x009c_7130, closest: 0x009c_7730, linear_cast: NOOP_DESTROY, flipped: false, predictive: false } }
/// 009c7a40: B30 channel, pairs (4,2)/(2,4), second filler = 6ee0 set.
pub fn f_009c7a40<R: Registry, F: EntryFiller>(r: &mut R, filler: &mut F) {
    let mut e = AgentEntry { create: 0, penetrations: 0, closest: 0, linear_cast: 0, flipped: false, predictive: false };
    filler.fill_first(&mut e); r.register_agent_b30(&e, 4, 2);
    r.register_agent_b30(&second_entry_6ee0(), 2, 4);
}
/// 009c7aa0: C10 channel, pairs (4,2)/(2,4), second filler = 6ee0 set.
pub fn f_009c7aa0<R: Registry, F: EntryFiller>(r: &mut R, filler: &mut F) {
    let mut e = AgentEntry { create: 0, penetrations: 0, closest: 0, linear_cast: 0, flipped: false, predictive: false };
    filler.fill_first(&mut e); r.register_agent_c10(&e, 4, 2);
    r.register_agent_c10(&second_entry_6ee0(), 2, 4);
}
/// 009c9010: direct ids; (6,2) flipped=true, then (2,6) flipped=false; predictive=false both.
pub fn f_009c9010<R: Registry>(r: &mut R) {
    let mut e = AgentEntry { create: 0x009c_80a0, penetrations: 0x009c_90e0, closest: 0x009c_9600, linear_cast: 0x009c_1960, flipped: true, predictive: false };
    r.register_agent_b30(&e, 6, 2);
    e = AgentEntry { create: 0x009c_8030, penetrations: 0x009c_80e0, closest: 0x009c_8b90, linear_cast: NOOP_DESTROY, flipped: false, predictive: false };
    r.register_agent_b30(&e, 2, 6);
}
/// 009cdc20: (-1,28) flipped+predictive true, then (28,-1) flipped=false predictive=true.
pub fn f_009cdc20<R: Registry>(r: &mut R) {
    let mut e = AgentEntry { create: 0x009c_db30, penetrations: 0x009c_de30, closest: 0x009c_de70, linear_cast: 0x009c_deb0, flipped: true, predictive: true };
    r.register_agent_b30(&e, -1, 28);
    e = AgentEntry { create: 0x009c_d4e0, penetrations: 0x009c_da40, closest: 0x009c_d950, linear_cast: 0x009c_d860, flipped: false, predictive: true };
    r.register_agent_b30(&e, 28, -1);
}
/// Funcs pair for the 9fd0/caf70 registrars: two zeroed bytes, seam-filled, then registered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FuncsPair { pub b1: u8, pub b2: u8 }
pub trait FuncsFiller { fn fill(&mut self, f: &mut FuncsPair); }
/// 009c9fd0: register on C10 channel with (2,2).
pub fn f_009c9fd0<R: Registry, F: FuncsFiller>(r: &mut R, filler: &mut F, sink: &mut dyn FnMut(&FuncsPair, i32, i32)) {
    let mut f = FuncsPair { b1: 0, b2: 0 }; filler.fill(&mut f); sink(&f, 2, 2); let _ = r;
}
/// 009caf70: register on B30 channel with (5,5).
pub fn f_009caf70<F: FuncsFiller>(filler: &mut F, sink: &mut dyn FnMut(&FuncsPair, i32, i32)) {
    let mut f = FuncsPair { b1: 0, b2: 0 }; filler.fill(&mut f); sink(&f, 5, 5);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)] struct Rec { convs: Vec<(Conversion, i32, i32)>, agents: Vec<(AgentEntry, i32, i32, u8)> }
    impl Registry for Rec {
        fn register_b30(&mut self, e: &Conversion, a: i32, b: i32) { self.convs.push((*e, a, b)); }
        fn register_agent_b30(&mut self, e: &AgentEntry, a: i32, b: i32) { self.agents.push((*e, a, b, 0)); }
        fn register_agent_c10(&mut self, e: &AgentEntry, a: i32, b: i32) { self.agents.push((*e, a, b, 1)); }
        fn register_agent_cb0(&mut self, e: &AgentEntry, a: i32, b: i32) { self.agents.push((*e, a, b, 2)); }
    }
    struct NoFill; impl EntryFiller for NoFill { fn fill_first(&mut self, _e: &mut AgentEntry) {} }
    #[test] fn conv_pairs() {
        let mut r = Rec::default(); f_009c00e0(&mut r);
        assert_eq!(r.convs.len(), 2); assert_eq!((r.convs[0].1, r.convs[0].2), (1, 23)); assert_eq!((r.convs[1].1, r.convs[1].2), (23, 1));
        assert!(r.convs[0].0.enabled && r.convs[0].0.supported); assert!(!r.convs[1].0.enabled && r.convs[1].0.supported);
        let mut r = Rec::default(); f_009d1fd0(&mut r); assert_eq!((r.convs[0].1, r.convs[0].2), (-1, 8)); assert_eq!((r.convs[1].1, r.convs[1].2), (8, -1));
        let mut r = Rec::default(); f_009c6bf0(&mut r); assert_eq!((r.convs[0].1, r.convs[0].2), (5, 2)); assert!(!r.convs[0].0.supported);
    }
    #[test] fn agent_pairs() {
        let mut r = Rec::default(); f_009c9010(&mut r);
        assert_eq!((r.agents[0].1, r.agents[0].2), (6, 2)); assert!(r.agents[0].0.flipped); assert_eq!((r.agents[1].1, r.agents[1].2), (2, 6)); assert!(!r.agents[1].0.flipped);
        let mut r = Rec::default(); f_009cdc20(&mut r); assert!(r.agents[0].0.predictive && r.agents[1].0.predictive); assert_eq!((r.agents[0].1, r.agents[0].2), (-1, 28));
        let mut r = Rec::default(); f_009c4060(&mut r, &mut NoFill); assert_eq!((r.agents[1].1, r.agents[1].2), (6, 4)); assert_eq!(r.agents[1].0.create, 0x009c_2a70);
    }
}
/// 009ca4c0: AgentFuncs ctor zeroes flipped/predictive/unk32 and fields unk18..unk28,
/// filler seam populates the rest, register on CB0 channel with (5,5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AgentFuncsBig { pub create: FnId, pub words: [i32; 5], pub tail: FnId, pub flipped: bool, pub predictive: bool, pub unk32: bool }
pub trait BigFuncsFiller { fn fill(&mut self, f: &mut AgentFuncsBig); }
pub fn f_009ca4c0<R: Registry, F: BigFuncsFiller>(r: &mut R, filler: &mut F) {
    let mut f = AgentFuncsBig { create: 0, words: [0, 0, 0, 0, 0], tail: 0, flipped: false, predictive: false, unk32: false };
    filler.fill(&mut f);
    let e = AgentEntry { create: f.create, penetrations: 0, closest: 0, linear_cast: f.tail, flipped: f.flipped, predictive: f.predictive };
    r.register_agent_cb0(&e, 5, 5);
}
