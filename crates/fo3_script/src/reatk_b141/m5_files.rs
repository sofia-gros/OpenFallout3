//! ledger-S008 行 108,110,111,114,118,122,123,124,131,133,139,166,175,176,178 の下書き。

use crate::reatk_b141::support::{ParamBag, ParseFn};

// ---- 行108 (0x00523f30): フォーム種別名の一致判定 ----
#[derive(Default)]
pub struct FormTypeState {
    /// seam: 種別情報テーブルの名前列
    pub type_names: Vec<String>,
    pub obj_type_index: usize,
    pub tls_echo: bool,
    pub result: f64,
    pub prints: Vec<String>,
}
pub fn is_form_type(st: &mut FormTypeState, parse: &mut ParseFn) -> bool {
    st.result = 0.0; // *result = 0.0 は抽出より前に書かれる
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        return false;
    }
    if let Some(expected) = st.type_names.get(st.obj_type_index) {
        if *expected == bag.text_string() {
            st.result = 1.0;
        }
    }
    if st.tls_echo {
        st.prints.push(format!("Get Is Form Type >> {:.2}", st.result));
    }
    true
}

// ---- 行110/111 (0x005240a0 / 0x00524160): セーブ／ロード系 callee ----
#[derive(Clone, Debug, PartialEq)]
pub enum SaveEvent {
    CallA { text: String, neg: i32, flag: bool },
    CallB { text: String, neg: i32, flag: bool, always: bool },
}
#[derive(Default)]
pub struct SaveLoadState {
    pub events: Vec<SaveEvent>,
}
pub fn save_load_a(st: &mut SaveLoadState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // mode = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    // seam: マネージャ callee (006d5ee0) を (text, -1, mode!=0) で
    st.events.push(SaveEvent::CallA { text: bag.text_string(), neg: -1, flag: bag.i[0] != 0 });
    true
}
pub fn save_load_b(st: &mut SaveLoadState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // iflag = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    // seam: マネージャ callee (006d5750) を (filename, -1, iflag!=0, true) で
    st.events.push(SaveEvent::CallB { text: bag.text_string(), neg: -1, flag: bag.i[0] != 0, always: true });
    true
}

// ---- 行114 (0x00524280): 名前の一致でモードを設定する ----
#[derive(Clone, Debug, PartialEq)]
pub enum ModeNameEvent {
    SetMode(bool),
}
#[derive(Default)]
pub struct ModeByNameState {
    pub manager_present: bool,
    /// seam: 比較対象文字列（内容未同定のため入力として受ける）
    pub compare_text: String,
    /// seam: バッファの初期文字列（内容未同定のため入力として受ける）
    pub default_buffer: String,
    pub events: Vec<ModeNameEvent>,
}
pub fn set_mode_by_name(st: &mut ModeByNameState, parse: &mut ParseFn) -> bool {
    // バッファは初期文字列で満たされた状態で抽出先になる
    let mut bag = ParamBag::default();
    let init = st.default_buffer.clone();
    bag.text[..init.len()].copy_from_slice(init.as_bytes());
    if !parse(&mut bag) {
        return false;
    }
    if st.manager_present {
        let matched = bag.text_string().eq_ignore_ascii_case(&st.compare_text);
        // seam: モード設定 callee (006d5230)
        st.events.push(ModeNameEvent::SetMode(matched));
    }
    true
}

// ---- 行118 (0x00524540): ファイルへダンプする ----
#[derive(Clone, Debug, PartialEq)]
pub enum DumpEvent {
    Report1,
    OpenStream,
    Seek,
    ControllerProcess,
    ServiceProcess,
    CloseStream,
    Report2,
}
#[derive(Default)]
pub struct DumpState {
    pub params_present: bool,
    pub controller_present: bool,
    /// seam: サービス取得 callee (0058a820) の結果の有無
    pub service_present: bool,
    pub counter: i64,
    pub events: Vec<DumpEvent>,
}
fn adjust_counter(st: &mut DumpState, enter: bool) {
    if enter {
        st.counter += 1;
    } else {
        st.counter -= 1;
    }
    if st.counter < 0 {
        st.counter = 0;
    }
}
pub fn dump_to_file(st: &mut DumpState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // buffer[0]=0 初期化
    if st.params_present && !parse(&mut bag) {
        return false;
    }
    adjust_counter(st, true);
    // seam: 報告 callee (00887da0)。書式文字列は未同定のため事象として記録
    st.events.push(DumpEvent::Report1);
    // ファイル名の組み立て (00403230) はバッファからの整形で、結果は接続側の責務
    // seam: ストリーム生成 (1, 0x2800, 0) とシーク (00bcde70) を (0,0) で
    st.events.push(DumpEvent::OpenStream);
    st.events.push(DumpEvent::Seek);
    if st.controller_present {
        // seam: コントローラ callee (0042fe30) を (stream, 0) で
        st.events.push(DumpEvent::ControllerProcess);
    }
    if st.service_present {
        // 正典はサービス取得を条件式と本体で2回評価する。seam の値は不変として1回だけ読む
        // seam: サービス callee (0058c860)
        st.events.push(DumpEvent::ServiceProcess);
    }
    // seam: ストリームの後処理 (00bcd770)
    st.events.push(DumpEvent::CloseStream);
    st.events.push(DumpEvent::Report2);
    adjust_counter(st, false);
    true
}

