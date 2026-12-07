//! ledger-S008 行 64,85,89,91,92,93,94,102 の下書き。

use crate::reatk_b141::support::{ParamBag, ParseFn};

// ---- 行64 (0x005224e0): 名前でファイルを引いて閉じる ----
#[derive(Clone, Debug, PartialEq)]
pub enum FileEvent {
    Close(u32),
}
#[derive(Default)]
pub struct FileCloseState {
    pub console_echo: bool,
    /// seam: ファイル検索 callee (0043cc80) の結果
    pub file_lookup: Option<u32>,
    pub closing: bool,
    pub prints: Vec<String>,
    pub events: Vec<FileEvent>,
}
pub fn close_named_file(st: &mut FileCloseState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // filename[0]=0 初期化
    if !parse(&mut bag) {
        return false;
    }
    if bag.text[0] != 0 {
        let filename = bag.text_string();
        if let Some(file) = st.file_lookup {
            st.closing = true;
            // seam: ファイルのクローズ callee (004485f0)
            st.events.push(FileEvent::Close(file));
            st.closing = false;
            if st.console_echo {
                st.prints.push(format!("Closed file '{}'.", filename));
            }
        } else if st.console_echo {
            st.prints.push(format!("ERR: Could not find file '{}'.", filename));
        }
    } else if st.console_echo {
        st.prints.push("ERR: No Filename.".into());
    }
    true
}

// ---- 行85 (0x005233d0): シーケンスを再生する ----
#[derive(Clone, Debug, PartialEq)]
pub enum SeqEvent {
    Reset(u32),
    Play { controller: u32, sequence: u32, other: u32 },
}
#[derive(Default)]
pub struct SequenceState {
    pub actor_present: bool,
    /// seam: シーケンスの仮想型判定 (table[6]) の戻り
    pub sequence_type: i32,
    pub controller: u32,
    pub other: u32,
    pub cell: Option<u32>,
    /// seam: マネージャのセル判定 callee (00433170) を (cell, 1) / (cell, 0) で呼んだ結果
    pub cell_check1: bool,
    pub cell_check0: bool,
    pub events: Vec<SeqEvent>,
}
pub fn play_sequence(st: &mut SequenceState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // value = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    if st.actor_present && bag.form != 0 && st.sequence_type != 4 {
        // seam: コントローラ取得 (table[102]) と相手取得 (table[103]) は状態に畳み込み済み
        // seam: コントローラのリセット callee (006adab0)
        st.events.push(SeqEvent::Reset(st.controller));
        if st.cell.is_some() && st.cell_check1 && st.cell_check0 {
            // seam: コントローラの再生 (table[3]) を (sequence, 0, other, 1.0f, 0) で
            st.events.push(SeqEvent::Play { controller: st.controller, sequence: bag.form, other: st.other });
        }
    }
    true
}

// ---- 行89 (0x00523640): リソースを読み込んで配置する ----
#[derive(Clone, Debug, PartialEq)]
pub enum ResEvent {
    SetPos([f32; 3]),
    Set(i32),
    Finalize(i32),
}
#[derive(Default)]
pub struct ResourceState {
    pub actor_present: bool,
    /// seam: アクターの仮想 callee (fn1D0) の戻り
    pub actor_check: i32,
    /// seam: アクターの位置取得 (fn1F4)
    pub position: [f32; 3],
    /// seam: 抽出された文字列オブジェクトのパスフィールド
    pub text_path: String,
    pub events: Vec<ResEvent>,
}
pub fn load_resource(st: &mut ResourceState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // text = 0 初期化
    let mut result = false;
    if parse(&mut bag) {
        if st.actor_present && st.actor_check != 0 {
            // seam: リソース取得 (00bcfbb0) を (path, 0x102) で。取得自体は事象化しない
            let _ = &st.text_path;
            // seam: リソースの配置 callee 群 (00bd0290 / 00bd0470 / 00bd00c0)
            st.events.push(ResEvent::SetPos(st.position));
            st.events.push(ResEvent::Set(st.actor_check));
            st.events.push(ResEvent::Finalize(0));
        }
        result = true;
    }
    result
}

// ---- 行91 (0x005237e0): 抽出成功時のみ3つの callee を順に呼ぶ ----
#[derive(Clone, Debug, PartialEq)]
pub enum TripleCallEvent {
    First(i32),
    Second,
    Third,
}
#[derive(Default)]
pub struct TripleCallState {
    pub events: Vec<TripleCallEvent>,
}
pub fn apply_triple_calls(st: &mut TripleCallState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    if parse(&mut bag) {
        // seam: callee 群 (006bdcd0 / 006bebf0 / 006bf3a0)
        st.events.push(TripleCallEvent::First(bag.i[0]));
        st.events.push(TripleCallEvent::Second);
        st.events.push(TripleCallEvent::Third);
    }
    true
}

