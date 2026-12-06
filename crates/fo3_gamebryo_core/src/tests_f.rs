//! Tests for band_f. Expected values derived in MAPPING.md (band F).
use crate::band_f::*;
use crate::band_f2::*;

#[derive(Default)]
struct InitMock {
    calls: Vec<String>,
    cast_result: RefId,
    create_target_result: RefId,
    create_location_result: RefId,
    warnings_ptr: Option<*mut i32>,
}
impl PackageInitSeams for InitMock {
    fn init_location(&mut self, l: RefId) {
        self.calls.push(format!("init_loc{l}"));
        if let Some(ptr) = self.warnings_ptr {
            unsafe {
                *ptr += 1;
            }
        }
    }
    fn init_target(&mut self, t: RefId) {
        self.calls.push(format!("init_tgt{t}"));
    }
    fn init_schedule(&mut self) {
        self.calls.push("init_sched".into());
    }
    fn init_idle(&mut self, i: RefId) {
        self.calls.push(format!("init_idle{i}"));
    }
    fn init_data(&mut self, d: RefId) {
        self.calls.push(format!("init_data{d}"));
    }
    fn resolve_style_id(&mut self, id: u32) -> u32 {
        id
    }
    fn cast_combat_style(&mut self, _f: u32) -> RefId {
        self.cast_result
    }
    fn report_style_missing(&mut self, _f: u32) {
        self.calls.push("report_style".into());
    }
    fn init_event(&mut self, w: u32) {
        self.calls.push(format!("ev{w}"));
    }
    fn report_warnings(&mut self) {
        self.calls.push("report_warn".into());
    }
    fn set_location_kind(&mut self, l: RefId, k: i32) {
        self.calls.push(format!("loc_kind{l}:{k}"));
    }
    fn create_target(&mut self) -> RefId {
        self.calls.push("create_tgt".into());
        self.create_target_result
    }
    fn set_target_kind(&mut self, t: RefId, k: i32) {
        self.calls.push(format!("tgt_kind{t}:{k}"));
    }
    fn create_location(&mut self) -> RefId {
        self.calls.push("create_loc".into());
        self.create_location_result
    }
    fn install_location(&mut self, l: RefId) {
        self.calls.push(format!("install{l}"));
    }
    fn delete_location(&mut self, l: RefId) {
        self.calls.push(format!("delete{l}"));
    }
    fn set_modified(&mut self, v: bool) {
        self.calls.push(format!("modified{v}"));
    }
}

fn pkg() -> PackageInit {
    PackageInit {
        deleted: false,
        location: 0,
        location2: 0,
        target: 0,
        idle: 0,
        data: 0,
        data_flag05: false,
        combat_style: 0,
        specific_flags: 0,
        pack_type: 0,
        pack_flags: 0,
        event_types: [0; 3],
    }
}

#[test]
fn init_deleted_no_calls() {
    let mut p = pkg();
    p.deleted = true;
    let mut m = InitMock::default();
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    assert!(m.calls.is_empty());
}

#[test]
fn init_plain_order() {
    let mut p = pkg();
    let mut m = InitMock::default();
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    assert_eq!(m.calls, ["init_sched", "ev0", "ev1", "ev2", "modifiedtrue"]);
    assert_eq!(p.event_types, [0, 1, 2]);
}

#[test]
fn init_both_locations() {
    let mut p = pkg();
    p.location = 3;
    p.location2 = 4;
    let mut m = InitMock::default();
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    assert_eq!(m.calls[0], "init_loc3");
    assert_eq!(m.calls[1], "init_loc4");
}

#[test]
fn init_style_cast_fail_reports() {
    let mut p = pkg();
    p.combat_style = 9;
    let mut m = InitMock {
        cast_result: 0,
        ..Default::default()
    };
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    assert!(m.calls.iter().any(|c| c == "report_style"));
    assert_eq!(p.combat_style, 0);
}

#[test]
fn init_warnings_change_sets_flag() {
    let mut p = pkg();
    p.location = 3;
    let mut w = 0;
    let mut m = InitMock {
        warnings_ptr: Some(&mut w as *mut i32),
        ..Default::default()
    };
    package_init(&mut p, &mut w, &mut m);
    assert_eq!(p.pack_flags & 0x8000, 0x8000);
    assert!(m.calls.iter().any(|c| c == "report_warn"));
}

#[test]
fn init_warnings_unchanged_no_flag() {
    let mut p = pkg();
    p.location = 3;
    let mut m = InitMock::default();
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    assert_eq!(p.pack_flags & 0x8000, 0);
}

