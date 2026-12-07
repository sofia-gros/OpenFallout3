//! Batch F drafts.
use super::Log;

// 0x007d2d10: cached float: if field5c < 0.0: field5c = compute(owner_id(),
// global_id(), 0) with the two id queries evaluated in that order; return
// field5c.
pub fn cached_float(field5c: &mut f32, owner_id_value: u32, global_id_value: u32, compute: impl Fn(u32, u32, u32) -> f32, log: &mut Log) -> f32 {
    if *field5c < 0.0 {
        log.rec("owner_id()");
        log.rec("global_id()");
        *field5c = compute(owner_id_value, global_id_value, 0);
    }
    *field5c
}

// 0x007d2f20: build a temporary location object from the reference, run the
// pathing query on it with (target, 0, 0), destroy the temporary.
pub fn pathing_query_once(log: &mut Log) {
    log.rec("location_ctor(ref)");
    log.rec("pathing_query(location,target,0,0)");
    log.rec("location_dtor()");
}

// 0x007d2f90: save: base save; write value10/14/18/1c (4,0 each); save the
// six timers at 0x20..0x48 in order; save the timestamp at 0x60; write
// flag50 (1,0); write value54 (4,0).
pub fn save_timed_procedure(log: &mut Log) {
    log.rec("base_save(buffer)");
    for name in ["value10", "value14", "value18", "value1c"] {
        log.rec(match name {
            "value10" => "write(value10,4,0)",
            "value14" => "write(value14,4,0)",
            "value18" => "write(value18,4,0)",
            _ => "write(value1c,4,0)",
        });
    }
    for t in ["timer20", "timer28", "timer30", "timer38", "timer40", "timer48"] {
        log.rec(match t {
            "timer20" => "timer20_save(buffer)",
            "timer28" => "timer28_save(buffer)",
            "timer30" => "timer30_save(buffer)",
            "timer38" => "timer38_save(buffer)",
            "timer40" => "timer40_save(buffer)",
            _ => "timer48_save(buffer)",
        });
    }
    log.rec("timestamp_save(buffer)");
    log.rec("write(flag50,1,0)");
    log.rec("write(value54,4,0)");
}

// 0x007d3040: load: base load; read fields 10/14/18/1c (4 each); load the
// six pairs at 0x20..0x48 in order; if stream version >= 0x12, load the
// extra at 0x60; read field50 (1); read field54 (4).
pub fn load_timed_procedure(version: u8, log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(0x10,4)");
    log.rec("read(0x14,4)");
    log.rec("read(0x18,4)");
    log.rec("read(0x1c,4)");
    for t in ["pair20", "pair28", "pair30", "pair38", "pair40", "pair48"] {
        log.rec(match t {
            "pair20" => "pair20_load(buffer)",
            "pair28" => "pair28_load(buffer)",
            "pair30" => "pair30_load(buffer)",
            "pair38" => "pair38_load(buffer)",
            "pair40" => "pair40_load(buffer)",
            _ => "pair48_load(buffer)",
        });
    }
    if version >= 0x12 {
        log.rec("extra60_load(buffer)");
    }
    log.rec("read(0x50,1)");
    log.rec("read(0x54,4)");
}

// 0x007d30f0: constructor: member init in declaration order — four zero
// points, bytes 30..33 zero, field34 zero, floats 38/3c zero, big field40
// = 0.0, head fields: field00 = 0x00e1d2d4, fields 04/08/0c = 0, bytes
// 64/65 = 0, field68 = 0, field6c = 0, bytes 6e..71 = 0, point74 = shared
// default; body: field04 = 0 (again), big.3c = big.38 = -1.0, field1c =
// 0xff, field10 = 0, big.40 = -FLT_MAX, field14 = 3, field18 = 3,
// big.34 = 0x100, big.30 = 0.
#[derive(Debug, PartialEq)]
pub struct BigState {
    pub field00: u32,
    pub field04: i32,
    pub field08: i32,
    pub field0c: i32,
    pub field10: i32,
    pub field14: i32,
    pub field18: i32,
    pub field1c: i32,
    pub big34: i32,
    pub big38: f32,
    pub big3c: f32,
    pub big40: f32,
    pub point74: [f32; 3],
}
pub fn big_state_new(default_point: [f32; 3]) -> BigState {
    BigState {
        field00: 0x00e1_d2d4,
        field04: 0,
        field08: 0,
        field0c: 0,
        field10: 0,
        field14: 3,
        field18: 3,
        field1c: 0xff,
        big34: 0x100,
        big38: -1.0,
        big3c: -1.0,
        big40: -f32::MAX,
        point74: default_point,
    }
}

