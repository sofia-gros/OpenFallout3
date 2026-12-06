//! d03 のトレース期待値（本体トレースだけから実装より先に記述）。
//! 対象: 0x0047d610, 0x00460340, 0x00471830。
use fo3_gamebryo_core::reatk_b1_460000d::d03::*;
use fo3_gamebryo_core::reatk_b1_460000d::d03b::*;

// ---------- 0x0047d610 ----------

#[derive(Default)]
struct CostRec {
    log: Vec<String>,
    skill: u16,
    global_setting: f32,
    mult_a: f32,
    mult_b: f32,
    perk_add: f32,
    mode1: f32,
    wealth: u32,
}

impl CostSeams for CostRec {
    fn skill_level(&mut self, _form: usize) -> u16 { self.log.push("skill".into()); self.skill }
    fn combine_value(&mut self, value: f32, skill: f32, base: f32) -> f32 {
        self.log.push(format!("combine_value:{value}:{skill}:{base}"));
        value + skill + base
    }
    fn global_setting(&mut self) -> f32 { self.log.push("global_setting".into()); self.global_setting }
    fn player_mult_a(&mut self, _actor: usize) -> f32 { self.mult_a }
    fn player_mult_b(&mut self, _actor: usize) -> f32 { self.mult_b }
    fn apply_perk_entry(&mut self, id: i32, who: usize, _form: usize, value: &mut f32) {
        self.log.push(format!("perk:{id}:{who}"));
        *value += self.perk_add;
    }
    fn round_value(&mut self, v: f32) -> f32 { v.round() }
    fn combine2(&mut self, a: f32, b: f32) -> f32 { self.log.push(format!("combine2:{a}:{b}")); a + b }
    fn cost_mode1(&mut self) -> f32 { self.log.push("mode1".into()); self.mode1 }
    fn actor_wealth(&mut self, _actor: usize) -> u32 { self.wealth }
}

fn bare_form() -> FormInfo {
    FormInfo { value: None, is_magic: false, magic_base: 0.0, enchantment: None, type_id: 0 }
}

#[test]
fn cost_no_value_no_magic_is_zero() {
    let mut rec = CostRec::default();
    let f = bare_form();
    assert_eq!(item_cost(1, &f, false, 2, false, 3, &mut rec), 0.0);
    assert!(rec.log.is_empty());
}

#[test]
fn cost_plain_value_then_mode1_combine() {
    let mut rec = CostRec { mode1: 10.0, ..Default::default() };
    let mut f = bare_form();
    f.value = Some(50);
    assert_eq!(item_cost(1, &f, false, 2, false, 3, &mut rec), 60.0);
}

#[test]
fn cost_ench_type3_sums_effect_costs() {
    let mut rec = CostRec { global_setting: 4.0, ..Default::default() };
    let mut f = bare_form();
    f.value = Some(100);
    f.enchantment = Some(EnchInfo {
        ench_type: 3,
        effects_base: 0.0,
        effects: vec![
            EffectItemData { setting: EffectSettingData { cost: 2.0, flag8: false }, magnitude: 3 },
            EffectItemData { setting: EffectSettingData { cost: 5.0, flag8: true }, magnitude: 999 },
        ],
    });
    // 100 + 2*3 + 5*4(global) = 126; combine2 は mode1=0 で +0
    assert_eq!(item_cost(1, &f, false, 2, false, 3, &mut rec), 126.0);
}

#[test]
fn cost_ench_type3_zero_value_skips_effects() {
    let mut rec = CostRec::default();
    let mut f = bare_form();
    f.value = Some(0);
    f.enchantment = Some(EnchInfo {
        ench_type: 3,
        effects_base: 0.0,
        effects: vec![EffectItemData { setting: EffectSettingData { cost: 7.0, flag8: false }, magnitude: 3 }],
    });
    assert_eq!(item_cost(1, &f, false, 2, false, 3, &mut rec), 0.0);
    assert!(!rec.log.iter().any(|l| l == "global_setting"));
}