#[test]
fn init_type9_bit1() {
    let mut p = pkg();
    p.pack_type = 9;
    p.specific_flags = 0b10;
    p.location = 3;
    let mut m = InitMock::default();
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    assert!(m.calls.iter().any(|c| c == "loc_kind3:6"));
}

#[test]
fn init_type14_creates_target() {
    let mut p = pkg();
    p.pack_type = 14;
    p.specific_flags = 0b10;
    let mut m = InitMock {
        create_target_result: 8,
        ..Default::default()
    };
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    let pos = m.calls.iter().position(|c| c == "create_tgt").unwrap();
    assert_eq!(m.calls[pos + 1], "tgt_kind8:3");
    assert_eq!(p.target, 8);
}

#[test]
fn init_type13_create_location() {
    let mut p = pkg();
    p.pack_type = 13;
    let mut m = InitMock {
        create_location_result: 6,
        ..Default::default()
    };
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    let tail: Vec<&str> = m
        .calls
        .iter()
        .map(|s| s.as_str())
        .filter(|c| {
            *c == "create_loc" || *c == "loc_kind6:6" || *c == "install6" || *c == "delete6"
        })
        .collect();
    assert_eq!(tail, ["create_loc", "loc_kind6:6", "install6", "delete6"]);
}

#[test]
fn init_type12_bit6() {
    let mut p = pkg();
    p.pack_type = 12;
    p.specific_flags = 1 << 6;
    p.location = 3;
    let mut m = InitMock::default();
    let mut w = 0;
    package_init(&mut p, &mut w, &mut m);
    assert!(m.calls.iter().any(|c| c == "loc_kind3:6"));
}

// ---- procedure select ----
#[derive(Default)]
struct ProcMock {
    form_types: Vec<(RefId, u32)>,
    obj_refs: Vec<(RefId, RefId)>,
    location_valid: bool,
    loc2: Option<Loc2Info>,
    messages: u32,
    set_type_calls: Vec<i32>,
}
impl ProcedureSeams for ProcMock {
    fn object_reference(&mut self, r: RefId) -> RefId {
        self.obj_refs
            .iter()
            .find(|(k, _)| *k == r)
            .map(|(_, v)| *v)
            .unwrap_or(0)
    }
    fn form_type(&mut self, r: RefId) -> u32 {
        self.form_types
            .iter()
            .find(|(k, _)| *k == r)
            .map(|(_, v)| *v)
            .unwrap_or(0)
    }
    fn location_valid(&mut self) -> bool {
        self.location_valid
    }
    fn location2_mode(&mut self) -> Option<Loc2Info> {
        self.loc2
    }
    fn invalid_package_message(&mut self) {
        self.messages += 1;
    }
    fn set_package_type(&mut self, t: i32) {
        self.set_type_calls.push(t);
    }
}

fn proc_pkg(pack_type: i32) -> ProcedurePkg {
    ProcedurePkg {
        pack_type,
        procedure: 0,
        target: None,
        has_location: false,
        linked_ref: 0,
    }
}

fn run(pack_type: i32) -> (ProcedurePkg, ProcMock) {
    let mut p = proc_pkg(pack_type);
    let mut m = ProcMock::default();
    package_procedure(&mut p, &mut m);
    (p, m)
}

#[test]
fn proc_simple_table() {
    for (t, expected) in [
        (5, 1),
        (6, 0),
        (3, 5),
        (4, 4),
        (15, 10),
        (28, 10),
        (18, 12),
        (20, 13),
        (21, 11),
        (23, 20),
        (26, 21),
        (27, 25),
        (7, 27),
        (8, 28),
        (16, 44),
        (9, 30),
        (29, 31),
        (22, 19),
        (10, 32),
        (24, 15),
        (30, 33),
        (31, 36),
        (12, 37),
        (13, 38),
        (32, 39),
        (33, 40),
        (14, 41),
        (34, 42),
        (35, 43),
        (36, 46),
    ] {
        let (p, _) = run(t);
        assert_eq!(p.procedure, expected, "type {t}");
    }
}

#[test]
fn proc_default_invalid() {
    let (p, m) = run(99);
    assert_eq!(p.procedure, 0);
    assert_eq!(p.pack_type, 6);
    assert_eq!(m.messages, 1);
    assert_eq!(m.set_type_calls, [6]);
}

#[test]
fn proc_type0_no_target_location_valid() {
    let mut p = proc_pkg(0);
    p.has_location = true;
    let mut m = ProcMock {
        location_valid: true,
        ..Default::default()
    };
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 1);
}

