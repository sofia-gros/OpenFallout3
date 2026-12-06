//! バッチ23: 対象設定、プロセス差し替え、レベル別プロセス生成、保存/読込、小物。

pub type V3 = [f32; 3];

/// VA 00764ec0: 対象の設定。同じ対象なら何もしない。検証を通れば対象を差し替え、
/// 一連の条件を満たせば形状の値と位置参照を更新する。
#[allow(clippy::too_many_arguments)]
pub fn set_processed_target(
    current: &mut Option<usize>,
    target: Option<usize>,
    flag: bool,
    inner: Option<usize>,
    other: Option<usize>,
    mut validate: impl FnMut(Option<usize>) -> bool,
    mut get_shape: impl FnMut(usize) -> Option<usize>,
    mut shape_set_value: impl FnMut(usize, f32),
    mut random_value: impl FnMut() -> f32,
    mut check_a: impl FnMut() -> bool,
    mut shape_mode: impl FnMut(usize) -> i32,
    mut set_position_ref: impl FnMut(usize, usize),
    mut compute_position_ref: impl FnMut() -> usize,
) {
    if target == *current {
        return;
    }
    if !validate(target) {
        return;
    }
    *current = target;
    if target.is_none() {
        return;
    }
    if flag {
        return;
    }
    let inner = match inner {
        None => return,
        Some(v) => v,
    };
    let shape = match get_shape(inner) {
        None => return,
        Some(s) => s,
    };
    shape_set_value(shape, random_value() * 0.1428767293691635);
    if !check_a() {
        return;
    }
    if shape_mode(shape) != 5 {
        return;
    }
    if random_value() != -3.4028234663852886e38f32 {
        return;
    }
    if let Some(o) = other {
        let value = compute_position_ref();
        set_position_ref(o, value);
    }
}

/// VA 00764fe0: プロセスの差し替え。現プロセスの値を管理者へ登録し、新プロセスを作って
/// 差し替え、初期化呼び出しを行って true を返す。
pub fn replace_process(
    process: &mut Option<(usize, i32)>, // (トークン, 値)
    mut manager_register: impl FnMut(i32),
    mut create: impl FnMut() -> usize,
    mut init_with_old: impl FnMut(usize, usize),
    mut release_old: impl FnMut(usize),
    mut manager_init: impl FnMut(i32, i32, i32, i32),
    mut self_call: impl FnMut(i32),
    mut process_start: impl FnMut(usize),
) -> bool {
    let snap = process.map(|(_, v)| v).unwrap_or(0);
    manager_register(snap);
    let fresh = create();
    if let Some((old, _)) = *process {
        init_with_old(fresh, old);
        release_old(old);
    }
    *process = Some((fresh, snap));
    manager_init(0, 0, 0, 0);
    self_call(0);
    process_start(fresh);
    true
}

/// VA 00765650: レベルに応じたプロセス生成。読み取ったレベルで分岐し、
/// 既存プロセスの種別が違えば切替呼び出し、無ければ生成して管理者へ登録する。
#[allow(clippy::too_many_arguments)]
pub fn apply_process_level(
    process: &mut Option<(usize, i32)>, // (トークン, 種別)
    a: usize,
    b: usize,
    mut read_level: impl FnMut() -> i8,
    mut manager_register: impl FnMut(i32),
    mut manager_init: impl FnMut(i32, i32, i32, i32),
    mut delete_process: impl FnMut(usize),
    mut create_process: impl FnMut(i32) -> usize,
    mut switch_call: impl FnMut(i32),
    mut self_check: impl FnMut() -> bool,
    mut cell_check: impl FnMut() -> bool,
    mut self_reset: impl FnMut(i32, i32),
    mut finish: impl FnMut(usize, usize),
    mut process_apply: impl FnMut(usize, usize, usize),
) {
    let level = read_level();
    match level {
        -1 => {
            if let Some((p, v)) = *process {
                manager_register(v);
                delete_process(p);
                *process = None;
            }
        }
        0..=3 => {
            let kind = level as i32;
            match *process {
                Some((_, v)) => {
                    if v != kind {
                        switch_call(kind);
                    }
                }
                None => {
                    let p = create_process(kind);
                    *process = Some((p, kind));
                    manager_init(kind, 0, 0, 0);
                }
            }
        }
        _ => {}
    }
    if self_check() {
        if !cell_check() || level != 0 {
            self_reset(0, 1);
        }
    }
    finish(a, b);
    if let Some((p, _)) = *process {
        process_apply(p, a, b);
    }
}

