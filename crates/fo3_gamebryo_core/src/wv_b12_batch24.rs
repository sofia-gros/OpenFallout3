//! バッチ24: 会話開始、忘却の伝播、表示切替、登録。

/// VA 00766070: 会話パッケージの開始。対象を取り、会話オブジェクトを作り、
/// 終端処理と相互参照の設定を行って、パッケージを組み立てて取り付ける。
#[allow(clippy::too_many_arguments)]
pub fn start_conversation(
    state_target: &mut Option<usize>,
    process: usize,
    self_token: usize,
    player: usize,
    pkg_flags: u32,
    pkg_has_schedule: bool,
    pkg_extra: usize,
    mut process_call_a: impl FnMut(usize),
    mut process_target: impl FnMut(usize) -> Option<usize>,
    mut create_talk: impl FnMut(usize, Option<usize>) -> Option<usize>,
    mut talk_ready: impl FnMut(usize) -> bool,
    mut finalize_tail: impl FnMut(),
    mut process_call_b: impl FnMut(usize),
    mut process_set_flag: impl FnMut(usize, i32),
    mut process_set_target: impl FnMut(usize, Option<usize>),
    mut target_process: impl FnMut(usize) -> usize,
    mut create_package: impl FnMut(Option<usize>, usize, Option<usize>) -> usize,
    mut package_init: impl FnMut(usize, usize, bool),
    mut package_set_flags: impl FnMut(usize, bool, bool),
    mut package_attach: impl FnMut(usize, usize),
    mut package_set_schedule: impl FnMut(usize, bool),
    mut package_set_value: impl FnMut(usize, i32),
    mut process_call_c: impl FnMut(usize),
    mut attach_package: impl FnMut(usize, i32, i32),
    mut process_set_target_b: impl FnMut(usize, Option<usize>),
    mut target_call: impl FnMut(usize, usize),
    mut process_inner: impl FnMut(usize) -> Option<usize>,
    mut target_attach: impl FnMut(usize, Option<usize>, i32, i32),
    mut target_set_self: impl FnMut(usize, usize),
    mut target_check: impl FnMut(usize) -> bool,
    mut process_call_d: impl FnMut(usize, usize, i32),
) -> bool {
    process_call_a(process);
    let mut obj: Option<usize> = None;
    let target = process_target(process);
    if target != Some(player) {
        obj = create_talk(self_token, target);
    }
    finalize_tail();
    process_call_b(process);
    if target != Some(player) {
        match obj {
            Some(o) if talk_ready(o) => {}
            _ => return false,
        }
    }
    if ((pkg_flags >> 20) & 1) == 0 {
        process_set_flag(process, 1);
        process_set_target(process, target);
        if let Some(t) = target {
            let tp = target_process(t);
            process_set_flag(tp, 1);
            process_set_target(tp, Some(self_token));
        }
    }
    let p = create_package(obj, self_token, target);
    package_init(p, 0, !pkg_has_schedule);
    let bit1 = ((pkg_flags >> 1) & 1) != 0;
    let bit2 = ((pkg_flags >> 2) & 1) != 0;
    package_set_flags(p, bit1, bit2);
    package_attach(p, pkg_extra);
    package_set_schedule(p, pkg_has_schedule);
    package_set_value(p, 10);
    process_call_c(process);
    attach_package(p, 0, 1);
    *state_target = target;
    process_set_target_b(process, target);
    if let Some(t) = target {
        if t != player && t != self_token {
            let tp = target_process(t);
            target_call(tp, t);
            let inner = process_inner(process);
            target_attach(t, inner, 0, 1);
            process_set_target_b(tp, Some(t));
            target_set_self(t, self_token);
        } else if !target_check(t) {
            process_call_d(process, self_token, 3);
        }
    }
    true
}

/// VA 007665f0 のモブ見え方。
#[derive(Clone, Copy)]
pub struct MobView {
    pub token: usize,
    pub is_self: bool,
    pub kind_a: bool,
    pub kind_b: bool,
    pub kind_c: bool,
    pub as_actor: Option<usize>,
    pub as_projectile: Option<usize>,
}