// 0x007d31c0: select: if index != 255 and current is present: manager =
// owner query; if manager.accepts(index): previous = current; current =
// null; selected = index.
pub struct Selection {
    pub has_current: bool,
    pub has_previous: bool,
    pub selected: i32,
}
pub fn select_index(sel: &mut Selection, index: i32, manager_accepts: bool, log: &mut Log) {
    if index != 255 && sel.has_current {
        log.rec("owner_manager()");
        if manager_accepts {
            log.rec("manager_accepts(index)");
            sel.has_previous = true;
            sel.has_current = false;
            sel.selected = index;
        }
    }
}

// 0x007d3430: if state == 2 and clock - start > duration: next = 2;
// state = 3. (clock is the shared time global, passed as a value.)
pub struct TimedState {
    pub state: i32,
    pub next: i32,
    pub start: f32,
    pub duration: f32,
}
pub fn advance_timed_state(s: &mut TimedState, clock: f32) {
    if s.state == 2 && clock - s.start > s.duration {
        s.next = 2;
        s.state = 3;
    }
}

// 0x007d3910: set mode: if state != mode: if mode == 0 and state == 4 and
// the guard query passes, return without changing state; if mode == 4 or
// state == 4, call the data reset; if the context query fails, flagged = 1.
// Then state = mode (reached on every non-return path).
pub struct ModeState {
    pub state: i32,
    pub flagged: u8,
}
pub fn set_mode(s: &mut ModeState, mode: i32, guard_ok: bool, context_ok: bool, log: &mut Log) {
    if s.state != mode {
        if mode == 0 && s.state == 4 {
            log.rec("guard_query()");
            if guard_ok {
                return;
            }
        }
        if mode == 4 || s.state == 4 {
            log.rec("data_reset()");
        }
        log.rec("context_query()");
        if !context_ok {
            s.flagged = 1;
        }
    }
    s.state = mode;
}

// 0x007d3c70: actor = owner query; actor.step_a(); actor.step_b(); then the
// sibling step on this.
pub fn actor_two_steps(log: &mut Log) {
    log.rec("owner_actor()");
    log.rec("actor_step_a()");
    log.rec("actor_step_b()");
    log.rec("sibling_step()");
}

// 0x007d41b0: accumulate: if clock - field1c > field20 or count > 0:
// count += inner(arg.field_bc, count). Then if count >= 4: byte00 = 0;
// count = 0; field1c = clock; field20 = the shared interval constant.
pub struct Accumulator {
    pub byte00: u8,
    pub count: u32,
    pub field1c: f32,
    pub field20: f32,
}
pub fn accumulate(
    acc: &mut Accumulator,
    clock: f32,
    interval_constant: f32,
    inner: impl Fn(u32) -> u32,
    log: &mut Log,
) {
    if clock - acc.field1c > acc.field20 || acc.count > 0 {
        log.rec("inner(arg_field_bc,count)");
        acc.count += inner(acc.count);
    }
    if acc.count >= 4 {
        acc.byte00 = 0;
        acc.count = 0;
        acc.field1c = clock;
        acc.field20 = interval_constant;
    }
}

// 0x007d46e0: reset to mode 0: if state != 0: if state == 4 and the guard
// query passes, return (state unchanged); if state == 4, call the data
// reset; if the context query fails, failed = true. Then state = 0.
pub struct ResettableTask {
    pub state: i32,
    pub failed: bool,
}
pub fn reset_task(t: &mut ResettableTask, guard_ok: bool, context_ok: bool, log: &mut Log) {
    if t.state != 0 {
        if t.state == 4 {
            log.rec("guard_query()");
            if guard_ok {
                return;
            }
        }
        if t.state == 4 {
            log.rec("data_reset()");
        }
        log.rec("context_query()");
        if !context_ok {
            t.failed = true;
        }
    }
    t.state = 0;
}