/// VA 00765960: 保存。プロセスのレベル（無ければ -1）を書き、基底保存の後、
/// フィールド群と参照 2 件を書き、プロセスがあればその保存を呼ぶ。
pub fn save_process_state(
    process_level: Option<i8>,
    linked: usize,
    mobile: usize,
    mut write: impl FnMut(i32, u32),
    mut write_ref: impl FnMut(usize),
    mut base_save: impl FnMut(),
    mut process_save: impl FnMut(),
) {
    let level: i8 = process_level.unwrap_or(-1);
    write(level as i32, 1);
    base_save();
    for size in [1u32, 1, 1, 1, 1, 1, 1, 1, 4, 4, 1, 1] {
        write(0, size);
    }
    write_ref(linked);
    write_ref(mobile);
    if process_level.is_some() {
        process_save();
    }
}

/// VA 00765a80: 読込。レベルを読んでプロセスへ適用し、基底読込の後、
/// フィールド群（版数 8 以上で 1 件追加）と参照 2 件を読み、プロセスがあればその読込を呼ぶ。
pub fn load_process_state(
    version: u32,
    has_process: bool,
    mut read: impl FnMut(u32) -> i32,
    mut read_ref: impl FnMut() -> usize,
    mut apply_level: impl FnMut(i32),
    mut base_load: impl FnMut(),
    mut process_load: impl FnMut(),
) {
    let level = read(1);
    apply_level(level);
    base_load();
    for size in [1u32, 1, 1, 1, 1, 1, 1, 1, 4, 4, 1] {
        let _ = read(size);
    }
    if version >= 8 {
        let _ = read(1);
    }
    let _ = read_ref();
    let _ = read_ref();
    if has_process {
        process_load();
    }
}

/// VA 00765c80: 範囲の差。提供者があればその範囲の差を大域へ書いて返し、
/// 無ければ既定の計算を返す。
pub fn bounds_difference(
    global: &mut f32,
    provider_bounds: Option<(f32, f32)>,
    mut fallback: impl FnMut() -> f32,
) -> f32 {
    if let Some((first, second)) = provider_bounds {
        *global = first - second;
        return *global;
    }
    fallback()
}

/// VA 00765d10: 中心とオフセットの和。参照の範囲があれば中心+オフセットを大域へ書いて返し、
/// 無ければ既定の計算を返す。
pub fn bound_center_sum(
    global: &mut V3,
    bound: Option<(V3, V3)>, // (中心, オフセット)
    mut fallback: impl FnMut() -> V3,
) -> V3 {
    if let Some((center, offset)) = bound {
        *global = [center[0] + offset[0], center[1] + offset[1], center[2] + offset[2]];
        return *global;
    }
    fallback()
}

/// VA 00765ee0 の自己状態。
#[derive(Default)]
pub struct TailState {
    pub f7b: i32,
    pub f7c: i32,
    pub f78: i32,
    pub f77: i32,
    pub f79: bool,
}

/// VA 00765ee0: 終端処理。プロセスのハンドルが有効なら情報の完了処理と後片付けを行い、
/// フラグ 2 件を立て、条件で自己呼び出しを行う。
#[allow(clippy::too_many_arguments)]
pub fn finalize_tail(
    state: &mut TailState,
    process: Option<usize>,
    mut handle_valid: impl FnMut(usize) -> bool,
    mut extra_info: impl FnMut() -> Option<usize>,
    mut extra_owner: impl FnMut() -> usize,
    mut self_clear: impl FnMut(i32),
    mut extra_clear: impl FnMut(),
    mut info_done: impl FnMut(usize) -> bool,
    mut info_finish: impl FnMut(usize, i32),
    mut begin_end: impl FnMut(usize, i32),
    mut process_call_a: impl FnMut(usize, i32),
    mut process_call_b: impl FnMut(usize, i32),
    mut process_call_c: impl FnMut(usize, i32),
    mut player_call: impl FnMut(),
    mut self_check: impl FnMut() -> bool,
    mut self_call: impl FnMut(),
) {
    if let Some(proc) = process {
        if handle_valid(proc) {
            let info = extra_info();
            let owner = extra_owner();
            self_clear(0);
            extra_clear();
            if let Some(i) = info {
                if !info_done(i) {
                    info_finish(i, 1);
                }
                begin_end(owner, 0x40000);
                state.f7b = 1;
                process_call_a(proc, 0);
            }
            state.f7c = 0xff;
            process_call_b(proc, 0);
            process_call_c(proc, 0);
            player_call();
        }
    }
    state.f78 = 1;
    state.f77 = 1;
    if !state.f79 && self_check() {
        self_call();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_diff() {
        let mut g = 0.0;
        assert_eq!(bounds_difference(&mut g, Some((10.0, 3.0)), || 99.0), 7.0);
        assert_eq!(bounds_difference(&mut g, None, || 99.0), 99.0);
    }

    #[test]
    fn level_minus_one_deletes() {
        let mut process = Some((5usize, 2i32));
        let mut deleted = 0;
        apply_process_level(&mut process, 0, 0,
            || -1, |_| {}, |_, _, _, _| {}, |_| deleted += 1, |_| 0,
            |_| {}, || false, || false, |_, _| {}, |_, _| {}, |_, _, _| {});
        assert_eq!(deleted, 1);
        assert!(process.is_none());
    }
}
