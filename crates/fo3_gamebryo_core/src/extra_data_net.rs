//! # NiObjectNET / NiExtraData ファミリ (ランタイム実装)
//!
//! Gamebryo NiMain の基底クラス群のランタイム挙動を実装する。
//! - `NiExtraData` とその派生 (文字列 / バイナリ / 文字列配列 / 切替文字列)
//! - `NiObjectNET` (名前・追加データ配列・コントローラ列の保持)
//!
//! 文字列はインターン化され、`FixedString` はその ID である。正典側では
//! インターン済み文字列へのポインタ比較で名前の同一性を判定し、追加データの
//! 二分探索もポインタ差で行うため、ID の比較・差がそのまま正典の意味になる。

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

// ---------------------------------------------------------------------------
// インターン済み文字列 (NiFixedString 相当)
// ---------------------------------------------------------------------------

fn string_table() -> &'static Mutex<Vec<String>> {
    static TABLE: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(vec![String::new()]))
}

/// インターン済み文字列へのハンドル。ID 0 は空文字列 (正典の空ハンドル)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FixedString(pub u32);

/// 文字列をインターンし、そのハンドルを返す。空文字列は常に ID 0。
pub fn intern_string(text: &str) -> FixedString {
    if text.is_empty() {
        return FixedString(0);
    }
    let mut table = string_table().lock().unwrap();
    if let Some(pos) = table.iter().position(|entry| entry == text) {
        return FixedString(pos as u32);
    }
    table.push(text.to_string());
    FixedString((table.len() - 1) as u32)
}

/// ハンドルから文字列を取り出す。
pub fn resolve_string(handle: FixedString) -> String {
    let table = string_table().lock().unwrap();
    table
        .get(handle.0 as usize)
        .cloned()
        .unwrap_or_default()
}

impl FixedString {
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
    pub fn text(self) -> String {
        resolve_string(self)
    }
}

// ---------------------------------------------------------------------------
// ストリーム (NiStream 相当の最小モデル)
// ---------------------------------------------------------------------------

/// リンクフェーズで解決されるオブジェクト。
#[derive(Clone, Debug, PartialEq)]
pub enum LoadedObject {
    ExtraData(ExtraData),
    /// 旧バージョン形式の追加データ連鎖 (リンク後に配列へ変換される)。
    ExtraDataChain(Vec<ExtraData>),
    ControllerChain(Vec<ControllerNode>),
    Name(FixedString),
}

/// バイナリ入出力とオブジェクト表を持つストリーム。
#[derive(Clone, Debug, Default)]
pub struct NiStream {
    /// NIF バージョン (例: 0x14020007)。
    pub version: u32,
    pub input: Vec<u8>,
    pub input_pos: usize,
    pub output: Vec<u8>,
    /// リンクフェーズで取り出されるオブジェクト列 (取り出し順)。
    pub loaded_objects: VecDeque<LoadedObject>,
    /// LoadBinary 中に登録されたオブジェクト。
    pub registered_objects: Vec<ExtraData>,
    /// SaveLinkID で記録されたリンク ID 列 (None は null リンク)。
    pub saved_link_ids: Vec<Option<u32>>,
    /// LoadBinary で読まれた追加データ数 (GetLinkID が返す値)。
    pub link_id_count: u32,
    /// ResetStreamState が呼ばれた回数。
    pub stream_state_resets: u32,
    /// RegisterStreamables が失敗を返すかどうか (ストリーム側の拒否)。
    pub register_rejected: bool,
    /// 文字列テーブル (ReadStringTableEntry の参照先)。
    pub string_table: Vec<String>,
}

impl NiStream {
    pub fn new(version: u32, input: Vec<u8>) -> Self {
        NiStream {
            version,
            input,
            ..Default::default()
        }
    }

    fn read_exact(&mut self, count: usize) -> Vec<u8> {
        let end = (self.input_pos + count).min(self.input.len());
        let bytes = self.input[self.input_pos..end].to_vec();
        self.input_pos = end;
        bytes
    }

    pub fn read_u32(&mut self) -> u32 {
        let bytes = self.read_exact(4);
        let mut buf = [0u8; 4];
        buf[..bytes.len()].copy_from_slice(&bytes);
        u32::from_le_bytes(buf)
    }

    pub fn read_bytes(&mut self, count: usize) -> Vec<u8> {
        self.read_exact(count)
    }