#[test]
fn cost_ench_other_type_form19_adds_value() {
    let mut rec = CostRec::default();
    let mut f = bare_form();
    f.value = Some(30);
    f.type_id = 0x19;
    f.enchantment = Some(EnchInfo { ench_type: 1, effects_base: 8.0, effects: vec![] });
    assert_eq!(item_cost(1, &f, false, 2, false, 3, &mut rec), 30.0);
}

#[test]
fn cost_ench_other_type_uses_combine_value() {
    let mut rec = CostRec { skill: 5, ..Default::default() };
    let mut f = bare_form();
    f.value = Some(30);
    f.type_id = 0x20;
    f.enchantment = Some(EnchInfo { ench_type: 1, effects_base: 8.0, effects: vec![] });
    // combine_value = 30 + 5 + 8 = 43
    assert_eq!(item_cost(1, &f, false, 2, false, 3, &mut rec), 43.0);
}

#[test]
fn cost_magic_only_uses_magic_base() {
    let mut rec = CostRec::default();
    let mut f = bare_form();
    f.is_magic = true;
    f.magic_base = 77.0;
    assert_eq!(item_cost(1, &f, false, 2, false, 3, &mut rec), 77.0);
}

#[test]
fn cost_player_perks_floor_is_original() {
    let mut rec = CostRec { mult_a: 0.5, ..Default::default() };
    let mut f = bare_form();
    f.value = Some(100);
    // 100*0.5=50 → perk +0 → round 50 → max(50, orig 100) = 100
    assert_eq!(item_cost(1, &f, true, 2, true, 3, &mut rec), 100.0);
    assert!(rec.log.contains(&"perk:17:3".to_string()));
}

#[test]
fn cost_npc_perks_capped_by_original_and_wealth() {
    let mut rec = CostRec { mult_b: 3.0, mode1: 0.0, wealth: 80, ..Default::default() };
    let mut f = bare_form();
    f.value = Some(100);
    // 300 → combine2 +0 → perk +0 → round → min(300, orig 100)=100 → min(100, wealth 80)=80
    assert_eq!(item_cost(1, &f, true, 2, false, 3, &mut rec), 80.0);
    assert!(rec.log.contains(&"perk:17:2".to_string()));
}

// ---------- 0x00460340 ----------

#[derive(Default)]
struct ResetRec {
    log: Vec<String>,
    check_value: i32,
    notify_sets_114: Option<u8>,
    query_result: i32,
}

impl ResetSeams for ResetRec {
    fn check(&mut self) -> i32 { self.check_value }
    fn notify(&mut self, index: i32, _value: f32, field114: &mut u8) {
        self.log.push(format!("notify:{index}"));
        if let Some(v) = self.notify_sets_114 { *field114 = v; }
    }
    fn anim_fade(&mut self, _anim: usize, target: usize, _v: f32) { self.log.push(format!("fade:{target}")); }
    fn act_stop(&mut self, act: usize, _v: f32, _f: i32) { self.log.push(format!("stop:{act}")); }
    fn cleanup2(&mut self) { self.log.push("cleanup2".into()); }
    fn reset_resource(&mut self, _res: &mut Option<ResObj>) { self.log.push("reset_res".into()); }
    fn query_ref(&mut self, ptr_plus4: usize) -> i32 { self.log.push(format!("query:{ptr_plus4}")); self.query_result }
    fn res_release(&mut self, res: usize) { self.log.push(format!("release:{res}")); }
    fn anim_set_ease(&mut self, anim: usize, _v: f32) { self.log.push(format!("ease:{anim}")); }
    fn heap_free(&mut self, ptr: Option<usize>) { self.log.push(format!("free:{ptr:?}")); }
}

#[test]
fn reset_check_one_skips_conditional_notifies() {
    let mut st = ResetState::default();
    let mut rec = ResetRec { check_value: 1, ..Default::default() };
    reset_state(&mut st, &mut rec);
    assert_eq!(rec.log, vec!["notify:1", "notify:3", "notify:5", "notify:6", "cleanup2"]);
}

