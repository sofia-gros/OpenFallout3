//! Trace-derived expectations for m10/m11 (task dispatch, 0x006f1300).
use fo3_gamebryo_core::reatk_b1_6e0000d2::m10::*;
use fo3_gamebryo_core::reatk_b1_6e0000d2::m11::dispatch_task;

#[derive(Default)]
struct Rec {
    log: Vec<String>,
    radius: Vec<std::collections::VecDeque<f32>>,
    pending: i32,
    nodes: i32,
    queue_flag: bool,
    is_actor: bool,
    is_explosion: bool,
    weapon_size: u32,
}

impl TaskFx for Rec {
    fn release_object(&mut self, o: usize) { self.log.push(format!("rel:{o}")); }
    fn lookup_form(&mut self, id: u32) -> usize { self.log.push(format!("lookup:{id}")); (id as usize) + 1000 }
    fn form_of_object(&mut self, o: usize) -> usize { o + 500 }
    fn set_object_color(&mut self, o: usize, c: [f32; 3]) { self.log.push(format!("color:{o}:{:?}", c)); }
    fn weapon_apply_ref(&mut self, w: usize, f: usize) { self.log.push(format!("weapon:{w}:{f}")); }
    fn form_op_a(&mut self, f: usize, c: i8, v: f32) { self.log.push(format!("opa:{f}:{c}:{v}")); }
    fn form_op_b(&mut self, f: usize, c: i8, v: f32) { self.log.push(format!("opb:{f}:{c}:{v}")); }
    fn form_op_c(&mut self, f: usize, v: f32) { self.log.push(format!("opc:{f}:{v}")); }
    fn form_op_d(&mut self, f: usize, v: f32) { self.log.push(format!("opd:{f}:{v}")); }
    fn form_op_e(&mut self, f: usize, t: usize, a: f32, b: f32, c: f32) { self.log.push(format!("ope:{f}:{t}:{a}:{b}:{c}")); }
    fn form_op_f(&mut self, f: usize, v: f32) { self.log.push(format!("opf:{f}:{v}")); }
    fn form_op_g(&mut self, f: usize, t: usize, i: i32) { self.log.push(format!("opg:{f}:{t}:{i}")); }
    fn pending_count(&mut self) -> i32 { self.pending }
    fn run_parallel_tasks(&mut self, n: i32) { self.log.push(format!("ptasks:{n}")); }
    fn clear_pending(&mut self) { self.log.push("clear".into()); }
    fn node_count(&mut self) -> i32 { self.nodes }
    fn run_parallel_nodes(&mut self, n: i32) { self.log.push(format!("pnodes:{n}")); }
    fn queue_flag(&mut self) -> bool { self.queue_flag }
    fn menu_refresh(&mut self) { self.log.push("mrefresh".into()); }
    fn remove_object(&mut self, o: usize) { self.log.push(format!("remove:{o}")); }
    fn object_radius(&mut self, _o: usize) -> f32 { self.radius.first_mut().and_then(|q| q.pop_front()).unwrap_or(0.0) }
    fn prepare_object(&mut self, o: usize) { self.log.push(format!("prep:{o}")); }
    fn register_object(&mut self, f: usize) { self.log.push(format!("reg:{f}")); }
    fn update_object(&mut self, o: usize) { self.log.push(format!("upd:{o}")); }
    fn reset_object(&mut self, o: usize) { self.log.push(format!("reset:{o}")); }
    fn object_update_now(&mut self, o: usize) { self.log.push(format!("updnow:{o}")); }
    fn object_apply_flags(&mut self, o: usize, f: i32, a: bool, b: bool, c: bool) { self.log.push(format!("oflags:{o}:{f}:{a}:{b}:{c}")); }
    fn object_set_channels(&mut self, o: usize, a: i8, b: i8, c: i8) { self.log.push(format!("chan:{o}:{a}:{b}:{c}")); }
    fn object_add_a(&mut self, o: usize, _a: bool, _b: bool, _c: i32) { self.log.push(format!("adda:{o}")); }
    fn object_add_b(&mut self, o: usize, _a: bool, _b: bool) { self.log.push(format!("addb:{o}")); }
    fn form_parent_cell(&mut self, _f: usize) -> usize { 60 }
    fn cell_world(&mut self, _c: usize) -> usize { 61 }
    fn world_add_object(&mut self, w: usize, o: usize, _a: bool, _b: bool, _c: i32, _d: bool) { self.log.push(format!("wadd:{w}:{o}")); }
    fn attach_child(&mut self, p: usize, o: usize, f: bool) { self.log.push(format!("attach:{p}:{o}:{f}")); }
    fn update_upward(&mut self, o: usize) { self.log.push(format!("upw:{o}")); }
    fn object_update_full(&mut self, o: usize) { self.log.push(format!("ufull:{o}")); }
    fn object_parent(&mut self, _o: usize) -> usize { 70 }
    fn detach_child(&mut self, p: usize, o: usize) { self.log.push(format!("detach:{p}:{o}")); }
    fn shadow_scene(&mut self, i: i32) -> usize { self.log.push(format!("scene:{i}")); 80 }
    fn scene_add_object(&mut self, s: usize, o: usize) { self.log.push(format!("sadd:{s}:{o}")); }
    fn hit_info(&mut self, _h: usize) -> HitInfo { HitInfo { amount: 2.5, attacker: 90 } }
    fn actor_hit(&mut self, a: usize, amt: f32, _h: usize) { self.log.push(format!("ahit:{a}:{amt}")); }
    fn attacker_hit(&mut self, at: usize, amt: f32, _h: usize, a: usize) { self.log.push(format!("thit:{at}:{amt}:{a}")); }
    fn hit_dispose(&mut self, h: usize) { self.log.push(format!("hdis:{h}")); }
    fn actor_apply_hit(&mut self, a: usize, h: usize) { self.log.push(format!("aahit:{a}:{h}")); }
    fn form_is_explosion(&mut self, _f: usize) -> bool { self.is_explosion }
    fn form_guard_check(&mut self, f: usize) { self.log.push(format!("guard:{f}")); }
    fn form_is_actor(&mut self, _f: usize) -> bool { self.is_actor }
    fn damage_health_fatigue(&mut self, f: usize, a: f32, _o: f32, _at: usize) { self.log.push(format!("dhf:{f}:{a}")); }
    fn damage_object(&mut self, f: usize, a: f32, al: bool) { self.log.push(format!("dobj:{f}:{a}:{al}")); }
    fn apply_flag_to_form(&mut self, f: usize, fl: bool) { self.log.push(format!("fflag:{f}:{fl}")); }
    fn form_set_field(&mut self, f: usize, v: usize) { self.log.push(format!("fset:{f}:{v}")); }
    fn form_set_3d(&mut self, f: usize, _v: usize, _fl: bool) { self.log.push(format!("f3d:{f}")); }
    fn form_set_pos(&mut self, f: usize, p: [f32; 3]) { self.log.push(format!("fpos:{f}:{:?}", p)); }
    fn form_refresh(&mut self, f: usize, _fl: bool) { self.log.push(format!("fref:{f}")); }
    fn form_animate(&mut self, f: usize) { self.log.push(format!("fanim:{f}")); }
    fn form_is_reference(&mut self, _f: usize) -> bool { true }
    fn form_unload_3d(&mut self, f: usize) { self.log.push(format!("funload:{f}")); }
    fn actor_killer(&mut self, _a: usize) -> usize { 95 }
    fn float_value(&mut self, _p: usize) -> f32 { 4.5 }
    fn limb_fields(&mut self, _l: usize) -> (i32, i32, usize) { (1, 2, 96) }
    fn actor_apply_limb(&mut self, a: usize, o: i32, l: i32, a2: usize) { self.log.push(format!("limb:{a}:{o}:{l}:{a2}")); }
    fn release_to_pool(&mut self, v: usize) { self.log.push(format!("pool:{v}")); }
    fn actor_kill_apply(&mut self, a: usize, k: usize, amt: f32) { self.log.push(format!("kill:{a}:{k}:{amt}")); }
    fn actor_set_power(&mut self, a: usize, p: bool, f: bool) { self.log.push(format!("power:{a}:{p}:{f}")); }
    fn actor_process(&mut self, _a: usize) -> usize { 97 }
    fn process_push_away(&mut self, p: usize, a: usize, pt: [f32; 3], f: f32) { self.log.push(format!("push:{p}:{a}:{:?}:{f}", pt)); }
    fn process_weapon_info(&mut self, _p: usize) -> usize { 98 }
    fn weapon_info_size(&mut self, _i: usize) -> u32 { self.weapon_size }
    fn actor_refresh(&mut self, a: usize) { self.log.push(format!("aref:{a}")); }
    fn process_refresh(&mut self, p: usize, _a: i32, _b: i32) { self.log.push(format!("pref:{p}")); }
    fn actor_dismember(&mut self, a: usize, v: u32, l: u32, fa: bool, d: bool, _x: bool, _y: bool) { self.log.push(format!("dism:{a}:{v}:{l}:{fa}:{d}")); }
    fn actor_reset(&mut self, a: usize) { self.log.push(format!("areset:{a}")); }
    fn actor_set_flag(&mut self, a: usize, f: bool) { self.log.push(format!("aflag:{a}:{f}")); }
    fn actor_set_flags2(&mut self, a: usize, x: bool, y: bool) { self.log.push(format!("aflags:{a}:{x}:{y}")); }
    fn actor_update_a(&mut self, a: usize) { self.log.push(format!("aupda:{a}")); }
    fn actor_update_b(&mut self, a: usize) { self.log.push(format!("aupdb:{a}")); }
    fn effect_compute_owner(&mut self, _e: usize) -> usize { 99 }
    fn effect_set_owner(&mut self, e: usize, o: usize) { self.log.push(format!("eowner:{e}:{o}")); }
    fn effect_dispose(&mut self, e: usize) { self.log.push(format!("edis:{e}")); }
    fn water_apply_a(&mut self, f: usize, w: usize, r: f32) { self.log.push(format!("watera:{f}:{w}:{r}")); }
    fn water_apply_b(&mut self, f: usize, w: usize, r: f32) { self.log.push(format!("waterb:{f}:{w}:{r}")); }
    fn water_ripple(&mut self, p: [f32; 3], r: f32) { self.log.push(format!("ripple:{:?}:{r}", p)); }
    fn list_add_a(&mut self, f: usize) { self.log.push(format!("lista:{f}")); }
    fn list_add_b(&mut self, f: usize) { self.log.push(format!("listb:{f}")); }
    fn door_toggle(&mut self, f: usize, o: bool, s: bool) { self.log.push(format!("door:{f}:{o}:{s}")); }
    fn spawn_effect(&mut self, l: f32, p: [f32; 3]) { self.log.push(format!("spawn:{l}:{:?}", p)); }
    fn actor_controller(&mut self, _a: usize) -> usize { 55 }
    fn actor_biped_anim(&mut self, _a: usize) -> usize { 56 }
    fn controller_set_anim(&mut self, c: usize, a: usize) { self.log.push(format!("canim:{c}:{a}")); }
    fn controller_wrapper(&mut self, _c: usize) -> usize { 57 }
    fn wrapper_apply(&mut self, w: usize) { self.log.push(format!("wrap:{w}")); }
    fn controller_reset_time(&mut self, c: usize) { self.log.push(format!("ctime:{c}")); }
    fn controller_update_a(&mut self, c: usize) { self.log.push(format!("cupda:{c}")); }
    fn controller_update_b(&mut self, c: usize) { self.log.push(format!("cupdb:{c}")); }
}

