//! m03: actor 値変更（int/float）・フレーム更新・所有者 tick。

/// 0x006fab20: int 版の値変更。av=0x16 で負 delta かつ喪失不可なら即帰り、
/// 定義の disabled（flags>>8 &1）でも即帰る。delta を調整し、旧 base を取り、
/// process があれば変更通知し、av=0x10 で負なら damage を受け、
/// dirty 0x100000 を立て、最後に (av, 旧値, delta, source) を通知する。
#[allow(clippy::too_many_arguments)]
pub fn modify_actor_value_int(
    av: u32,
    delta: i32,
    source: Option<u32>,
    can_lose: bool,
    definition_flags: u32,
    adjust_delta: &mut dyn FnMut(u32, i32, Option<u32>) -> i32,
    has_base: &mut dyn FnMut(u32) -> bool,
    base_value: &mut dyn FnMut(u32) -> f32,
    process_change: &mut dyn FnMut(u32, i32),
    on_damage: &mut dyn FnMut(Option<u32>, f32),
    set_dirty: &mut dyn FnMut(u32),
    notify_final: &mut dyn FnMut(u32, f32, f32, Option<u32>),
) {
    if av == 0x16 && delta < 0 && !can_lose {
        return;
    }
    if ((definition_flags >> 8) as u8) & 1 == 1 {
        return;
    }
    let delta = adjust_delta(av, delta, source);
    let before = if has_base(av) { base_value(av) } else { 0.0 };
    process_change(av, delta);
    if av == 0x10 && delta < 0 {
        on_damage(source, delta as f32);
    }
    set_dirty(0x100000);
    notify_final(av, before, delta as f32, source);
}

/// 0x006f5220: float 版の値変更。av=0x16 で負 delta かつ不可なら即帰り、
/// disabled でも即帰る。旧値を取り、mods へ (av, delta, 2) を適用し、
/// av=0x10 で負なら damage、changed 0x800000 を立て、process があれば通知し、
/// 最後に (av, 旧値, delta, attacker) を通知する。
/// ※ process 通知は process 存在時のみ（seam 側で存在を表す）。
#[allow(clippy::too_many_arguments)]
pub fn modify_actor_value_float(
    av: u32,
    delta: f32,
    attacker: Option<u32>,
    definition_flags: u32,
    can_lose: &mut dyn FnMut() -> bool,
    has_base: &mut dyn FnMut(u32) -> bool,
    base_value: &mut dyn FnMut(u32) -> f32,
    apply_mods: &mut dyn FnMut(u32, f32, i32),
    on_damage: &mut dyn FnMut(Option<u32>, f32),
    mark_changed: &mut dyn FnMut(u32),
    process_notify: &mut dyn FnMut(u32),
    notify_final: &mut dyn FnMut(u32, f32, f32, Option<u32>),
) {
    if av == 0x16 && delta < 0.0 && !can_lose() {
        return;
    }
    if ((definition_flags >> 8) as u8) & 1 == 1 {
        return;
    }
    let old = if has_base(av) { base_value(av) } else { 0.0 };
    apply_mods(av, delta, 2);
    if av == 0x10 && delta < 0.0 {
        on_damage(attacker, delta);
    }
    mark_changed(0x800000);
    process_notify(av);
    notify_final(av, old, delta, attacker);
}

/// フレーム更新の状態フラグ群。
#[derive(Clone, Debug, Default)]
pub struct ActorFrameState {
    pub has_process: bool,
    pub process_flag: bool,
    pub extra_flag: bool,
    pub state_code: i32,
}

