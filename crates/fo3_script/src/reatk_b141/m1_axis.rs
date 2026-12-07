//! ledger-S008 行 5,9,10,11,12,13,14,15,16,17,19 の下書き。
//! いずれも引数抽出が先行し、失敗時は即 false を返す形が正典。

use crate::reatk_b141::support::{ParamBag, ParseFn};

// ---- 行5 (0x00520260): 軸文字と値で位置ベクトルを組み立てて適用する ----
#[derive(Clone, Debug, PartialEq)]
pub enum AxisEvent {
    Apply { object: u32, vector: [f32; 3], flag: i32 },
}
#[derive(Default)]
pub struct AxisState {
    pub self_object: Option<u32>,
    pub events: Vec<AxisEvent>,
}
pub fn set_position_on_axis(st: &mut AxisState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // value = 0.0f 初期化
    if !parse(&mut bag) {
        return false;
    }
    if let Some(object) = st.self_object {
        let mut v = [0.0f32; 3];
        match bag.byte {
            b'X' => v[0] = bag.f[0],
            b'Y' => v[1] = bag.f[0],
            b'Z' => v[2] = bag.f[0],
            _ => {}
        }
        // seam: 対象オブジェクトへのベクトル適用 callee (00570a30)
        st.events.push(AxisEvent::Apply { object, vector: v, flag: 1 });
    }
    true
}

// ---- 行9 (0x005203e0): デバッグ文字列と値をマネージャ／ini へ出す ----
#[derive(Clone, Debug, PartialEq)]
pub enum DebugTextEvent {
    UsePrintFunction,
    SetText { text: String, value: u32 },
    WriteIni { section: String, key: String, text: String, file: String },
}
#[derive(Default)]
pub struct DebugTextState {
    /// seam: ini パスの元になる大域名文字列（内容未同定のため入力として受ける）
    pub ini_base: String,
    pub events: Vec<DebugTextEvent>,
}
pub fn set_debug_text(st: &mut DebugTextState, parse: &mut ParseFn) -> bool {
    // debugText[0]=0 の後ろを 0 埋めし、value=0 で初期化した状態で抽出する
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        return false;
    }
    if bag.text[0] == 0 {
        // seam: マネージャへ印字関数ポインタを渡す callee (006a0170)
        st.events.push(DebugTextEvent::UsePrintFunction);
    } else {
        let text = bag.text_string();
        // seam: マネージャへ文字列と値を渡す callee (006a02b0)。マネージャ取得自体も seam
        st.events.push(DebugTextEvent::SetText { text: text.clone(), value: bag.u[0] });
        // 元パスへ "Custom.ini" を連結した先へ ini 書き込みする
        let file = format!("{}Custom.ini", st.ini_base);
        st.events.push(DebugTextEvent::WriteIni {
            section: "Display".into(),
            key: "sDebugText".into(),
            text,
            file,
        });
    }
    true
}

// ---- 行10 (0x00520570): 4値抽出して先頭3値を適用する ----
#[derive(Clone, Debug, PartialEq)]
pub enum Vec3Event {
    Apply(f32, f32, f32),
}
#[derive(Default)]
pub struct Vec3State {
    pub events: Vec<Vec3Event>,
}
pub fn set_vector3(st: &mut Vec3State, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.f = [0.0, 0.0, 1.0, 0.0, 0.0]; // x=0, y=0, z=1 初期化（4番目は未初期化相当で不使用）
    if !parse(&mut bag) {
        return false;
    }
    // seam: 3値適用 callee (00689a90)。抽出した4番目の値は使われない
    st.events.push(Vec3Event::Apply(bag.f[0], bag.f[1], bag.f[2]));
    true
}

// ---- 行11 (0x00520600): 既定値15で timed 効果を適用する ----
#[derive(Clone, Debug, PartialEq)]
pub enum TimedEvent {
    Apply { value: i32 },
}
#[derive(Default)]
pub struct TimedState {
    pub self_present: bool,
    /// seam: self の仮想チェック (vtable +0x1d0 相当)
    pub self_check: bool,
    pub manager_field0: Option<i32>,
    pub events: Vec<TimedEvent>,
}
pub fn timed_effect(st: &mut TimedState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.f[0] = 15.0; // value = 15.0f 初期化
    if !parse(&mut bag) {
        return false;
    }
    if st.self_present && st.self_check {
        // seam: マネージャ経由の適用 callee (0069e4e0)。引数は (self, (int)value, 0)
        st.events.push(TimedEvent::Apply { value: bag.f[0] as i32 });
        st.manager_field0 = Some(0);
    }
    true
}

// ---- 行12/13 (0x005206a0 / 0x00520740): 効果の開始と停止 ----
#[derive(Clone, Debug, PartialEq)]
pub enum StartEvent {
    CallA,
    CallB,
    CallZero,
    CallD,
}
#[derive(Default)]
pub struct StartEffectState {
    pub self_present: bool,
    pub self_object: bool,
    pub manager_active: Option<i32>,
    pub events: Vec<StartEvent>,
}
pub fn start_effect(st: &mut StartEffectState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.f[0] = 15.0; // duration = 15.0f 初期化
    if !parse(&mut bag) {
        return false;
    }
    if st.self_present && st.self_object {
        // seam: マネージャ callee 群 (0069e670 / 0069e770)
        st.events.push(StartEvent::CallA);
        st.events.push(StartEvent::CallB);
        st.manager_active = Some(1);
    }
    true
}
pub fn stop_effect(st: &mut StartEffectState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.f[0] = 15.0; // value = 15.0f 初期化
    if !parse(&mut bag) {
        return false;
    }
    if st.self_present && st.self_object {
        // seam: マネージャ callee 群 (0069e4e0 を (0,0,0) で / 0069e7d0)
        st.events.push(StartEvent::CallZero);
        st.events.push(StartEvent::CallD);
        st.manager_active = Some(0);
    }
    true
}