#[test]
fn reset_check_zero_full_notify_order() {
    let mut st = ResetState::default();
    let mut rec = ResetRec { check_value: 0, ..Default::default() };
    reset_state(&mut st, &mut rec);
    assert_eq!(rec.log[..7], ["notify:7", "notify:0", "notify:1", "notify:2", "notify:3", "notify:5", "notify:6"]);
}

#[test]
fn reset_notify_side_effect_on_114_suppresses_zero() {
    let mut st = ResetState::default();
    let mut rec = ResetRec { check_value: 0, notify_sets_114: Some(3), ..Default::default() };
    reset_state(&mut st, &mut rec);
    assert_eq!(rec.log[0], "notify:7");
    assert_eq!(rec.log[1], "notify:1");
    assert_eq!(st.field114, 3);
}

#[test]
fn reset_act_and_resource_paths() {
    let mut st = ResetState {
        anim: Some(9),
        act_f0: Some(ActState { id: 20, field44_present: true, field58: Some(21) }),
        act_fc: Some(ActState { id: 30, field44_present: true, field58: Some(31) }),
        res118: Some(ResObj { id: 40 }),
        res11c: None,
        list128: vec![Some(51), None, Some(53)],
        ..Default::default()
    };
    let mut rec = ResetRec { check_value: 1, query_result: 0, ..Default::default() };
    reset_state(&mut st, &mut rec);
    assert!(rec.log.contains(&"fade:21".to_string()));
    assert!(rec.log.contains(&"stop:20".to_string()));
    // fc は代入で消えた直後に判定されるため fade/stop は呼ばれない
    assert!(!rec.log.contains(&"stop:30".to_string()));
    assert!(rec.log.contains(&"query:44".to_string()));
    assert!(rec.log.contains(&"release:40".to_string()));
    assert!(st.res118.is_none() && st.act_f0.is_none() && st.act_fc.is_none());
    assert_eq!((st.field54, st.fielda4, st.field6c), (0xff, 0xff, -1));
    assert_eq!((st.field5a, st.fieldaa, st.field78), (0xff, 0xff, -1));
    assert!(rec.log.contains(&"ease:9".to_string()));
    assert!(rec.log.contains(&"free:Some(51)".to_string()) && rec.log.contains(&"free:None".to_string()));
    assert!(st.list128_cleared);
}

#[test]
fn reset_query_nonzero_skips_release_but_clears() {
    let mut st = ResetState { res118: Some(ResObj { id: 40 }), ..Default::default() };
    let mut rec = ResetRec { check_value: 1, query_result: 2, ..Default::default() };
    reset_state(&mut st, &mut rec);
    assert!(!rec.log.iter().any(|l| l.starts_with("release")));
    assert!(st.res118.is_none());
}

// ---------- 0x00471830 ----------

#[derive(Default)]
struct AttachRec {
    log: Vec<String>,
    sources: Vec<Option<usize>>,
    extras: Vec<Option<ExtraInfo>>,
    root_children: Vec<Option<usize>>,
    children: Vec<Option<usize>>,
    x: Option<XInfo>,
    names: Vec<String>,
    scales: Vec<f32>,
    tick: u32,
    current_root: usize,
    special: usize,
    t: Option<TInfo>,
    q_flags_value: i32,
    interned: usize,
}