/// VA 007665f0: 忘却の伝播。第 1 群では種別ごとに忘却/通知を送り、
/// 第 2 群ではアクターなら値の伝播と種別リセット、投射物なら通知を行う。
/// 最後にプレイヤー側の後処理を行う。
#[allow(clippy::too_many_arguments)]
pub fn propagate_forget(
    b: bool,
    self_token: usize,
    group_a: &[MobView],
    group_b: &[MobView],
    player: Option<PlayerForgetView>,
    mut forget: impl FnMut(usize, usize, bool),
    mut notify_a: impl FnMut(usize, usize),
    mut notify_b: impl FnMut(usize, usize),
    mut projectile_notify: impl FnMut(usize, usize),
    mut self_value: impl FnMut() -> usize,
    mut actor_propagate: impl FnMut(usize, usize),
    mut actor_process_value: impl FnMut(usize) -> i32,
    mut self_process_value: impl FnMut() -> i32,
    mut actor_process_reset: impl FnMut(usize),
    mut player_process_notify: impl FnMut(usize, usize),
    mut player_clear_target: impl FnMut(),
) {
    for m in group_a {
        if m.is_self {
            continue;
        }
        if m.kind_a {
            forget(m.token, self_token, b);
        } else if m.kind_b {
            notify_a(m.token, self_token);
        } else if m.kind_c {
            notify_b(m.token, self_token);
        } else if b {
            if let Some(p) = m.as_projectile {
                projectile_notify(p, self_value());
            }
        }
    }
    for m in group_b {
        if m.is_self {
            continue;
        }
        if let Some(a) = m.as_actor {
            if b {
                actor_propagate(a, self_value());
            }
            let t = actor_process_value(a);
            if t == self_process_value() {
                actor_process_reset(a);
            }
        } else if b {
            if let Some(p) = m.as_projectile {
                projectile_notify(p, self_value());
            }
        }
    }
    if let Some(pl) = player {
        if let Some(proc) = pl.process {
            player_process_notify(proc, self_token);
        }
        if b {
            actor_propagate(pl.token, self_value());
        }
        if pl.process_value == self_process_value() {
            if let Some(proc) = pl.process {
                actor_process_reset(proc);
            }
        }
        if pl.target_is_self {
            player_clear_target();
        }
    }
}

/// VA 007665f0 のプレイヤー見え方。
#[derive(Clone, Copy)]
pub struct PlayerForgetView {
    pub token: usize,
    pub process: Option<usize>,
    pub process_value: i32,
    pub target_is_self: bool,
}

/// VA 007669d0: 表示の切替。プロセスとその対象が無ければ何もしない。
/// オンなら表示してサブの値を送り、オフなら隠す。
pub fn toggle_display(
    process: Option<usize>,
    on: bool,
    mut get_target: impl FnMut(usize) -> Option<usize>,
    mut show: impl FnMut(usize, i32),
    mut sub_value: impl FnMut(usize) -> Option<usize>,
    mut send_value: impl FnMut(Option<usize>, i32),
    mut hide: impl FnMut(usize),
) {
    let proc = match process {
        None => return,
        Some(p) => p,
    };
    let x = match get_target(proc) {
        None => return,
        Some(x) => x,
    };
    if on {
        show(x, 0);
        send_value(sub_value(x), 1);
    } else {
        hide(x);
    }
}

/// VA 00766d00: 有効化。基底へ伝え、管理者へ登録し、有効なら種別判定の結果で
/// 忘却伝播を行って自己呼び出しをする。
pub fn activate_object(
    a: bool,
    is_caster: bool,
    mut base_call: impl FnMut(bool),
    mut manager_register: impl FnMut(),
    mut propagate: impl FnMut(bool),
    mut self_call: impl FnMut(),
) {
    base_call(a);
    manager_register();
    if a {
        propagate(is_caster);
        self_call();
    }
}

/// VA 00766e70: オブジェクトの取得と提供者への設定。関連が有効なら管理者へ登録し、
/// オブジェクトのコンポーネントがあれば提供者へ設定して、オブジェクトを返す。
pub fn acquire_object(
    input: usize,
    related: Option<(usize, u32)>, // (トークン, フラグ)
    provider: Option<usize>,
    mut create_object: impl FnMut(usize) -> Option<usize>,
    mut check_related: impl FnMut() -> bool,
    mut manager_register: impl FnMut(usize),
    mut get_component: impl FnMut(usize) -> Option<usize>,
    mut provider_set: impl FnMut(usize, usize),
) -> Option<usize> {
    let object = create_object(input);
    if let Some((rel, flags)) = related {
        if (flags & 1) == 0 && check_related() {
            manager_register(rel);
        }
    }
    if let (Some(obj), Some(prov)) = (object, provider) {
        if let Some(component) = get_component(obj) {
            provider_set(prov, component);
        }
    }
    object
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forget_skips_self() {
        let mut count = 0;
        let mobs = [
            MobView { token: 1, is_self: true, kind_a: true, kind_b: false, kind_c: false, as_actor: None, as_projectile: None },
            MobView { token: 2, is_self: false, kind_a: true, kind_b: false, kind_c: false, as_actor: None, as_projectile: None },
        ];
        propagate_forget(true, 9, &mobs, &[], None,
            |_, _, _| count += 1, |_, _| {}, |_, _| {}, |_, _| {},
            || 0, |_, _| {}, |_| 0, || 0, |_| {}, |_, _| {}, || {});
        assert_eq!(count, 1);
    }
}
