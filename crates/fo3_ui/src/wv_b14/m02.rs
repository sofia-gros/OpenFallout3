//! オプション同期コールバック群: メニューが有効な間は引数→大域値、
//! そうでなければ大域値→引数へ写す、という対の処理。
//! 丸め関数（刻み 1.0 固定の呼び出し）はシームとして受ける。

/// 有効ビット（ビット5）を持つメニュー状態。
pub struct MenuGate {
    pub flags: u32,
}

impl MenuGate {
    pub fn enabled(&self) -> bool {
        (self.flags >> 5) & 1 != 0
    }
}

/// 値と状態を持つ引数レコード（0067b3a0）。
pub struct ValueStateArg {
    pub value: i32,
    pub state: i32,
}

/// メニュー有効時: 引数の値を共有セルへ写し、保存値と異なればフラグを立てる。
/// そうでなければ保存値を引数へ戻し、状態を 0 にする。
pub fn sync_value_state(
    menu: Option<&mut MenuGate>,
    arg: &mut ValueStateArg,
    shared: &mut i32,
    saved: i32,
) {
    if let Some(state) = menu {
        if state.enabled() {
            *shared = arg.value;
            if saved != arg.value {
                state.flags |= 0x400000;
            } else {
                state.flags &= !0x400000;
            }
            return;
        }
    }
    arg.value = saved;
    arg.state = 0;
}

/// 真偽オプションの同期（0067bcb0）: 有効時は大域真偽へ、そうでなければ引数へ。
pub struct BoolOption {
    pub state: u32,
    pub aux: u32,
}

pub fn sync_bool_option(menu: Option<&MenuGate>, option: &mut BoolOption, global: &mut bool) {
    if let Some(state) = menu {
        if state.enabled() {
            *global = option.state == 1;
            return;
        }
    }
    option.state = *global as u32;
    option.aux = 0;
}

/// 真偽レコードの同期（0067b150 / 0067b240 / 0067b1a0 と同形）。
pub struct BoolRecord {
    pub choice: i32,
    pub enabled: i32,
}

pub fn sync_bool_record(menu: Option<&MenuGate>, record: &mut BoolRecord, global: &mut bool) {
    if let Some(state) = menu {
        if state.enabled() {
            *global = record.choice == 1;
            return;
        }
    }
    record.choice = *global as i32;
    record.enabled = 1;
}

/// ビットフィールド状態版の同期（0067b1f0: 復帰時の追加フィールドは 1）。
pub struct FieldOption {
    pub value: i32,
    pub extra: i32,
}

pub fn sync_field_option_1(menu_enabled: bool, option: &mut FieldOption, global: &mut u8) {
    if menu_enabled {
        *global = (option.value == 1) as u8;
    } else {
        option.value = (*global != 0) as i32;
        option.extra = 1;
    }
}

/// ビットフィールド状態版の同期（0067b290: 復帰時の追加フィールドは 0）。
pub fn sync_field_option_0(menu_enabled: bool, option: &mut FieldOption, global: &mut u8) {
    if menu_enabled {
        *global = (option.value == 1) as u8;
    } else {
        option.value = (*global != 0) as i32;
        option.extra = 0;
    }
}

/// 同期（0067b0f0）: 有効時は大域真偽へ写し、もう一方のメニューのフラグを反転する。
pub struct ChangeOption {
    pub value: u32,
    pub changed: u32,
}

pub fn sync_change_option(
    menu: Option<&MenuGate>,
    other_menu_flags: Option<&mut u32>,
    option: &mut ChangeOption,
    global: &mut bool,
) {
    if let Some(state) = menu {
        if state.enabled() {
            *global = option.value == 1;
            if let Some(flags) = other_menu_flags {
                *flags ^= 0x40;
            }
            return;
        }
    }
    option.value = *global as u32;
    option.changed = 1;
}

/// 全画面切替オプション（0067a4c0）。
pub struct ToggleEntry {
    pub value: i32,
    pub dirty: i32,
}

