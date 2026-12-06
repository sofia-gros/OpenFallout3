//! バッチ26: アニメーション時刻、値の減算、登録解除、セル再設定、プロセス後処理。

/// VA 00767bf0: アニメーション時刻の前進。内部が有効なら要素を引き、
/// 経過フレーム数から補間値を計算して適用し、時刻を進める。
#[allow(clippy::too_many_arguments)]
pub fn advance_animation_time(
    flag: bool,
    inner: Option<usize>,
    clock_now: u32,
    mut get_element: impl FnMut(usize) -> Option<usize>,
    mut find_in_map: impl FnMut(usize) -> Option<usize>,
    mut clock_start: impl FnMut() -> u32,
    mut clock_source: impl FnMut() -> Option<usize>,
    mut limit_value: impl FnMut() -> u32,
    mut curve_value: impl FnMut(usize, u32) -> f32,
    mut apply_value: impl FnMut(f32, usize, usize),
    mut element_reset: impl FnMut(usize, usize),
    mut clock_clear_a: impl FnMut(),
    mut clock_clear_b: impl FnMut(),
    mut inner_call: impl FnMut(usize),
    mut element_update: impl FnMut(usize, f32),
) {
    if !flag {
        return;
    }
    let obj = match inner {
        None => return,
        Some(v) => v,
    };
    let root = match get_element(obj) {
        None => return,
        Some(v) => v,
    };
    if let Some(e) = find_in_map(root) {
        if let Some(x) = {
            let found = find_in_map(e);
            found
        } {
            let t = clock_now;
            let mut d: u32 = 0;
            let start = clock_start();
            if t > start {
                d = (t - start) / 33;
            }
            if let Some(src) = clock_source() {
                let mut f = curve_value(src, d);
                if f < 0.01 {
                    f = 0.01;
                }
                apply_value(f, e, x);
                if d > limit_value() {
                    apply_value(0.0, e, x);
                    element_reset(e, x);
                    clock_clear_a();
                    clock_clear_b();
                } else {
                    apply_value(f, e, x);
                }
            }
        }
    }
    inner_call(obj);
    element_update(root, clock_now as f32 / 1000.0);
}

/// VA 00767dd0: 値の減算。基本値を取り、条件を満たせばリストを辿って
/// 最初に見つかった内部値だけ引いて丸め直す。
pub fn subtract_found_value(
    base: f32,
    check_a: bool,
    field_check: bool,
    sub: Option<usize>,
    mut get_base: impl FnMut(usize) -> Option<usize>,
    mut find_global: impl FnMut(usize) -> Option<usize>,
    mut list_of: impl FnMut(usize) -> Vec<Option<usize>>,
    mut find_in_table: impl FnMut(usize) -> Option<usize>,
    mut entry_inner: impl FnMut(usize) -> usize,
    mut inner_value: impl FnMut(usize) -> f32,
    mut wrap_value: impl FnMut(f32) -> f32,
) -> f32 {
    let mut result = base;
    if check_a && field_check {
        if let Some(s) = sub {
            if let Some(b) = get_base(s) {
                if let Some(found) = find_global(b) {
                    for node in list_of(found) {
                        let data = match node {
                            None => break,
                            Some(d) => d,
                        };
                        if let Some(p) = find_in_table(data) {
                            let inner = entry_inner(p);
                            result -= inner_value(inner);
                            result = wrap_value(result);
                            break;
                        }
                    }
                }
            }
        }
    }
    result
}

/// VA 00767ea0: 登録解除。前処理を行い、プロセスがあれば自身を登録し、
/// 会話パッケージ中でなければ関連を片付けて管理者から外す。
pub fn unregister_object(
    flag: bool,
    process: Option<usize>,
    inner: Option<usize>,
    mut pre_call: impl FnMut(),
    mut process_register_self: impl FnMut(usize),
    mut process_package: impl FnMut(usize) -> Option<(usize, i32)>,
    mut inner_clear: impl FnMut(usize),
    mut manager_register: impl FnMut(i32),
    mut manager_unregister: impl FnMut(),
) {
    pre_call();
    if let Some(p) = process {
        process_register_self(p);
    }
    if !flag {
        return;
    }
    if let Some(p) = process {
        if let Some((_, ty)) = process_package(p) {
            if ty == 0x1c {
                return;
            }
        }
    }
    if let Some(i) = inner {
        inner_clear(i);
    }
    manager_register(0);
    manager_unregister();
}

