//! バッチ13: FOV 設定、再初期化、更新、対象探索、述語、保存サイズ計算。

/// VA 0076fc10: FOV の設定。フィールドへ書き、シーンとシェーダ管理へ同じ値を伝え、
/// フィールド値を返す。
pub fn set_fov(
    field: &mut f32,
    value: f32,
    mut scene_set: impl FnMut(f32, bool, i32, bool),
    mut shader_set: impl FnMut(f32),
) -> f32 {
    *field = value;
    scene_set(value, false, 0, false);
    shader_set(value);
    *field
}

/// VA 0076fc50 の所有者状態。
#[derive(Default)]
pub struct ReinitState {
    pub value: f32,
    pub process: Option<usize>,
    pub extra: Option<usize>,
}

/// VA 0076fc50: プロセスの再初期化。値を 0 にして通知し、旧プロセスを破棄して
/// 新プロセスと作業オブジェクトを作り、管理者へ自身値で 2 回登録し（間に旧プロセス破棄）、
/// 自己呼び出しの後、保持者から鍵上位で追加オブジェクトを作り、仕上げの 2 呼び出しを行う。
#[allow(clippy::too_many_arguments)]
pub fn reinitialize_process(
    state: &mut ReinitState,
    global_arg: usize,
    mut notify: impl FnMut(i32),
    mut delete_process: impl FnMut(usize),
    mut create_process: impl FnMut() -> usize,
    mut create_worker: impl FnMut() -> usize,
    mut worker_init: impl FnMut(usize, usize),
    mut self_value: impl FnMut() -> i32,
    mut manager_register: impl FnMut(i32),
    mut self_call: impl FnMut(),
    mut get_holder: impl FnMut() -> Option<usize>,
    mut holder_key: impl FnMut(usize) -> i32,
    mut create_extra: impl FnMut(usize, i32) -> usize,
    mut finish_first: impl FnMut(i32, i32, i32),
    mut finish_second: impl FnMut(),
) {
    state.value = 0.0;
    notify(0x10);
    if let Some(p) = state.process {
        delete_process(p);
    }
    state.process = Some(create_process());
    let worker = create_worker();
    worker_init(worker, state.process.unwrap());
    manager_register(self_value());
    if let Some(p) = state.process {
        delete_process(p);
    }
    state.process = Some(worker);
    manager_register(self_value());
    self_call();
    match get_holder() {
        Some(s) => {
            let hi = holder_key(s) >> 16;
            state.extra = Some(create_extra(global_arg, hi));
        }
        None => {
            state.extra = None;
        }
    }
    finish_first(0, 0, 0);
    finish_second();
}

/// VA 0076fe20: 更新ティック。大域値へ管理者の係数を掛け、カウンタを挟んで
/// 対象・サブ・制御へ適用し、自己更新を行う。
pub fn tick_update(
    counter: &mut i32,
    base_value: f32,
    global_constant: f32,
    mut factor: impl FnMut() -> f32,
    mut get_target: impl FnMut() -> Option<usize>,
    mut apply_target: impl FnMut(usize, f32, f32),
    sub: Option<usize>,
    mut apply_sub: impl FnMut(usize, f32, f32),
    ctrl: Option<usize>,
    mut apply_ctrl: impl FnMut(usize, f32),
    mut update_self: impl FnMut(),
) {
    let mut f = base_value;
    *counter += 1;
    f *= factor();
    if let Some(t) = get_target() {
        apply_target(t, f, global_constant);
    }
    if let Some(s) = sub {
        apply_sub(s, f, global_constant);
    }
    if let Some(c) = ctrl {
        apply_ctrl(c, f);
    }
    update_self();
    *counter -= 1;
}

