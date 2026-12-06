//! 0x004e8150: set/clear a process flag (mask 0x10000000) and mirror the
//! value into the extra list when no process consumed it.
//! Trace notes: inside the gate, a present process whose level is 0 or 1
//! receives the value and the function returns at once; the level test
//! for that is an unsigned comparison, so a negative level counts as
//! "no process". The vs260 seam fires only for level not in {0,1} with a
//! nonzero value, and it fires before the process-null decision.

pub struct FlagState {
    pub gate: bool,
    pub process_level: Option<i32>,
    pub extra_current: i32,
    pub events: Vec<&'static str>,
}

pub fn set_process_flag(s: &mut FlagState, value: i32) -> i32 {
    if s.gate {
        if value != 0 {
            s.events.push("set_flag");
        } else {
            s.events.push("clear_flag");
        }
        if let Some(level) = s.process_level {
            if level != 1 && level != 0 && value != 0 {
                s.events.push("vs260");
            }
            let process = if (level as u32) <= 1 { Some(level) } else { None };
            if process.is_some() {
                s.events.push("proc_apply");
                return value;
            }
        }
    }
    if s.extra_current != value {
        if value != 0 {
            s.events.push("extra_set");
            return value;
        }
        s.events.push("extra_clear");
    }
    value
}