// ---- 行92 (0x00523830): フェード時間をミリ秒化して音響 callee へ渡す ----
#[derive(Clone, Debug, PartialEq)]
pub enum AudioEvent {
    Call { code: u32, ms: u32, third: u32 },
}
#[derive(Default)]
pub struct AudioState {
    pub events: Vec<AudioEvent>,
}
pub fn audio_fade(st: &mut AudioState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.f[0] = 1.0; // fadeTime = 1.0f 初期化
    if parse(&mut bag) {
        // seam: 音響マネージャ callee (00bcf590)。第2引数は (unsigned)fadeTime * 1000
        st.events.push(AudioEvent::Call { code: 0x18002003, ms: (bag.f[0] as u32) * 1000, third: 6000 });
    }
    true
}

// ---- 行93 (0x005238c0): 抽出値を 1/0 にして大域へ格納する ----
#[derive(Default)]
pub struct ByteStore {
    pub stored: u32,
}
pub fn store_byte_flag(st: &mut ByteStore, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // result = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    // 正典の抽出値はフォーム／ポインタであり、非ゼロ判定は form スロットに対して行う
    st.stored = if bag.form != 0 { 1 } else { 0 };
    true
}

// ---- 行94 (0x00523910): 抽出値を印字する ----
#[derive(Default)]
pub struct PrintValueState {
    pub prints: Vec<(String, f32)>,
}
pub fn print_extracted_value(st: &mut PrintValueState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // value = 0.0f 初期化
    if !parse(&mut bag) {
        return false;
    }
    // seam: 印字 callee (006195d0)。書式は固定文字列 "Value = %0.4f"（バイナリ実測）
    st.prints.push(("Value = %0.4f".to_string(), bag.f[0]));
    true
}

// ---- 行102 (0x00523bd0): フォームの有効化 ----
#[derive(Clone, Debug)]
pub struct FormInfo {
    pub id: u32,
    pub flags: u32,
    pub ref_id: u32,
    pub name: String,
    pub fallback_name: String,
    pub has_name_object: bool,
    /// seam: 有効化状態の親取得 callee (004e78e0) の有無
    pub has_parent: bool,
    /// seam: フラグ bit11
    pub flag11: bool,
    pub field_1c: i32,
}
impl Default for FormInfo {
    fn default() -> Self {
        FormInfo { id: 1, flags: 0, ref_id: 0, name: String::new(), fallback_name: String::new(), has_name_object: false, has_parent: false, flag11: false, field_1c: 0 }
    }
}
#[derive(Clone, Debug)]
pub struct ScriptInfo {
    pub ref_id: u32,
    pub name: String,
}
#[derive(Clone, Debug)]
pub struct HolderInfo {
    pub state: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub enum EnableEvent {
    Report { kind: u8, ref_id: u32, name: String, script_id: u32, script_name: String },
    Enable(u32),
    EnableSecond(u32),
    ClearEventFlag,
}
#[derive(Default)]
pub struct EnableState {
    pub this_obj: Option<FormInfo>,
    pub script: Option<ScriptInfo>,
    /// seam: 状態保持者（取得元がある場合のみ）
    pub holder: Option<HolderInfo>,
    /// seam: セルから状態を求める callee (00434130) の結果
    pub state_from_cell: i32,
    pub event_flags: u8,
    pub events: Vec<EnableEvent>,
}
pub fn enable_form(st: &mut EnableState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.i[0] = 1; // fadeIn = 1 初期化
    if !parse(&mut bag) {
        return false;
    }
    // 正典は fadeIn==0 のとき thisObj の null 確認より前にフラグを書く
    // （null の場合は原典の未定義動作側であり、ここでは存在を前提とする）
    if bag.i[0] == 0 {
        if let Some(obj) = &mut st.this_obj {
            obj.flags |= 0x8000000;
        }
    }
    if let Some(obj) = &st.this_obj {
        let obj = obj.clone();
        if obj.has_parent {
            let name = if obj.has_name_object { obj.name.clone() } else { obj.fallback_name.clone() };
            let (kind, script_id, script_name) = match &st.script {
                Some(s) if s.ref_id != 0 => (1u8, s.ref_id, s.name.clone()),
                // 正典の else 節は script が null でも refID を読む（未定義動作側）。
                // ここでは 0 / 空として記録するに留める
                Some(s) => (2u8, s.ref_id, s.name.clone()),
                None => (2u8, 0, String::new()),
            };
            // seam: エラー報告 callee (00887da0)。書式2種は正典リテラル
            st.events.push(EnableEvent::Report { kind, ref_id: obj.ref_id, name, script_id, script_name });
            return true;
        }
        // seam: 有効化 callee 群 (00519040 / 00518ff0)
        st.events.push(EnableEvent::Enable(obj.id));
        if obj.flag11 {
            st.events.push(EnableEvent::EnableSecond(obj.id));
        }
        if let Some(holder) = &mut st.holder {
            if holder.state == 9 {
                holder.state = st.state_from_cell;
            }
        }
    }
    st.event_flags &= !1;
    st.events.push(EnableEvent::ClearEventFlag);
    true
}
