//! ledger-S008 行 23,25,26,27,34,35,36,38,39 の下書き。

use crate::reatk_b141::support::{ParamBag, ParseFn};
use std::collections::HashMap;

// ---- 行23 (0x00520c70): AI 処理のトグル ----
#[derive(Clone, Debug)]
pub struct ActorInfo {
    pub enabled: bool,
    pub name: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum AiEvent {
    ProcessToggle(u32),
    ResetAll,
}
#[derive(Default)]
pub struct AiState {
    pub console_echo: bool,
    pub all_ai: bool,
    /// seam: 参照からアクターへの動的キャスト結果
    pub ref_actor: Option<u32>,
    pub actors: HashMap<u32, ActorInfo>,
    pub prints: Vec<String>,
    pub events: Vec<AiEvent>,
}
pub fn toggle_ai_processing(st: &mut AiState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // actor = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    let actor = if bag.form != 0 { Some(bag.form) } else { st.ref_actor };
    if let Some(id) = actor {
        if let Some(info) = st.actors.get_mut(&id) {
            info.enabled = !info.enabled;
            let (enabled, name) = (info.enabled, info.name.clone());
            // seam: アクター側の処理リセット callee (006f4d30)
            st.events.push(AiEvent::ProcessToggle(id));
            if st.console_echo {
                // 正典の書式は "%s processing is  %s"（空白2つ）
                st.prints.push(format!("{} processing is  {}", name, if enabled { "On" } else { "Off" }));
            }
        }
        // 正典では actor が指す実体がある前提で進む。登録のない識別子は seam 側の責務として無処理
    } else {
        st.all_ai = !st.all_ai;
        if st.console_echo {
            st.prints.push(format!("All AI Processing is  {}", if st.all_ai { "On" } else { "Off" }));
        }
        if !st.all_ai {
            // seam: 全体リセット callee (0078d030)
            st.events.push(AiEvent::ResetAll);
        }
    }
    true
}

// ---- 行25/26 (0x00520df0 / 0x00520e40): 抽出値を真偽として別々の大域へ格納 ----
#[derive(Default)]
pub struct FlagStore {
    pub stored: bool,
}
pub fn store_requested_flag(st: &mut FlagStore, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // requested = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    st.stored = bag.i[0] != 0;
    true
}
pub fn store_value_flag(st: &mut FlagStore, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // value = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    st.stored = bag.i[0] != 0;
    true
}

// ---- 行27 (0x00520e90): モード値とマネージャ確認の合成で設定する ----
#[derive(Clone, Debug, PartialEq)]
pub enum ModeSetEvent {
    Apply(bool),
}
#[derive(Default)]
pub struct ModeSetState {
    /// seam: マネージャ callee (0076d870) の戻り
    pub manager_check_result: bool,
    pub checked_with: Option<bool>,
    pub events: Vec<ModeSetEvent>,
}
pub fn set_mode_flag(st: &mut ModeSetState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // mode = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    let mode = bag.i[0];
    let check_arg = (mode >= 1 && mode <= 2) || mode == 5;
    st.checked_with = Some(check_arg);
    let checked = st.manager_check_result;
    let arg = mode != 4 && checked && mode >= 1;
    // seam: 設定 callee (00b2adb0)
    st.events.push(ModeSetEvent::Apply(arg));
    true
}

// ---- 行34 (0x00521160): UI モード切替 ----
#[derive(Clone, Debug)]
pub struct GridInfo {
    pub interior: bool,
    pub center: (i32, i32),
    /// seam: 範囲設定値。半径は (値-1)/2 で求まる
    pub radius_setting: i32,
    pub current_cell: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub enum UiEvent {
    SetActive(bool),
    SetUnknownFlag(bool),
    ApplyCell(u32),
}
#[derive(Default)]
pub struct UiModeState {
    pub manager_active: bool,
    pub saved_mode: u32,
    pub flag_c: bool,
    pub flag_d: bool,
    pub flag_e: bool,
    pub grid: Option<GridInfo>,
    /// seam: 座標からセル識別子を引くグリッド検索（セル→ハンドル→セルの2段）
    pub cell_lookup: HashMap<(i32, i32), u32>,
    pub events: Vec<UiEvent>,
}
pub fn set_ui_mode(st: &mut UiModeState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.u[0] = 4; // uiMode = 4 初期化
    if !parse(&mut bag) {
        return false;
    }
    let mut ui_mode = bag.u[0];
    if ui_mode > 6 {
        ui_mode = 4;
    }
    let mut b_active = st.manager_active;
    if ui_mode == 4 {
        ui_mode = (!b_active) as u32;
    }
    if ui_mode == 5 {
        st.flag_c = !st.flag_c;
        if b_active {
            ui_mode = st.saved_mode;
            // seam: マネージャ callee (005c8720) を false で
            st.events.push(UiEvent::SetActive(false));
            b_active = false;
        } else {
            ui_mode = 0;
        }
    }
    if ui_mode == 6 {
        st.flag_d = !st.flag_d;
        if b_active {
            ui_mode = st.saved_mode;
            st.events.push(UiEvent::SetActive(false));
            b_active = false;
        }
        ui_mode = 3;
    }
    if ui_mode != 0 {
        st.flag_e = true;
        if ui_mode == 2 {
            // seam: マネージャ callee (005c8890) を true で
            st.events.push(UiEvent::SetUnknownFlag(true));
        } else if ui_mode == 1 || ui_mode == 3 {
            st.events.push(UiEvent::SetUnknownFlag(false));
        }
        st.saved_mode = ui_mode;
        if !b_active {
            if let Some(grid) = &st.grid {
                if !grid.interior {
                    let radius = (grid.radius_setting - 1) / 2;
                    let (cx, cy) = grid.center;
                    let mut x = cx - radius;
                    while x <= cx + radius {
                        let mut y = cy - radius;
                        while y <= cy + radius {
                            if let Some(cell) = st.cell_lookup.get(&(x, y)) {
                                // seam: マネージャ callee (005c9bf0) を (セル, false) で
                                st.events.push(UiEvent::ApplyCell(*cell));
                            }
                            y += 1;
                        }
                        x += 1;
                    }
                } else {
                    st.events.push(UiEvent::ApplyCell(grid.current_cell));
                }
            }
            // 正典ではセルの有無によらず最後に有効化 callee (005c8720) を true で呼ぶ
            st.events.push(UiEvent::SetActive(true));
        }
    } else {
        st.flag_e = false;
        st.events.push(UiEvent::SetActive(false));
    }
    true
}

// ---- 行35/36 (0x00521370 / 0x00521460): 文字列を走査して id を引き、対象を呼ぶ ----
#[derive(Clone, Debug, PartialEq)]
pub enum IdEvent {
    Register { id: u32, parent: u32 },
    Call5520(u32),
    Call5500(u32),
}
#[derive(Default)]
pub struct IdCallState {
    /// seam: スクリプトの親取得 callee (00455470) の戻り（なし = 0）
    pub script_parent: Option<u32>,
    pub script_present: bool,
    pub events: Vec<IdEvent>,
}
fn scanned_id_common(st: &mut IdCallState, id: u32) -> (bool, Option<u32>) {
    if id == 0 {
        return (false, None);
    }
    // 正典は親取得を条件式と実引数の2回評価する。seam の値は不変として1回だけ読む
    // （script の有無は script_parent の有無に畳み込んである）
    let parent = st.script_parent;
    (true, parent)
}
pub fn call_by_scanned_id_a(st: &mut IdCallState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        return false;
    }
    // 正典は抽出テキストを書式 "%x"（バイナリ実測）で走査する callee (00c04515) に渡す。
    // 走査そのものは行36と共通の scan_hex が担う
    let id = scan_hex(&bag.text_string());
    let (go, parent) = scanned_id_common(st, id);
    if go {
        if let Some(p) = parent {
            // seam: 登録 callee (00454a40)
            st.events.push(IdEvent::Register { id, parent: p });
        }
        // seam: 対象取得 (005e9ad0) 後のメソッド (005e5520)
        st.events.push(IdEvent::Call5520(id));
    }
    true
}
/// 16進走査（書式 "%x"）: 先行空白を飛ばし、符号と 0x 接頭辞を許す C の %x 相当。
fn scan_hex(text: &str) -> u32 {
    let t = text.trim_start();
    let (neg, t) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let t = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    let digits: String = t.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    if digits.is_empty() {
        return 0;
    }
    let v = u32::from_str_radix(&digits, 16).unwrap_or(u32::MAX);
    if neg { v.wrapping_neg() } else { v }
}
pub fn call_by_scanned_id_b(st: &mut IdCallState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        return false;
    }
    let id = scan_hex(&bag.text_string());
    let (go, parent) = scanned_id_common(st, id);
    if go {
        if let Some(p) = parent {
            st.events.push(IdEvent::Register { id, parent: p });
        }
        // seam: 対象取得 (005e9ad0) 後のメソッド (005e5500)
        st.events.push(IdEvent::Call5500(id));
    }
    true
}

