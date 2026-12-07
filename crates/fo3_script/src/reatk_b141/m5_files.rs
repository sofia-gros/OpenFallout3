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
    pub events: Vec<ModeNameEvent>,
}
pub fn set_mode_by_name(st: &mut ModeByNameState, parse: &mut ParseFn) -> bool {
    // バッファは空文字列（バイナリ実測の初期文字列 ""）で初期化され、抽出先になる。
    // ParamBag の既定は全ゼロ終端であり、これは空文字列と一致する
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        return false;
    }
    if st.manager_present {
        // 比較文字列は固定の "ms"（バイナリ実測）。大文字小文字を無視する比較
        let matched = bag.text_string().eq_ignore_ascii_case("ms");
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

// ---- 行122,123,124,139,175,176,178: 抽出値を束縛した転送先 callee へ渡して結果を返す ----
// 各行の転送先 callee・対象・値の型・結果スロットは行ごとに固定であり、
// 呼出はその全要素をイベントとして記録する。戻り値は束縛された callee の戻り。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ForwardCallee {
    /// 行122 の転送先 (00514490): (対象, フォーム値, 0, 結果アドレス)
    CallA,
    /// 行123 の転送先 (0050f630): (対象, 符号なし値, 0, 結果)
    CallB,
    /// 行124 の転送先 (0050f6b0): (対象, フォーム値, 0, 結果アドレス)
    CallC,
    /// 行139 の転送先 (0050faf0): (対象, フォーム値, 0, 結果アドレス)
    CallD,
    /// 行175 の転送先 (00510230): (プレイヤー大域, int 値, 0, 結果)
    CallPlayerA,
    /// 行176 の転送先 (005102b0): (プレイヤー大域, フォーム値, 0, 結果アドレス)
    CallPlayerB,
    /// 行178 の転送先 (00510520): (プレイヤー大域, フォーム値, 0, 結果)
    CallPlayerForm,
}
/// 転送される値。抽出スロットの型は行ごとに固定である。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ForwardValue {
    Form(u32),
    UInt(u32),
    Int(i32),
}
/// 結果スロットの渡し方（行ごとに固定）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ForwardResult {
    /// 結果ポインタ（double 値スロット）をそのまま渡す
    Value,
    /// 第7引数（結果アドレス）を渡す
    Address,
}
#[derive(Clone, Debug, PartialEq)]
pub enum ForwardEvent {
    Call { callee: ForwardCallee, target: u32, value: ForwardValue, zero: i32, result: ForwardResult },
}
#[derive(Default)]
pub struct ForwardState {
    /// ハンドラの対象引数（第3引数。行123 では this オブジェクトにあたる）
    pub subject: u32,
    /// プレイヤー大域の現在値（行175/176/178 の対象）
    pub player: u32,
    /// seam: 束縛された転送先 callee の戻り
    pub callee_result: bool,
    pub events: Vec<ForwardEvent>,
}
fn forward_call(
    st: &mut ForwardState,
    parse: &mut ParseFn,
    callee: ForwardCallee,
    target: u32,
    pick: fn(&ParamBag) -> ForwardValue,
    result: ForwardResult,
) -> bool {
    let mut bag = ParamBag::default(); // value/form = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    st.events.push(ForwardEvent::Call { callee, target, value: pick(&bag), zero: 0, result });
    st.callee_result
}
/// 行122 (0x00524750): フォーム値を対象へ転送する
pub fn forward_value_a(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let target = st.subject;
    forward_call(st, parse, ForwardCallee::CallA, target, |b| ForwardValue::Form(b.form), ForwardResult::Address)
}
/// 行123 (0x005247b0): 符号なし値を this オブジェクトへ転送する
pub fn forward_value_b(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let target = st.subject;
    forward_call(st, parse, ForwardCallee::CallB, target, |b| ForwardValue::UInt(b.u[0]), ForwardResult::Value)
}
/// 行124 (0x00524810): フォーム値を対象へ転送する
pub fn forward_value_c(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let target = st.subject;
    forward_call(st, parse, ForwardCallee::CallC, target, |b| ForwardValue::Form(b.form), ForwardResult::Address)
}
/// 行139 (0x00524cb0): フォーム値を対象へ転送する
pub fn forward_value_d(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let target = st.subject;
    forward_call(st, parse, ForwardCallee::CallD, target, |b| ForwardValue::Form(b.form), ForwardResult::Address)
}
/// 行175 (0x005257a0): int 値をプレイヤー大域へ転送する
pub fn forward_value_player_a(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let target = st.player;
    forward_call(st, parse, ForwardCallee::CallPlayerA, target, |b| ForwardValue::Int(b.i[0]), ForwardResult::Value)
}
/// 行176 (0x00525800): フォーム値をプレイヤー大域へ転送する
pub fn forward_value_player_b(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let target = st.player;
    forward_call(st, parse, ForwardCallee::CallPlayerB, target, |b| ForwardValue::Form(b.form), ForwardResult::Address)
}
/// 行178 (0x005258c0): フォーム値をプレイヤー大域へ転送する
pub fn forward_form_player(st: &mut ForwardState, parse: &mut ParseFn) -> bool {
    let target = st.player;
    forward_call(st, parse, ForwardCallee::CallPlayerForm, target, |b| ForwardValue::Form(b.form), ForwardResult::Value)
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
