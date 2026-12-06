//! m10: パックタスクの型と効果 seam（0x006f1300 用）。

/// パックタスク: 種別と共用体ペイロード（スロット 0..6）。
#[derive(Clone, Copy, Debug, Default)]
pub struct PackedTask {
    pub task_type: i32,
    pub ptrs: [usize; 6],
    pub floats: [f32; 6],
    pub ints: [i32; 6],
    pub uints: [u32; 6],
    pub bools: [bool; 6],
    pub chars: [i8; 6],
}

/// ヒット情報の読み出し結果。
#[derive(Clone, Copy, Debug)]
pub struct HitInfo {
    pub amount: f32,
    pub attacker: usize,
}

/// 0x006f1300 の効果 seam 群。未同定の呼び先は全てここへ畳む。
#[allow(clippy::too_many_arguments)]
pub trait TaskFx {
    // 汎用
    fn release_object(&mut self, object: usize);
    fn lookup_form(&mut self, id: u32) -> usize;
    fn form_of_object(&mut self, object: usize) -> usize;
    // case 2 / 32
    fn set_object_color(&mut self, object: usize, color: [f32; 3]);
    fn weapon_apply_ref(&mut self, weapon: usize, form: usize);
    // case 31 のサブコマンド
    fn form_op_a(&mut self, form: usize, c: i8, f: f32);
    fn form_op_b(&mut self, form: usize, c: i8, f: f32);
    fn form_op_c(&mut self, form: usize, f: f32);
    fn form_op_d(&mut self, form: usize, f: f32);
    fn form_op_e(&mut self, form: usize, target: usize, a: f32, b: f32, c: f32);
    fn form_op_f(&mut self, form: usize, f: f32);
    fn form_op_g(&mut self, form: usize, target: usize, i: i32);
    // case 4
    fn pending_count(&mut self) -> i32;
    fn run_parallel_tasks(&mut self, count: i32);
    fn clear_pending(&mut self);
    fn node_count(&mut self) -> i32;
    fn run_parallel_nodes(&mut self, count: i32);
    fn queue_flag(&mut self) -> bool;
    fn menu_refresh(&mut self);
    // case 3 / 5 / 6 / 47 / 10 / 34 / 49 / 20 / 19
    fn remove_object(&mut self, object: usize);
    fn object_radius(&mut self, object: usize) -> f32;
    fn prepare_object(&mut self, object: usize);
    fn register_object(&mut self, form: usize);
    fn update_object(&mut self, object: usize);
    fn reset_object(&mut self, object: usize);
    fn object_update_now(&mut self, object: usize);
    fn object_apply_flags(&mut self, object: usize, flags: i32, a: bool, b: bool, c: bool);
    fn object_set_channels(&mut self, object: usize, a: i8, b: i8, c: i8);
    fn object_add_a(&mut self, object: usize, a: bool, b: bool, c: i32);
    fn object_add_b(&mut self, object: usize, a: bool, b: bool);
    fn form_parent_cell(&mut self, form: usize) -> usize;
    fn cell_world(&mut self, cell: usize) -> usize;
    fn world_add_object(&mut self, world: usize, object: usize, a: bool, b: bool, c: i32, d: bool);
    // case 7 / 8
    fn attach_child(&mut self, parent: usize, object: usize, first: bool);
    fn update_upward(&mut self, object: usize);
    fn object_update_full(&mut self, object: usize);
    fn object_parent(&mut self, object: usize) -> usize;
    fn detach_child(&mut self, parent: usize, object: usize);
    // case 9
    fn shadow_scene(&mut self, index: i32) -> usize;
    fn scene_add_object(&mut self, scene: usize, object: usize);
    // case 11 / 17
    fn hit_info(&mut self, hit: usize) -> HitInfo;
    fn actor_hit(&mut self, actor: usize, amount: f32, hit: usize);
    fn attacker_hit(&mut self, attacker: usize, amount: f32, hit: usize, actor: usize);
    fn hit_dispose(&mut self, hit: usize);
    fn actor_apply_hit(&mut self, actor: usize, hit: usize);
    // case 12 / 13
    fn form_is_explosion(&mut self, form: usize) -> bool;
    fn form_guard_check(&mut self, form: usize);
    fn form_is_actor(&mut self, form: usize) -> bool;
    fn damage_health_fatigue(&mut self, form: usize, amount: f32, other: f32, attacker: usize);
    fn damage_object(&mut self, form: usize, amount: f32, allow_destroyed: bool);
    // case 48 / 21 / 23 / 33 / 41 / 45 / 42
    fn apply_flag_to_form(&mut self, form: usize, flag: bool);
    fn form_set_field(&mut self, form: usize, value: usize);
    fn form_set_3d(&mut self, form: usize, value: usize, flag: bool);
    fn form_set_pos(&mut self, form: usize, pos: [f32; 3]);
    fn form_refresh(&mut self, form: usize, flag: bool);
    fn form_animate(&mut self, form: usize);
    fn form_is_reference(&mut self, form: usize) -> bool;
    fn form_unload_3d(&mut self, form: usize);
    // case 14 / 15 / 16 / 22 / 24 / 29 / 35 / 38 / 39 / 40
    fn actor_killer(&mut self, actor: usize) -> usize;
    fn float_value(&mut self, ptr: usize) -> f32;
    fn limb_fields(&mut self, limb: usize) -> (i32, i32, usize);
    fn actor_apply_limb(&mut self, actor: usize, option: i32, limb: i32, actor2: usize);
    fn release_to_pool(&mut self, value: usize);
    fn actor_kill_apply(&mut self, actor: usize, killer: usize, amount: f32);
    fn actor_set_power(&mut self, actor: usize, power: bool, force: bool);
    fn actor_process(&mut self, actor: usize) -> usize;
    fn process_push_away(&mut self, process: usize, actor: usize, point: [f32; 3], force: f32);
    fn process_weapon_info(&mut self, process: usize) -> usize;
    fn weapon_info_size(&mut self, info: usize) -> u32;
    fn actor_refresh(&mut self, actor: usize);
    fn process_refresh(&mut self, process: usize, a: i32, b: i32);
    fn actor_dismember(&mut self, actor: usize, value: u32, limb: u32, flag_a: bool, dismember: bool, a: bool, b: bool);
    fn actor_reset(&mut self, actor: usize);
    fn actor_set_flag(&mut self, actor: usize, flag: bool);
    fn actor_set_flags2(&mut self, actor: usize, first: bool, second: bool);
    fn actor_update_a(&mut self, actor: usize);
    fn actor_update_b(&mut self, actor: usize);
    // case 18 / 46
    fn effect_compute_owner(&mut self, effect: usize) -> usize;
    fn effect_set_owner(&mut self, effect: usize, owner: usize);
    fn effect_dispose(&mut self, effect: usize);
    // case 25 / 26 / 37
    fn water_apply_a(&mut self, form: usize, water: usize, rate: f32);
    fn water_apply_b(&mut self, form: usize, water: usize, rate: f32);
    fn water_ripple(&mut self, point: [f32; 3], radius: f32);
    // case 27 / 28 / 30 / 36
    fn list_add_a(&mut self, form: usize);
    fn list_add_b(&mut self, form: usize);
    fn door_toggle(&mut self, form: usize, open: bool, snap: bool);
    fn spawn_effect(&mut self, level: f32, point: [f32; 3]);
    // case 44
    fn actor_controller(&mut self, actor: usize) -> usize;
    fn actor_biped_anim(&mut self, actor: usize) -> usize;
    fn controller_set_anim(&mut self, controller: usize, anim: usize);
    fn controller_wrapper(&mut self, controller: usize) -> usize;
    fn wrapper_apply(&mut self, wrapper: usize);
    fn controller_reset_time(&mut self, controller: usize);
    fn controller_update_a(&mut self, controller: usize);
    fn controller_update_b(&mut self, controller: usize);
}
