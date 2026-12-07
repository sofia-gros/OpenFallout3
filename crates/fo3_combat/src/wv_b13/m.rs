//! Batch M drafts (medium bodies).
use crate::Log;

// 0x007d6710: camera check: if the stored position equals the shared
// default point, return false. ctx = owner query; fov = camera fov;
// f = fov > shared threshold ? fov : 15.0; r = f * 0.01745329238474369
// (double constant); return the frustum query (ctx, &pos, r, r) — the
// canon passes the float r for both angle arguments.
pub fn camera_position_check(
    position: [f32; 3],
    default_point: [f32; 3],
    fov: f32,
    threshold: f64,
    query: impl Fn(f32) -> bool,
    log: &mut Log,
) -> bool {
    if position == default_point {
        return false;
    }
    log.rec("owner_context()");
    let f = if (fov as f64) > threshold { fov } else { 15.0 };
    let r = (f as f64 * 0.01745329238474369) as f32;
    query(r)
}

// 0x007d7a80: save: base save; same = (owner.info.current == field14);
// write field10 (4,0); write the same byte (1,0); write the three triples
// at 0x18/0x24/0x30 (0xc,0 each); save the six parts at 0x3c..0x64 in
// order.
pub fn save_with_same_flag(owner_current: i32, field14: i32, log: &mut Log) -> bool {
    log.rec("base_save(stream)");
    let same = owner_current == field14;
    log.rec("write(field10,4,0)");
    log.rec("write(same,1,0)");
    log.rec("write(triple18,0xc,0)");
    log.rec("write(triple24,0xc,0)");
    log.rec("write(triple30,0xc,0)");
    for t in ["part3c", "part44", "part4c", "part54", "part5c", "part64"] {
        log.rec(match t {
            "part3c" => "part3c_save(stream)",
            "part44" => "part44_save(stream)",
            "part4c" => "part4c_save(stream)",
            "part54" => "part54_save(stream)",
            "part5c" => "part5c_save(stream)",
            _ => "part64_save(stream)",
        });
    }
    same
}

// 0x007d84f0: mode switch with argument unused: case 1: t =
// timer.random_a(); field3c = clock; field40 = t. Case 2: owner query's
// step; sibling call; field10 = 4; t = timer.random_b(); field4c = clock;
// field50 = t. Other modes: nothing.
pub struct ModeTimers {
    pub field10: i32,
    pub field3c: f32,
    pub field40: f32,
    pub field4c: f32,
    pub field50: f32,
}
pub fn mode_timer_switch(s: &mut ModeTimers, clock: f32, rand_a: f32, rand_b: f32, log: &mut Log) {
    match s.field10 {
        1 => {
            log.rec("timer_random_a()");
            s.field3c = clock;
            s.field40 = rand_a;
        }
        2 => {
            log.rec("owner_step()");
            log.rec("sibling()");
            s.field10 = 4;
            log.rec("timer_random_b()");
            s.field4c = clock;
            s.field50 = rand_b;
        }
        _ => {}
    }
}

// 0x007d8570: cover debug print: switch on state prints the state line and
// (for states 1/3/4/7) its timer line with elapsed = clock - start; state
// 3 also prints the blocked timer line when its time != 0. After the
// switch: if reevaluate time != 0, print its timer line; print the cover
// location line; print the fire location line. Strings are the canon
// literals, recorded as tags with their elapsed/limit pairs returned.
pub struct CoverDebug {
    pub state: i32,
    pub wait: (f32, f32),
    pub waiting: (f32, f32),
    pub blocked: (f32, f32),
    pub firing: (f32, f32),
    pub holding: (f32, f32),
    pub reevaluate: (f32, f32),
}
pub fn cover_debug_lines(s: &CoverDebug, clock: f32, log: &mut Log) {
    match s.state {
        0 => log.rec("print(INITIALIZING)"),
        1 => {
            log.rec("print(WAITING_BEHIND_COVER)");
            log.rec("print(Wait Timer)");
        }
        2 => log.rec("print(MOVING_OUT)"),
        3 => {
            log.rec("print(WAITING_OUT_OF_COVER)");
            log.rec("print(Waiting Timer)");
            if s.blocked.1 != 0.0 {
                log.rec("print(Target Blocked Timer)");
            }
        }
        4 => {
            log.rec("print(FIRING_OUT_OF_COVER)");
            log.rec("print(Firing Timer)");
        }
        5 => log.rec("print(MOVING_IN)"),
        6 => log.rec("print(MOVING_IN_AND_ROTATE)"),
        7 => {
            log.rec("print(HOLDING_GROUND)");
            log.rec("print(Holding Ground Timer)");
        }
        _ => {}
    }
    if s.reevaluate.1 != 0.0 {
        log.rec("print(Reevaluate Cover Timer)");
    }
    let _ = clock;
    log.rec("print(Cover Location)");
    log.rec("print(Fire Location)");
}