    /// 長さ前置き文字列を読む (旧形式の名前読み取り)。
    pub fn read_fixed_string(&mut self) -> String {
        let len = self.read_u32() as usize;
        let bytes = self.read_exact(len);
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// 文字列テーブルのエントリを読む (u32 インデックス)。
    pub fn read_string_table_entry(&mut self) -> String {
        let index = self.read_u32() as usize;
        self.string_table.get(index).cloned().unwrap_or_default()
    }

    /// ストリーム文字列を読む。長さ 0 は null 文字列として None。
    pub fn read_stream_string(&mut self) -> Option<String> {
        let len = self.read_u32() as usize;
        if len == 0 {
            return None;
        }
        let bytes = self.read_exact(len);
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn write_u32(&mut self, value: u32) {
        self.output.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.output.extend_from_slice(bytes);
    }

    /// 長さ前置きで文字列を書く。
    pub fn serialize_string(&mut self, text: &str) {
        self.write_u32(text.len() as u32);
        self.write_bytes(text.as_bytes());
    }

    pub fn reset_stream_state(&mut self) {
        self.stream_state_resets += 1;
    }

    pub fn get_loaded_object(&mut self) -> Option<LoadedObject> {
        self.loaded_objects.pop_front()
    }

    pub fn get_link_id(&self) -> u32 {
        self.link_id_count
    }

    pub fn save_link_id(&mut self, id: Option<u32>) {
        self.saved_link_ids.push(id);
    }

    /// 基底の RegisterStreamables。ストリームが拒否した場合のみ失敗する。
    pub fn register_base_streamables(&self) -> bool {
        !self.register_rejected
    }

    /// 固定文字列の登録。基底登録と同じ成否を返す。
    pub fn register_fixed_string(&self, _name: FixedString) -> bool {
        !self.register_rejected
    }
}

// ---------------------------------------------------------------------------
// クローン処理 (CloningProcess 相当)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct CloningProcess {
    /// 0 = 既定 / 1 = 名前を共有 / 2 = 名前に接尾辞文字を付ける。
    pub clone_copy_mode: i32,
    /// モード 2 で名前に付けられる接尾辞文字。
    pub exact_type_suffix: u8,
    /// ProcessClone で訪問されたクラス名 (呼び出し順)。
    pub processed_kinds: Vec<&'static str>,
}

// ---------------------------------------------------------------------------
// コントローラ (NiTimeController 相当の列要素)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControllerNode {
    pub id: u32,
    /// SaveBinary でリンク対象になる (streamable) かどうか。
    pub streamable: bool,
}

static NEXT_CLONE_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1 << 20);

fn fresh_controller_id() -> u32 {
    NEXT_CLONE_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

// ---------------------------------------------------------------------------
// NiExtraData ファミリ
// ---------------------------------------------------------------------------

/// 追加データの中身 (クラスごとの保持データ)。
#[derive(Clone, Debug, PartialEq)]
pub enum ExtraDataPayload {
    /// NiExtraData 基底 (追加フィールドなし)。
    Base,
    /// NiStringExtraData: 文字列ハンドル 1 つ。
    Text(FixedString),
    /// NiBinaryExtraData: バイト列。
    Binary(Vec<u8>),
    /// NiStringsExtraData: 文字列配列。None は配列なし (null)。
    TextList(Option<Vec<Option<String>>>),
    /// NiSwitchStringExtraData: 文字列配列と選択インデックス。
    SwitchTextList {
        strings: Option<Vec<Option<String>>>,
        index: i32,
    },
}

/// 追加データ 1 件 (基底の名前 + クラスごとの中身)。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtraData {
    /// 名前 (基底フィールド、オブジェクト先頭から 8 バイト目)。
    pub name: FixedString,
    /// ジオメトリコントローラとして扱われるか (RTTI 述語の移植側表現)。
    pub is_geometry_controller: bool,
    /// 旧形式リンク変換で除去対象となる正確型かどうか。
    pub is_legacy_placeholder: bool,
    /// ストリーム保存時のリンク ID。
    pub link_id: u32,
    pub payload: ExtraDataPayload,
}

impl Default for ExtraData {
    fn default() -> Self {
        ExtraData {
            name: FixedString(0),
            is_geometry_controller: false,
            is_legacy_placeholder: false,
            link_id: 0,
            payload: ExtraDataPayload::Base,
        }
    }
}

impl ExtraData {
    pub fn new(name: &str) -> Self {
        ExtraData {
            name: intern_string(name),
            ..Default::default()
        }
    }

    pub fn new_text(name: &str, text: &str) -> Self {
        ExtraData {
            name: intern_string(name),
            payload: ExtraDataPayload::Text(intern_string(text)),
            ..Default::default()
        }
    }

    pub fn new_binary(name: &str, data: Vec<u8>) -> Self {
        ExtraData {
            name: intern_string(name),
            payload: ExtraDataPayload::Binary(data),
            ..Default::default()
        }
    }

    pub fn new_text_list(name: &str, strings: Option<Vec<Option<String>>>) -> Self {
        ExtraData {
            name: intern_string(name),
            payload: ExtraDataPayload::TextList(strings),
            ..Default::default()
        }
    }

    pub fn new_switch_text_list(
        name: &str,
        strings: Option<Vec<Option<String>>>,
        index: i32,
    ) -> Self {
        ExtraData {
            name: intern_string(name),
            payload: ExtraDataPayload::SwitchTextList { strings, index },
            ..Default::default()
        }
    }