#[test]
fn proc_type0_kind0_form2a_early() {
    let mut p = proc_pkg(0);
    p.target = Some(TargetInfo {
        kind: 0,
        obj_ref: 5,
        acoustic_ref: 0,
        type2_value: 0,
    });
    let mut m = ProcMock::default();
    m.obj_refs = vec![(5, 6)];
    m.form_types = vec![(6, 0x2a)];
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 0x16);
}

#[test]
fn proc_type0_kind0_form15_has() {
    let mut p = proc_pkg(0);
    p.target = Some(TargetInfo {
        kind: 0,
        obj_ref: 5,
        acoustic_ref: 0,
        type2_value: 0,
    });
    let mut m = ProcMock::default();
    m.obj_refs = vec![(5, 6)];
    m.form_types = vec![(6, 0x15)];
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 2);
}

#[test]
fn proc_type0_kind1_form1b_not_in_list() {
    let mut p = proc_pkg(0);
    p.target = Some(TargetInfo {
        kind: 1,
        obj_ref: 0,
        acoustic_ref: 5,
        type2_value: 0,
    });
    let mut m = ProcMock::default();
    m.obj_refs = vec![(5, 6)];
    m.form_types = vec![(6, 0x1b)];
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 0x1a);
}

#[test]
fn proc_type0_kind2_type2_e() {
    let mut p = proc_pkg(0);
    p.target = Some(TargetInfo {
        kind: 2,
        obj_ref: 0,
        acoustic_ref: 0,
        type2_value: 0xe,
    });
    let mut m = ProcMock::default();
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 0x16);
}

#[test]
fn proc_type0_target_no_refs_keeps_procedure() {
    let mut p = proc_pkg(0);
    p.procedure = 55;
    p.target = Some(TargetInfo::default());
    let mut m = ProcMock::default();
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 55);
    assert_eq!(m.messages, 0);
}

#[test]
fn proc_type1_mode6() {
    let mut p = proc_pkg(1);
    p.target = Some(TargetInfo::default());
    let mut m = ProcMock {
        loc2: Some(Loc2Info {
            mode_is_6: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 7);
}

#[test]
fn proc_type1_no_loc2() {
    let mut p = proc_pkg(1);
    p.target = Some(TargetInfo::default());
    let mut m = ProcMock::default();
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 0x2d);
}

#[test]
fn proc_type1_no_target_invalid() {
    let (p, m) = run(1);
    assert_eq!(p.procedure, 0);
    assert_eq!(m.messages, 1);
}

#[test]
fn proc_type2_kind2_f() {
    let mut p = proc_pkg(2);
    p.target = Some(TargetInfo {
        kind: 2,
        obj_ref: 0,
        acoustic_ref: 0,
        type2_value: 0xf,
    });
    let mut m = ProcMock::default();
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 8);
}

#[test]
fn proc_type2_kind0_form2b() {
    let mut p = proc_pkg(2);
    p.target = Some(TargetInfo {
        kind: 0,
        obj_ref: 5,
        acoustic_ref: 0,
        type2_value: 0,
    });
    let mut m = ProcMock::default();
    m.obj_refs = vec![(5, 6)];
    m.form_types = vec![(6, 0x2b)];
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 8);
}

#[test]
fn proc_type2_kind1_acoustic_none() {
    let mut p = proc_pkg(2);
    p.target = Some(TargetInfo {
        kind: 1,
        obj_ref: 0,
        acoustic_ref: 0,
        type2_value: 0,
    });
    let mut m = ProcMock::default();
    package_procedure(&mut p, &mut m);
    assert_eq!(p.procedure, 9);
}