// ---- 行38/39 (0x005215a0 / 0x00521650): 通知して対象へ渡す ----
#[derive(Clone, Debug, PartialEq)]
pub enum TextEvent {
    Notify,
    PlayerCall { text: String, arg: u32 },
}
#[derive(Default)]
pub struct TextNotifyState {
    pub events: Vec<TextEvent>,
}
pub fn notify_text(st: &mut TextNotifyState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        return false;
    }
    // seam: 通知 callee (00619660)、続いてプレイヤー側 callee (00783100) を (text, 0) で
    st.events.push(TextEvent::Notify);
    st.events.push(TextEvent::PlayerCall { text: bag.text_string(), arg: 0 });
    true
}

#[derive(Default)]
pub struct LookupState {
    pub manager_present: bool,
    pub lookup1: Option<u32>,
    pub lookup2: Option<u32>,
    pub lookup3: Option<u32>,
    pub player_changed: u32,
    pub events: Vec<TextEvent>,
}
pub fn lookup_and_call(st: &mut LookupState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // object/first/second = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    if bag.form == 0 {
        return false;
    }
    if st.manager_present {
        // seam: マネージャの解放 callee (004c1be0)。事象は TextEvent::Notify とは別系統だが
        // 呼び出し順の記録として Notify を流用しない: ここでは専用に数えない
    }
    // seam: 3段の検索 callee (00501d20 / 00503ea0 / 0043c3c0)
    let target = st.lookup1.or(st.lookup2).or(st.lookup3);
    if let Some(t) = target {
        st.events.push(TextEvent::Notify);
        st.events.push(TextEvent::PlayerCall { text: String::new(), arg: t });
    }
    st.player_changed = 1;
    true
}