    /// クラス名 (RTTI 名)。
    pub fn class_name(&self) -> &'static str {
        match &self.payload {
            ExtraDataPayload::Base => "NiExtraData",
            ExtraDataPayload::Text(_) => "NiStringExtraData",
            ExtraDataPayload::Binary(_) => "NiBinaryExtraData",
            ExtraDataPayload::TextList(_) => "NiStringsExtraData",
            ExtraDataPayload::SwitchTextList { .. } => "NiSwitchStringExtraData",
        }
    }

    /// NiStringExtraData のクラス名アクセサ (RTTI 名グローバルを返す関数)。
    pub fn string_class_name() -> &'static str {
        "NiStringExtraData"
    }

    /// 同じクラスかどうか (IsSameAs 相当: 正確な型の一致)。
    pub fn is_same_kind(&self, other: &ExtraData) -> bool {
        std::mem::discriminant(&self.payload) == std::mem::discriminant(&other.payload)
    }

    pub fn is_cloneable(&self) -> bool {
        true
    }

    // -- 等価判定 --------------------------------------------------------

    /// NiExtraData::IsEqual — 同クラス判定を通った上で名前が等しい。
    pub fn is_equal(&self, other: &ExtraData) -> bool {
        if !self.is_same_kind(other) {
            return false;
        }
        self.name == other.name
    }

    /// クラスごとの IsEqual への仮想ディスパッチ (NiObjectNET::IsEqual が使う)。
    pub fn equal_virtual(&self, other: &ExtraData) -> bool {
        match &self.payload {
            ExtraDataPayload::Base => self.is_equal(other),
            ExtraDataPayload::Text(_) => self.text_is_equal(Some(other)),
            ExtraDataPayload::Binary(_) => self.binary_is_equal(Some(other)),
            ExtraDataPayload::TextList(_) => self.text_list_is_equal(Some(other)),
            ExtraDataPayload::SwitchTextList { .. } => self.switch_is_equal(Some(other)),
        }
    }

    /// NiStringExtraData::IsEqual — null 判定の後、文字列ハンドルの一致のみを見る。
    pub fn text_is_equal(&self, other: Option<&ExtraData>) -> bool {
        let other = match other {
            None => return false,
            Some(o) => o,
        };
        match (&self.payload, &other.payload) {
            (ExtraDataPayload::Text(a), ExtraDataPayload::Text(b)) => a == b,
            _ => false,
        }
    }

    /// NiBinaryExtraData::IsEqual — null / サイズ / バイト列 memcmp。
    pub fn binary_is_equal(&self, other: Option<&ExtraData>) -> bool {
        let other = match other {
            None => return false,
            Some(o) => o,
        };
        match (&self.payload, &other.payload) {
            (ExtraDataPayload::Binary(a), ExtraDataPayload::Binary(b)) => a == b,
            _ => false,
        }
    }

    /// NiStringsExtraData::IsEqual — サイズ、配列の有無、各要素の文字列比較。
    pub fn text_list_is_equal(&self, other: Option<&ExtraData>) -> bool {
        let other = match other {
            None => return false,
            Some(o) => o,
        };
        let (a, b) = match (&self.payload, &other.payload) {
            (ExtraDataPayload::TextList(a), ExtraDataPayload::TextList(b)) => (a, b),
            _ => return false,
        };
        // 個数の比較と配列有無・要素比較は string_list_equal が正典の順序で行う。
        string_list_equal(a, b)
    }

    /// NiSwitchStringExtraData::IsEqual — サイズ、インデックス、配列の有無、各要素。
    pub fn switch_is_equal(&self, other: Option<&ExtraData>) -> bool {
        let other = match other {
            None => return false,
            Some(o) => o,
        };
        let (a, ai, b, bi) = match (&self.payload, &other.payload) {
            (
                ExtraDataPayload::SwitchTextList { strings: a, index: ai },
                ExtraDataPayload::SwitchTextList { strings: b, index: bi },
            ) => (a, ai, b, bi),
            _ => return false,
        };
        if a.as_ref().map_or(0, |v| v.len()) != b.as_ref().map_or(0, |v| v.len()) {
            return false;
        }
        if ai != bi {
            return false;
        }
        string_list_equal(a, b)
    }

    // -- コピー / クローン -------------------------------------------------

    /// NiExtraData::CopyMemberData — 基底コピー + 名前の引き継ぎ。
    pub fn copy_member_data_to(&self, dest: &mut ExtraData, _cloning: &CloningProcess) {
        dest.name = self.name;
    }

    /// クラスごとの MakeClone。
    pub fn make_clone(&self, cloning: &CloningProcess) -> ExtraData {
        match &self.payload {
            ExtraDataPayload::Binary(data) => {
                let mut clone = ExtraData {
                    payload: ExtraDataPayload::Binary(Vec::new()),
                    ..Default::default()
                };
                self.copy_member_data_to(&mut clone, cloning);
                // NiBinaryExtraData のクローン: サイズ > 0 のときだけ中身を複製する。
                if !data.is_empty() {
                    clone.payload = ExtraDataPayload::Binary(data.clone());
                }
                clone.is_geometry_controller = self.is_geometry_controller;
                clone
            }
            ExtraDataPayload::TextList(_) => {
                let mut clone = ExtraData::default();
                self.copy_strings_to(&mut clone, cloning);
                clone.is_geometry_controller = self.is_geometry_controller;
                clone
            }
            ExtraDataPayload::SwitchTextList { .. } => {
                let mut clone = ExtraData::default();
                self.copy_string_list_to(&mut clone, cloning);
                clone.is_geometry_controller = self.is_geometry_controller;
                clone
            }
            ExtraDataPayload::Text(text) => {
                // NiStringExtraData のコピー生成: 基底コピーの後、文字列を引き継ぐ。
                let mut clone = ExtraData::default();
                self.copy_member_data_to(&mut clone, cloning);
                clone.payload = ExtraDataPayload::Text(*text);
                clone.is_geometry_controller = self.is_geometry_controller;
                clone
            }
            ExtraDataPayload::Base => {
                let mut clone = ExtraData::default();
                self.copy_member_data_to(&mut clone, cloning);
                clone.is_geometry_controller = self.is_geometry_controller;
                clone
            }
        }
    }

    /// NiStringsExtraData::CopyMemberData — 文字列配列の深いコピー。
    pub fn copy_strings_to(&self, dest: &mut ExtraData, cloning: &CloningProcess) {
        self.copy_member_data_to(dest, cloning);
        if let ExtraDataPayload::TextList(strings) = &self.payload {
            if let Some(list) = strings {
                if !list.is_empty() {
                    dest.payload = ExtraDataPayload::TextList(Some(list.clone()));
                    return;
                }
            }
            dest.payload = ExtraDataPayload::TextList(None);
        }
    }

    /// NiSwitchStringExtraData::CopyMemberData — 配列の深いコピーと
    /// インデックスの引き継ぎ (範囲外は -1 に丸める)。
    pub fn copy_string_list_to(&self, dest: &mut ExtraData, cloning: &CloningProcess) {
        self.copy_member_data_to(dest, cloning);
        if let ExtraDataPayload::SwitchTextList { strings, index } = &self.payload {
            // 配列なし / 個数 0 のときは dest の配列と個数だけを空にし、
            // インデックスには触れない (正典は早期リターンする)。
            let dest_index = match &dest.payload {
                ExtraDataPayload::SwitchTextList { index: di, .. } => *di,
                _ => 0,
            };
            match strings {
                None => {
                    dest.payload = ExtraDataPayload::SwitchTextList {
                        strings: None,
                        index: dest_index,
                    };
                }
                Some(list) if list.is_empty() => {
                    dest.payload = ExtraDataPayload::SwitchTextList {
                        strings: None,
                        index: dest_index,
                    };
                }
                Some(list) => {
                    let new_index = if *index > -1 && (*index as usize) < list.len() {
                        *index
                    } else {
                        -1
                    };
                    dest.payload = ExtraDataPayload::SwitchTextList {
                        strings: Some(list.clone()),
                        index: new_index,
                    };
                }
            }
        }
    }

    /// NiStringsExtraData::FreeStrings — 全文字列と配列を解放する。
    pub fn free_strings(&mut self) {
        if let ExtraDataPayload::TextList(strings) = &mut self.payload {
            *strings = None;
        }
    }

    /// NiSwitchStringExtraData の破棄処理 — 全文字列と配列を解放する。
    pub fn clear_switch_strings(&mut self) {
        if let ExtraDataPayload::SwitchTextList { strings, .. } = &mut self.payload {
            *strings = None;
        }
    }

    pub fn process_clone(&self, cloning: &mut CloningProcess) {
        cloning.processed_kinds.push(self.class_name());
    }

    // -- ストリーム --------------------------------------------------------

    /// NiExtraData::RegisterStreamables — 基底登録 + 名前の固定文字列登録。
    pub fn register_streamables(&self, stream: &NiStream) -> bool {
        if !stream.register_base_streamables() {
            return false;
        }
        stream.register_fixed_string(self.name)
    }

    /// NiStringExtraData::RegisterStreamables — 基底登録 + 文字列の固定文字列登録。
    pub fn text_register_streamables(&self, stream: &NiStream) -> bool {
        if !self.register_streamables(stream) {
            return false;
        }
        if let ExtraDataPayload::Text(text) = &self.payload {
            return stream.register_fixed_string(*text);
        }
        true
    }

    /// NiExtraData::LinkObject — 旧バージョン (< 0x0500000b) では
    /// 名前をロード済みオブジェクトから解決する。
    pub fn link_object(&mut self, stream: &mut NiStream) {
        if stream.version < 0x0500_000b {
            if let Some(LoadedObject::Name(name)) = stream.get_loaded_object() {
                self.name = name;
            }
        }
    }

    /// NiExtraData::SaveBinary — リンク処理 + 名前の直列化。
    pub fn save_binary(&self, stream: &mut NiStream) {
        stream.serialize_string(&self.name.text());
    }

    /// NiExtraData::LoadBinary — 基底読み取り + バージョン分岐。
    /// 旧バージョンで生成された NiBinaryExtraData は戻り値で返す。
    pub fn load_binary(&mut self, stream: &mut NiStream) -> Option<ExtraData> {
        let mut created = None;
        if stream.version < 0x0500_000b {
            stream.reset_stream_state();
            let count = stream.read_u32();
            // 正確に基底クラスそのもののときだけ、旧データをバイナリ追加データとして読み直す。
            if count > 0 && matches!(self.payload, ExtraDataPayload::Base) {
                let buffer = stream.read_bytes(count as usize);
                let extra = ExtraData::new_binary("", buffer);
                created = Some(extra.clone());
                stream.registered_objects.push(extra);
            }
        } else if stream.version < 0x1401_0001 {
            self.name = intern_string(&stream.read_fixed_string());
        } else {
            self.name = intern_string(&stream.read_string_table_entry());
        }
        created
    }

    /// NiStringExtraData::LoadBinary — 基底読み取り + 文字列のバージョン分岐。
    pub fn text_load_binary(&mut self, stream: &mut NiStream) -> Option<ExtraData> {
        let created = self.load_binary(stream);
        let text = if stream.version < 0x1401_0001 {
            intern_string(&stream.read_fixed_string())
        } else {
            intern_string(&stream.read_string_table_entry())
        };
        self.payload = ExtraDataPayload::Text(text);
        created
    }

    /// NiStringExtraData::SaveBinary — 基底保存 + 文字列の直列化。
    pub fn text_save_binary(&self, stream: &mut NiStream) {
        self.save_binary(stream);
        if let ExtraDataPayload::Text(text) = &self.payload {
            stream.serialize_string(&text.text());
        }
    }

    /// NiBinaryExtraData::LoadBinary — 基底読み取り + サイズ + 中身。
    pub fn binary_load_binary(&mut self, stream: &mut NiStream) {
        let _ = self.load_binary(stream);
        let size = stream.read_u32();
        if size == 0 {
            self.payload = ExtraDataPayload::Binary(Vec::new());
            return;
        }
        let data = stream.read_bytes(size as usize);
        self.payload = ExtraDataPayload::Binary(data);
    }

    /// NiBinaryExtraData::SaveBinary — 基底保存 + サイズ (登録書き込み) + 中身。
    pub fn binary_save_binary(&self, stream: &mut NiStream) {
        self.save_binary(stream);
        if let ExtraDataPayload::Binary(data) = &self.payload {
            stream.write_u32(data.len() as u32);
            if !data.is_empty() {
                stream.write_bytes(data);
            }
        }
    }

    /// NiStringsExtraData::LoadBinary — 基底読み取り + 個数 + 各文字列。
    pub fn text_list_load_binary(&mut self, stream: &mut NiStream) {
        let _ = self.load_binary(stream);
        let count = stream.read_u32();
        if count > 0 {
            let mut list = Vec::with_capacity(count as usize);
            for _ in 0..count {
                list.push(stream.read_stream_string());
            }
            self.payload = ExtraDataPayload::TextList(Some(list));
        } else {
            self.payload = ExtraDataPayload::TextList(None);
        }
    }

    /// NiStringsExtraData::SaveBinary — 基底保存 + 個数 + 各文字列。
    pub fn text_list_save_binary(&self, stream: &mut NiStream) {
        self.save_binary(stream);
        if let ExtraDataPayload::TextList(strings) = &self.payload {
            let count = strings.as_ref().map_or(0, |v| v.len());
            stream.write_u32(count as u32);
            if let Some(list) = strings {
                for entry in list {
                    match entry {
                        Some(text) => stream.serialize_string(text),
                        None => stream.write_u32(0),
                    }
                }
            }
        }
    }

    /// NiSwitchStringExtraData::LoadBinary — 基底読み取り + 個数 + 各文字列 + インデックス。
    pub fn switch_load_binary(&mut self, stream: &mut NiStream) {
        let _ = self.load_binary(stream);
        let count = stream.read_u32();
        let strings = if count > 0 {
            let mut list = Vec::with_capacity(count as usize);
            for _ in 0..count {
                list.push(stream.read_stream_string());
            }
            Some(list)
        } else {
            None
        };
        let index = stream.read_u32() as i32;
        self.payload = ExtraDataPayload::SwitchTextList { strings, index };
    }

    /// NiSwitchStringExtraData::SaveBinary — 基底保存 + 個数 + 各文字列 +
    /// 末尾のインデックス。
    pub fn switch_save_binary(&self, stream: &mut NiStream) {
        self.save_binary(stream);
        if let ExtraDataPayload::SwitchTextList { strings, index } = &self.payload {
            let count = strings.as_ref().map_or(0, |v| v.len());
            stream.write_u32(count as u32);
            if let Some(list) = strings {
                for entry in list {
                    match entry {
                        Some(text) => stream.serialize_string(text),
                        None => stream.write_u32(0),
                    }
                }
            }
            stream.write_u32(*index as u32);
        }
    }

    // -- ビューア文字列 ------------------------------------------------------

    /// NiExtraData::GetViewerStrings — クラス名エントリ + 名前エントリ。
    pub fn viewer_strings(&self) -> Vec<String> {
        vec![
            self.class_name().to_string(),
            format!("m_kName = {}", self.name.text()),
        ]
    }

    /// NiStringExtraData::GetViewerStrings — 基底 + 文字列エントリ。
    pub fn text_viewer_strings(&self) -> Vec<String> {
        let mut out = self.viewer_strings();
        if let ExtraDataPayload::Text(text) = &self.payload {
            out.push(format!("m_kString = {}", text.text()));
        }
        out
    }

    /// NiBinaryExtraData::GetViewerStrings — 基底 + データポインタエントリ。
    pub fn binary_viewer_strings(&self) -> Vec<String> {
        let mut out = self.viewer_strings();
        if let ExtraDataPayload::Binary(data) = &self.payload {
            out.push(format!("m_pData = {}", data.len()));
        }
        out
    }

    /// NiStringsExtraData::GetViewerStrings — 基底 + 個数 + 各要素。
    pub fn text_list_viewer_strings(&self) -> Vec<String> {
        let mut out = self.viewer_strings();
        if let ExtraDataPayload::TextList(strings) = &self.payload {
            let count = strings.as_ref().map_or(0, |v| v.len());
            out.push(format!("m_uiSize = {}", count));
            if let Some(list) = strings {
                for entry in list {
                    out.push(format!("m_ppcValue[i] = {}", entry.as_deref().unwrap_or("")));
                }
            }
        }
        out
    }

    /// NiSwitchStringExtraData::GetViewerStrings — 基底 + 個数 + 各要素 + インデックス。
    pub fn switch_viewer_strings(&self) -> Vec<String> {
        let mut out = self.viewer_strings();
        if let ExtraDataPayload::SwitchTextList { strings, index } = &self.payload {
            let count = strings.as_ref().map_or(0, |v| v.len());
            out.push(format!("m_uiSize = {}", count));
            if let Some(list) = strings {
                for entry in list {
                    out.push(format!("m_ppcValue[i] = {}", entry.as_deref().unwrap_or("")));
                }
            }
            out.push(format!("m_iIndex = {}", index));
        }
        out
    }
}