// ---- 行14 (0x005207e0): 既定値つき3値をマネージャへ渡す ----
#[derive(Clone, Debug, PartialEq)]
pub enum TripleEvent {
    Apply(f32, f32, f32),
}
#[derive(Default)]
pub struct TripleState {
    pub events: Vec<TripleEvent>,
}
pub fn apply_triple(st: &mut TripleState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.f = [500.0, 0.1, 0.05, 0.0, 0.0]; // first/second/third 初期化、4番目は不使用
    if !parse(&mut bag) {
        return false;
    }
    // seam: マネージャ callee (00696f90)
    st.events.push(TripleEvent::Apply(bag.f[0], bag.f[1], bag.f[2]));
    true
}

// ---- 行15 (0x00520880): index/value で生成して有効化する ----
#[derive(Clone, Debug, PartialEq)]
pub enum IndexedEvent {
    Create { index: i32, value: i32, constant: f32, flag: i32 },
    Activate,
}
#[derive(Default)]
pub struct IndexedState {
    /// seam: 生成 callee の第3引数に渡る大域定数（値未同定のため入力として受ける）
    pub scale_constant: f32,
    pub events: Vec<IndexedEvent>,
}
pub fn indexed_activate(st: &mut IndexedState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        return false;
    }
    // seam: 生成 callee (00619e90 相当の生成側) と返却オブジェクトの有効化 callee (00697360)
    st.events.push(IndexedEvent::Create { index: bag.i[0], value: bag.i[1], constant: st.scale_constant, flag: 1 });
    st.events.push(IndexedEvent::Activate);
    true
}

// ---- 行16 (0x005208f0): 抽出した float を大域 float へ格納する ----
// 正典は float を抽出して float 大域へ格納する（バイナリでも flds/fstps の
// float 格納を確認）。格納先の大域そのものは seam として状態に持つ。
#[derive(Default)]
pub struct StoreState {
    /// 格納先の大域 float
    pub stored: f32,
}
pub fn store_result_form(st: &mut StoreState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        return false;
    }
    st.stored = bag.f[0];
    true
}

// ---- 行17 (0x00520940): 2つのフェード値でトグルを決めて適用する ----
#[derive(Clone, Debug, PartialEq)]
pub enum FadeEvent {
    Apply { flag: bool, field: [i32; 3], f1: f32, f2: f32 },
}
#[derive(Default)]
pub struct FadeState {
    pub toggle: bool,
    /// seam: 対象オブジェクトのオフセット 0x1f0 の3値フィールド
    pub field_1f0: [i32; 3],
    pub events: Vec<FadeEvent>,
}
pub fn fade_pair(st: &mut FadeState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.f[0] = -1.0; // f1 = -1.0f
    bag.f[1] = -1.0; // f2 = -1.0f
    if !parse(&mut bag) {
        return false;
    }
    // 代入式そのものが第1引数になる: (f1<=0 && f2<=0) なら反転、それ以外は true
    st.toggle = if bag.f[0] <= 0.0 && bag.f[1] <= 0.0 { !st.toggle } else { true };
    // seam: 対象オブジェクトの適用 callee (00727160)
    st.events.push(FadeEvent::Apply { flag: st.toggle, field: st.field_1f0, f1: bag.f[0], f2: bag.f[1] });
    true
}

// ---- 行19 (0x00520a20): 既存を破棄してから5値で生成する ----
#[derive(Clone, Debug, PartialEq)]
pub struct Created {
    pub flags: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub enum CreateEvent {
    Destroy,
    Create { values: [f32; 5], range: [f32; 2] },
    DebugPrint,
}
#[derive(Default)]
pub struct CreateState {
    pub existing: Option<Created>,
    /// seam: 生成 callee が返すオブジェクト（テスト／接続側が供給）
    pub create_result: Option<Created>,
    /// seam: 範囲定数（値未同定のため入力として受ける）
    pub range_constant: f32,
    /// seam: スレッド局所の印字ゲート
    pub tls_echo: bool,
    pub events: Vec<CreateEvent>,
}
pub fn create_ranged(st: &mut CreateState, parse: &mut ParseFn) -> bool {
    let mut success = true;
    if st.existing.is_some() {
        // seam: 破棄 callee (004c2660)
        st.events.push(CreateEvent::Destroy);
        st.existing = None;
    }
    let mut bag = ParamBag::default();
    if !parse(&mut bag) {
        if st.tls_echo {
            // seam: 印字 callee (006195d0)。書式文字列は未同定のため事象として記録
            st.events.push(CreateEvent::DebugPrint);
        }
        success = false;
    } else {
        let range = [st.range_constant, st.range_constant];
        // seam: 生成 callee (004c2ac0)。末尾引数は 0
        st.events.push(CreateEvent::Create { values: bag.f, range });
        st.existing = st.create_result.clone();
        if let Some(obj) = &mut st.existing {
            obj.flags |= success as u32;
        }
    }
    success
}
