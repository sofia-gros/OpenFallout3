// Actor / object flag helpers. Hex addresses in comments are evidence anchors.

// 006f9540: non-null value triggers the downcast update call.
pub fn forward_f9540(value_present: bool, calls: &mut Vec<&'static str>) {
    if value_present {
        calls.push("downcast_update");
    }
}

// 006f0dc0: node at index receives an update with a zeroed update record.
pub fn update_node_f0dc0(nodes: &[bool], index: usize, calls: &mut Vec<&'static str>) {
    if nodes[index] {
        calls.push("update_node_zeroed");
    }
}

// 006f91c0: clear bit 0x10 on the current value's flags when the whole chain exists.
pub fn clear_flag_f91c0(owner: Option<Option<Option<&mut u32>>>) {
    if let Some(Some(Some(flags))) = owner {
        *flags &= !0x10;
    }
}

pub struct EnvF90c0 {
    pub process_present: bool,
    pub permanent: f32,
    pub calls: Vec<String>,
    pub flag_data: u32,
}
// 006f90c0: health/damage-style actor value threshold flags (av 16 and 22 only).
pub fn av_threshold_f90c0(env: &mut EnvF90c0, owner_present: bool, av: i32, previous: f32, change: f32) {
    if !owner_present || (av != 16 && av != 22) {
        return;
    }
    if !env.process_present {
        return;
    }
    let new_value = previous + change;
    env.calls.push("get_permanent".into());
    let permanent = env.permanent;
    let decrease = change < 0.0 && new_value < permanent;
    let increase = change > 0.0 && new_value >= permanent;
    let mask = if av == 16 { 0x20000000u32 } else { 0x40000000u32 };
    if decrease {
        env.calls.push(format!("set_{:08x}_true", mask));
        env.flag_data |= mask;
    } else if increase {
        env.calls.push(format!("set_{:08x}_false", mask));
        env.flag_data &= !mask;
    }
}

pub struct EnvF9c20 {
    pub is_global_self: bool,
    pub flag181: u8,
    pub counter: i32,
}
// 006f9c20: membership counter on the global object; global self is exempt entirely.
pub fn set_member_f9c20(env: &mut EnvF9c20, param: u8) {
    if !env.is_global_self {
        if param != 0 {
            if env.flag181 == 0 {
                env.counter += 1;
            }
        } else if env.flag181 != 0 {
            env.counter -= 1;
        }
        env.flag181 = param;
    }
}

// 006e4060: call the global object's slot when present; always returns 0.
pub fn call_global_4060(present: bool, calls: &mut Vec<&'static str>) -> i32 {
    if present {
        calls.push("slot_8c");
    }
    0
}

// 006e4080: eligible objects report their scale; everything else reports 1.0.
pub fn scale_4080(object: Option<(bool, f32)>, calls: &mut Vec<&'static str>) -> f32 {
    if let Some((eligible, scale)) = object {
        calls.push("is_eligible");
        if eligible {
            calls.push("scale");
            return scale;
        }
    }
    1.0
}