// 0x007d4ba0: enter mode 4: if field10 != 4: call the data reset on the
// stored sub-object; s = owner query; if s.context query fails, byte64 = 1.
// Then field10 = 4; call the sibling setter(3); field28 = clock;
// field2c = 3.0; call the sibling update.
pub struct ModeFour {
    pub field10: i32,
    pub byte64: u8,
    pub field28: f32,
    pub field2c: f32,
}
pub fn enter_mode_four(m: &mut ModeFour, clock: f32, context_ok: bool, log: &mut Log) {
    if m.field10 != 4 {
        log.rec("data_reset()");
        log.rec("owner_query()");
        log.rec("context_query()");
        if !context_ok {
            m.byte64 = 1;
        }
    }
    m.field10 = 4;
    log.rec("sibling_set(3)");
    m.field28 = clock;
    m.field2c = 3.0;
    log.rec("sibling_update()");
}

// 0x007d67c0: save: base save; write value10 (4,0); write the position
// triple (12,0); save timers in the order 20, 30, 40, 28, 38.
pub fn save_position_timed(log: &mut Log) {
    log.rec("base_save(buffer)");
    log.rec("write(value10,4,0)");
    log.rec("write(position,12,0)");
    for t in ["timer20", "timer30", "timer40", "timer28", "timer38"] {
        log.rec(match t {
            "timer20" => "timer20_save(buffer)",
            "timer30" => "timer30_save(buffer)",
            "timer40" => "timer40_save(buffer)",
            "timer28" => "timer28_save(buffer)",
            _ => "timer38_save(buffer)",
        });
    }
}

// 0x007d6820: load: base load; read mode (4); read vector (12); load timers
// in the order 20, 30, 40, 28; if version >= 10, load timer38.
pub fn load_position_timed(version: u8, log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(mode,4)");
    log.rec("read(vector,12)");
    for t in ["timer20", "timer30", "timer40", "timer28"] {
        log.rec(match t {
            "timer20" => "timer20_load(buffer)",
            "timer30" => "timer30_load(buffer)",
            "timer40" => "timer40_load(buffer)",
            _ => "timer28_load(buffer)",
        });
    }
    if version >= 10 {
        log.rec("timer38_load(buffer)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_save_orders() {
        let mut log = Log::default();
        save_timed_procedure(&mut log);
        assert_eq!(log.0.len(), 14);
        let mut log = Log::default();
        save_position_timed(&mut log);
        assert_eq!(log.0[3], "timer20_save(buffer)");
        assert_eq!(log.0[6], "timer28_save(buffer)");
        let mut log = Log::default();
        load_position_timed(9, &mut log);
        assert_eq!(log.0.len(), 7);
        load_position_timed(10, &mut log);
        assert_eq!(log.0.len(), 15);
    }

    #[test]
    fn mode_transitions() {
        let mut log = Log::default();
        let mut s = ModeState { state: 4, flagged: 0 };
        set_mode(&mut s, 0, true, true, &mut log);
        assert_eq!(s.state, 4);
        set_mode(&mut s, 0, false, false, &mut log);
        assert_eq!((s.state, s.flagged), (0, 1));
        let mut t = ResettableTask { state: 4, failed: false };
        reset_task(&mut t, true, true, &mut log);
        assert_eq!(t.state, 4);
        reset_task(&mut t, false, true, &mut log);
        assert_eq!(t.state, 0);
    }

    #[test]
    fn big_state_and_accumulator() {
        let s = big_state_new([0.0; 3]);
        assert_eq!((s.field00, s.field1c, s.big40), (0x00e1_d2d4, 0xff, -f32::MAX));
        let mut log = Log::default();
        let mut acc = Accumulator { byte00: 1, count: 3, field1c: 0.0, field20: 10.0 };
        accumulate(&mut acc, 1.0, 5.0, |c| c, &mut log);
        assert_eq!((acc.count, acc.field20), (0, 5.0));
    }

    #[test]
    fn timed_and_selection() {
        let mut s = TimedState { state: 2, next: 0, start: 1.0, duration: 2.0 };
        advance_timed_state(&mut s, 2.5);
        assert_eq!(s.state, 2);
        advance_timed_state(&mut s, 3.5);
        assert_eq!((s.state, s.next), (3, 2));
        let mut log = Log::default();
        let mut sel = Selection { has_current: true, has_previous: false, selected: 0 };
        select_index(&mut sel, 255, true, &mut log);
        assert!(sel.has_current);
        select_index(&mut sel, 3, true, &mut log);
        assert!(!sel.has_current && sel.selected == 3);
    }
}