/// VA 00768f10: セルの再設定。制御が無ければ何もしない。名前が本体と違えば
/// 付け替えと初期化を行い、ノードの付け替えと資産の接続を行う。
#[allow(clippy::too_many_arguments)]
pub fn reset_cell(
    ctrl: Option<usize>,
    is_actor_kind: bool,
    actor_field: i32,
    cell: Option<usize>,
    process: Option<usize>,
    process_kind: i32,
    is_player: bool,
    self_token: usize,
    mut ctrl_body: impl FnMut(usize) -> Option<usize>,
    mut cell_name: impl FnMut(usize) -> Option<usize>,
    mut ctrl_clear_value: impl FnMut(usize),
    mut cell_scale: impl FnMut(usize) -> f32,
    mut ctrl_set_value: impl FnMut(usize, f32),
    mut ctrl_set_name: impl FnMut(usize, Option<usize>),
    mut ctrl_set_position: impl FnMut(usize),
    mut process_attach: impl FnMut(usize, usize),
    mut actor_inner_ok: bool,
    mut ctrl_old_node: impl FnMut(usize) -> Option<usize>,
    mut get_3d: impl FnMut() -> usize,
    mut sub_set_node: impl FnMut(usize, usize),
    mut ctrl_sub_a: impl FnMut(usize) -> Option<usize>,
    mut ctrl_sub_b: impl FnMut(usize) -> Option<usize>,
    mut global_detach: impl FnMut(usize),
    mut global_attach_check: impl FnMut(usize),
    mut ctrl_filter_group: impl FnMut(usize) -> u32,
    mut name_locked: impl FnMut(usize) -> bool,
    mut name_prepare: impl FnMut(usize),
    mut name_attach: impl FnMut(usize, usize, u32),
    mut name_finish: impl FnMut(usize),
    mut actor_extra: impl FnMut() -> Option<(usize, bool)>,
    mut self_check: impl FnMut() -> bool,
    mut extra_call_a: impl FnMut(usize),
    mut extra_check: impl FnMut() -> bool,
    mut extra_call_b: impl FnMut(usize),
    mut self_has_process_check: impl FnMut() -> bool,
    mut read_chain: impl FnMut() -> bool,
    mut set_global_value: impl FnMut(f32),
    mut process_controller: impl FnMut(usize) -> Option<usize>,
    mut ctrl_set_flag_bits: impl FnMut(usize, u32),
    scale_constant: f32,
    global_value: f32,
) {
    let ctrl = match ctrl {
        None => return,
        Some(c) => c,
    };
    let actor = if is_actor_kind { Some(self_token) } else { None };
    let skip_name = actor.is_some() && actor_field == 2;
    let name = cell.and_then(|c| cell_name(c));
    let body = ctrl_body(ctrl);
    if name != body {
        ctrl_clear_value(ctrl);
        let scale = cell.map(|c| cell_scale(c)).unwrap_or(0.0);
        ctrl_set_value(ctrl, scale * scale_constant);
        if !skip_name {
            ctrl_set_name(ctrl, name);
        }
        ctrl_set_position(ctrl);
        if process_kind == 0 && !is_player && actor.is_some() && actor_inner_ok {
            if let Some(p) = process {
                process_attach(p, self_token);
            }
        }
    }
    let mut changed = false;
    let node = get_3d();
    if ctrl_old_node(ctrl) != Some(node) {
        if let Some(s) = ctrl_sub_a(ctrl) {
            sub_set_node(s, node);
        }
        if let Some(s) = ctrl_sub_b(ctrl) {
            sub_set_node(s, node);
        }
    }
    if body != name {
        if body.is_some() {
            global_detach(node);
        }
        changed = true;
    }
    let name = match name {
        None => return,
        Some(n) => n,
    };
    if changed {
        let group = ctrl_filter_group(ctrl);
        let locked = name_locked(name);
        if !locked {
            name_prepare(name);
        }
        name_attach(name, node, group);
        if !locked {
            name_finish(name);
        }
    } else {
        global_attach_check(node);
    }
    if let Some((extra, has_flag)) = actor_extra() {
        if has_flag {
            if !self_check() {
                extra_call_a(extra);
            }
            if extra_check() {
                extra_call_b(extra);
            }
        }
    }
    if self_has_process_check() && process.is_some() {
        if read_chain() {
            set_global_value(global_value);
            if let Some(p) = process {
                if let Some(c2) = process_controller(p) {
                    ctrl_set_flag_bits(c2, 0x800);
                }
            }
            ctrl_set_flag_bits(ctrl, 0x8000000);
        }
    }
}

