//! 第一群その3: 対象配置・電源断音・ウィジェット構築・先頭要素保証等の本体群。

/// 0x0069d550: 対象が存在すれば位置を (seam x, 0, 0) に置き、全て 0 の引数で適用する。
pub fn place_target(
    position: &mut Option<[f32; 3]>,
    seam_x: f32,
    apply: &mut dyn FnMut([f32; 6]),
) {
    if let Some(pos) = position {
        *pos = [seam_x, 0.0, 0.0];
        apply([0.0; 6]);
    }
}

/// 0x0069d720: 電源断音を再生し、対象があれば破棄して消去し、最後に大域呼び出し 0 を行う。
/// 手順は log seam に記録する（音生成→再生→破棄→大域）。
pub fn terminal_power_down(object: &mut Option<u32>, log: &mut dyn FnMut(&'static str)) {
    log("sound");
    log("play");
    if object.is_some() {
        log("destroy");
        *object = None;
    }
    log("global0");
}

/// ウィジェット構築時に読む大域値 seam。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidgetGlobals {
    pub a: i32,
    pub b: i32,
    pub f58: f32,
    pub f5c: f32,
    pub f60: f32,
}

/// 構築後のウィジェット所有者の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidgetState {
    pub widget_created: bool,
    pub widget_a: i32,
    pub widget_b: i32,
    pub widget_val: i32,
    pub smart_reset: bool,
    pub flag28: bool,
    pub a: i32,
    pub b: i32,
    pub flag54: bool,
    pub f58: f32,
    pub f5c: f32,
    pub f60: f32,
}

/// 0x00697200: ウィジェットを生成・初期化し、大域値 seam から各フィールドを埋める。
pub fn construct_widget(globals: WidgetGlobals) -> WidgetState {
    WidgetState {
        widget_created: true,
        widget_a: 0,
        widget_b: 0,
        widget_val: 1,
        smart_reset: true,
        flag28: false,
        a: globals.a,
        b: globals.b,
        flag54: false,
        f5c: globals.f5c,
        f60: globals.f60,
        f58: globals.f58,
    }
}

/// 鎖要素（empty が番兵）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntryNode {
    pub empty: bool,
}

/// 0x0068b6f0: 所有者が存在すれば鎖を辿り、empty で止めて各要素へ通知する。
pub fn notify_all_entries(present: bool, nodes: &[EntryNode], call: &mut dyn FnMut()) {
    if present {
        for node in nodes {
            if node.empty {
                break;
            }
            call();
        }
    }
}

/// 0x00680cb0: 先頭要素かそのデータが無ければ初期化し、直後に読み直して
/// 有効なら有効化、そうでなければエラー記録を行い、最後に後処理を呼ぶ。
/// activatable は読み直し後の「先頭が存在し empty でない」状態の seam。
pub fn ensure_head(
    has_head: bool,
    has_data: bool,
    activatable: bool,
    init: &mut dyn FnMut(),
    activate: &mut dyn FnMut(),
    error: &mut dyn FnMut(),
    finish: &mut dyn FnMut(),
) {
    if !has_head || !has_data {
        init();
    }
    if activatable {
        activate();
    } else {
        error();
    }
    finish();
}

/// 0x0069d360: 電源断音を名前 seam・フラグ 0x121・遅延なしで再生する。
pub fn play_power_down_sound(name: &str, play: &mut dyn FnMut(&str, u32, bool)) {
    play(name, 0x121, false);
}

/// 0x0069d7d0: 参照が存在すれば管理呼び出しの後に参照を落として消去する。
pub fn release_global_ref(
    present: &mut bool,
    manager_call: &mut dyn FnMut(),
    drop_ref: &mut dyn FnMut(),
) {
    if *present {
        manager_call();
        drop_ref();
        *present = false;
    }
}

/// 0x0069a750: 表示指定されたタイルについて隠しフラグ bit0 を落とす。
pub fn show_menu_tiles(show: [bool; 3], flags: &mut [u32; 3]) {
    for i in 0..3 {
        if show[i] {
            flags[i] &= !1u32;
        }
    }
}
