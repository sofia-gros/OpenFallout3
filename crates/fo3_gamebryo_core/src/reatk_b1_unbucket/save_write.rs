// Save / reference streaming writers and counters. Hex addresses are evidence anchors.

pub struct SeamResult {
    pub entry_type: Option<u8>,
    pub probe_byte: u8,
    pub field10: u32,
    pub pos: [f32; 3],
    pub rot: [f32; 4],
    pub a: [f32; 3],
    pub c: [f32; 3],
}
pub struct WriterLog {
    pub writes: Vec<u32>,
    pub calls: Vec<&'static str>,
}
impl WriterLog {
    pub fn new() -> Self {
        WriterLog { writes: vec![], calls: vec![] }
    }
}
fn probe(result: &SeamResult, log: &mut WriterLog) -> bool {
    log.calls.push("probe");
    result.entry_type.is_some() && result.probe_byte != 0
}
fn get_tr(result: &SeamResult, log: &mut WriterLog) {
    log.calls.push("get_pos");
    log.calls.push("get_rot");
    let _ = (result.pos, result.rot);
}
fn get_ac(result: &SeamResult, log: &mut WriterLog) {
    log.calls.push("get_a");
    log.calls.push("get_c");
    let _ = (result.a, result.c);
}

pub struct StateAb90 {
    pub flags: u8,
    pub selected_ref: bool,
}
// 004eab90: conditional transform write + flag byte + bounds write.
pub fn write_ab90(id: u32, is_selected_ref: bool, state: &StateAb90, result: Option<&SeamResult>, log: &mut WriterLog) {
    if id == 0 {
        return;
    }
    let result = match result {
        Some(r) => r,
        None => return,
    };
    if !is_selected_ref {
        get_tr(result, log);
        log.writes.push(12);
        log.writes.push(16);
    }
    let b = probe(result, log);
    if state.flags & 4 != 0 {
        let mut flags = 0u8;
        if b {
            flags |= 1;
        }
        if result.entry_type.unwrap_or(0) == 6 && ((result.field10 >> 9) & 1) == 0 {
            flags |= 2;
        }
        let _ = flags;
        log.writes.push(1);
    }
    if b {
        get_ac(result, log);
        log.writes.push(12);
        log.writes.push(12);
    }
}

pub struct ObjA5c0 {
    pub is_selected: bool,
    pub model_name: Option<String>,
    pub model_chain: Vec<u32>,
    pub id: u32,
}
pub const TYPE_ID_TARGET: u32 = 0x0116eeec;
// 004ea5c0: name/type filtered transform writer with enabled-byte echo.
pub fn write_a5c0(obj: &ObjA5c0, state_flags: u8, checker_relevant: bool, result: Option<&SeamResult>, log: &mut WriterLog) {
    if !obj.is_selected {
        if let Some(name) = &obj.model_name {
            if name == "Arrow" {
                return;
            }
        }
    }
    if checker_relevant && obj.model_name.is_some() {
        for t in &obj.model_chain {
            if *t == TYPE_ID_TARGET {
                return;
            }
        }
    }
    if obj.id == 0 {
        return;
    }
    let result = match result {
        Some(r) => r,
        None => return,
    };
    if !obj.is_selected {
        get_tr(result, log);
        log.writes.push(12);
        log.writes.push(16);
    }
    let enabled = probe(result, log);
    if state_flags & 4 != 0 {
        log.writes.push(1);
    }
    if enabled {
        get_ac(result, log);
        log.writes.push(12);
        log.writes.push(12);
    }
}

pub struct ObjA4e0 {
    pub chain: Vec<u32>,
    pub is_selected: bool,
    pub model_name: Option<String>,
    pub model_kind_target: bool,
    pub id: u32,
}
pub struct StateA4e0 {
    pub flags: u8,
    pub enabled_count: u16,
    pub disabled_count: u16,
}
pub const TYPE_ID_KIND: u32 = 0x010f31e4;
// 004ea4e0: classification counter over looked-up results.
pub fn count_a4e0(obj: Option<&ObjA4e0>, checker_relevant: bool, result: Option<&SeamResult>, state: &mut StateA4e0, log: &mut WriterLog) {
    if let Some(o) = obj {
        if o.chain.contains(&TYPE_ID_KIND) {
            state.flags |= 8;
        }
    }
    let obj = match obj {
        Some(o) => o,
        None => return,
    };
    if !obj.is_selected {
        if let Some(name) = &obj.model_name {
            if name == "Arrow" {
                return;
            }
        }
    }
    if checker_relevant && obj.model_name.is_some() && obj.model_kind_target {
        return;
    }
    if obj.id == 0 {
        return;
    }
    let result = match result {
        Some(r) => r,
        None => return,
    };
    if obj.is_selected {
        state.flags |= 2;
    }
    if probe(result, log) {
        state.enabled_count = state.enabled_count.wrapping_add(1);
    } else {
        state.disabled_count = state.disabled_count.wrapping_add(1);
    }
}