// 0x007d87e0: constructor: base fields 04/08/0c = 0; member init in order:
// field10 = 0, floats 14/18/1c = 0, timer pairs zero, bytes 30/31/32 =
// false, byte33 = true, point34 = shared default, the two point-with-ref
// members default (point = shared default, ref = 0), timestamp = -FLT_MAX
// (its default).
pub struct TimestampedState {
    pub field10: i32,
    pub byte33: bool,
    pub point34: [f32; 3],
    pub timestamp: f32,
}
pub fn timestamped_state_new(default_point: [f32; 3]) -> TimestampedState {
    TimestampedState { field10: 0, byte33: true, point34: default_point, timestamp: -f32::MAX }
}

// 0x007d8970: save: base save; write fields at 0x10/0x14/0x18/0x1c (4,0
// each); save the timers at 0x20 and 0x28; write bytes at 0x30/0x31/0x32
// (1,0 each); write the triple at 0x34 (12,0); save the coordinate
// triples at 0x40 and 0x50; write the byte at 0x33 (1,0) — note it is
// written after the triples, not in offset order; save the timestamp at
// 0x60.
pub fn save_timestamped(log: &mut Log) {
    log.rec("base_save(buffer)");
    log.rec("write(0x10,4,0)");
    log.rec("write(0x14,4,0)");
    log.rec("write(0x18,4,0)");
    log.rec("write(0x1c,4,0)");
    log.rec("timer20_save(buffer)");
    log.rec("timer28_save(buffer)");
    log.rec("write(0x30,1,0)");
    log.rec("write(0x31,1,0)");
    log.rec("write(0x32,1,0)");
    log.rec("write(0x34,12,0)");
    log.rec("coord40_save(buffer)");
    log.rec("coord50_save(buffer)");
    log.rec("write(0x33,1,0)");
    log.rec("timestamp60_save(buffer)");
}

// 0x007d8a40: load: base load; read fields 0x10/0x14/0x18 (4 each); if
// version >= 14 read field 0x1c (4), else field1c = the shared default
// float; load timers at 0x20/0x28; read bytes 0x30/0x31/0x32 (1 each);
// read triple 0x34 (12); load points at 0x40/0x50; if version >= 10: read
// byte 0x33 (1); load the timestamp at 0x60 (version-aware variant).
pub fn load_timestamped(version: u8, field1c: &mut f32, default_float: f32, log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(0x10,4)");
    log.rec("read(0x14,4)");
    log.rec("read(0x18,4)");
    if version >= 14 {
        log.rec("read(0x1c,4)");
    } else {
        *field1c = default_float;
    }
    log.rec("timer20_load(buffer)");
    log.rec("timer28_load(buffer)");
    log.rec("read(0x30,1)");
    log.rec("read(0x31,1)");
    log.rec("read(0x32,1)");
    log.rec("read(0x34,12)");
    log.rec("point40_load(buffer)");
    log.rec("point50_load(buffer)");
    if version >= 10 {
        log.rec("read(0x33,1)");
        log.rec("timestamp60_load(buffer)");
    }
}

// 0x007da260: save: base save; write field10 (4,0), field14 (4,0); save
// the part; write triples at 0x20/0x2c (0xc,0 each); write bytes 0x3c and
// 0x3d (1,0 each); state byte = 0; if target present: state = (target ==
// owner.info.current) + 1; write the state byte (1,0).
pub fn save_with_target_state(has_target: bool, target_is_current: bool, log: &mut Log) -> u8 {
    log.rec("base_save(stream)");
    log.rec("write(field10,4,0)");
    log.rec("write(field14,4,0)");
    log.rec("part_save(stream)");
    log.rec("write(triple20,0xc,0)");
    log.rec("write(triple2c,0xc,0)");
    log.rec("write(byte3c,1,0)");
    log.rec("write(byte3d,1,0)");
    let mut state = 0u8;
    if has_target {
        state = target_is_current as u8 + 1;
    }
    log.rec("write(state,1,0)");
    state
}

// 0x007da310: load: base load; read value10 (4), value14 (4); load the
// field at 0x18; read triples at 0x20 and 0x2c (12 each); read bytes 0x3c
// and 0x3d (1 each); then read a state byte into a scratch (canon reuses
// the buffer pointer variable as scratch storage): if it == 2, value38 =
// owner.mode.field_e0; else if it == 1, value38 = owner.mode.field_dc.
pub fn load_with_mode_value(state_byte: u8, mode_e0: i32, mode_dc: i32, value38: &mut i32, log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(value10,4)");
    log.rec("read(value14,4)");
    log.rec("field18_load(buffer)");
    log.rec("read(triple20,12)");
    log.rec("read(triple2c,12)");
    log.rec("read(byte3c,1)");
    log.rec("read(byte3d,1)");
    log.rec("read(state_byte,1)");
    if state_byte == 2 {
        *value38 = mode_e0;
    } else if state_byte == 1 {
        *value38 = mode_dc;
    }
}