#[allow(clippy::too_many_arguments)]
pub fn apply_fullscreen_toggle(
    menu: Option<&MenuGate>,
    menu_tile: Option<&mut dyn FnMut(i32, f32)>,
    entry: &mut ToggleEntry,
    global_setting: &mut bool,
    property: i32,
    set_interface_bool: &mut dyn FnMut(bool),
    set_device_value: &mut dyn FnMut(bool),
    refresh_device: &mut dyn FnMut(),
    audio_active: Option<&mut bool>,
) {
    if let Some(state) = menu {
        if state.enabled() {
            let selected = entry.value == 1;
            set_interface_bool(!selected);
            if let Some(tile) = menu_tile {
                tile(property, selected as i32 as f32);
            }
            return;
        }
    }
    entry.value = !*global_setting as i32;
    let setting = *global_setting;
    set_device_value(setting);
    refresh_device();
    if let Some(active) = audio_active {
        *active = !*global_setting;
    }
    entry.dirty = 1;
}

/// プロファイル連動オプション（0067bd00）。
pub struct ProfileArg {
    pub value_field: i32,
    pub state_field: i32,
}

pub fn sync_profile_option(
    menu_active: bool,
    arg: &mut ProfileArg,
    global: &mut bool,
    audio_flag: Option<&mut bool>,
    profile_flag: bool,
) {
    if menu_active {
        *global = arg.value_field == 1;
        if let Some(flag) = audio_flag {
            *flag = *global;
        }
        return;
    }
    arg.value_field = *global as i32;
    arg.state_field = profile_flag as i32;
}

/// リスト再同期（00679a20 は selector=1、00679ad0 は selector=4）。
pub struct SyncList {
    pub index: u32,
    pub first: u32,
    pub count: u32,
}

pub fn resync_list(
    menu: Option<&MenuGate>,
    list: &mut SyncList,
    table: &[i32],
    control_value: &mut dyn FnMut() -> i32,
    set_control: &mut dyn FnMut(i32),
    set_tile_float: &mut dyn FnMut(f32),
) {
    if let Some(state) = menu {
        if state.enabled() {
            set_control(table[list.index as usize]);
            set_tile_float(0.0);
            return;
        }
    }
    list.first = 0;
    list.index = 0;
    while table[list.index as usize] != control_value() {
        list.index += 1;
        if list.index >= list.count {
            list.index = list.first;
            return;
        }
    }
}

/// スライダー同期（0067b790）。
pub struct SliderList {
    pub index: i32,
    pub first: i32,
    pub count: i32,
}

pub fn sync_slider_from_audio(
    list: Option<&mut SliderList>,
    menu: Option<&MenuGate>,
    global: &mut f32,
    audio_get: &mut dyn FnMut() -> f32,
    audio_set: &mut dyn FnMut(f32),
    round: &mut dyn FnMut(f32) -> f32,
) {
    if let Some(list) = list {
        if let Some(state) = menu {
            if state.enabled() {
                *global = list.index as f32 / (list.count - 1) as f32;
            } else {
                let last = (list.count - 1) as f32;
                list.index = round(audio_get() * last) as i32;
                list.first = round(last) as i32;
                return;
            }
        } else {
            let last = (list.count - 1) as f32;
            list.index = round(audio_get() * last) as i32;
            list.first = round(last) as i32;
            return;
        }
    }
    audio_set(*global);
}

/// 行スライダー同期（0067b940）。
pub struct SliderRow {
    pub value: i32,
    pub scaled: i32,
    pub count: u32,
}

pub fn sync_slider_row(
    row: Option<&mut SliderRow>,
    menu_active: bool,
    global: &mut f32,
    audio_get: &mut dyn FnMut() -> f32,
    audio_set: &mut dyn FnMut(f32),
    scaled_const: f64,
    round: &mut dyn FnMut(f32) -> f32,
) {
    if let Some(row) = row {
        if menu_active {
            *global = row.value as f32 / (row.count - 1) as f32;
        } else {
            let count = (row.count - 1) as f32;
            row.value = round(audio_get() * count) as i32;
            row.scaled = round((count as f64 * scaled_const) as f32) as i32;
            return;
        }
    }
    audio_set(*global);
}

/// データスライダー同期（0067bbd0）。
pub struct SliderData {
    pub value: i32,
    pub half: i32,
    pub count: u32,
}