/// VA 007698d0: 名前と位置の再設定。解決先の種別で分岐し、後段では
/// フラグと種別で管理者登録か自己登録かを決める。
#[allow(clippy::too_many_arguments)]
pub fn reset_name_and_process(
    flags: u32,
    self_flags: u32,
    process: &mut Option<usize>,
    process_kind: i32,
    is_player: bool,
    hit: Option<i32>, // 解決先の種別フィールド（1 か 2 で分岐）
    mut base_call: impl FnMut(),
    mut self_call_a: impl FnMut(),
    mut process_controller: impl FnMut(usize) -> Option<usize>,
    mut cell_name: impl FnMut() -> Option<String>,
    mut ctrl_set_name: impl FnMut(usize, String),
    mut ctrl_mode: impl FnMut(usize) -> i32,
    mut ctrl_set_position: impl FnMut(usize),
    mut self_check: impl FnMut() -> bool,
    mut self_call_b: impl FnMut(),
    mut clock_value: impl FnMut() -> f32,
    mut process_set_time: impl FnMut(usize, f32),
    mut manager_notify: impl FnMut(usize),
    mut manager_register: impl FnMut(usize, i32),
    mut process_set_flag: impl FnMut(usize, i32),
    mut process_apply: impl FnMut(usize),
    constant_time: f32,
) {
    base_call();
    if let Some(kind) = hit {
        if kind == 2 || kind == 1 {
            self_call_a();
        }
    } else if (flags & 6) != 0 {
        if let Some(p) = *process {
            if let Some(ctrl) = process_controller(p) {
                if let Some(nm) = cell_name() {
                    ctrl_set_name(ctrl, nm);
                }
                if ctrl_mode(ctrl) != 4 {
                    ctrl_set_position(ctrl);
                }
            }
        }
    }
    let p = match *process {
        None => return,
        Some(p) => p,
    };
    let bit5 = ((self_flags >> 5) & 1) != 0;
    let bit11 = ((self_flags >> 11) & 1) != 0;
    if bit5 || bit11 {
        manager_register(p, process_kind);
        process_set_flag(p, 1);
        *process = None;
    } else if !self_check() && !is_player && (process_kind == 0 || process_kind == 1) {
        self_call_b();
        let t = clock_value() - constant_time;
        process_set_time(p, t);
        manager_notify(p);
    }
    if let Some(p) = *process {
        process_apply(p);
    }
}

/// VA 00769bf0 の自己状態。
#[derive(Default)]
pub struct ProcessUpdateState {
    pub process: Option<usize>,
    pub process_kind: i32,
    pub f78: bool,
}