/// 文字列配列同士の比較 (有無の不一致は false、要素は null 同士を許す)。
fn string_list_equal(a: &Option<Vec<Option<String>>>, b: &Option<Vec<Option<String>>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
        (Some(x), Some(y)) => {
            if x.len() != y.len() {
                return false;
            }
            for (lhs, rhs) in x.iter().zip(y.iter()) {
                match (lhs, rhs) {
                    (None, None) => {}
                    (Some(_), None) | (None, Some(_)) => return false,
                    (Some(p), Some(q)) => {
                        if p != q {
                            return false;
                        }
                    }
                }
            }
            true
        }
    }
}

// ---------------------------------------------------------------------------
// NiObjectNET (ランタイム)
// ---------------------------------------------------------------------------

/// 名前・追加データ配列・コントローラ列を持つオブジェクト基底。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NiObjectNet {
    pub name: FixedString,
    pub extra_data: Vec<ExtraData>,
    /// 追加データ配列の確保済み容量 (正典の m_usMaxSize)。
    pub extra_capacity: u16,
    /// コントローラ列 (先頭が現在コントローラ)。
    pub controllers: Vec<ControllerNode>,
}

impl NiObjectNet {
    pub fn new(name: &str) -> Self {
        NiObjectNet {
            name: intern_string(name),
            ..Default::default()
        }
    }