/// 0x006fed80: queue モードなら queue へ (this, arg) を委譲して 0。
/// そうでなければ 3D node を取り、process とそのフラグと対象 node が揃ったときだけ
/// target を探し、enabled を (!arg && !v22c && !v230) || extra_flag で決め、
/// out を作り、controller が既存なら (arg, out, node, enabled) で呼び、
/// 無ければ生成して、arg が偽のときだけ呼ぶ。
/// 最後に stop 条件（state_code==3 || v22c || v2e8 || v230）で controller を止める。常時 0 を返す。
#[allow(clippy::too_many_arguments)]
pub fn update_actor_frame(
    queue_mode: bool,
    this_id: u32,
    arg: bool,
    state: &mut ActorFrameState,
    queue_submit: &mut dyn FnMut(u32, bool),
    get_node: &mut dyn FnMut() -> Option<u32>,
    find_target: &mut dyn FnMut(u32, u32, i32) -> Option<u32>,
    pred_a: &mut dyn FnMut() -> bool,
    pred_b: &mut dyn FnMut() -> bool,
    pred_c: &mut dyn FnMut() -> bool,
    make_out: &mut dyn FnMut() -> i32,
    extra_of: &mut dyn FnMut(u32) -> Option<u32>,
    find_controller: &mut dyn FnMut(u32, u32) -> Option<u32>,
    create_controller: &mut dyn FnMut(i32, u32, u32, bool) -> Option<u32>,
    call_controller: &mut dyn FnMut(u32, i32, i32, bool),
    stop_controller: &mut dyn FnMut(u32),
) -> i32 {
    if queue_mode {
        queue_submit(this_id, arg);
        return 0;
    }
    if let Some(node) = get_node() {
        if state.has_process && state.process_flag {
            if let Some(target) = find_target(node, 0, 1) {
                // enabled: 短絡順序どおり !arg のときだけ pred_a/pred_b を評価する
                let mut enabled = false;
                if !arg && !pred_a() && !pred_b() {
                    enabled = true;
                }
                if state.extra_flag {
                    enabled = true;
                }
                let out = make_out();
                let mut ctrl;
                if let Some(extra) = extra_of(target) {
                    if let Some(found) = find_controller(extra, target) {
                        ctrl = Some(found);
                        call_controller(found, arg as i32, out, enabled);
                    } else {
                        ctrl = create_controller(out, node, target, enabled);
                        if let (Some(c), false) = (ctrl, arg) {
                            call_controller(c, arg as i32, out, enabled);
                        }
                    }
                } else {
                    ctrl = create_controller(out, node, target, enabled);
                    if let (Some(c), false) = (ctrl, arg) {
                        call_controller(c, arg as i32, out, enabled);
                    }
                }
                let _ = &mut ctrl;
                if let Some(c) = ctrl {
                    let mut stop = state.state_code == 3;
                    if !stop {
                        stop = pred_a();
                    }
                    if !stop {
                        stop = pred_c();
                    }
                    if !stop {
                        stop = pred_b();
                    }
                    if stop {
                        stop_controller(c);
                    }
                }
            }
        }
    }
    0
}

/// 0x006fecd0: 所有者の tick。子の update、cache 取得、子の resource 処理、
/// first(dt)・middle・（flag があれば追加処理 0）・cache の後処理・second(dt)・
/// link 処理・finish の順に呼ぶ。
/// ※ resource 処理は「子に resource があり、そのフラグが真」のときだけ（seam 側で条件を畳む）。
#[allow(clippy::too_many_arguments)]
pub fn tick_owner(
    dt: f32,
    has_flag: bool,
    child_resource_ready: bool,
    has_link: bool,
    _has_cache: bool,
    child_update: &mut dyn FnMut(),
    get_cache: &mut dyn FnMut() -> Option<u32>,
    resource_process: &mut dyn FnMut(),
    first: &mut dyn FnMut(f32),
    middle: &mut dyn FnMut(),
    extra: &mut dyn FnMut(i32),
    cache_after: &mut dyn FnMut(u32),
    second: &mut dyn FnMut(f32),
    link_process: &mut dyn FnMut(),
    finish: &mut dyn FnMut(),
) {
    child_update();
    let saved = get_cache();
    if child_resource_ready {
        resource_process();
    }
    first(dt);
    middle();
    if has_flag {
        extra(0);
    }
    if let Some(cache) = saved {
        cache_after(cache);
    }
    second(dt);
    if has_link {
        link_process();
    }
    finish();
}