pub struct StateAb00 {
    pub flags: u8,
    pub count_true: i32,
    pub count_false: i32,
    pub count_third: i32,
}
// 004eab00: counter variant; third count is not gated by state flags.
pub fn count_ab00(id: u32, is_selected_ref: bool, result: Option<&SeamResult>, state: &mut StateAb00, log: &mut WriterLog) {
    if id == 0 {
        return;
    }
    let result = match result {
        Some(r) => r,
        None => return,
    };
    if is_selected_ref {
        state.flags |= 2;
    }
    if probe(result, log) {
        state.count_true += 1;
    } else {
        state.count_false += 1;
    }
    if result.entry_type.unwrap_or(0) == 6 && ((result.field10 >> 9) & 1) == 0 {
        state.count_third += 1;
    }
}

pub struct Stream5130 {
    pub pos: [f32; 3],
    pub rot: [f32; 4],
    pub extra: u8,
    pub linear: [f32; 3],
    pub angular: [f32; 3],
    pub reads: Vec<u32>,
}
pub struct StateAcb0 {
    pub flags: u8,
    pub ref_pos: [f32; 3],
    pub ref_rot: [f32; 4],
}
pub struct BodyAcb0 {
    pub has_target: bool,
    pub calls: Vec<String>,
}
// 004eacb0: stream reader applying transform/velocity to a body.
pub fn read_acb0(arg1_flags: &mut u16, world_present: bool, body: Option<&mut BodyAcb0>, state: &mut StateAcb0, stream: &mut Stream5130) {
    // SetFlag(false): clear 0x40 before anything else.
    *arg1_flags &= !0x40;
    if !world_present {
        return;
    }
    let body = match body {
        Some(b) => b,
        None => return,
    };
    let (pos, rot);
    if state.flags & 2 != 0 {
        state.flags &= !2;
        pos = state.ref_pos;
        rot = state.ref_rot;
        body.calls.push("ref_transform".into());
    } else {
        stream.reads.push(12);
        pos = stream.pos;
        stream.reads.push(16);
        rot = stream.rot;
    }
    let _ = (pos, rot);
    body.calls.push("set_rot".into());
    body.calls.push("set_pos".into());
    let mut update = false;
    if state.flags & 1 != 0 {
        update = true;
    }
    if state.flags & 4 != 0 {
        stream.reads.push(1);
        let extra = stream.extra;
        if extra & 1 != 0 {
            update = true;
        }
        if extra & 2 != 0 {
            body.calls.push("set_motion_6".into());
        }
    }
    if update {
        stream.reads.push(12);
        stream.reads.push(12);
        body.calls.push("set_linear".into());
        body.calls.push("set_angular".into());
        if body.has_target {
            body.calls.push("wake".into());
            body.calls.push("target_call".into());
            body.calls.push("wake".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn res(entry: Option<u8>, probe_byte: u8, field10: u32) -> SeamResult {
        SeamResult { entry_type: entry, probe_byte, field10, pos: [0.0; 3], rot: [0.0; 4], a: [0.0; 3], c: [0.0; 3] }
    }
    #[test]
    fn tab90() {
        let st = StateAb90 { flags: 4, selected_ref: false };
        let mut log = WriterLog::new();
        write_ab90(5, false, &st, Some(&res(Some(6), 1, 0)), &mut log);
        assert_eq!(log.writes, [12, 16, 1, 12, 12]);
        let mut log = WriterLog::new();
        write_ab90(5, false, &st, Some(&res(Some(6), 1, 0x200)), &mut log);
        assert_eq!(log.writes, [12, 16, 1, 12, 12]);
        let mut log = WriterLog::new();
        write_ab90(0, false, &st, Some(&res(Some(6), 1, 0)), &mut log);
        assert!(log.writes.is_empty());
        let st0 = StateAb90 { flags: 0, selected_ref: false };
        let mut log = WriterLog::new();
        write_ab90(5, true, &st0, Some(&res(None, 0, 0)), &mut log);
        assert!(log.writes.is_empty());
        assert_eq!(log.calls, ["probe"]);
    }
    #[test]
    fn ta5c0() {
        let obj = ObjA5c0 { is_selected: false, model_name: Some("Arrow".into()), model_chain: vec![], id: 3 };
        let mut log = WriterLog::new();
        write_a5c0(&obj, 4, false, Some(&res(Some(1), 1, 0)), &mut log);
        assert!(log.writes.is_empty());
        let obj = ObjA5c0 { is_selected: false, model_name: Some("Rock".into()), model_chain: vec![TYPE_ID_TARGET], id: 3 };
        let mut log = WriterLog::new();
        write_a5c0(&obj, 4, true, Some(&res(Some(1), 1, 0)), &mut log);
        assert!(log.writes.is_empty());
        let obj = ObjA5c0 { is_selected: true, model_name: Some("Rock".into()), model_chain: vec![], id: 3 };
        let mut log = WriterLog::new();
        write_a5c0(&obj, 4, false, Some(&res(Some(1), 1, 0)), &mut log);
        assert_eq!(log.writes, [1, 12, 12]);
    }
    #[test]
    fn ta4e0() {
        let mut st = StateA4e0 { flags: 0, enabled_count: 0, disabled_count: 0 };
        let mut log = WriterLog::new();
        let obj = ObjA4e0 { chain: vec![TYPE_ID_KIND], is_selected: true, model_name: None, model_kind_target: false, id: 2 };
        count_a4e0(Some(&obj), false, Some(&res(Some(1), 0, 0)), &mut st, &mut log);
        assert_eq!(st.flags, 8 | 2);
        assert_eq!(st.disabled_count, 1);
        let obj = ObjA4e0 { chain: vec![], is_selected: false, model_name: Some("Arrow".into()), model_kind_target: false, id: 2 };
        count_a4e0(Some(&obj), false, Some(&res(Some(1), 1, 0)), &mut st, &mut log);
        assert_eq!(st.enabled_count, 0);
    }
    #[test]
    fn tab00() {
        let mut st = StateAb00 { flags: 0, count_true: 0, count_false: 0, count_third: 0 };
        let mut log = WriterLog::new();
        count_ab00(7, true, Some(&res(Some(6), 1, 0x1ff)), &mut st, &mut log);
        assert_eq!((st.flags, st.count_true, st.count_third), (2, 1, 1));
        count_ab00(7, false, Some(&res(Some(6), 0, 0x200)), &mut st, &mut log);
        assert_eq!((st.count_false, st.count_third), (1, 1));
        count_ab00(7, false, Some(&res(Some(5), 0, 0)), &mut st, &mut log);
        assert_eq!(st.count_third, 1);
    }
    #[test]
    fn tacb0() {
        let mut f = 0x40u16;
        let mut body = BodyAcb0 { has_target: true, calls: vec![] };
        let mut st = StateAcb0 { flags: 7, ref_pos: [1.0; 3], ref_rot: [0.0; 4] };
        let mut stream = Stream5130 { pos: [0.0; 3], rot: [0.0; 4], extra: 3, linear: [0.0; 3], angular: [0.0; 3], reads: vec![] };
        read_acb0(&mut f, true, Some(&mut body), &mut st, &mut stream);
        assert_eq!(f, 0);
        assert_eq!(st.flags, 5);
        assert_eq!(stream.reads, [1, 12, 12]);
        assert_eq!(body.calls, ["ref_transform", "set_rot", "set_pos", "set_motion_6", "set_linear", "set_angular", "wake", "target_call", "wake"]);
        let mut f = 0x40u16;
        let mut st = StateAcb0 { flags: 0, ref_pos: [0.0; 3], ref_rot: [0.0; 4] };
        let mut stream = Stream5130 { pos: [0.0; 3], rot: [0.0; 4], extra: 0, linear: [0.0; 3], angular: [0.0; 3], reads: vec![] };
        read_acb0(&mut f, false, None, &mut st, &mut stream);
        assert_eq!(f, 0);
        assert!(stream.reads.is_empty());
    }
}
