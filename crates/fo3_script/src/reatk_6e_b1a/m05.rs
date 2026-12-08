//! m05: 0x006f4f30, 0x006f4f80, 0x006f59a0, 0x006f5b30, 0x006f5b90,
//! 0x006f6590, 0x006f7690, 0x006f7aa0.
use crate::reatk_6e_b1a::{e, Log};

// ---- 0x006f4f30: value through the manager, or the virtual fallback ----
pub fn manager_value(
    value: i32,
    third: u32,
    manager_present: bool,
    first: u32,
    log: &mut Log,
    manager_target: &mut dyn FnMut(u32, i32, u32) -> f32,
    fallback: &mut dyn FnMut(i32) -> i32,
) -> f32 {
    if manager_present {
        // The third argument is the pointer 0x9C bytes before the object
        // (the enclosing record), not the object itself (VV-143).
        e(log, format!("manager_fields(first={first},third={third})"));
        let r = manager_target(first, value, third);
        e(log, format!("manager_target({first},{value},third)->{r}"));
        r
    } else {
        let r = fallback(value);
        e(log, format!("fallback_virt0({value})->{r}"));
        r as f32
    }
}

// ---- 0x006f4f80: set a member value, then notify ----
pub fn set_and_notify(value: u32, scale: f32, log: &mut Log) {
    e(log, format!("member_af30({value},{scale})"));
    e(log, "notify(0x400000)".into());
}

// ---- 0x006f59a0: actor predicate over package/faction state ----
pub struct ActorPred {
    pub flag140: u8,
    pub has_process: bool,
    pub has_base: bool,
}

#[derive(Clone, Copy)]
pub struct Package {
    pub kind: u8,
    pub flags: u32,
}

pub fn actor_predicate(
    st: &ActorPred,
    log: &mut Log,
    get_package: &mut dyn FnMut() -> Option<Package>,
    get_faction: &mut dyn FnMut() -> u32,
    base_check_a8a0: &mut dyn FnMut() -> bool,
    base_check_a880: &mut dyn FnMut() -> bool,
    check218: &mut dyn FnMut() -> bool,
) -> bool {
    if st.flag140 != 0 {
        return true;
    }
    if st.has_process {
        let package = get_package();
        e(log, "get_package()".into());
        if let Some(pkg) = package {
            if pkg.kind == 0x12 || pkg.kind == 0x15 {
                let faction = get_faction();
                e(log, format!("get_faction()->{faction}"));
                if faction != 0 {
                    if !base_check_a8a0() {
                        e(log, "base_a8a0()->false".into());
                        e(log, format!("faction_995e0({faction})"));
                    }
                    return false;
                }
                let r = base_check_a880();
                e(log, format!("base_a880()->{r}"));
                return r;
            }
        }
    }
    let mut result = false;
    if check218() {
        e(log, "check218()->true".into());
        if st.has_process {
            let package = get_package();
            e(log, "get_package()".into());
            if let Some(pkg) = package {
                if (pkg.flags >> 18) & 1 != 0 {
                    result = true;
                }
            }
        }
    } else {
        result = base_check_a880();
        e(log, format!("base_a880()->{result}"));
    }
    result
}

// ---- 0x006f5b30: clear two flag bits on a doubly-indirected target ----
#[derive(Default)]
pub struct FlagChain {
    pub mid_present: bool,
    pub target_flags: Option<u32>,
}

pub fn clear_two_flags(chain: &mut FlagChain) {
    if chain.mid_present {
        if let Some(f) = &mut chain.target_flags {
            *f &= !0x2000;
        }
        if let Some(f) = &mut chain.target_flags {
            *f &= !0x1000;
        }
    }
}

// ---- 0x006f5b90: set a child value and raise a flag ----
#[derive(Default)]
pub struct ValueChain {
    pub link_present: bool,
    pub child: Option<(f32, u32)>,
}

pub fn set_child_value(chain: &mut ValueChain, value: f32) {
    if chain.link_present {
        if let Some(child) = &mut chain.child {
            child.0 = value;
            child.1 |= 0x2000;
        }
    }
}

// ---- 0x006f6590: ratio of two holder values, or 1 ----
// Seam note: the second holder call is modelled as returning f32 and the
// division as floating point (see MAPPING).
pub fn ratio_or_one(
    log: &mut Log,
    count_of: &mut dyn FnMut(i32) -> i32,
    value_of: &mut dyn FnMut(i32) -> f32,
) -> f32 {
    let count = count_of(0x16);
    e(log, format!("holder_count(0x16)->{count}"));
    if count != 0 {
        let v = value_of(0x16);
        e(log, format!("holder_value(0x16)->{v}"));
        v / count as f32
    } else {
        1.0
    }
}

// ---- 0x006f7690: return the stored vector by value ----
pub fn copy_vector(v: [f32; 3]) -> [f32; 3] {
    v
}

// ---- 0x006f7aa0: condition value from the equipped entry ----
pub struct ConditionState {
    pub process: Option<ProcessCond>,
    pub cached: Option<(f32, u32)>,
}

#[derive(Clone, Copy)]
pub struct ProcessCond {
    pub level: i32,
    pub cached_present: bool,
}

#[derive(Clone, Copy)]
pub struct EntryCond {
    pub form: u32,
    pub condition_raw: f32,
}

pub fn condition_value(
    st: &mut ConditionState,
    log: &mut Log,
    process_entry: &mut dyn FnMut() -> Option<EntryCond>,
    inventory_entry: &mut dyn FnMut(i32, i32) -> Option<EntryCond>,
    combine: &mut dyn FnMut(u32, f32) -> f32,
) -> f32 {
    let mut condition = 1.0f32;
    let mut form = 0u32;
    let use_process = matches!(st.process, Some(p) if p.level <= 1);
    if use_process {
        if let Some(entry) = process_entry() {
            e(log, "process_entry()".into());
            form = entry.form;
            condition = entry.condition_raw / 100.0;
        }
    } else {
        if let Some(entry) = inventory_entry(5, 0) {
            e(log, "inventory_entry(5,0)".into());
            form = entry.form;
            condition = entry.condition_raw / 100.0;
            e(log, "entry_delete()".into());
        }
    }
    let result = combine(form, condition);
    e(log, format!("combine(form={form},cond={condition})->{result}"));
    if let Some(p) = st.process {
        if p.cached_present {
            if let Some(cached) = &mut st.cached {
                cached.0 = result;
                cached.1 |= 8;
                e(log, format!("cached_store({result},flags|=8)"));
            }
        }
    }
    result
}