    /// クラス名アクセサ (RTTI 名グローバルを返す関数)。
    pub fn class_name() -> &'static str {
        "NiObjectNET"
    }

    pub fn extra_data_count(&self) -> u16 {
        self.extra_data.len() as u16
    }

    /// NiObjectNET::ResizeExtraData — 容量 0 は失敗。初回は個数を 0 に戻す。
    pub fn resize_extra_data(&mut self, capacity: u16) -> bool {
        if capacity == 0 {
            return false;
        }
        if self.extra_capacity == 0 {
            self.extra_capacity = capacity;
            self.extra_data.clear();
            return true;
        }
        self.extra_capacity = capacity;
        true
    }

    /// NiObjectNET::AddExtraData — 無名の追加データには、クラス名を
    /// "ExtraData" の位置で切り詰めた接頭辞 + "ED%03d" (現在の個数) の
    /// 名前を生成してから追加する。
    pub fn add_extra_data(&mut self, mut extra: ExtraData) -> bool {
        if extra.name.is_empty() {
            let class = extra.class_name();
            let prefix_len = class.find("ExtraData").unwrap_or(0);
            let generated = format!(
                "{}ED{:03}",
                &class[..prefix_len],
                self.extra_data.len() as u16
            );
            extra.name = intern_string(&generated);
        }
        if (self.extra_data.len() as u16) >= self.extra_capacity {
            self.extra_capacity = self.extra_data.len() as u16 + 1;
        }
        self.extra_data.push(extra);
        true
    }

    /// NiObjectNET::DeleteExtraData — 指定位置の追加データを除去する。
    pub fn delete_extra_data(&mut self, index: u16) -> bool {
        let index = index as usize;
        if index >= self.extra_data.len() {
            return false;
        }
        self.extra_data.remove(index);
        true
    }

    /// NiObjectNET::RemoveExtraDataByName 相当の位置指定除去 (後方走査用)。
    pub fn remove_extra_data_at(&mut self, index: usize) -> Option<ExtraData> {
        if index >= self.extra_data.len() {
            return None;
        }
        Some(self.extra_data.remove(index))
    }

    /// 名前で追加データを探す。
    pub fn get_extra_data(&self, name: FixedString) -> Option<usize> {
        self.extra_data.iter().position(|extra| extra.name == name)
    }

    /// NiObjectNET::DeleteExtraDataByKey — インターン ID の差による二分探索。
    /// 配列は名前 ID の昇順に並んでいる前提 (正典のポインタ順と同じ)。
    pub fn delete_extra_data_by_key(&mut self, key: FixedString) -> bool {
        if self.extra_data.is_empty() {
            return false;
        }
        if key.is_empty() {
            return false;
        }
        let mut low: i32 = 0;
        let mut high: i32 = self.extra_data.len() as i32 - 1;
        while low <= high {
            let middle = (low + high) >> 1;
            let compare = key.0 as i64 - self.extra_data[middle as usize].name.0 as i64;
            if compare == 0 {
                self.delete_extra_data(middle as u16);
                return true;
            }
            if compare > 0 {
                low = middle + 1;
            } else {
                high = middle - 1;
            }
        }
        false
    }

    /// NiObjectNET::ClearExtraData — 後ろから順に全て除去し、配列を空にする。
    pub fn clear_extra_data(&mut self) {
        while !self.extra_data.is_empty() {
            let last = self.extra_data.len() - 1;
            self.delete_extra_data(last as u16);
        }
        self.extra_capacity = 0;
    }

    /// NiObjectNET::AddController — コントローラを列の先頭へ追加する。
    pub fn add_controller(&mut self, controller: ControllerNode) {
        self.controllers.insert(0, controller);
    }

    /// NiObjectNET::RemoveController — 一致するコントローラを列から外し、
    /// その後続との接続を切る。見つからなければ何もしない。
    pub fn remove_controller(&mut self, controller: ControllerNode) {
        if self.controllers.is_empty() {
            return;
        }
        if let Some(pos) = self.controllers.iter().position(|c| *c == controller) {
            self.controllers.remove(pos);
        }
    }

    pub fn controller_count(&self) -> u32 {
        self.controllers.len() as u32
    }

    /// NiObjectNET::ProcessClone — 基底の後に各追加データとコントローラを処理する。
    pub fn process_clone(&self, cloning: &mut CloningProcess) {
        cloning.processed_kinds.push(Self::class_name());
        for extra in &self.extra_data {
            extra.process_clone(cloning);
        }
        if let Some(head) = self.controllers.first() {
            let _ = head;
            cloning.processed_kinds.push("NiTimeController");
        }
    }

    /// NiObjectNET::CopyMemberData — 名前の引き継ぎモード (1 = 共有、
    /// 2 = 接尾辞文字を付けた名前を新規登録)、 cloneable な追加データと
    /// コントローラのクローンを dest へ作る。
    pub fn copy_member_data_to(&self, dest: &mut NiObjectNet, cloning: &CloningProcess) {
        if cloning.clone_copy_mode == 1 {
            dest.name = self.name;
        } else if cloning.clone_copy_mode == 2 {
            // 名前ハンドルが存在する限り、末尾に接尾辞文字を付けた名前を登録する。
            let mut renamed = self.name.text();
            renamed.push(cloning.exact_type_suffix as char);
            dest.name = intern_string(&renamed);
        }
        for extra in &self.extra_data {
            if extra.is_cloneable() {
                let clone = extra.make_clone(cloning);
                if (dest.extra_data.len() as u16) >= dest.extra_capacity {
                    dest.extra_capacity = dest.extra_data.len() as u16 + 1;
                }
                dest.extra_data.push(clone);
            }
        }
        if !self.controllers.is_empty() {
            dest.controllers = self
                .controllers
                .iter()
                .map(|c| ControllerNode {
                    id: fresh_controller_id(),
                    streamable: c.streamable,
                })
                .collect();
        }
    }

    /// NiObjectNET::RegisterStreamables — 基底登録、名前、各ジオメトリ
    /// コントローラ追加データ、コントローラの順に登録する。
    pub fn register_streamables(&self, stream: &NiStream) -> bool {
        if !stream.register_base_streamables() {
            return false;
        }
        if !stream.register_fixed_string(self.name) {
            return false;
        }
        for extra in &self.extra_data {
            if extra.is_geometry_controller {
                // 追加データの登録結果は伝播しない (正典は戻り値を見ない)。
                let _ = extra.register_streamables(stream);
            }
        }
        if self.controllers.first().is_some() {
            // コントローラの登録は成否を伝播しない (正典は戻り値を見ない)。
            let _ = stream.register_base_streamables();
        }
        true
    }

    /// NiObjectNET::LoadBinary — 名前のバージョン分岐 + 追加データ個数。
    pub fn load_binary(&mut self, stream: &mut NiStream) {
        if stream.version < 0x1401_0001 {
            self.name = intern_string(&stream.read_fixed_string());
        } else {
            self.name = intern_string(&stream.read_string_table_entry());
        }
        if stream.version < 0x0500_000b {
            stream.reset_stream_state();
            stream.reset_stream_state();
        } else {
            stream.link_id_count = stream.read_u32();
            stream.reset_stream_state();
        }
    }

    /// NiObjectNET::LinkObject — 追加データ列とコントローラを解決する。
    pub fn link_object(&mut self, stream: &mut NiStream) {
        if stream.version < 0x0500_000b {
            if let Some(LoadedObject::ExtraDataChain(chain)) = stream.get_loaded_object() {
                self.extra_data = chain;
                self.extra_capacity = self.extra_data.len() as u16;
            }
        } else {
            let count = stream.get_link_id();
            self.resize_extra_data(count as u16);
            let mut remaining = count;
            while remaining > 0 {
                if let Some(LoadedObject::ExtraData(extra)) = stream.get_loaded_object() {
                    self.add_extra_data(extra);
                }
                remaining -= 1;
            }
        }
        if let Some(LoadedObject::ControllerChain(chain)) = stream.get_loaded_object() {
            self.controllers = chain;
        }
    }

    /// NiObjectNET の後段リンク処理 — 旧形式の連鎖を配列へ変換し、
    /// 正確型が旧プレースホルダのエントリを除去する (除去ごとに走査を最初から)。
    pub fn link_object_post_pass(&mut self, stream: &mut NiStream) {
        self.link_object(stream);
        if stream.version < 0x0500_000b {
            let chain = std::mem::take(&mut self.extra_data);
            self.extra_capacity = 0;
            for extra in chain {
                self.add_extra_data(extra);
            }
        }
        let mut i = 0usize;
        while i < self.extra_data.len() {
            if self.extra_data[i].is_legacy_placeholder {
                self.remove_extra_data_at(i);
                i = 0;
            } else {
                i += 1;
            }
        }
    }

    /// NiObjectNET::SaveBinary — 名前リンク、ジオメトリコントローラ追加データの
    /// 個数とリンク ID、最初の streamable コントローラのリンク ID を書く。
    pub fn save_binary(&self, stream: &mut NiStream) {
        stream.write_u32(self.name.0);
        let streamable_extras: Vec<&ExtraData> = self
            .extra_data
            .iter()
            .filter(|extra| extra.is_geometry_controller)
            .collect();
        stream.write_u32(streamable_extras.len() as u32);
        for extra in &streamable_extras {
            stream.save_link_id(Some(extra.link_id));
        }
        let first_streamable = self.controllers.iter().find(|c| c.streamable);
        stream.save_link_id(first_streamable.map(|c| c.id));
    }

    /// NiObjectNET::IsEqual — 同クラス、名前、ジオメトリコントローラ追加データの
    /// 対応ペア、コントローラ個数と対応ペアが全て等しい。
    pub fn is_equal(&self, other: &NiObjectNet) -> bool {
        if self.name != other.name {
            return false;
        }
        let first: Vec<&ExtraData> = self
            .extra_data
            .iter()
            .filter(|e| e.is_geometry_controller)
            .collect();
        let second: Vec<&ExtraData> = other
            .extra_data
            .iter()
            .filter(|e| e.is_geometry_controller)
            .collect();
        if first.len() != second.len() {
            return false;
        }
        for (a, b) in first.iter().zip(second.iter()) {
            if !a.equal_virtual(b) {
                return false;
            }
        }
        if self.controller_count() != other.controller_count() {
            return false;
        }
        for (a, b) in self.controllers.iter().zip(other.controllers.iter()) {
            if a.id != b.id {
                return false;
            }
        }
        true
    }

    /// NiObjectNET::GetViewerStrings — 基底エントリ + クラス名 + 名前エントリ。
    pub fn viewer_strings(&self) -> Vec<String> {
        vec![
            Self::class_name().to_string(),
            format!("m_kName = {}", self.name.text()),
        ]
    }
}

// ---------------------------------------------------------------------------
// 同じ正典ファイルに属する小クラス
// ---------------------------------------------------------------------------

/// NiAccumulator — カメラ参照を 1 つ持つ累積器。ClearCamera で参照を外す。
#[derive(Clone, Debug, Default)]
pub struct NiAccumulator {
    pub camera: Option<u32>,
}

impl NiAccumulator {
    pub fn clear_camera(&mut self) {
        self.camera = None;
    }
}

/// NiMorphData::MorphTarget — 対象インターポレータへの参照を持つ。
#[derive(Clone, Debug, Default)]
pub struct MorphTarget {
    pub target_interpolator: Option<u32>,
}

impl MorphTarget {
    pub fn set_target_interpolator(&mut self, interpolator: Option<u32>) {
        self.target_interpolator = interpolator;
    }
}

/// 対象オブジェクト上の追加データを名前で引き直し、キャッシュが変われば差し替える。
pub fn refresh_extra_data_cache(
    target: &NiObjectNet,
    name: FixedString,
    cached: &mut Option<usize>,
) {
    let found = target.get_extra_data(name);
    if *cached != found {
        *cached = found;
    }
}