// ---- target resolve ----
#[derive(Default)]
struct ResolveMock {
    extra: Vec<(RefId, RefId)>,
    linked: RefId,
    flag39_set: Vec<RefId>,
    player: RefId,
    player_acoustic: RefId,
    found: RefId,
    search_calls: u32,
    flag800: bool,
    base_tex: u32,
    can_apply: bool,
    player_value: f32,
    setting: f32,
    calls: Vec<String>,
}
impl TargetResolveSeams for ResolveMock {
    fn extra_target(&mut self, r: RefId) -> RefId {
        self.extra
            .iter()
            .find(|(k, _)| *k == r)
            .map(|(_, v)| *v)
            .unwrap_or(r)
    }
    fn linked_ref(&mut self, _t: RefId) -> RefId {
        self.linked
    }
    fn flag39(&mut self, r: RefId) -> bool {
        self.flag39_set.contains(&r)
    }
    fn player(&mut self) -> RefId {
        self.player
    }
    fn player_acoustic(&mut self) -> RefId {
        self.player_acoustic
    }
    fn spatial_search(&mut self, _t: RefId, _o: bool) {
        self.search_calls += 1;
    }
    fn take_found(&mut self) -> RefId {
        let f = self.found;
        self.found = 0;
        f
    }
    fn global_flag_800(&mut self) -> bool {
        self.flag800
    }
    fn base_texture_id(&mut self, _t: RefId) -> u32 {
        self.base_tex
    }
    fn player_can_apply(&mut self, _t: RefId) -> bool {
        self.can_apply
    }
    fn player_value(&mut self) -> f32 {
        self.player_value
    }
    fn setting_value(&mut self) -> f32 {
        self.setting
    }
    fn apply_texture(&mut self, _t: RefId) {
        self.calls.push("apply_tex".into());
    }
    fn notify_apply(&mut self) {
        self.calls.push("notify".into());
    }
    fn follow(&mut self, f: RefId, t: RefId) {
        self.calls.push(format!("follow{f}>{t}"));
    }
}

fn data(kind: i32) -> TargetData {
    TargetData {
        ref_kind: kind,
        obj_ref: 0,
        acoustic_ref: 0,
        type2_ref: 0,
    }
}

#[test]
fn resolve_no_data() {
    let mut m = ResolveMock::default();
    assert_eq!(package_target_resolve(None, 0, 9, false, &mut m), 0);
}

#[test]
fn resolve_kind0_chain() {
    let mut m = ResolveMock::default();
    m.extra = vec![(5, 6)];
    let mut d = data(0);
    d.obj_ref = 5;
    assert_eq!(package_target_resolve(Some(d), 0, 9, false, &mut m), 6);
}

#[test]
fn resolve_kind1_player_acoustic() {
    let mut m = ResolveMock::default();
    m.player = 7;
    m.player_acoustic = 8;
    m.flag39_set = vec![8];
    let mut d = data(1);
    d.acoustic_ref = 8;
    assert_eq!(package_target_resolve(Some(d), 0, 9, false, &mut m), 7);
    assert_eq!(m.search_calls, 0);
}

#[test]
fn resolve_kind1_search_found() {
    let mut m = ResolveMock::default();
    m.player = 7;
    m.player_acoustic = 8;
    m.found = 12;
    let mut d = data(1);
    d.acoustic_ref = 3;
    assert_eq!(package_target_resolve(Some(d), 0, 9, false, &mut m), 12);
    assert_eq!(m.search_calls, 1);
    assert_eq!(m.found, 0);
}

#[test]
fn resolve_kind2_search() {
    let mut m = ResolveMock::default();
    m.found = 4;
    let d = data(2);
    assert_eq!(package_target_resolve(Some(d), 0, 9, false, &mut m), 4);
}

#[test]
fn resolve_post_pack1_apply_texture() {
    let mut m = ResolveMock::default();
    m.player = 7;
    m.flag39_set = vec![7];
    m.base_tex = 99;
    m.can_apply = true;
    m.player_value = 50.0;
    m.setting = 10.0;
    let mut d = data(0);
    d.obj_ref = 7;
    assert_eq!(package_target_resolve(Some(d), 1, 9, false, &mut m), 7);
    assert_eq!(m.calls, ["apply_tex", "notify"]);
}

#[test]
fn resolve_post_pack1_follow() {
    let mut m = ResolveMock::default();
    m.flag39_set = vec![5];
    let mut d = data(0);
    d.obj_ref = 5;
    package_target_resolve(Some(d), 7, 9, false, &mut m);
    assert_eq!(m.calls, ["follow5>9"]);
}

#[test]
fn resolve_post_pack2_follow() {
    let mut m = ResolveMock::default();
    m.flag39_set = vec![5];
    m.player = 7;
    let mut d = data(0);
    d.obj_ref = 5;
    package_target_resolve(Some(d), 2, 9, false, &mut m);
    assert_eq!(m.calls, ["follow9>5"]);
}

#[test]
fn resolve_post_flag800_skips() {
    let mut m = ResolveMock::default();
    m.flag39_set = vec![5];
    m.flag800 = true;
    let mut d = data(0);
    d.obj_ref = 5;
    package_target_resolve(Some(d), 1, 9, false, &mut m);
    assert!(m.calls.is_empty());
}