/// VA 00769bf0: プロセスの更新。基底へ伝え、プロセスがあれば更新し、
/// 削除条件では管理者登録して破棄し、そうでなければ種別で再登録を行う。
/// 末尾で参照先のフラグ設定と、条件でのレベル適用を行う。
#[allow(clippy::too_many_arguments)]
pub fn update_process(
    state: &mut ProcessUpdateState,
    a: i32,
    flags: u32,
    list_empty: bool,
    ref_id: u32,
    mut base_call: impl FnMut(i32),
    mut process_update: impl FnMut(usize, i32),
    mut manager_register: impl FnMut(usize, i32),
    mut process_delete: impl FnMut(usize),
    mut get_node: impl FnMut() -> Option<usize>,
    mut is_player: impl FnMut() -> bool,
    mut self_kind: impl FnMut() -> i32,
    mut manager_ready: impl FnMut() -> bool,
    mut kind_call_a: impl FnMut(usize),
    mut kind_call_b: impl FnMut(usize),
    mut clock_value: impl FnMut() -> f32,
    mut process_set_time: impl FnMut(usize, f32),
    mut manager_notify: impl FnMut(usize),
    mut manager_unregister: impl FnMut(usize),
    mut resolve_form: impl FnMut(u32) -> Option<usize>,
    mut form_check: impl FnMut(usize) -> bool,
    mut form_set_flags: impl FnMut(usize),
    mut apply_level: impl FnMut(i32),
    constant_time: f32,
) {
    base_call(a);
    if let Some(p) = state.process {
        process_update(p, a);
        if (flags & 0x820) != 0 {
            manager_register(p, state.process_kind);
            process_delete(p);
            state.process = None;
        } else {
            let node = get_node();
            if node.is_none() && !is_player() {
                let lvl = state.process_kind;
                if lvl == 0 || lvl == 1 {
                    let t = self_kind();
                    if t == 2 || t == 3 {
                        if manager_ready() {
                            if t == 2 {
                                kind_call_a(p);
                            } else {
                                kind_call_b(p);
                            }
                            let f = clock_value() - constant_time;
                            process_set_time(p, f);
                            manager_notify(p);
                        } else {
                            manager_unregister(p);
                        }
                    }
                }
            }
        }
    }
    if !state.f78 && list_empty {
        if let Some(o) = resolve_form(ref_id) {
            if form_check(o) {
                form_set_flags(o);
            }
        }
    }
    if manager_ready() && (flags & 0x820) == 0 {
        apply_level(self_kind());
    }
}

/// VA 00769d80 の自己状態。
#[derive(Default)]
pub struct AnimStartState {
    pub f75: bool,
    pub f77: bool,
    pub f74: bool,
    pub f78: bool,
    pub self_global: usize,
}

/// VA 00769d80: アニメーションの開始。前処理の後、条件を満たせば音声ハンドルを
/// 予約してスケジューラへ登録し、開始/終了の仮想呼び出しを挟んで、
/// 対話相手があれば逆参照を設定する。
#[allow(clippy::too_many_arguments)]
pub fn start_animation(
    state: &mut AnimStartState,
    a: f32,
    anim: Option<AnimView>,
    skip: bool,
    self_token: usize,
    mut pre_call: impl FnMut(),
    mut current_package: impl FnMut() -> Option<(usize, i32)>,
    mut reserve_with_inner: impl FnMut(i32) -> usize,
    mut reserve_global: impl FnMut(i32) -> usize,
    mut play_handle: impl FnMut(usize),
    mut schedule: impl FnMut(usize, i32, usize),
    mut compute_time: impl FnMut(&AnimView) -> (f32, usize),
    mut process_set_time: impl FnMut(f32),
    mut call_a: impl FnMut(f32),
    mut call_b: impl FnMut(),
    mut call_c: impl FnMut(f32),
    mut set_partner: impl FnMut(usize, usize),
    mut cell_call: impl FnMut(),
    mut post_call: impl FnMut(),
    has_process: bool,
    has_inner: bool,
) {
    pre_call();
    let mut reference: Option<usize> = None;
    if let Some((pkg, ty)) = current_package() {
        if ty == 0x1c {
            reference = Some(pkg);
        }
    }
    let mut started = false;
    if let Some(an) = anim {
        if has_process && state.f74 {
            state.self_global = self_token;
            state.f75 = true;
            started = true;
            let mut fresh = true;
            if let Some(form_id) = an.form_id {
                let h = if has_inner {
                    let h = reserve_with_inner(form_id);
                    play_handle(h);
                    h
                } else {
                    reserve_global(form_id)
                };
                schedule(h, 0, self_token);
                fresh = false;
                state.f77 = false;
                state.f74 = false;
            }
            if state.f77 && fresh {
                let (t, h2) = compute_time(&an);
                schedule(h2, 1, self_token);
                state.f78 = false;
                process_set_time(t);
            }
        }
    }
    if !skip {
        call_a(a);
    }
    call_b();
    if !skip {
        call_c(a);
    }
    if started {
        if let Some(r) = reference {
            set_partner(r, self_token);
        }
    }
    cell_call();
    post_call();
}

/// VA 00769d80 のアニメーション見え方。
#[derive(Clone, Copy)]
pub struct AnimView {
    pub form_id: Option<i32>,
    pub v1c: i32,
    pub v0c: i32,
    pub v18: i32,
    pub v08: i32,
    pub v10: i32,
}