impl AttachSeams for AttachRec {
    fn lookup_extra_source(&mut self, node: usize, _key: usize) -> Option<usize> {
        self.log.push(format!("lookup:{node}"));
        self.sources.pop().flatten()
    }
    fn extra_from(&mut self, _src: usize) -> Option<ExtraInfo> { self.extras.pop().flatten() }
    fn find_root_child(&mut self, _root: usize, name: &str, _f: i32) -> Option<usize> {
        self.log.push(format!("find_root:{name}"));
        self.root_children.pop().flatten()
    }
    fn find_child(&mut self, _node: usize, token: usize, _f: i32) -> Option<usize> {
        self.log.push(format!("find_child:{token:x}"));
        self.children.pop().flatten()
    }
    fn get_x(&mut self, _root: usize) -> Option<XInfo> { self.x.clone() }
    fn notify_attach(&mut self, obj: usize) { self.log.push(format!("notify_attach:{obj}")); }
    fn log_error(&mut self, fmt_token: usize, args: &[String]) {
        self.log.push(format!("error:{fmt_token:x}:{}", args.join(",")));
    }
    fn node_name(&mut self, _node: usize) -> String { self.names.pop().unwrap_or_default() }
    fn node_scale(&mut self, _node: usize) -> f32 { self.scales.pop().unwrap_or(1.0) }
    fn node_set_scale(&mut self, node: usize, v: f32) { self.log.push(format!("set_scale:{node}:{v}")); }
    fn node_or_flags(&mut self, node: usize, bits: u32) { self.log.push(format!("or_flags:{node}:{bits}")); }
    fn attach_child(&mut self, parent: usize, child: usize, _f: i32) { self.log.push(format!("attach:{parent}:{child}")); }
    fn node_update(&mut self, node: usize, time: f32, _flags: [bool; 5], _a: i32) { self.log.push(format!("update:{node}:{time}")); }
    fn global_tick(&mut self) -> u32 { self.tick }
    fn singleton_register(&mut self, obj: usize) { self.log.push(format!("register:{obj}")); }
    fn refresh_node(&mut self, node: usize, _a: i32) { self.log.push(format!("refresh:{node}")); }
    fn node_update_world(&mut self, node: usize) { self.log.push(format!("world:{node}")); }
    fn sub_init_a(&mut self, obj: usize) { self.log.push(format!("sub_a:{obj}")); }
    fn sub_init_b(&mut self, obj: usize) { self.log.push(format!("sub_b:{obj}")); }
    fn current_root(&mut self, _a: i32) -> usize { self.current_root }
    fn intern(&mut self, _token: usize) -> usize { self.interned }
    fn intern_release(&mut self, ptr: usize) { self.log.push(format!("intern_release:{ptr}")); }
    fn special_node(&mut self, _a: i32) -> usize { self.special }
    fn finish_two(&mut self, obj: usize, _a: i32, _b: i32) { self.log.push(format!("finish_two:{obj}")); }
    fn finish_four(&mut self, obj: usize, _a: i32, _b: i32, _c: i32, _d: i32) { self.log.push(format!("finish_four:{obj}")); }
    fn get_t(&mut self, _obj: usize) -> Option<TInfo> { self.t.clone() }
    fn q_flags(&mut self, _q: usize) -> i32 { self.q_flags_value }
}

#[test]
fn attach_no_source_logs_error_and_finishes() {
    let mut rec = AttachRec { sources: vec![None, None], names: vec!["objname".into()], ..Default::default() };
    attach_node(1, 2, Some(3), None, 0, &mut rec);
    assert!(rec.log.iter().any(|l| l.starts_with("error:dbfdb8:objname")), "{:?}", rec.log);
    assert!(rec.log.contains(&"finish_four:2".to_string()));
}

#[test]
fn attach_parent_found_full_flow() {
    let mut rec = AttachRec {
        // lookup は flag 側で成功させる: pop 順で obj 側は使われない
        sources: vec![Some(50)],
        extras: vec![Some(ExtraInfo { name: "pname".into() })],
        root_children: vec![Some(60)],
        // find_child は bp→scb の順に呼ばれる…原典は scb が先。pop 順: bp 用, scb 用
        children: vec![None, Some(70)],
        scales: vec![2.5],
        tick: 123,
        names: vec![],
        ..Default::default()
    };
    attach_node(1, 2, Some(3), None, 0, &mut rec);
    assert!(rec.log.contains(&"attach:60:2".to_string()));
    assert!(rec.log.contains(&"update:2:123".to_string()));
    assert!(rec.log.contains(&"register:2".to_string()));
    assert!(rec.log.contains(&"attach:60:70".to_string()));
    assert!(rec.log.contains(&"refresh:60".to_string()));
    assert!(rec.log.contains(&"world:70".to_string()));
    assert!(rec.log.contains(&"sub_a:2".to_string()) && rec.log.contains(&"sub_b:2".to_string()));
}

