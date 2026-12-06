//! 状態・フラグ・大域まわりの下書き群。

/// VA 00763790 は small 側。こちらは VA 00763860: 値と内部を相手から複写する。
pub fn copy_from(other_value: i32, mut copy_inner: impl FnMut()) -> i32 {
    copy_inner();
    other_value
}

/// VA 0076a900: 4 フィールドを 0 にして自分を返す（コンストラクタ的初期化）。
pub fn init_four_zero() -> [i32; 4] {
    [0, 0, 0, 0]
}

/// VA 0076ab60: 大域初期化を行い、件数があればスロット配列を 0 初期化で作る。
pub fn build_slots(global_count: usize, mut init_global: impl FnMut()) -> Vec<Option<usize>> {
    init_global();
    if global_count != 0 {
        vec![None; global_count]
    } else {
        Vec::new()
    }
}

/// VA 0076d800: モードを落とし、取得したモードで分岐する。
pub fn mode_transition(
    mode_out: &mut i32,
    mode: i32,
    mut on_mode1: impl FnMut(),
    changed: &mut i32,
) {
    *mode_out = 0;
    if mode == 1 {
        on_mode1();
    } else if mode == 2 {
        *changed = 1;
    }
}

/// VA 0076d830: 前処理→保存方向で大域へ／復元方向で大域から→後処理、の順序。
pub fn save_restore_swap(
    local: &mut i32,
    global: &mut i32,
    save: bool,
    mut pre: impl FnMut(),
    mut post: impl FnMut(bool),
) {
    pre();
    if save {
        *global = *local;
    } else {
        *local = *global;
    }
    post(save);
}

/// VA 0076db10: 未開始なら開始フラグを立てて開始呼び出しをする。
pub fn start_once(started: &mut i32, mut start: impl FnMut()) {
    if *started == 0 {
        *started = 1;
        start();
    }
}

/// VA 0076d2a0: 1 を作ってフラグへ書き、カウンタへ加える。
pub fn inc_flag_and_counter(flag: &mut u8, counter: &mut i32) {
    let one = 1i32;
    *flag = one as u8;
    *counter += one;
}

/// VA 0076e130 は lists 側。こちらは VA 0076b7c0: 4 バイト全て 0 なら 0、そうでなければ 1。
pub fn any_byte_nonzero(bytes: [u8; 4]) -> i32 {
    if bytes.iter().all(|b| *b == 0) {
        0
    } else {
        1
    }
}

/// VA 0076dfa0 / 0076dff0: 4 フラグのいずれかが立ち、解決先の種別が一致すれば 1。
pub fn flag_kind_match(flags: [bool; 4], resolved_kind: Option<u8>, want: u8) -> i8 {
    if flags.iter().any(|f| *f) {
        if let Some(k) = resolved_kind {
            if k == want {
                return 1;
            }
        }
    }
    0
}

/// VA 0076b7f0: 取得できれば設定、無ければサブへ設定し、2 つの通知を順に呼ぶ。
pub fn get_or_sub_set(
    found: bool,
    mut set_value: impl FnMut(),
    mut set_sub: impl FnMut(),
    mut notify_a: impl FnMut(),
    mut notify_b: impl FnMut(),
) {
    if found {
        set_value();
    } else {
        set_sub();
    }
    notify_a();
    notify_b();
}

/// VA 0076b860: 照会結果で設定先を切り替え、2 つの通知を順に呼ぶ（0076b7f0 と同型）。
pub fn query_or_other_set(
    local: bool,
    mut set_local: impl FnMut(),
    mut set_other: impl FnMut(),
    mut notify_a: impl FnMut(),
    mut notify_b: impl FnMut(),
) {
    if local {
        set_local();
    } else {
        set_other();
    }
    notify_a();
    notify_b();
}

/// VA 0076bbd0: 転送→通知→通知 の順序。
pub fn forward_then_notify(
    mut fwd: impl FnMut(),
    mut notify_a: impl FnMut(),
    mut notify_b: impl FnMut(),
) {
    fwd();
    notify_a();
    notify_b();
}

/// VA 0076bac0: 結果へ転送値を、値へキー 46 の取得値を書く（順序どおり）。
pub fn write_two_outputs(
    compute: impl Fn() -> f32,
    get46: impl Fn() -> i32,
    value: &mut f32,
    result: &mut f32,
) {
    *result = compute();
    *value = get46() as f32;
}

/// VA 0076ba70: 大域有無を bool 化し、計算して仮想スロットへ渡す。
pub fn compute_and_dispatch(
    global_present: bool,
    value: i32,
    compute: impl Fn(i32, i32, f32, i32) -> i32,
    mut dispatch: impl FnMut(i32),
) {
    let enabled = global_present as i32;
    let result = compute(value, enabled, 0.0, 0);
    dispatch(result);
}

/// VA 007640f0 / 00764130 / 00764170: ストリーム読み込みの共通形。
/// 基礎処理→固定長読み→条件フラグで追加処理、の順序。
pub fn stream_load(
    mut base: impl FnMut(),
    mut read: impl FnMut(),
    flag: bool,
    mut extra: impl FnMut(),
) {
    base();
    read();
    if flag {
        extra();
    }
}