// ---- 行122,123,124,139,175,176,178: 抽出値をそのまま転送して結果を返す ----
#[derive(Default)]
pub struct ForwardState {
    /// seam: 転送先 callee の戻り
    pub seam_result: bool,
    pub calls: Vec<(i32, i32)>,
}
fn forward(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // value/form = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    // 転送先は行ごとに異なる callee（MAPPING.md 参照）。引数は (対象, value, 0, result)
    st.calls.push((bag.i[0], 0));
    st.seam_result
}
/// 行122 (0x00524750): 転送先 00514490
pub fn forward_value_a(st: &mut ForwardState, parse: &mut ParseFn) -> bool { forward(st, parse) }
/// 行123 (0x005247b0): 転送先 0050f630
pub fn forward_value_b(st: &mut ForwardState, parse: &mut ParseFn) -> bool { forward(st, parse) }
/// 行124 (0x00524810): 転送先 0050f6b0
pub fn forward_value_c(st: &mut ForwardState, parse: &mut ParseFn) -> bool { forward(st, parse) }
/// 行139 (0x00524cb0): 転送先 0050faf0
pub fn forward_value_d(st: &mut ForwardState, parse: &mut ParseFn) -> bool { forward(st, parse) }
/// 行175 (0x005257a0): 転送先 00510230（対象はプレイヤー大域）
pub fn forward_value_player_a(st: &mut ForwardState, parse: &mut ParseFn) -> bool { forward(st, parse) }
/// 行176 (0x00525800): 転送先 005102b0（対象はプレイヤー大域）
pub fn forward_value_player_b(st: &mut ForwardState, parse: &mut ParseFn) -> bool { forward(st, parse) }
/// 行178 (0x005258c0): 転送先 00510520（対象はプレイヤー大域、値はフォーム）
pub fn forward_form_player(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // form = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    st.calls.push((bag.form as i32, 0));
    st.seam_result
}

// ---- 行131 (0x005249b0): プレイヤーの有効フラグを設定する ----
#[derive(Default)]
pub struct PlayerFlagState {
    pub enabled: bool,
}
pub fn set_player_enabled(st: &mut PlayerFlagState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // value = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    st.enabled = bag.i[0] > 0;
    true
}

// ---- 行133 (0x00524b00): NPC データを複写する ----
#[derive(Clone, Debug, PartialEq)]
pub enum NpcEvent {
    CopyA { npc: u32, value: u32 },
    CopyB { npc: u32, value: u32 },
    Finish { npc: u32, arg: i32 },
}
#[derive(Default)]
pub struct NpcState {
    pub this_present: bool,
    /// seam: 対象の仮想チェック (slot_064)
    pub check064: bool,
    /// seam: 基礎オブジェクトへの動的キャスト結果（自分側／相手側）
    pub npc_cast: Option<u32>,
    pub other_cast: Option<u32>,
    pub other_field130: u32,
    pub other_sub_value: u32,
    pub events: Vec<NpcEvent>,
}
pub fn copy_npc_data(st: &mut NpcState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // result = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    if st.this_present && st.check064 && bag.form != 0 {
        if let (Some(npc), Some(_other)) = (st.npc_cast, st.other_cast) {
            // seam: callee 群 (00554cf0 / 0044f850+0044f2e0 / 00554dc0)
            st.events.push(NpcEvent::CopyA { npc, value: st.other_field130 });
            st.events.push(NpcEvent::CopyB { npc, value: st.other_sub_value });
            st.events.push(NpcEvent::Finish { npc, arg: 0 });
        }
    }
    true
}

// ---- 行166 (0x00525470): 対象へ真偽フラグを設定する ----
#[derive(Clone, Debug, PartialEq)]
pub enum TargetEvent {
    Set { target: u32, value: bool },
}
#[derive(Default)]
pub struct TargetFlagState {
    pub events: Vec<TargetEvent>,
}
pub fn set_target_flag(st: &mut TargetFlagState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // target=0, value=0 初期化
    if !parse(&mut bag) {
        return false;
    }
    if bag.form != 0 {
        // seam: 対象の callee (004d3340) を (value>0) で
        st.events.push(TargetEvent::Set { target: bag.form, value: bag.i[0] > 0 });
    }
    true
}