pub fn sync_slider_data(
    data: Option<&mut SliderData>,
    menu_set: bool,
    global: &mut f32,
    manager_get: &mut dyn FnMut() -> f32,
    manager_set: &mut dyn FnMut(f32),
    round: &mut dyn FnMut(f32) -> f32,
) {
    if let Some(data) = data {
        if menu_set {
            *global = data.value as f32 / (data.count - 1) as f32;
        } else {
            let maximum = (data.count - 1) as f32;
            data.value = round(manager_get() * maximum) as i32;
            data.half = round(maximum * 0.5) as i32;
            return;
        }
    }
    manager_set(*global);
}

/// 音量スライダー同期（0067b860）。
pub struct VolumeArg {
    pub value: i32,
    pub scaled: i32,
    pub count: u32,
}

pub fn sync_volume(
    argument: Option<&mut VolumeArg>,
    menu_active: bool,
    global: &mut f32,
    audio_get: &mut dyn FnMut() -> f32,
    audio_set: &mut dyn FnMut(f32),
    scaled_const: f64,
    round: &mut dyn FnMut(f32) -> f32,
) {
    if let Some(argument) = argument {
        if menu_active {
            *global = argument.value as f32 / (argument.count - 1) as f32;
        } else {
            let denominator = (argument.count - 1) as f32;
            argument.value = round(audio_get() * denominator) as i32;
            argument.scaled = round((denominator as f64 * scaled_const) as f32) as i32;
            return;
        }
    }
    audio_set(*global);
}

/// 汎用スライダー同期（0067ba20: 復帰時の第2値は 0.75 倍）。
pub struct GenericSlider {
    pub position: i32,
    pub alt: i32,
    pub steps: u32,
}

pub fn sync_generic_slider(
    slider: Option<&mut GenericSlider>,
    menu: Option<&MenuGate>,
    global: &mut f32,
    audio_get: &mut dyn FnMut() -> f32,
    audio_set: &mut dyn FnMut(f32),
    round: &mut dyn FnMut(f32) -> f32,
) {
    if let Some(slider) = slider {
        let active = menu.map(|m| m.enabled()).unwrap_or(false);
        if !active {
            let mut count = (slider.steps - 1) as f32;
            slider.position = round(audio_get() * count) as i32;
            count *= 0.75;
            slider.alt = round(count) as i32;
            return;
        }
        *global = slider.position as f32 / (slider.steps - 1) as f32;
    }
    audio_set(*global);
}

/// ユーザーオプション同期（0067bb00）。
pub struct UserOptionSync {
    pub current_value: i32,
    pub pending_value: i32,
    pub count: u32,
}

pub fn sync_user_option(
    option: Option<&mut UserOptionSync>,
    menu: Option<&MenuGate>,
    global: &mut f32,
    audio_get: &mut dyn FnMut() -> f32,
    audio_set: &mut dyn FnMut(f32),
    round: &mut dyn FnMut(f32) -> f32,
) {
    if let Some(option) = option {
        if let Some(state) = menu {
            if state.enabled() {
                *global = option.current_value as f32 / (option.count - 1) as f32;
            } else {
                let count = (option.count - 1) as f32;
                option.current_value = round(audio_get() * count) as i32;
                option.pending_value = round(count) as i32;
                return;
            }
        } else {
            let count = (option.count - 1) as f32;
            option.current_value = round(audio_get() * count) as i32;
            option.pending_value = round(count) as i32;
            return;
        }
    }
    audio_set(*global);
}

/// 選択インデックスの同期（006799d0）。
pub fn sync_selection_index(
    menu: Option<&MenuGate>,
    list: &mut SyncList,
    saved: &mut i32,
    player_selection: &mut i32,
) {
    if let Some(state) = menu {
        if state.enabled() {
            let value = list.index as i32;
            *saved = value;
            *player_selection = value;
            return;
        }
    }
    list.index = *player_selection as u32;
    list.first = 2;
}

/// 保留値の確定（0067d3b0）: 現在値と保留値が異なれば確定し、変更通知を出す。
pub struct PendingOption {
    pub current_value: i32,
    pub pending_value: i32,
    pub has_callback: bool,
}

pub fn commit_pending_option(
    option: Option<&mut PendingOption>,
    menu_flags: &mut u32,
    show_option: &mut dyn FnMut(i32),
    arg: i32,
    run_callback: &mut dyn FnMut(),
) {
    if let Some(user) = option {
        if user.current_value != user.pending_value {
            user.current_value = user.pending_value;
            show_option(arg);
            if user.has_callback {
                run_callback();
                *menu_flags |= 2;
            }
        }
    }
}