pub struct Pick8bc0 {
    pub node_flags: u32,
    pub resolved: Option<ResolvedRef>,
}
pub struct ResolvedRef {
    pub base_present: bool,
    pub type_id: u8,
    pub type_check: bool,
    pub light_on: Option<bool>,
}
pub struct Env8bc0 {
    pub f4: bool,
    pub f3c: bool,
    pub hit: bool,
    pub calls: Vec<&'static str>,
}
fn mark_node(pick: &mut Pick8bc0, env: &mut Env8bc0) {
    pick.node_flags = (pick.node_flags & !6) | 0x10;
    env.hit = false;
}
// 004e8bc0: pick filtering against light-type referenced forms.
pub fn pick_filter_8bc0(env: &mut Env8bc0, pick: &mut Pick8bc0) {
    if !env.f4 {
        if env.f3c {
            if let Some(resolved) = &pick.resolved {
                if resolved.base_present && resolved.type_check {
                    let light: Option<bool> = if resolved.type_id == 0x1e { resolved.light_on } else { None };
                    if light.is_none() {
                        mark_node(pick, env);
                        return;
                    }
                    if light.is_none() || light == Some(true) {
                        mark_node(pick, env);
                        return;
                    }
                }
            }
        }
        env.calls.push("fallback_pick");
    } else {
        mark_node(pick, env);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tf9540() {
        let mut c = vec![];
        forward_f9540(false, &mut c);
        assert!(c.is_empty());
        forward_f9540(true, &mut c);
        assert_eq!(c, ["downcast_update"]);
    }
    #[test]
    fn tf0dc0() {
        let mut c = vec![];
        update_node_f0dc0(&[false, true], 0, &mut c);
        assert!(c.is_empty());
        update_node_f0dc0(&[false, true], 1, &mut c);
        assert_eq!(c, ["update_node_zeroed"]);
    }
    #[test]
    fn tf91c0() {
        let mut flags = 0x1fu32;
        clear_flag_f91c0(Some(Some(Some(&mut flags))));
        assert_eq!(flags, 0x0f);
        clear_flag_f91c0(None);
        clear_flag_f91c0(Some(None));
    }
    fn env90(perm: f32) -> EnvF90c0 {
        EnvF90c0 { process_present: true, permanent: perm, calls: vec![], flag_data: 0 }
    }
    #[test]
    fn tf90c0() {
        let mut e = env90(50.0);
        av_threshold_f90c0(&mut e, true, 15, 40.0, -20.0);
        assert!(e.calls.is_empty());
        av_threshold_f90c0(&mut e, true, 16, 60.0, -20.0);
        assert_eq!(e.flag_data, 0x20000000);
        let mut e = env90(50.0);
        av_threshold_f90c0(&mut e, true, 22, 40.0, 10.0);
        assert_eq!(e.calls, ["get_permanent", "set_40000000_false"]);
        let mut e = env90(50.0);
        e.flag_data = 0x40000000;
        av_threshold_f90c0(&mut e, true, 22, 60.0, -10.0);
        assert_eq!(e.flag_data, 0x40000000);
        assert_eq!(e.calls.len(), 1);
        let mut e = env90(50.0);
        e.process_present = false;
        av_threshold_f90c0(&mut e, true, 16, 60.0, -20.0);
        assert!(e.calls.is_empty());
    }
    #[test]
    fn tf9c20() {
        let mut e = EnvF9c20 { is_global_self: false, flag181: 0, counter: 10 };
        set_member_f9c20(&mut e, 1);
        assert_eq!((e.counter, e.flag181), (11, 1));
        set_member_f9c20(&mut e, 1);
        assert_eq!(e.counter, 11);
        set_member_f9c20(&mut e, 0);
        assert_eq!((e.counter, e.flag181), (10, 0));
        let mut e = EnvF9c20 { is_global_self: true, flag181: 0, counter: 10 };
        set_member_f9c20(&mut e, 1);
        assert_eq!((e.counter, e.flag181), (10, 0));
    }
    #[test]
    fn t4060_4080() {
        let mut c = vec![];
        assert_eq!(call_global_4060(false, &mut c), 0);
        assert_eq!(call_global_4060(true, &mut c), 0);
        assert_eq!(c, ["slot_8c"]);
        let mut c = vec![];
        assert_eq!(scale_4080(None, &mut c), 1.0);
        assert_eq!(scale_4080(Some((false, 2.5)), &mut c), 1.0);
        assert_eq!(c, ["is_eligible"]);
        assert_eq!(scale_4080(Some((true, 2.5)), &mut c), 2.5);
    }
    fn pick(resolved: Option<ResolvedRef>) -> Pick8bc0 {
        Pick8bc0 { node_flags: 0xffff, resolved }
    }
    #[test]
    fn t8bc0() {
        let mut e = Env8bc0 { f4: true, f3c: false, hit: true, calls: vec![] };
        let mut p = pick(None);
        pick_filter_8bc0(&mut e, &mut p);
        assert_eq!(p.node_flags, 0xfff9 | 0x10);
        assert!(!e.hit);
        let mut e = Env8bc0 { f4: false, f3c: true, hit: true, calls: vec![] };
        let mut p = pick(Some(ResolvedRef { base_present: true, type_id: 0x1e, type_check: true, light_on: Some(false) }));
        pick_filter_8bc0(&mut e, &mut p);
        assert_eq!(e.calls, ["fallback_pick"]);
        let mut e = Env8bc0 { f4: false, f3c: true, hit: true, calls: vec![] };
        let mut p = pick(Some(ResolvedRef { base_present: true, type_id: 0x1e, type_check: true, light_on: Some(true) }));
        pick_filter_8bc0(&mut e, &mut p);
        assert!(e.calls.is_empty());
        assert!(!e.hit);
        let mut e = Env8bc0 { f4: false, f3c: true, hit: true, calls: vec![] };
        let mut p = pick(Some(ResolvedRef { base_present: true, type_id: 0x20, type_check: true, light_on: None }));
        pick_filter_8bc0(&mut e, &mut p);
        assert!(e.calls.is_empty());
        let mut e = Env8bc0 { f4: false, f3c: false, hit: true, calls: vec![] };
        let mut p = pick(None);
        pick_filter_8bc0(&mut e, &mut p);
        assert_eq!(e.calls, ["fallback_pick"]);
    }
}