/// VA 007705f0: 対象の探索。対象が大域対象と一致すればヘルパーを適用してフラグを立てる。
/// その後リストを辿り、各要素の取得結果が対象と一致するか、解決先の確認が立てばフラグを立てる。
/// 取得結果の確認は原典では同じ呼び出しを 2 回並べる。
pub fn search_target_in_list(
    found_flag: &mut bool,
    target: usize,
    global_target: usize,
    helper: Option<usize>,
    out_token: usize,
    items: &[Option<usize>],
    mut apply_helper: impl FnMut(usize, usize, i32),
    mut get_related: impl FnMut(usize) -> Option<usize>,
    mut related_check: impl FnMut(usize) -> bool,
    mut resolve: impl FnMut(usize) -> Option<usize>,
    mut code_of: impl FnMut(usize) -> i32,
    mut resolved_check: impl FnMut(usize, i32) -> bool,
) {
    if target == global_target {
        if let Some(h) = helper {
            apply_helper(h, out_token, 0);
        }
        *found_flag = true;
    }
    for item in items {
        let it = match item {
            None => break,
            Some(x) => *x,
        };
        if *found_flag {
            break;
        }
        let p = get_related(it);
        if p == Some(target) {
            *found_flag = true;
        }
        if let Some(pp) = p {
            if related_check(pp) && related_check(pp) {
                if let Some(q) = resolve(pp) {
                    let code = code_of(pp);
                    if resolved_check(q, code) {
                        *found_flag = true;
                    }
                }
            }
        }
    }
}

/// VA 00770700: アイテムの生成。プレイヤー確認が無ければサブを呼び、フィールドを 1 にし、
/// 内部スロットが 7 なら呼び出しを行い、種別 6 のアイテムを作って整え、
/// 作業オブジェクトを付けて破棄し、自己へ取り付ける。
#[allow(clippy::too_many_arguments)]
pub fn create_and_attach_item(
    field: &mut i32,
    item_flags: &mut i32,
    arg: usize,
    mut player_ready: impl FnMut() -> bool,
    mut player_sub_call: impl FnMut(),
    mut slot_call: impl FnMut(i32),
    mut inner_slot: impl FnMut() -> i32,
    mut call_zero: impl FnMut(i32),
    mut create_item: impl FnMut(i32) -> usize,
    mut init_item: impl FnMut(usize, i32),
    mut create_worker: impl FnMut() -> usize,
    mut init_worker: impl FnMut(usize, usize),
    mut attach_worker: impl FnMut(usize, usize),
    mut finish_worker: impl FnMut(usize),
    mut free_worker: impl FnMut(usize),
    mut clear_item_field: impl FnMut(usize),
    mut attach_self: impl FnMut(usize, i32, i32),
) {
    if !player_ready() {
        player_sub_call();
    }
    *field = 1;
    slot_call(0);
    if inner_slot() == 7 {
        call_zero(0);
    }
    let item = create_item(6);
    init_item(item, 6);
    *item_flags = (*item_flags & !2) | 4;
    let worker = create_worker();
    init_worker(worker, arg);
    attach_worker(item, worker);
    if worker != 0 {
        finish_worker(worker);
        free_worker(worker);
    }
    clear_item_field(item);
    attach_self(item, 0, 1);
}

/// VA 00770860: アクターがプレイヤーを対象にできるかの述語。
pub fn actor_can_target_player(
    check_first: bool,
    flags: u32,
    check_second: bool,
    field: i32,
    package: Option<(i32, usize, bool)>, // (種別, プロセス所有者, 第3確認)
    player: usize,
) -> bool {
    let mut result = false;
    if !check_first && ((flags >> 11) & 1) == 0 && !check_second && field != 5 {
        if let Some((ty, owner, third_ok)) = package {
            if (ty == 1 || ty == 7) && owner == player && !third_ok {
                result = true;
            }
        }
    }
    result
}