// 0x007da970: load: base load; read field10 (4); load sub-objects at 0x14
// and 0x24; read field34 (4); read form field38; read field3c (4); read
// field60 (4) — note field60 is read before the pairs; load pairs in the
// order 64, 40, 6c; if version >= 8 load pair74; read vector48 (0xc);
// read byte54 (1); if version >= 0xc read byte5c (1).
pub fn load_scattered(version: u8, log: &mut Log) {
    log.rec("base_load(stream)");
    log.rec("read(field10,4)");
    log.rec("sub14_load(stream)");
    log.rec("sub24_load(stream)");
    log.rec("read(field34,4)");
    log.rec("read_form(field38)");
    log.rec("read(field3c,4)");
    log.rec("read(field60,4)");
    log.rec("pair64_load(stream)");
    log.rec("pair40_load(stream)");
    log.rec("pair6c_load(stream)");
    if version >= 8 {
        log.rec("pair74_load(stream)");
    }
    log.rec("read(vector48,0xc)");
    log.rec("read(byte54,1)");
    if version >= 0xc {
        log.rec("read(byte5c,1)");
    }
}

// 0x007daa40: constructor from source: member init fields 04..10 = 0,
// value = v, field38 = 0, count = n, flag54 = false, field58 = 0, flag5c
// = false, field60 = -1, segments and pairs default. Body: if src: seg_a
// = src.seg; seg_b = src.seg; field38 = src.field10; (barrier); if
// src.flag1, value = -value.
pub struct SegmentState {
    pub seg_a: ([f32; 3], i32),
    pub seg_b: ([f32; 3], i32),
    pub value: f32,
    pub field38: i32,
    pub count: i32,
    pub field60: i32,
}
pub fn segment_state_new(
    source: Option<(([f32; 3], i32), i32, bool)>,
    v: f32,
    n: i32,
    default_point: [f32; 3],
) -> SegmentState {
    let mut s = SegmentState {
        seg_a: (default_point, 0),
        seg_b: (default_point, 0),
        value: v,
        field38: 0,
        count: n,
        field60: -1,
    };
    if let Some((seg, field10, flag1)) = source {
        s.seg_a = seg;
        s.seg_b = seg;
        s.field38 = field10;
        if flag1 {
            s.value = -s.value;
        }
    }
    s
}

// 0x007dab90: fill avoid pointer: actor = owner query 1; controller =
// context.controller; assign out = global search.find(actor position,
// actor, -1.0) through the refcounted pointer assignment (decref old,
// incref new); controller.timer = clock; target = null; switch on mode:
// 0 or 1 -> target = owner query 2; 4 -> out.assign(movement.find_a(
// actor, &position, 0.0, out current)). After: if the mode table entry
// for mode says use-target: out = movement.find_b(actor, &position, 0.0,
// out current, target) (plain assignment overwriting, per canon `*out =
// ...` on the Pointer, which is its refcounted assignment).
pub fn fill_avoid_pointer(mode: i32, use_target_table: &[bool], log: &mut Log) {
    log.rec("owner_actor()");
    log.rec("search_find(actor_pos,actor,-1.0)");
    log.rec("controller_timer_set(clock)");
    match mode {
        0 | 1 => log.rec("target_query()"),
        4 => log.rec("movement_find_a(actor,position,0,current)"),
        _ => {}
    }
    if use_target_table.get(mode as usize).copied().unwrap_or(false) {
        log.rec("movement_find_b(actor,position,0,current,target)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_and_timers() {
        let mut log = Log::default();
        assert!(!camera_position_check([0.0; 3], [0.0; 3], 30.0, 10.0, |_| true, &mut log));
        assert!(camera_position_check([1.0; 3], [0.0; 3], 5.0, 10.0, |r| r > 0.2, &mut log));
        let mut s = ModeTimers { field10: 2, field3c: 0.0, field40: 0.0, field4c: 0.0, field50: 0.0 };
        mode_timer_switch(&mut s, 9.0, 1.0, 2.0, &mut log);
        assert_eq!((s.field10, s.field4c, s.field50), (4, 9.0, 2.0));
    }

    #[test]
    fn save_orders_m() {
        let mut log = Log::default();
        save_timestamped(&mut log);
        assert_eq!(log.0[13], "write(0x33,1,0)");
        let mut log = Log::default();
        load_scattered(7, &mut log);
        assert_eq!(log.0.len(), 13);
        load_scattered(12, &mut log);
        assert_eq!(log.0.len(), 28);
        let mut log = Log::default();
        assert_eq!(save_with_target_state(true, true, &mut log), 2);
        assert_eq!(save_with_target_state(false, true, &mut log), 0);
    }

    #[test]
    fn segment_and_debug() {
        let s = segment_state_new(Some((([1.0; 3], 0), 4, true)), 2.0, 3, [0.0; 3]);
        assert_eq!((s.value, s.field38, s.field60), (-2.0, 4, -1));
        let mut log = Log::default();
        let cd = CoverDebug {
            state: 3, wait: (0.0, 0.0), waiting: (1.0, 2.0), blocked: (0.0, 1.0),
            firing: (0.0, 0.0), holding: (0.0, 0.0), reevaluate: (0.0, 0.0),
        };
        cover_debug_lines(&cd, 5.0, &mut log);
        assert_eq!(log.0.len(), 5);
        fill_avoid_pointer(4, &[false; 8], &mut log);
        assert!(log.0.contains(&"movement_find_a(actor,position,0,current)"));
    }
}
