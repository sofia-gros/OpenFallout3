//! 0x006fb820 (animation start on an actor) and 0x006f5830 (gate predicate).

#[derive(Clone, Default)]
pub struct ProcInfo {
    pub kind: i32,
    /// Process inner object's index field, when the inner object exists.
    pub inner: Option<u32>,
}

#[derive(Clone, Default)]
pub struct AnimStartState {
    pub is_player: bool,
    pub has_anim_obj: bool,
    pub proc: Option<ProcInfo>,
    pub field_fc: u32,
    pub path_check: bool,
    pub path_source: String,
    pub base_key: u32,
    pub name: String,
    pub form_id: u32,
}

pub trait AnimStartFx {
    fn v74(&mut self) -> Option<u32>;
    fn check_724400(&mut self) -> bool;
    fn mgr_6f3680(&mut self, this_id: u32);
    fn call_4e8150_null(&mut self);
    fn v108(&mut self, a: i32, b: i32);
    fn check_6f7110(&mut self) -> bool;
    fn group_table(&mut self, idx: u32) -> i32;
    fn make_base(&mut self) -> u32;
    fn anim_for_group(&mut self, group: i32) -> u32;
    fn actor_base(&mut self) -> u32;
    fn v8b(&mut self, a: i32) -> bool;
    fn ctx_v03(&mut self, ctx: u32) -> u32;
    fn base_init(&mut self, base: u32, anim: u32, ctxv: u32, this_id: u32, flag: bool) -> bool;
    fn error_log(&mut self, name: &str, form_id: u32);
    fn base_464600(&mut self, base: u32, key: u32, path: &str);
}

/// 0x006fb820
pub fn start_animation(this_id: u32, st: &AnimStartState, fx: &mut dyn AnimStartFx) {
    if !st.is_player && fx.v74().is_some() {
        if fx.check_724400() {
            fx.mgr_6f3680(this_id);
        } else {
            fx.call_4e8150_null();
            if st.has_anim_obj {
                fx.v108(0, 0);
                fx.v108(1, 0);
                fx.v108(2, 0);
            }
            let mut group: i32 = 0;
            if let Some(proc) = &st.proc {
                match proc.kind {
                    0 | 1 => {
                        if let Some(t) = proc.inner {
                            group = fx.group_table(t);
                        } else if fx.check_6f7110() {
                            group = 1;
                        }
                    }
                    _ => {}
                }
            }
            let base = fx.make_base();
            let animation = fx.anim_for_group(group);
            let list = fx.actor_base();
            let _ = list;
            let c = fx.v74().unwrap_or(0);
            let mode = fx.v8b(0);
            let ctx_value = fx.ctx_v03(c);
            if !fx.base_init(base, animation, ctx_value, this_id, !mode) {
                fx.error_log(&st.name, st.form_id);
            }
            if st.field_fc != 2 && st.path_check {
                // Bounded copy into a 260-byte buffer, then truncate at the last '\\' (92).
                let mut path: String = st.path_source.chars().take(259).collect();
                if let Some(pos) = path.rfind('\\') {
                    path.truncate(pos);
                    // The key is the actor-base sub-object's value (seam-supplied in the state).
                    fx.base_464600(base, st.base_key, &path);
                }
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct GateState {
    pub vf22c_1: bool,
    pub vf4a4: bool,
    pub flags: u32,
    pub proc_vf3e0: Option<i32>,
    /// The related object's field at 0x116, when that object exists.
    pub vf1e4: Option<u8>,
}

/// 0x006f5830
pub fn gate_6f5830(st: &GateState) -> bool {
    if st.vf22c_1 {
        return false;
    }
    if st.vf4a4 {
        return false;
    }
    let flag = (!(st.flags >> 26)) as u8;
    if flag & 1 == 0 {
        return false;
    }
    if let Some(v) = st.proc_vf3e0 {
        if v == 9 {
            return false;
        }
    }
    if let Some(v) = st.vf1e4 {
        if v != 0xFF {
            return false;
        }
    }
    true
}

/// Recording seam used by the trace tests.
#[derive(Default)]
pub struct AnimFx {
    pub ctx: Option<u32>,
    pub fast: bool,
    pub table: Vec<i32>,
    pub mode: bool,
    pub init_ok: bool,
    pub fallback: bool,
    pub log: Vec<String>,
}

impl AnimStartFx for AnimFx {
    fn v74(&mut self) -> Option<u32> { self.log.push("v74".into()); self.ctx }
    fn check_724400(&mut self) -> bool { self.log.push("check724400".into()); self.fast }
    fn mgr_6f3680(&mut self, this_id: u32) { self.log.push(format!("mgr6f3680:{this_id}")); }
    fn call_4e8150_null(&mut self) { self.log.push("call4e8150null".into()); }
    fn v108(&mut self, a: i32, b: i32) { self.log.push(format!("v108:{a}:{b}")); }
    fn check_6f7110(&mut self) -> bool { self.fallback }
    fn group_table(&mut self, idx: u32) -> i32 { self.table.get(idx as usize).copied().unwrap_or(0) }
    fn make_base(&mut self) -> u32 { self.log.push("makebase".into()); 100 }
    fn anim_for_group(&mut self, group: i32) -> u32 { self.log.push(format!("animforgroup:{group}")); 200 }
    fn actor_base(&mut self) -> u32 { self.log.push("actorbase".into()); 300 }
    fn v8b(&mut self, a: i32) -> bool { self.log.push(format!("v8b:{a}")); self.mode }
    fn ctx_v03(&mut self, _ctx: u32) -> u32 { 400 }
    fn base_init(&mut self, _base: u32, _anim: u32, _ctxv: u32, _this_id: u32, flag: bool) -> bool {
        self.log.push(format!("baseinit:!mode={flag}"));
        self.init_ok
    }
    fn error_log(&mut self, name: &str, form_id: u32) { self.log.push(format!("errorlog:{name}:{form_id}")); }
    fn base_464600(&mut self, _base: u32, key: u32, path: &str) { self.log.push(format!("base464600:{key}:{path}")); }
}