/// VA 007708e0: 対象判定の述語（引数フラグで 2 形）。
/// 前段の確認がどれか立てば false。前処理呼び出しの後、パッケージとデータで分岐する。
/// フラグ無し形ではパッケージが無い場合の種別参照は原典では未定義動作（対象外）。
#[allow(clippy::too_many_arguments)]
pub fn actor_targets_player(
    check_first: bool,
    flags: u32,
    check_second: bool,
    field: i32,
    flag: bool,
    player: usize,
    player_field: usize,
    mut process_call: impl FnMut(i32),
    package: Option<PackageView>,
    data_target: Option<usize>,
    mut package_owner_of: impl FnMut(usize) -> usize,
    mut process_owner: impl FnMut() -> usize,
    mut actor_check_third: impl FnMut() -> bool,
) -> bool {
    if check_first || ((flags >> 11) & 1) != 0 || check_second || field == 5 {
        return false;
    }
    process_call(1);
    if flag {
        let target = data_target;
        let first = matches!(package, Some(ref p) if package_owner_of(p.token) == player);
        let second = (target == Some(player) || process_owner() == player)
            && package.map(|p| p.ty).unwrap_or(0) != 9;
        if first || second {
            if target == Some(player) {
                return !actor_check_third();
            }
            return true;
        }
    } else if let Some(p) = package {
        if (p.ty == 1 || p.ty == 7) && p.has_target {
            let t = data_target;
            let resolved_matches = match p.target_resolved {
                Some(x) => x == player_field,
                None => false,
            };
            if (!t.is_some() && p.target_resolved.is_some() && resolved_matches) || t == Some(player) {
                return !p.done;
            }
        }
    }
    false
}

/// VA 007708e0 のパッケージ見え方。
#[derive(Clone, Copy)]
pub struct PackageView {
    pub token: usize,
    pub ty: i32,
    pub has_target: bool,
    pub target_resolved: Option<usize>,
    pub done: bool,
}

