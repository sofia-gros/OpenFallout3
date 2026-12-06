// Dispatch / toggle family. Hex addresses in comments are evidence anchors.

pub struct Env338f0 {
    pub has_child: bool,
    pub calls: Vec<&'static str>,
}
// 004338f0: child present -> child refresh; else other refresh.
pub fn dispatch_338f0(env: &mut Env338f0) {
    if env.has_child {
        env.calls.push("child_refresh");
    } else {
        env.calls.push("other_refresh");
    }
}

pub struct Env33910 {
    pub global_flag: bool,
    pub has_mode: bool,
    pub calls: Vec<(&'static str, bool)>,
}
// 00433910: global toggled first; flag value = new global; mode else child receives it.
pub fn toggle_33910(env: &mut Env33910) {
    env.global_flag = !env.global_flag;
    let flag = env.global_flag;
    if env.has_mode {
        env.calls.push(("mode_set", flag));
    } else {
        env.calls.push(("child_set", flag));
    }
}

pub struct Host33950 {
    pub field60: u8,
    pub field34: i32,
    pub global_enable: bool,
    pub calls: Vec<u8>,
}
// 00433950: only on change; store, then if enabled and field34 == 0 forward to sub.
pub fn set_byte_33950(h: &mut Host33950, v: u8) {
    if h.field60 != v {
        h.field60 = v;
        if h.global_enable && h.field34 == 0 {
            h.calls.push(v);
        }
    }
}

// 00424780: target virtual slot result + data offset (i32 wrapping add).
pub fn sum_24780(slot_result: i32, offset: i32) -> i32 {
    slot_result.wrapping_add(offset)
}

pub struct Env21b0 {
    pub flags: u8,
    pub source_stage: Option<u8>,
    pub global_stage: Option<u8>,
    pub calls: Vec<&'static str>,
    pub notified: Vec<bool>,
}
// 004e21b0: stage chosen by flags bit0; result = stage byte == 0; notify only when stage exists.
pub fn stage_check_21b0(env: &mut Env21b0) -> bool {
    let stage = if env.flags & 1 != 0 {
        env.calls.push("source_stage");
        env.source_stage
    } else {
        env.global_stage
    };
    let mut result = false;
    if let Some(byte1e) = stage {
        result = byte1e == 0;
        env.notified.push(result);
    }
    result
}

pub struct Target375 {
    pub byte1d: u8,
    pub calls: Vec<String>,
}
pub struct Obj375 {
    pub flag24: u8,
    pub sub_target: Option<Target375>,
}
pub struct Env375 {
    pub manager_obj: Option<Obj375>,
    pub fallback: Option<Target375>,
}
impl Env375 {
    // Shared resolution: obj present and flag24 bit0 -> sub target; else fallback.
    pub fn resolve(&mut self) -> Option<&mut Target375> {
        let use_sub = match &self.manager_obj {
            Some(o) => o.flag24 & 1 != 0,
            None => false,
        };
        if use_sub {
            if let Some(o) = &mut self.manager_obj {
                if o.sub_target.is_some() {
                    return o.sub_target.as_mut();
                }
            }
        }
        self.fallback.as_mut()
    }
}
// 00437500: build path + ".hkx" and call target method; no-op without path or target.
pub fn load_named_37500(env: &mut Env375, path: Option<&str>) {
    let path = match path {
        Some(p) => p,
        None => return,
    };
    if let Some(t) = env.resolve() {
        let mut buf = String::from(path);
        buf.push_str(".hkx");
        t.calls.push(buf);
    }
}
pub struct Env375a0 {
    pub toggle: u8,
    pub second: u8,
    pub inner: Env375,
}
// 004375a0: b = (toggle == 0); toggle = b; target byte = !b; second = !b.
pub fn toggle_375a0(env: &mut Env375a0) {
    let b = env.toggle == 0;
    env.toggle = b as u8;
    if let Some(t) = env.inner.resolve() {
        t.byte1d = !b as u8;
    }
    env.second = !b as u8;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn t338f0() {
        let mut e = Env338f0 { has_child: true, calls: vec![] };
        dispatch_338f0(&mut e);
        assert_eq!(e.calls, ["child_refresh"]);
        let mut e = Env338f0 { has_child: false, calls: vec![] };
        dispatch_338f0(&mut e);
        assert_eq!(e.calls, ["other_refresh"]);
    }
    #[test]
    fn t33910() {
        let mut e = Env33910 { global_flag: false, has_mode: true, calls: vec![] };
        toggle_33910(&mut e);
        assert!(e.global_flag);
        assert_eq!(e.calls, [("mode_set", true)]);
        let mut e = Env33910 { global_flag: true, has_mode: false, calls: vec![] };
        toggle_33910(&mut e);
        assert!(!e.global_flag);
        assert_eq!(e.calls, [("child_set", false)]);
    }
    #[test]
    fn t33950() {
        let mut h = Host33950 { field60: 1, field34: 0, global_enable: true, calls: vec![] };
        set_byte_33950(&mut h, 1);
        assert!(h.calls.is_empty());
        set_byte_33950(&mut h, 2);
        assert_eq!(h.calls, [2]);
        let mut h = Host33950 { field60: 0, field34: 5, global_enable: true, calls: vec![] };
        set_byte_33950(&mut h, 3);
        assert_eq!(h.field60, 3);
        assert!(h.calls.is_empty());
        let mut h = Host33950 { field60: 0, field34: 0, global_enable: false, calls: vec![] };
        set_byte_33950(&mut h, 3);
        assert!(h.calls.is_empty());
    }
    #[test]
    fn t24780() {
        assert_eq!(sum_24780(10, -3), 7);
        assert_eq!(sum_24780(i32::MAX, 1), i32::MIN);
    }
    #[test]
    fn t21b0() {
        let mut e = Env21b0 { flags: 1, source_stage: Some(0), global_stage: Some(9), calls: vec![], notified: vec![] };
        assert!(stage_check_21b0(&mut e));
        assert_eq!(e.notified, [true]);
        let mut e = Env21b0 { flags: 0, source_stage: Some(0), global_stage: Some(3), calls: vec![], notified: vec![] };
        assert!(!stage_check_21b0(&mut e));
        assert_eq!(e.notified, [false]);
        let mut e = Env21b0 { flags: 0, source_stage: None, global_stage: None, calls: vec![], notified: vec![] };
        assert!(!stage_check_21b0(&mut e));
        assert!(e.notified.is_empty());
    }
    #[test]
    fn t37500() {
        let mut e = Env375 { manager_obj: Some(Obj375 { flag24: 1, sub_target: Some(Target375 { byte1d: 0, calls: vec![] }) }), fallback: None };
        load_named_37500(&mut e, Some("anim"));
        assert_eq!(e.manager_obj.unwrap().sub_target.unwrap().calls, ["anim.hkx"]);
        let mut e = Env375 { manager_obj: Some(Obj375 { flag24: 0, sub_target: None }), fallback: Some(Target375 { byte1d: 0, calls: vec![] }) };
        load_named_37500(&mut e, Some("x"));
        assert_eq!(e.fallback.unwrap().calls, ["x.hkx"]);
        let mut e = Env375 { manager_obj: None, fallback: None };
        load_named_37500(&mut e, Some("x"));
        load_named_37500(&mut e, None);
    }
    #[test]
    fn t375a0() {
        let mut e = Env375a0 { toggle: 0, second: 9, inner: Env375 { manager_obj: None, fallback: Some(Target375 { byte1d: 7, calls: vec![] }) } };
        toggle_375a0(&mut e);
        assert_eq!(e.toggle, 1);
        assert_eq!(e.second, 0);
        assert_eq!(e.inner.fallback.unwrap().byte1d, 0);
        let mut e = Env375a0 { toggle: 3, second: 9, inner: Env375 { manager_obj: None, fallback: None } };
        toggle_375a0(&mut e);
        assert_eq!(e.toggle, 0);
        assert_eq!(e.second, 1);
    }
}