#[test]
fn attach_missing_parent_special_x_notifies() {
    let mut rec = AttachRec {
        sources: vec![Some(50)],
        extras: vec![Some(ExtraInfo { name: "pname".into() })],
        root_children: vec![None],
        x: Some(XInfo { field1c: Some(XInner { field04: 0x2b }) }),
        ..Default::default()
    };
    attach_node(1, 2, None, None, 0, &mut rec);
    assert!(rec.log.contains(&"notify_attach:2".to_string()));
}

#[test]
fn attach_missing_parent_logs_error() {
    let mut rec = AttachRec {
        sources: vec![Some(50)],
        extras: vec![Some(ExtraInfo { name: "pname".into() })],
        root_children: vec![None],
        x: None,
        names: vec!["objname".into()],
        ..Default::default()
    };
    attach_node(1, 2, None, None, 0, &mut rec);
    assert!(rec.log.iter().any(|l| l.starts_with("error:dbfe30:pname,objname")), "{:?}", rec.log);
}

#[test]
fn attach_bp_current_root_sets_flag() {
    let mut rec = AttachRec {
        sources: vec![None, None],
        names: vec!["objname".into()],
        children: vec![Some(80)],
        current_root: 1,
        ..Default::default()
    };
    attach_node(1, 2, None, None, 0, &mut rec);
    assert!(rec.log.contains(&"or_flags:80:1".to_string()));
    assert!(!rec.log.iter().any(|l| l.starts_with("set_scale")));
}

#[test]
fn attach_bp_other_root_sets_abs_scale_and_reparents() {
    let mut rec = AttachRec {
        sources: vec![Some(90), None],
        extras: vec![Some(ExtraInfo { name: "qname".into() })],
        root_children: vec![Some(95)],
        children: vec![Some(80)],
        current_root: 999,
        interned: 4242,
        names: vec!["objname".into()],
        ..Default::default()
    };
    attach_node(1, 2, None, None, 0, &mut rec);
    // scale は親なしで 1.0 → set_scale は 1
    assert!(rec.log.contains(&"set_scale:80:1".to_string()), "{:?}", rec.log);
    assert!(rec.log.contains(&"attach:95:80".to_string()));
    assert!(rec.log.contains(&"intern_release:4242".to_string()));
}

#[test]
fn attach_special_a3_returns_early() {
    let mut rec = AttachRec {
        sources: vec![None, None],
        names: vec!["objname".into()],
        special: 55,
        ..Default::default()
    };
    attach_node(1, 2, None, Some(55), 5, &mut rec);
    assert!(rec.log.contains(&"finish_two:2".to_string()));
    assert!(!rec.log.contains(&"finish_four:2".to_string()));
}

#[test]
fn attach_a4_five_missing_t_logs() {
    let mut rec = AttachRec {
        sources: vec![None, None],
        names: vec!["objname".into(), "objname".into()],
        ..Default::default()
    };
    attach_node(1, 2, None, None, 5, &mut rec);
    assert!(rec.log.iter().any(|l| l.starts_with("error:dbfcf8")), "{:?}", rec.log);
    assert!(rec.log.contains(&"finish_four:2".to_string()));
}

#[test]
fn attach_a4_five_broken_chain_and_kind_logs() {
    let t = TInfo { field10: Some(QInfo { id: 7, field08: None }) };
    let mut rec = AttachRec {
        sources: vec![None, None],
        names: vec!["objname".into(), "objname".into(), "objname".into()],
        t: Some(t),
        q_flags_value: 3,
        ..Default::default()
    };
    attach_node(1, 2, None, None, 5, &mut rec);
    assert!(rec.log.iter().any(|l| l.starts_with("error:dbfd74")), "{:?}", rec.log);
    assert!(rec.log.iter().any(|l| l.starts_with("error:dbfd30")), "{:?}", rec.log);
}