fn task(t: i32) -> PackedTask {
    let mut k = PackedTask::default();
    k.task_type = t;
    k
}

#[test]
fn dispatch_noop_types() {
    for t in [0, 1, 43, 99] {
        let mut fx = Rec::default();
        dispatch_task(&task(t), &mut fx);
        assert!(fx.log.is_empty(), "type {t}");
    }
}

#[test]
fn dispatch_case2_color() {
    let mut k = task(2);
    k.ptrs[0] = 10;
    k.floats[1] = 0.1;
    k.floats[2] = 0.2;
    k.floats[3] = 0.3;
    let mut fx = Rec::default();
    dispatch_task(&k, &mut fx);
    assert_eq!(fx.log, ["color:10:[0.1, 0.2, 0.3]"]);
}

#[test]
fn dispatch_case31_subcommand() {
    let mut k = task(31);
    k.uints[1] = 77;
    k.ints[0] = 0x1007;
    k.chars[2] = 3;
    k.floats[3] = 1.5;
    let mut fx = Rec::default();
    dispatch_task(&k, &mut fx);
    assert_eq!(fx.log, ["lookup:77", "opa:1077:3:1.5"]);
    // unknown subcommand: lookup only
    let mut k2 = task(31);
    k2.uints[1] = 77;
    k2.ints[0] = 0x9999;
    let mut fx2 = Rec::default();
    dispatch_task(&k2, &mut fx2);
    assert_eq!(fx2.log, ["lookup:77"]);
}

