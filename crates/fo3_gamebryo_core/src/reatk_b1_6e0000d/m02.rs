//! m02: 子呼び出し転送・キャッシュ値補充・親通知・値クランプ設定。

/// 0x006f6f70: 子があればその仮想スロット（475番相当）を1回呼ぶ。
pub fn forward_child_call(child: Option<&mut dyn FnMut()>) {
    if let Some(call) = child {
        call();
    }
}

/// 0x006fb3b0 / 0x006fb460 共通トレース（呼び先だけが異なる2行を seam で分ける）:
/// allow = !check()。値が -1.0 のときだけ inventory から取得して補充し、
/// 補充後の値を (allow, query218, query358) とともに適用 seam へ渡す。
pub fn refresh_cached_value(
    value: &mut f32,
    check: &mut dyn FnMut() -> bool,
    fetch_inventory_value: &mut dyn FnMut() -> f32,
    apply: &mut dyn FnMut(f32, bool, u32, bool),
    query218: &mut dyn FnMut() -> u32,
    query358: &mut dyn FnMut() -> bool,
) {
    let allow = !check();
    if *value == -1.0 {
        *value = fetch_inventory_value();
    }
    let v = *value;
    apply(v, allow, query218(), query358());
}

/// 親通知の可変状態。
#[derive(Clone, Debug)]
pub struct NotifyState {
    pub flagged: bool,
    pub cached: Option<CommandInfo>,
    pub global_flag: bool,
}

/// 親コマンドの要約（type と param の状態）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommandInfo {
    pub id: u32,
    pub ty: i32,
    pub param_state: Option<i32>,
}

/// 0x006fc9a0: フラグ（bit11）が立っていれば即帰る（末尾処理も呼ばれない）。
/// キャッシュ不使用時は親へ s028→（述語が真なら s014）→s024 の順で通知する。
/// コマンドを取得し、大域フラグが偽でキャッシュが無ければキャッシュし、
/// キャッシュ使用時はキャッシュで置き換える。type>2 のコマンドで slot が失敗したときだけ
/// first/second を取り timer を設定し、param 状態が 1 でなく type が 13 でなければ
/// third を slot2a8 へ渡して (first,second) を適用する。最後は常に末尾処理。
#[allow(clippy::too_many_arguments)]
pub fn notify_parent_command(
    state: &mut NotifyState,
    use_cache: bool,
    timer_value: f32,
    slot028: &mut dyn FnMut(),
    predicate: &mut dyn FnMut() -> bool,
    slot014: &mut dyn FnMut(),
    slot024: &mut dyn FnMut(),
    fetch_command: &mut dyn FnMut() -> Option<CommandInfo>,
    command_slot: &mut dyn FnMut(u32) -> bool,
    first: &mut dyn FnMut(u32) -> i32,
    second: &mut dyn FnMut(u32) -> i32,
    set_timer: &mut dyn FnMut(f32),
    third: &mut dyn FnMut(u32) -> u32,
    slot2a8: &mut dyn FnMut(u32),
    apply_pair: &mut dyn FnMut(i32, i32),
    tail: &mut dyn FnMut(),
) {
    if state.flagged {
        return;
    }
    {
        if !use_cache {
            slot028();
            if predicate() {
                slot014();
            }
            slot024();
        }
        let mut command = fetch_command();
        if !state.global_flag && state.cached.is_none() {
            state.cached = command;
        }
        if use_cache {
            command = state.cached;
        }
        if let Some(cmd) = command {
            if cmd.ty > 2 && !command_slot(cmd.id) {
                let f = first(cmd.id);
                let s = second(cmd.id);
                set_timer(timer_value);
                if cmd.param_state != Some(1) && cmd.ty != 13 {
                    slot2a8(third(cmd.id));
                    apply_pair(f, s);
                }
            }
        }
    }
    tail();
}

/// 0x006f4fb0: actor 値の設定。述語が真なら旧値を読み、偽なら 0。
/// 定義の bit8 が立っていれば負は 0 にクランプし、上限があれば上限以上を max-1 にする。
/// 設定後に process の述語が偽なら process へ通知し、最後に (av, 旧値, 新値, 0) を通知する。
#[allow(clippy::too_many_arguments)]
pub fn set_actor_value_clamped(
    av: i32,
    value: f32,
    bit8: bool,
    max_of: &mut dyn FnMut(i32) -> Option<i32>,
    base_value: &mut dyn FnMut(i32) -> f32,
    has_base: bool,
    set_value: &mut dyn FnMut(i32, f32),
    process_check: &mut dyn FnMut() -> bool,
    process_notify: &mut dyn FnMut(i32),
    notify_change: &mut dyn FnMut(i32, f32, f32, i32),
) {
    let old = if has_base { base_value(av) } else { 0.0 };
    let mut value = value;
    if bit8 {
        if value < 0.0 {
            value = 0.0;
        } else if let Some(max) = max_of(av) {
            let max = max as f32;
            if value >= max {
                value = max - 1.0;
            }
        }
    }
    set_value(av, value);
    if !process_check() {
        process_notify(av);
    }
    notify_change(av, old, value, 0);
}
