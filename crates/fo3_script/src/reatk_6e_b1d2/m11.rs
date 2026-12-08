//! m11: パックタスクのディスパッチ（0x006f1300）。

use crate::reatk_6e_b1d2::m10::{PackedTask, TaskFx};

/// 0x006f1300: タスク種別で分岐する巨大なディスパッチャ。
/// 種別 0/1/43 は即帰る。12 は break を持たず 13 へ落ちる（原典どおり）。
/// 未知の種別は何もしない。各ケースの呼び出し順序・引数は原典どおり。
/// ペイロードの共用体読みはスロット番号を原典と一致させている
/// （例: 種別 24 はスロット2を符号なし値と真偽値の両方で読む）。
pub fn dispatch_task(task: &PackedTask, fx: &mut dyn TaskFx) {
    let p = &task.ptrs;
    let f = &task.floats;
    let i = &task.ints;
    let u = &task.uints;
    let b = &task.bools;
    let c = &task.chars;
    match task.task_type {
        0 | 1 | 43 => {}
        2 => {
            let object = p[0];
            fx.set_object_color(object, [f[1], f[2], f[3]]);
        }
        32 => {
            fx.weapon_apply_ref(p[0], p[1]);
        }
        31 => {
            let form = fx.lookup_form(u[1]);
            if form != 0 {
                match i[0] {
                    0x1007 => fx.form_op_a(form, c[2], f[3]),
                    0x1009 => fx.form_op_b(form, c[2], f[3]),
                    0x113c => fx.form_op_c(form, f[2]),
                    0x1156 => fx.form_op_d(form, f[2]),
                    0x109e => {
                        let target = fx.lookup_form(u[2]);
                        fx.form_op_e(form, target, f[3], f[4], f[5]);
                    }
                    0x116c => fx.form_op_f(form, f[2]),
                    0x11df => {
                        let target = fx.lookup_form(u[2]);
                        fx.form_op_g(form, target, i[3]);
                    }
                    _ => {}
                }
            }
        }
        4 => {
            if fx.pending_count() > 0 {
                let count = fx.pending_count();
                fx.run_parallel_tasks(count);
                fx.clear_pending();
            }
            if fx.node_count() > 0 {
                let count = fx.node_count();
                fx.run_parallel_nodes(count);
            }
            if !fx.queue_flag() {
                fx.menu_refresh();
            }
        }
        3 => {
            fx.remove_object(p[0]);
        }
        5 => {
            let object = p[0];
            let mut test_bound = false;
            if fx.object_radius(object) == 0.0 {
                test_bound = true;
            }
            fx.prepare_object(object);
            if test_bound && fx.object_radius(object) > 0.0 {
                let form = fx.form_of_object(object);
                fx.register_object(form);
            }
            fx.release_object(object);
        }
        6 => {
            let object = p[0];
            fx.update_object(object);
            fx.release_object(object);
        }
        7 => {
            let object = p[0];
            let parent = p[1];
            fx.attach_child(parent, object, b[2]);
            fx.update_upward(object);
            if b[3] {
                fx.object_update_full(object);
            }
            fx.release_object(object);
            fx.release_object(parent);
        }
        8 => {
            let object = p[0];
            let parent = fx.object_parent(object);
            if parent != 0 {
                fx.detach_child(parent, object);
            }
            fx.release_object(object);
        }
        47 => {
            let object = p[0];
            fx.reset_object(object);
            fx.release_object(object);
        }
        9 => {
            let object = p[0];
            let scene = fx.shadow_scene(i[1]);
            if scene != 0 {
                fx.scene_add_object(scene, object);
            }
            fx.release_object(object);
        }
        10 => {
            let object = p[0];
            fx.object_update_now(object);
            fx.release_object(object);
        }
        11 => {
            let actor = p[0];
            let hit = p[1];
            let info = fx.hit_info(hit);
            fx.actor_hit(actor, info.amount, hit);
            if info.attacker != 0 {
                let info2 = fx.hit_info(hit);
                fx.attacker_hit(info2.attacker, info2.amount, hit, actor);
            }
            fx.hit_dispose(hit);
        }
        12 => {
            let form = p[0];
            if fx.form_is_explosion(form) {
                fx.form_guard_check(form);
            }
            // break なし: 種別 13 へ落ちる（原典どおり）
            let amount = f[1];
            let allow = b[2];
            if fx.form_is_actor(form) {
                fx.damage_health_fatigue(form, amount, 0.0, 0);
            } else {
                fx.damage_object(form, amount, allow);
            }
        }
        13 => {
            let form = p[0];
            let amount = f[1];
            let allow = b[2];
            if fx.form_is_actor(form) {
                fx.damage_health_fatigue(form, amount, 0.0, 0);
            } else {
                fx.damage_object(form, amount, allow);
            }
        }
        48 => {
            fx.apply_flag_to_form(p[0], b[1]);
        }
        14 => {
            let actor = p[0];
            let amount_ptr = p[1];
            let killer = fx.actor_killer(actor);
            let amount = fx.float_value(amount_ptr);
            fx.actor_kill_apply(actor, killer, amount);
            let limb = p[2];
            if limb != 0 {
                let (option, limb_id, limb_actor) = fx.limb_fields(limb);
                fx.actor_apply_limb(actor, option, limb_id, limb_actor);
                fx.release_to_pool(limb);
            }
            fx.release_to_pool(amount_ptr);
        }
        15 => {
            fx.actor_set_power(p[0], b[1], b[2]);
        }
        16 => {
            let actor = p[0];
            let point = [f[1], f[2], f[3]];
            let force = f[4];
            if actor != 0 {
                let process = fx.actor_process(actor);
                if process != 0 {
                    fx.process_push_away(process, actor, point, force);
                }
            }
        }
        17 => {
            let actor = p[0];
            let hit = p[1];
            if actor != 0 {
                fx.actor_apply_hit(actor, hit);
            }
            fx.hit_dispose(hit);
        }
        18 => {
            let effect = p[0];
            if effect != 0 {
                let owner = fx.effect_compute_owner(effect);
                fx.effect_set_owner(effect, owner);
            }
        }
        19 => {
            let object = p[0];
            if object != 0 {
                let form = fx.form_of_object(object);
                let cell = if form != 0 { fx.form_parent_cell(form) } else { 0 };
                let world = if cell != 0 { fx.cell_world(cell) } else { 0 };
                if world != 0 {
                    fx.world_add_object(world, object, true, true, 0, false);
                }
                fx.release_object(object);
            }
        }
        20 => {
            let object = p[0];
            if object != 0 {
                fx.object_add_a(object, true, true, 0);
                fx.object_add_b(object, true, false);
                fx.release_object(object);
            }
        }
        21 => {
            fx.form_set_field(p[0], p[1]);
        }
        22 => {
            let actor = p[0];
            let id = u[1];
            let mut process = fx.actor_process(actor);
            if process != 0 {
                let info = fx.process_weapon_info(process);
                if info != 0 {
                    let process2 = fx.actor_process(actor);
                    let info2 = fx.process_weapon_info(process2);
                    if fx.weapon_info_size(info2) == id {
                        fx.actor_refresh(actor);
                        process = fx.actor_process(actor);
                        if process != 0 {
                            fx.process_refresh(process, 0, 0);
                        }
                    }
                }
            }
        }
        24 => {
            fx.actor_dismember(p[0], u[1], u[2], b[2], b[3], true, false);
        }
        23 => {
            fx.form_set_3d(p[0], 0, false);
        }
        25 => {
            fx.water_apply_a(p[0], p[1], f[2]);
        }
        26 => {
            fx.water_apply_b(p[0], p[1], f[2]);
        }
        27 => {
            fx.list_add_a(p[0]);
        }
        28 => {
            fx.list_add_b(p[0]);
        }
        29 => {
            let actor = p[0];
            if actor != 0 {
                fx.actor_reset(actor);
            }
        }
        30 => {
            let form = p[0];
            if form != 0 {
                fx.door_toggle(form, b[1], b[2]);
            }
        }
        33 => {
            let form = p[0];
            let position = [f[1], f[2], f[3]];
            if form != 0 {
                fx.form_set_pos(form, position);
            }
        }
        34 => {
            let object = p[0];
            if object != 0 {
                fx.object_apply_flags(object, i[1], true, false, true);
                fx.release_object(object);
            }
        }
        35 => {
            let actor = p[0];
            if actor != 0 {
                fx.actor_set_flag(actor, b[1]);
            }
        }
        36 => {
            fx.spawn_effect(f[0], [f[1], f[2], f[3]]);
        }
        37 => {
            fx.water_ripple([f[1], f[2], f[3]], f[0]);
        }
        38 => {
            let actor = p[0];
            if actor != 0 {
                fx.actor_set_flags2(actor, b[1], b[2]);
            }
        }
        39 => {
            let actor = p[0];
            if actor != 0 {
                fx.actor_update_a(actor);
            }
        }
        40 => {
            let actor = p[0];
            if actor != 0 {
                fx.actor_update_b(actor);
            }
        }
        41 => {
            fx.form_refresh(p[0], false);
        }
        45 => {
            fx.form_animate(p[0]);
        }
        42 => {
            let form = fx.lookup_form(u[0]);
            if form != 0 && fx.form_is_reference(form) {
                fx.form_unload_3d(form);
            }
        }
        49 => {
            let object = p[0];
            fx.object_set_channels(object, c[1], c[2], c[3]);
            fx.release_object(object);
        }
        44 => {
            let actor = p[0];
            let controller = fx.actor_controller(actor);
            if controller != 0 {
                let anim = fx.actor_biped_anim(actor);
                fx.controller_set_anim(controller, anim);
                let wrapper = fx.controller_wrapper(controller);
                if wrapper != 0 {
                    fx.wrapper_apply(wrapper);
                }
                fx.controller_reset_time(controller);
                fx.controller_update_a(controller);
                fx.controller_update_b(controller);
            }
        }
        46 => {
            fx.effect_dispose(p[0]);
        }
        _ => {}
    }
}