/// VA 00763c70: 強制／未準備／時刻変化のいずれかで本体を実行し、時刻を記録する。
pub fn timed_update(
    current: i64,
    force: bool,
    ready: bool,
    last: &mut i32,
    mut body: impl FnMut() -> bool,
) -> bool {
    let mut result = false;
    if force || !ready || *last != current as i32 {
        result = body();
        *last = current as i32;
    }
    result
}

/// VA 00775570: 遮断→立旗→時刻最大化→別フラグで早期復帰→立旗→本体、の順序。
pub fn blocked_gate(
    blocked: bool,
    flag_a: &mut bool,
    a: bool,
    stored_time: &mut f32,
    now: f32,
    flag_b: bool,
    flag_c: &mut bool,
    body: impl Fn(bool) -> bool,
) -> bool {
    if blocked {
        return false;
    }
    *flag_a = true;
    if a {
        if *stored_time < now {
            *stored_time = now;
        }
    }
    if flag_b {
        return false;
    }
    *flag_c = true;
    body(false)
}

/// VA 007755e0: 二重条件が揃ったときだけフラグを落とし、条件つきで本体を呼ぶ。
pub fn release_gate(
    flag: &mut bool,
    slot_a: i32,
    slot_b: i32,
    global_a: bool,
    global_b: bool,
    flag_c: &mut bool,
    mut body: impl FnMut(i32),
) {
    if *flag {
        if slot_a == -1 {
            if slot_b == 0 && !global_a && !global_b {
                *flag = false;
                if *flag_c {
                    body(1);
                }
                *flag_c = false;
            }
        }
    }
}

/// VA 007785d0: 両ポインタがあり、名前が違えば名前を設定する。
pub fn sync_name(
    has_text: bool,
    has_data: bool,
    text_name: &str,
    data_name: &str,
    mut set_name: impl FnMut(&str),
) {
    if !has_text || !has_data {
        return;
    }
    if text_name == data_name {
        return;
    }
    set_name(data_name);
}

/// VA 007789e0: 引数が非 0 なら登録シームを呼ぶ。
pub fn register_if_nonzero(a: i32, mut reg: impl FnMut(i32)) {
    if a != 0 {
        reg(a);
    }
}

/// VA 00779250: 対象があり、種別 2 かつ kind が 0x25 未満ならスロット登録する。
pub fn register_slot(
    present: bool,
    kind_of: i32,
    slot_kind: u32,
    mut reg: impl FnMut(u32),
) {
    if present && kind_of == 2 && slot_kind < 0x25 {
        reg(slot_kind);
    }
}

/// VA 0077a770（HELD・デストラクタ形）: 本体破棄を行い、フラグ bit0 があれば解放する。
pub fn scalar_delete(flags: u32, mut destroy: impl FnMut(), mut release: impl FnMut()) -> bool {
    destroy();
    if flags & 1 != 0 {
        release();
    }
    true // this を返す
}

/// VA 0076d310: 大域が無く、現在値が上限未満なら真。
pub fn below_limit(global: bool, current: f32, limit: f32) -> bool {
    if !global {
        if current < limit {
            return true;
        }
    }
    false
}

/// VA 0076d630: 対象があり仮想条件が真なら、大域で 100／無ければ転送、そうでなければ 0。
pub fn gated_value(present_and_ok: bool, global: bool, fwd: impl Fn() -> i32) -> i32 {
    if present_and_ok {
        if global {
            return 100;
        }
        return fwd();
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]

    #[test]

    #[test]
    fn t_timed_update() {
        let mut last = 0i32;
        let mut runs = 0;
        assert!(timed_update(5, false, true, &mut last, || {
            runs += 1;
            true
        }));
        assert_eq!(last, 5);
        assert!(!timed_update(5, false, true, &mut last, || {
            runs += 1;
            true
        }));
        assert_eq!(runs, 1);
    }

    #[test]
    fn t_blocked_gate() {
        let (mut fa, mut fc) = (false, false);
        let mut t = 1.0f32;
        assert!(blocked_gate(false, &mut fa, true, &mut t, 9.0, false, &mut fc, |_| true));
        assert!(fa && fc);
        assert_eq!(t, 9.0);
        let (mut fa2, mut fc2) = (false, false);
        let mut t2 = 0.0f32;
        assert!(!blocked_gate(true, &mut fa2, false, &mut t2, 0.0, false, &mut fc2, |_| true));
        assert!(!fa2);
    }

    #[test]
    fn t_any_byte() {
        assert_eq!(any_byte_nonzero([0, 0, 0, 0]), 0);
        assert_eq!(any_byte_nonzero([0, 0, 1, 0]), 1);
    }

    #[test]
    fn t_flag_kind() {
        assert_eq!(flag_kind_match([false, true, false, false], Some(0x25), 0x25), 1);
        assert_eq!(flag_kind_match([false; 4], Some(0x25), 0x25), 0);
        assert_eq!(flag_kind_match([true, false, false, false], Some(0x26), 0x25), 0);
        assert_eq!(flag_kind_match([true, false, false, false], None, 0x25), 0);
    }
}