#[test]
fn dispatch_case12_falls_through_to_13() {
    let mut k = task(12);
    k.ptrs[0] = 10;
    k.floats[1] = 7.0;
    k.bools[2] = true;
    let mut fx = Rec { is_explosion: true, is_actor: false, ..Default::default() };
    dispatch_task(&k, &mut fx);
    assert_eq!(fx.log, ["guard:10", "dobj:10:7:true"]);
}

#[test]
fn dispatch_case5_radius_transition() {
    let mut k = task(5);
    k.ptrs[0] = 10;
    let mut fx = Rec::default();
    fx.radius = vec![std::collections::VecDeque::from(vec![0.0, 2.0])];
    dispatch_task(&k, &mut fx);
    assert_eq!(fx.log, ["prep:10", "reg:510", "rel:10"]);
    // radius nonzero first: no registration
    let mut fx2 = Rec::default();
    fx2.radius = vec![std::collections::VecDeque::from(vec![1.0])];
    dispatch_task(&k, &mut fx2);
    assert_eq!(fx2.log, ["prep:10", "rel:10"]);
}

#[test]
fn dispatch_case4_branches() {
    let mut fx = Rec { pending: 3, nodes: 0, queue_flag: false, ..Default::default() };
    dispatch_task(&task(4), &mut fx);
    assert_eq!(fx.log, ["ptasks:3", "clear", "mrefresh"]);
}

#[test]
fn dispatch_case22_weapon_match() {
    let mut k = task(22);
    k.ptrs[0] = 10;
    k.uints[1] = 8;
    let mut fx = Rec { weapon_size: 8, ..Default::default() };
    dispatch_task(&k, &mut fx);
    assert_eq!(fx.log, ["aref:10", "pref:97"]);
    let mut fx2 = Rec { weapon_size: 9, ..Default::default() };
    dispatch_task(&k, &mut fx2);
    assert!(fx2.log.is_empty());
}

#[test]
fn dispatch_case44_controller() {
    let mut k = task(44);
    k.ptrs[0] = 10;
    let mut fx = Rec::default();
    dispatch_task(&k, &mut fx);
    assert_eq!(fx.log, ["canim:55:56", "wrap:57", "ctime:55", "cupda:55", "cupdb:55"]);
}

#[test]
fn dispatch_case11_hit() {
    let mut k = task(11);
    k.ptrs[0] = 10;
    k.ptrs[1] = 20;
    let mut fx = Rec::default();
    dispatch_task(&k, &mut fx);
    assert_eq!(fx.log, ["ahit:10:2.5", "thit:90:2.5:10", "hdis:20"]);
}