/// VA 00770a10: 保存サイズの計算。版数と有効フラグに応じた加算を u16 の折り返しで行う。
/// デバッグ時は 2 回ログを出す（書式は原典の文字列定数）。
#[allow(clippy::too_many_arguments)]
pub fn compute_save_size(
    flags: u32,
    version: u32,
    stream_active: bool,
    debug: bool,
    entry: Option<(u32, i32, String)>,
    count_field: i32,
    global_list_count: i32,
    own_list_count: i32,
    effects_count: i32,
    mods_count: i32,
    full_name_len: usize,
    cell_matches_default: Option<bool>,
    mut size_extra_first: impl FnMut(u32) -> u16,
    mut size_extra_second: impl FnMut(usize) -> u16,
    mut size_tail: impl FnMut(u32) -> u16,
    mut size_misc: impl FnMut() -> u16,
    mut size_base: impl FnMut() -> u16,
    mut size_cell: impl FnMut() -> u16,
    mut log: impl FnMut(String),
) -> u16 {
    let mut size: u16 = 0;
    if stream_active {
        size = size.wrapping_add(6);
    }
    size = size.wrapping_add(0x248);
    if version >= 0x31 {
        size = size.wrapping_add(0x124);
    }
    size = size.wrapping_add(4);
    if debug {
        if let Some((id, value, ref name)) = entry {
            log(format!(
                "GetSaveSize(): {:<5} for form {:08X} {} with flags {:08X} ending at line {} in file {}",
                size, id, name, value, 0x2ba9, "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\AI\\PlayerCharacter.cpp"
            ));
        }
    }
    size = size.wrapping_add(size_extra_first(flags));
    let start_size = size;
    if stream_active {
        size = size.wrapping_add(6);
    }
    if flags & 0x1000_0000 != 0 {
        size = size.wrapping_add(size_extra_second(0));
    }
    size = size.wrapping_add(0x54);
    if (0x28..0x2d).contains(&version) {
        size = size.wrapping_add(0x18);
    }
    if version >= 0x39 {
        size = size.wrapping_add(0x7c);
    }
    if version >= 0x3f {
        size = size.wrapping_add(1);
    }
    if version >= 0x40 {
        size = size.wrapping_add(0xc);
    }
    if version >= 0x49 {
        size = size.wrapping_add(5);
    }
    if version >= 0x71 {
        size = size.wrapping_add(0xa);
    }
    if version >= 0x78 {
        size = size.wrapping_add(1);
    }
    if version >= 0x7a {
        size = size.wrapping_add(4);
    }
    size = size.wrapping_add(0x28);
    if (0x28..0x2d).contains(&version) {
        size = size.wrapping_add(4);
    }
    if version >= 0x40 {
        size = size.wrapping_add(4);
    }
    if version >= 0x42 {
        size = size.wrapping_add(4);
    }
    if version >= 0x57 {
        size = size.wrapping_add(4);
    }
    if version >= 0x60 {
        size = size.wrapping_add(4);
    }
    if version >= 0x63 {
        size = size.wrapping_add(2);
    }
    if version >= 0x6c {
        size = size.wrapping_add(4);
    }
    if version >= 0x6f {
        size = size.wrapping_add((count_field * 5 + 2) as u16);
    }
    if version >= 0x73 {
        size = size.wrapping_add(2);
        size = size.wrapping_add((global_list_count * 4) as u16);
    }
    size = size.wrapping_add(size_extra_second(1));
    size = size.wrapping_add(size_tail(flags).wrapping_add(6));
    size = size.wrapping_add((own_list_count * 4 + 2) as u16);
    size = size.wrapping_add((effects_count * 6) as u16);
    size = size.wrapping_add((mods_count * 5) as u16).wrapping_add(size_misc());
    size = size.wrapping_add(size_base());
    size = size.wrapping_add(((full_name_len + 1) as u8) as u16).wrapping_add(1);
    if version >= 0x2c {
        size = size.wrapping_add(4);
        if cell_matches_default == Some(true) {
            size = size.wrapping_add(size_cell());
        }
    }
    if version >= 0x45 {
        size = size.wrapping_add(4);
    }
    if debug {
        if let Some((id, value, ref name)) = entry {
            log(format!(
                "GetSaveSize(): {:<5} for form {:08X} {} with flags {:08X} ending at line {} in file {}",
                size.wrapping_sub(start_size), id, name, value, 0x2cb5, "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\AI\\PlayerCharacter.cpp"
            ));
        }
    }
    size
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn fov_roundtrip() {
        let mut f = 0.0;
        let v = set_fov(&mut f, 75.0, |_, _, _, _| {}, |_| {});
        assert_eq!(v, 75.0);
    }

    #[test]
    fn save_size_versions() {
        let s = compute_save_size(0, 0x20, false, false, None, 0, 0, 0, 0, 0, 3, None,
            |_| 0, |_| 0, |_| 0, || 0, || 0, || 0, |_| {});
        // 0x248 + 4 + 0x54 + 0x28 + tail 6 + own 2 + name ((3+1) as u8 +1=5)
        assert_eq!(s, 0x248 + 4 + 0x54 + 0x28 + 6 + 2 + 5);
        let s2 = compute_save_size(0, 0x31, true, false, None, 0, 0, 0, 0, 0, 0, None,
            |_| 0, |_| 0, |_| 0, || 0, || 0, || 0, |_| {});
        assert_eq!(s2, 6 + 0x248 + 0x124 + 4 + 6 + 0x54 + 0x28 + 6 + 2 + 2 + 4); // 最後の 4 は版数 0x2c 以上の分
    }

    #[test]
    fn target_search() {
        let mut found = false;
        search_target_in_list(&mut found, 5, 9, None, 0,
            &[Some(1), Some(2)],
            |_, _, _| {},
            |i| if i == 2 { Some(5) } else { None },
            |_| false,
            |_| None,
            |_| 0,
            |_, _| false);
        assert!(found);
    }

    #[test]
    fn predicates() {
        assert!(actor_can_target_player(false, 0, false, 0, Some((1, 42, false)), 42));
        assert!(!actor_can_target_player(false, 1 << 11, false, 0, Some((1, 42, false)), 42));
        assert!(!actor_can_target_player(false, 0, false, 5, Some((1, 42, false)), 42));
    }
}
