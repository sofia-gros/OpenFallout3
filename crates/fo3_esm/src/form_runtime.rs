//! # フォーム実行時コア (TESForm / TESFile / DataHandler)
//!
//! プラグインファイルを「レコード構造体の集合」として読むだけだった従来の
//! パーサー層の上に、本体が持つフォームオブジェクト実行時の中核を置く
//! モジュール。フォーム型テーブル、フォーム登録簿 (ID 表 / エディタ ID 表 /
//! 変更済みフォーム一覧)、TESForm の同一性と ID 割り当て、TESFile の
//! 実行時レコード (開く / ヘッダー読み込み / 閉じる / マスター解決)、
//! DataHandler のフォーム表とファイル一覧構築を実装する。
//!
//! 挙動は原典バイナリの逆コンパイル済みソースとバイナリ自体 (フォーム型
//! テーブルの実データ) を正典として要素単位で一致させている。

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::Path;

// ---------------------------------------------------------------------------
// フォーム型テーブル
// ---------------------------------------------------------------------------

/// フォーム型の総数。原典のフォーム型文字列テーブルは 103 件からなる。
pub const FORM_TYPE_COUNT: usize = 0x67;

/// フォーム型文字列テーブル (添字 = フォーム型番号)。
/// 原典では各要素が「型番号・名前・名前先頭 4 文字から作るコード」を持ち、
/// コードは TESForm 生成時に名前から再計算される (下記
/// [`validate_form_type_table`] 参照)。ここでは名前だけを保持し、コードは
/// [`form_type_code`] で都度計算する。
pub const FORM_TYPE_NAMES: [&str; FORM_TYPE_COUNT] = [
    "NONE", "TES4", "GRUP", "GMST", "TXST", "MICN", "GLOB", "CLAS", "FACT",
    "HDPT", "HAIR", "EYES", "RACE", "SOUN", "ASPC", "SKIL", "MGEF", "SCPT",
    "LTEX", "ENCH", "SPEL", "ACTI", "TACT", "TERM", "ARMO", "BOOK", "CLOT",
    "CONT", "DOOR", "INGR", "LIGH", "MISC", "STAT", "SCOL", "MSTT", "PWAT",
    "GRAS", "TREE", "FLOR", "FURN", "WEAP", "AMMO", "NPC_", "CREA", "LVLC",
    "LVLN", "KEYM", "ALCH", "IDLM", "NOTE", "COBJ", "PROJ", "LVLI", "WTHR",
    "CLMT", "REGN", "NAVI", "CELL", "REFR", "ACHR", "ACRE", "PMIS", "PGRE",
    "PBEA", "PFLA", "WRLD", "LAND", "NAVM", "TLOD", "DIAL", "INFO", "QUST",
    "IDLE", "PACK", "CSTY", "LSCR", "LVSP", "ANIO", "WATR", "EFSH", "TOFT",
    "EXPL", "DEBR", "IMGS", "IMAD", "FLST", "PERK", "BPTD", "ADDN", "AVIF",
    "RADS", "CAMS", "CPTH", "VTYP", "IPCT", "IPDS", "ARMA", "ECZN", "MESG",
    "RGDL", "DOBJ", "LGTM", "MUSC",
];

/// フォーム型名の先頭 4 文字から作るコード (リトルエンディアン詰め)。
/// 名前が 4 文字未満の場合は足りないバイトを 0 として扱う。
pub fn form_type_code(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let mut code = 0u32;
    for i in 0..4 {
        let byte = if i < bytes.len() { bytes[i] as u32 } else { 0 };
        code |= byte << (8 * i);
    }
    code
}

/// 4 文字シグネチャ値からフォーム型番号を引く。原典は直近の検索結果を
/// 1 件だけ覚えるキャッシュを持つが、結果は同じになる。該当なしは 0
/// (NONE) を返す点も原典通り。
pub fn form_type_index_from_code(code: u32) -> usize {
    for (index, name) in FORM_TYPE_NAMES.iter().enumerate() {
        if form_type_code(name) == code {
            return index;
        }
    }
    0
}

/// フォーム型テーブルの検証。原典は TESForm の初回生成時に一度だけ実行し、
/// 問題があれば診断メッセージを出す。ここではメッセージ文字列を集めて
/// 返す (呼び出し側が原典の診断出力に相当する場所へ送る)。
/// - 型番号が添字と食い違う要素 (この移植では名前表が添字順なので発生しない
///   が、原典の検査順序をそのまま写す)
/// - 同じコードを持つ名前の組 (全組合わせを走査)
pub fn validate_form_type_table() -> Vec<String> {
    let mut messages = Vec::new();
    // 原典のテーブルは各要素に型番号フィールドを持ち、添字と一致するか
    // 検査する。本移植の表は添字そのものが型番号なので、この検査は常に
    // 通過する (検査の存在と順序だけを写す)。
    for i in 0..FORM_TYPE_COUNT {
        for j in 0..FORM_TYPE_COUNT {
            if i != j && form_type_code(FORM_TYPE_NAMES[i]) == form_type_code(FORM_TYPE_NAMES[j])
            {
                messages.push(format!(
                    "FORMS: formEnumString[ {} ] and formEnumString[ {} ] have the same iFormString {} in TESForm.cpp.",
                    i, j, FORM_TYPE_NAMES[i]
                ));
            }
        }
    }
    messages
}

// ---------------------------------------------------------------------------
// TESForm
// ---------------------------------------------------------------------------

/// フォームフラグ: ファイルがマスター (ESM) かどうか等ではなく、フォーム
/// 自身の状態を表すビット群。原典の判定関数が使うビットだけを名前付ける。
pub const FORM_FLAG_ALTERED: u32 = 0x2;
pub const FORM_FLAG_TEMPORARY: u32 = 0x4000;

/// 実行時フォームオブジェクトの基礎部分。全フォーム種別が共有する
/// 同一性 (型・フラグ・フォーム ID) と、所属ファイル一覧を持つ。
#[derive(Clone, Debug, PartialEq)]
pub struct TesForm {
    /// フォーム型番号 ([`FORM_TYPE_NAMES`] の添字)。
    pub form_type: u8,
    /// フォームフラグ。
    pub flags: u32,
    /// フォーム ID。最上位バイトは所有ファイルのコンパイル添字。
    pub form_id: u32,
    /// このフォームを含むファイル (DataHandler のファイル一覧への添字)。
    /// 原典では所属ファイル一覧はマスター優先の順序規則で維持される
    /// ([`TesForm::add_file`] 参照)。
    pub file_list: Vec<usize>,
}

impl TesForm {
    /// 変更済み (altered) かどうか。フラグ bit1。
    pub fn is_altered(&self) -> bool {
        (self.flags >> 1) & 1 != 0
    }

    /// 一時フォームかどうか。フラグ bit14。
    pub fn is_temporary(&self) -> bool {
        (self.flags >> 14) & 1 != 0
    }

    /// 所属ファイル一覧へファイルを追加する。原典の規則:
    /// - ファイルには「親ファイル」があり、まず親をたどって根のファイルに
    ///   置き換える。
    /// - ファイル指定なし (None) の場合は一覧の最後の要素を取り除く。
    /// - 追加するのがマスターファイルの場合、一覧からマスターでない
    ///   要素を全て取り除いてから末尾へ追加する。
    /// - それ以外の場合、既に一覧にあれば何もせず、なければ末尾へ追加する。
    ///
    /// `file_is_master` と `file_parent` は DataHandler のファイル一覧に
    /// 対する問い合わせ。
    pub fn add_file(
        &mut self,
        file: Option<usize>,
        file_is_master: impl Fn(usize) -> bool,
        file_parent: impl Fn(usize) -> Option<usize>,
    ) {
        let mut target = file;
        if let Some(mut current) = target {
            while let Some(parent) = file_parent(current) {
                current = parent;
            }
            target = Some(current);
        }
        let Some(file_index) = target else {
            // 最後の要素を取り除く (要素が無ければ何もしない)。
            self.file_list.pop();
            return;
        };
        if file_is_master(file_index) {
            self.file_list.retain(|&entry| file_is_master(entry));
            self.file_list.push(file_index);
            return;
        }
        if self.file_list.contains(&file_index) {
            return;
        }
        self.file_list.push(file_index);
    }
}

// ---------------------------------------------------------------------------
// フォーム登録簿 (原典のグローバルなフォーム表群)
// ---------------------------------------------------------------------------

/// 原典がプロセス全体で保持するフォーム関連の表:
/// フォーム ID → フォーム、エディタ ID → フォーム、変更済みフォーム一覧。
/// 原典ではこれらは TESForm の初回生成時に生成される (ハッシュ表の
/// バケット数は ID 表 0x2008d 件、エディタ ID 表 0xfa1 件で生成されるが、
/// バケット数は割り当ての内部事情なので容量の目安としてだけ写す)。
#[derive(Default)]
pub struct FormGlobals {
    /// 表が生成済みかどうか。
    maps_created: bool,
    /// フォーム ID → フォーム置き場の添字。
    form_by_id: HashMap<u32, usize>,
    /// エディタ ID → フォーム置き場の添字。
    form_by_editor_id: HashMap<String, usize>,
    /// 変更済みフォーム一覧 (フォーム置き場の添字)。
    altered_forms: Vec<usize>,
    /// フォーム置き場。
    forms: Vec<TesForm>,
    /// 生存中のフォーム総数 (原典の参照カウンタに相当)。
    live_form_count: u32,
    /// フォーム型テーブル検証が済んだかどうか。
    form_type_table_validated: bool,
    /// テーブル検証の再入を防ぐカウンタ (原典はインターロック付きで
    /// 増減し、負になったら 0 に戻す)。
    table_validation_guard: i32,
    /// 診断メッセージの蓄積 (原典の診断出力関数の送り先)。
    pub diagnostics: Vec<String>,
}

impl FormGlobals {
    pub fn new() -> Self {
        Self::default()
    }

    /// フォーム表群を生成する (生成済みなら何もしない)。原典では
    /// ID 表・補助表・変更済み一覧の 3 つをそれぞれ必要時に作る。
    pub fn ensure_form_maps(&mut self) {
        if self.maps_created {
            return;
        }
        self.form_by_id = HashMap::with_capacity(0x2008d);
        self.form_by_editor_id = HashMap::with_capacity(0xfa1);
        self.altered_forms = Vec::new();
        self.maps_created = true;
    }

    /// フォーム型テーブルの初回検証。原典は検証カウンタを増やし、
    /// テーブル要素のコードを名前から再計算して順序と重複を検査し、
    /// カウンタを戻してから「検証済み」を立てる。本移植の表はコードを
    /// 保持しないため、検査は [`validate_form_type_table`] が都度計算する。
    fn validate_form_type_table_once(&mut self) {
        if self.form_type_table_validated {
            return;
        }
        self.table_validation_guard += 1;
        if self.table_validation_guard < 0 {
            self.table_validation_guard = 0;
        }
        let messages = validate_form_type_table();
        self.diagnostics.extend(messages);
        self.table_validation_guard -= 1;
        if self.table_validation_guard < 0 {
            self.table_validation_guard = 0;
        }
        self.form_type_table_validated = true;
    }

    /// TESForm を生成する。原典の生成手順:
    /// 1. フォーム表が無ければ生成し、生存カウンタを増やす。
    /// 2. 初回だけフォーム型テーブルを検証する。
    /// 3. 型 0 (NONE)・フラグ 8・フォーム ID 0 で初期化する。
    /// 4. DataHandler があり「ID 割り当て抑制」フラグが立っていない場合、
    ///    DataHandler から次のフォーム ID を受け取り、読み込み中ファイル
    ///    を所属ファイル一覧へ加え、ID が 0x7ff 以下なら 0x800 に直す。
    /// 5. フォーム ID が 0 でなければ ID 表へ登録する。
    ///
    /// 戻り値はフォーム置き場の添字。
    pub fn create_form(&mut self, handler: Option<&mut DataHandlerCore>) -> usize {
        if self.live_form_count == 0 {
            self.ensure_form_maps();
        }
        self.live_form_count += 1;
        self.validate_form_type_table_once();
        let mut form = TesForm {
            form_type: 0,
            flags: 8,
            form_id: 0,
            file_list: Vec::new(),
        };
        if let Some(handler) = handler {
            if !handler.suppress_id_allocation {
                form.form_id = handler.get_next_id(self);
                if let Some(current) = handler.current_file {
                    let files = &handler.files;
                    form.add_file(
                        Some(current),
                        |index| files[index].is_master(),
                        |index| files[index].parent_file,
                    );
                }
                if form.form_id <= 0x7ff {
                    // SetFormID 経由で 0x800 に直す (登録処理も伴う)。
                    let slot = self.forms.len();
                    self.forms.push(form);
                    self.set_form_id(slot, 0x800, Some(handler));
                    return slot;
                }
            }
        }
        let slot = self.forms.len();
        let form_id = form.form_id;
        self.forms.push(form);
        if form_id != 0 {
            self.form_by_id.insert(form_id, slot);
        }
        slot
    }

    /// フォーム ID を変更する。原典の規則:
    /// - 同じ ID なら何もしない。
    /// - 一時フォームでない場合、旧 ID が 0 でなければ ID 表と
    ///   DataHandler の表から旧 ID を外し、新 ID で ID 表へ登録する。
    ///   DataHandler 側では、動的 ID (最上位バイト 0xff) の付け替え時に
    ///   次 ID カウンタの巻き戻しが起こる ([`DataHandlerCore::recycle_dynamic_id`])。
    /// - 最後にフォーム ID フィールドを書き換える。
    pub fn set_form_id(
        &mut self,
        slot: usize,
        new_id: u32,
        handler: Option<&mut DataHandlerCore>,
    ) {
        let form = &self.forms[slot];
        if form.form_id == new_id {
            return;
        }
        let old_id = form.form_id;
        let temporary = form.is_temporary();
        if !temporary {
            if old_id != 0 {
                self.form_by_id.remove(&old_id);
                if let Some(handler) = handler {
                    handler.recycle_dynamic_id(old_id);
                }
            }
            self.form_by_id.insert(new_id, slot);
        }
        self.forms[slot].form_id = new_id;
    }

    /// フォーム ID からフォームを引く。表が無ければ None。
    pub fn lookup_form(&self, form_id: u32) -> Option<usize> {
        if !self.maps_created {
            return None;
        }
        self.form_by_id.get(&form_id).copied()
    }

    /// エディタ ID からフォームを引く。空のエディタ ID は常に None。
    pub fn lookup_form_by_editor_id(&self, editor_id: &str) -> Option<usize> {
        if editor_id.is_empty() || !self.maps_created {
            return None;
        }
        self.form_by_editor_id.get(editor_id).copied()
    }

    /// エディタ ID を登録する (原典ではエディタ ID 表への登録はフォームの
    /// エディタ ID 設定時に行われる)。
    pub fn register_editor_id(&mut self, editor_id: &str, slot: usize) {
        self.ensure_form_maps();
        self.form_by_editor_id
            .insert(editor_id.to_string(), slot);
    }

    /// フォーム置き場への参照。
    pub fn form(&self, slot: usize) -> &TesForm {
        &self.forms[slot]
    }

    /// フォーム置き場への可変参照。
    pub fn form_mut(&mut self, slot: usize) -> &mut TesForm {
        &mut self.forms[slot]
    }

    /// 変更済みフラグを設定/解除する。原典の規則:
    /// - 設定時: 既に変更済みでなく、一時フォームでもなく、変更済み一覧が
    ///   存在すれば、一覧に無かった場合だけ追加し、フラグ bit1 を立てる。
    /// - 解除時: 変更済みで、一覧が存在すれば一覧から取り除き、
    ///   フラグ bit1 を落とす。
    pub fn set_form_altered(&mut self, slot: usize, altered: bool) {
        if altered {
            let form = &self.forms[slot];
            if !form.is_altered() && !form.is_temporary() && self.maps_created {
                if !self.altered_forms.contains(&slot) {
                    self.altered_forms.push(slot);
                }
            }
            self.forms[slot].flags |= FORM_FLAG_ALTERED;
        } else {
            if self.forms[slot].is_altered() && self.maps_created {
                if let Some(position) = self.altered_forms.iter().position(|&s| s == slot) {
                    self.altered_forms.remove(position);
                }
            }
            self.forms[slot].flags &= !FORM_FLAG_ALTERED;
        }
    }

    /// 変更済みフォーム一覧。
    pub fn altered_forms(&self) -> &[usize] {
        &self.altered_forms
    }
}

// ---------------------------------------------------------------------------
// TESAttributes (フォーム部品)
// ---------------------------------------------------------------------------

/// 属性部品: 7 つの属性値 (各 1 バイト)。生成時は全て 5 で初期化される。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TesAttributes {
    pub attributes: [u8; 7],
}

impl Default for TesAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl TesAttributes {
    /// 全属性を 5 で初期化する (原典のコンストラクタの唯一の仕事)。
    pub fn new() -> Self {
        TesAttributes { attributes: [5; 7] }
    }

    /// 他の属性部品から値をコピーする。原典は部品オフセット表
    /// (添字 + 5) 経由でバイト単位に読むが、配置上は各属性バイトそのもの
    /// を指すため、結果は 7 バイトの単純コピーと等しい。
    pub fn copy_from(&mut self, other: &TesAttributes) {
        for i in 0..7 {
            self.attributes[i] = other.attributes[i];
        }
    }

    /// 他の属性部品と異なるかどうか。1 つでも違えば true。
    pub fn differs_from(&self, other: &TesAttributes) -> bool {
        for i in 0..7 {
            if self.attributes[i] != other.attributes[i] {
                return true;
            }
        }
        false
    }
}

// ---------------------------------------------------------------------------
// TESFile (実行時プラグインファイル)
// ---------------------------------------------------------------------------

/// レコードヘッダー (24 バイト): 型・データサイズ・フラグ・フォーム ID・
/// バージョン管理情報 2 つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuntimeRecordHeader {
    pub record_type: u32,
    pub data_size: u32,
    pub flags: u32,
    pub form_id: u32,
    pub version_control_1: u32,
    pub version_control_2: u32,
}

impl RuntimeRecordHeader {
    /// バイト列 (リトルエンディアン) から読む。24 バイト未満なら None。
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 24 {
            return None;
        }
        let read = |offset: usize| {
            u32::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
            ])
        };
        Some(RuntimeRecordHeader {
            record_type: read(0),
            data_size: read(4),
            flags: read(8),
            form_id: read(12),
            version_control_1: read(16),
            version_control_2: read(20),
        })
    }

    /// フィールドをバイトスワップする (ビッグエンディアンファイル用)。
    pub fn swap_bytes(&mut self) {
        self.record_type = self.record_type.swap_bytes();
        self.data_size = self.data_size.swap_bytes();
        self.flags = self.flags.swap_bytes();
        self.form_id = self.form_id.swap_bytes();
        self.version_control_1 = self.version_control_1.swap_bytes();
        self.version_control_2 = self.version_control_2.swap_bytes();
    }
}

/// TES4 ヘッダーの中身 (HEDR サブレコードの 12 バイト):
/// バージョン・レコード総数・次に割り当てるオブジェクト ID。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TesFileHeaderFields {
    pub version: f32,
    pub num_records: u32,
    pub next_object_id: u32,
}

impl Default for TesFileHeaderFields {
    fn default() -> Self {
        // 原典の TESFile 生成時の既定値: バージョン 0.94、次 ID 0x800。
        TesFileHeaderFields {
            version: 0.94,
            num_records: 0,
            next_object_id: 0x800,
        }
    }
}

impl TesFileHeaderFields {
    /// 3 フィールドをバイトスワップする (ビッグエンディアンファイル用)。
    pub fn swap_bytes(&mut self) {
        self.version = f32::from_bits(self.version.to_bits().swap_bytes());
        self.num_records = self.num_records.swap_bytes();
        self.next_object_id = self.next_object_id.swap_bytes();
    }
}

/// レコードフラグ: データが zlib 圧縮されている。
pub const RECORD_FLAG_COMPRESSED: u32 = 0x40000;
/// レコードフラグ: 「無視」対象 (ヘッダー走査で読み飛ばす)。
pub const RECORD_FLAG_IGNORED: u32 = 0x1000;

/// TESFile の開く処理のエラーコード (原典の内部エラー値)。
pub const TESFILE_ERROR_NONE: u32 = 0;
pub const TESFILE_ERROR_NOT_FOUND: u32 = 2;
pub const TESFILE_ERROR_ACCESS: u32 = 9;
pub const TESFILE_ERROR_WRONG_EXTENSION: u32 = 12;

/// 実行時プラグインファイル。本体がプラグイン 1 件について保持する
/// 状態 (開いているストリーム、現在のレコード/チャンク位置、TES4
/// ヘッダー、マスター一覧) をそのまま写す。
///
/// ストリームは原典ではファイルハンドルだが、本移植ではファイル内容を
/// 丸ごとメモリに載せたバイト列で代用する (読み取り位置の意味論は同一)。
pub struct TesFile {
    /// 内部エラーコード ([`TESFILE_ERROR_NONE`] 等)。
    pub error_code: u32,
    /// ファイルの置き場所 (ディレクトリ部分、末尾の区切り含む)。
    pub path: String,
    /// ファイル名。
    pub name: String,
    /// ファイル内容 (開いている間だけ保持)。
    stream: Option<Vec<u8>>,
    /// ストリーム読み取り位置。
    stream_pos: usize,
    /// 検索で得たファイルサイズ (0 のファイルは一覧構築で除外される)。
    pub file_size: u64,
    /// 最終更新時刻 (FILETIME 相当の単調値。順序比較だけに使う)。
    pub last_write_time: u64,
    /// メタデータ変更検出用の控え (サイズと更新時刻)。
    cached_file_size: u64,
    cached_last_write_time: u64,
    /// 現在のレコードヘッダー。
    pub current_record: RuntimeRecordHeader,
    /// 現在のチャンク (サブレコード) 型。
    pub chunk_type: u32,
    /// 現在のチャンクのサイズ。
    pub chunk_size: u32,
    /// 現在のレコードのデータ開始位置 (ストリーム先頭からのオフセット)。
    record_data_offset: usize,
    /// 現在のチャンクヘッダーの、レコードデータ先頭からの位置。
    record_chunk_offset: usize,
    /// 現在のチャンク内で読み進めたバイト数。
    chunk_offset: usize,
    /// 圧縮レコードの展開済みバッファ。
    decompressed: Option<Vec<u8>>,
    /// TES4 ヘッダーの中身。
    pub header: TesFileHeaderFields,
    /// ファイルフラグ (bit0 = マスター、bit1 = メタデータ変更検出)。
    pub file_flags: u32,
    /// マスター名一覧 (MAST の出現順)。
    pub masters: Vec<String>,
    /// DATA サブレコードの値一覧 (8 バイト整数)。
    pub master_data: Vec<u64>,
    /// 解決済みマスター (ファイル一覧への添字。未解決は None)。
    pub resolved_masters: Vec<Option<usize>>,
    /// コンパイル添字 (ロードオーダー位置)。未割り当ては 0xff。
    pub compile_index: u8,
    /// 作者名 (CNAM)。
    pub author: String,
    /// 説明文 (SNAM)。
    pub description: String,
    /// ヘッダー読み込みが正常に終わったかどうか。
    pub loaded: bool,
    /// 保存用に開かれているかどうか (閉じる処理の分岐に使う)。
    pub opened_for_save: bool,
    /// バイトスワップが必要なファイルかどうか。
    pub endian_swap: bool,
    /// 内部バッファサイズ既定値 (原典のフィールド既定値 0x2800)。
    pub buffer_capacity: u32,
    /// 親ファイル (ファイル一覧への添字)。
    pub parent_file: Option<usize>,
    /// グループレコード型コード 2 種 (原典ではエンジン初期化時に設定される
    /// グローバル値。バイナリのデータ区画上の初期値はどちらも 0)。
    pub group_type_code: u32,
    pub group_type_code_2: u32,
}

impl Default for TesFile {
    fn default() -> Self {
        TesFile::blank()
    }
}

impl TesFile {
    /// フィールド既定値だけを持つ空の TESFile。原典コンストラクタの
    /// 「開く前」の状態: ヘッダーバージョン 0.94、次 ID 0x800、
    /// コンパイル添字 0xff、バッファ容量 0x2800、その他は 0 / 空。
    pub fn blank() -> Self {
        TesFile {
            error_code: TESFILE_ERROR_NONE,
            path: String::new(),
            name: String::new(),
            stream: None,
            stream_pos: 0,
            file_size: 0,
            last_write_time: 0,
            cached_file_size: 0,
            cached_last_write_time: 0,
            current_record: RuntimeRecordHeader::default(),
            chunk_type: 0,
            chunk_size: 0,
            record_data_offset: 0,
            record_chunk_offset: 0,
            chunk_offset: 0,
            decompressed: None,
            header: TesFileHeaderFields::default(),
            file_flags: 0,
            masters: Vec::new(),
            master_data: Vec::new(),
            resolved_masters: Vec::new(),
            compile_index: 0xff,
            author: String::new(),
            description: String::new(),
            loaded: false,
            opened_for_save: false,
            endian_swap: false,
            buffer_capacity: 0x2800,
            parent_file: None,
            group_type_code: 0,
            group_type_code_2: 0,
        }
    }

    /// TESFile を生成する (原典コンストラクタ)。手順:
    /// 1. 既定値で初期化する。
    /// 2. ファイルを開く ([`TesFile::open_file`])。開けなければそこで終わる。
    /// 3. ファイルサイズが 0 でなく、ヘッダー読み込みが失敗したら
    ///    診断メッセージ "MASTERFILE: File '%s' is not a valid TES file."
    ///    を出す。
    /// 4. ファイルを閉じる ([`TesFile::close_file`])。失敗したら
    ///    診断メッセージ "MASTERFILE: Could not close file '%s'." を出す。
    ///
    /// 診断メッセージは戻り値のベクタに集める。
    pub fn new(path: &str, name: &str, mode: i32) -> (Self, Vec<String>) {
        let mut file = TesFile::blank();
        let mut diagnostics = Vec::new();
        if file.open_file(path, name, mode, false) {
            if file.file_size != 0 && file.load_header() != 0 {
                diagnostics.push(format!(
                    "MASTERFILE: File '{}' is not a valid TES file.",
                    name
                ));
            }
            if !file.close_file(None) {
                diagnostics.push(format!(
                    "MASTERFILE: Could not close file '{}'.",
                    name
                ));
            }
        }
        (file, diagnostics)
    }

    /// ファイルを開く。原典の手順:
    /// - パスか名前が無ければ false。
    /// - 強制フラグがあればモードを 1 にする。
    /// - 完全パス = パス + 名前。ファイルが存在しなければ、拡張子を
    ///   ".tes" に変えて再検索する。再検索で見つかればエラー 12 を
    ///   設定して false、どちらも無ければエラー 2 で false。
    /// - 見つかったメタデータ (サイズ・更新時刻) が控えと違えば
    ///   ファイルフラグ bit1 を立てて控えを更新する。
    /// - ストリームを開く。開けなければ理由に応じてエラー 2 / 9。
    /// - ファイルサイズを記録する。読み取りモード (mode 0) では
    ///   閉じる準備 ([`TesFile::close_stream_for_reading`]) を呼ぶ。
    /// - 最後に、現在のチャンク型が "HEDR" でなく、バージョンが
    ///   2.0 でもなければ、バージョンを 0.85 に付け替えて開き直す。
    pub fn open_file(&mut self, path: &str, name: &str, mode: i32, force: bool) -> bool {
        self.open_file_impl(path, name, mode, force, false)
    }

    fn open_file_impl(
        &mut self,
        path: &str,
        name: &str,
        mode: i32,
        force: bool,
        reopened: bool,
    ) -> bool {
        let mut mode = mode;
        if force {
            mode = 1;
        }
        if path.is_empty() || name.is_empty() {
            return false;
        }
        self.path = path.to_string();
        self.name = name.to_string();
        let full_path = format!("{}{}", path, name);
        let metadata = std::fs::metadata(&full_path);
        let metadata = match metadata {
            Ok(found) => found,
            Err(_) => {
                // 拡張子を ".tes" に変えた名前で再検索する。
                let stem = match name.find('.') {
                    Some(dot) => &name[..dot],
                    None => name,
                };
                let fallback = format!("{}{}.tes", path, stem);
                if std::fs::metadata(&fallback).is_ok() {
                    self.error_code = TESFILE_ERROR_WRONG_EXTENSION;
                    return false;
                }
                self.error_code = TESFILE_ERROR_NOT_FOUND;
                return false;
            }
        };
        let size = metadata.len();
        let write_time = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        if size != self.cached_file_size || write_time != self.cached_last_write_time {
            self.file_flags |= 2;
            self.cached_file_size = size;
            self.cached_last_write_time = write_time;
        }
        match std::fs::read(&full_path) {
            Ok(bytes) => {
                self.file_size = bytes.len() as u64;
                self.stream = Some(bytes);
                self.stream_pos = 0;
            }
            Err(error) => {
                // 原典は理由が「見つからない」なら 2、「アクセス拒否」
                // なら 9 を設定し、それ以外ではエラー値を変えない。
                match error.kind() {
                    std::io::ErrorKind::NotFound => {
                        self.error_code = TESFILE_ERROR_NOT_FOUND;
                    }
                    std::io::ErrorKind::PermissionDenied => {
                        self.error_code = TESFILE_ERROR_ACCESS;
                    }
                    _ => {}
                }
                return false;
            }
        }
        if mode != 0 {
            self.opened_for_save = true;
        }
        if mode == 0 {
            self.close_stream_for_reading();
        }
        // バージョン付け替え (原典の末尾処理): 現在のチャンク型が
        // "HEDR" (0x52444548) でなく、バージョンが 2.0 でもなければ、
        // バージョンを 0.85 にして開き直し、その結果を返す。原典は
        // 開き直しを再帰呼び出しで行い、再入のたびにチャンク状態が
        // 読み直されて条件が再評価されるが、その読み直しは本移植の
        // 開く処理ではモデル化されていないため、ここでは開き直しを
        // 1 回だけ適用する。
        if !reopened && self.chunk_type != 0x5244_4548 && self.header.version != 2.0 {
            self.header.version = 0.85;
            return self.open_file_impl(path, name, mode, false, true);
        }
        true
    }

    /// 読み取りモードで開いた直後の後処理 (原典では次回ヘッダー読み込みに
    /// 備えて先頭レコードを覗く準備をする)。本移植では読み取り位置を
    /// 先頭に戻すだけに留める。
    fn close_stream_for_reading(&mut self) {
        self.stream_pos = 0;
    }

    /// マスターファイルかどうか (ファイルフラグ bit0)。
    pub fn is_master(&self) -> bool {
        (self.file_flags as u8 & 1) != 0
    }

    /// マスター総数。
    pub fn master_count(&self) -> usize {
        self.masters.len()
    }

    /// 添字でマスターを引く。原典の規則: 0 は自分自身、総数を超えたら
    /// None、1..=総数 は解決済みマスターの (添字 - 1) 番目。
    /// `files` は DataHandler のファイル一覧。
    pub fn master_by_index<'a>(
        &'a self,
        index: usize,
        files: &'a [TesFile],
    ) -> Option<&'a TesFile> {
        if index > self.master_count() {
            return None;
        }
        if index == 0 {
            return Some(self);
        }
        if self.resolved_masters.is_empty() {
            return None;
        }
        self.resolved_masters
            .get(index - 1)
            .copied()
            .flatten()
            .and_then(|slot| files.get(slot))
    }

    /// マスター名一覧をファイル一覧と突き合わせて解決する。原典の手順:
    /// - 既存の解決結果は破棄する。
    /// - マスターが無ければ true。
    /// - 各マスター名について、ファイル一覧を先頭から走査して名前が
    ///   一致 (大文字小文字を区別しない) する最初のファイルを選ぶ。
    /// - 見つからなければ解決結果は空欄にし、`report_missing` が真なら
    ///   診断 "MASTERFILE: Missing Masterfile: %s" を出し、全体の結果を
    ///   false にする。
    pub fn resolve_masters(
        &mut self,
        files: &[TesFile],
        report_missing: bool,
        diagnostics: &mut Vec<String>,
    ) -> bool {
        self.resolved_masters.clear();
        let count = self.master_count();
        if count == 0 {
            return true;
        }
        let mut success = true;
        for master_name in &self.masters {
            let mut resolved = None;
            for (index, candidate) in files.iter().enumerate() {
                if candidate.name.eq_ignore_ascii_case(master_name) {
                    resolved = Some(index);
                    break;
                }
            }
            if resolved.is_none() {
                if report_missing {
                    diagnostics.push(format!(
                        "MASTERFILE: Missing Masterfile: {}",
                        master_name
                    ));
                }
                success = false;
            }
            self.resolved_masters.push(resolved);
        }
        success
    }

    // -- ストリーム読み取り (原典のチャンク読み取り系) ---------------------

    /// ストリームから正確に `out.len()` バイト読む。読めなければ false。
    fn read_exact_from_stream(&mut self, out: &mut [u8]) -> bool {
        let Some(stream) = &self.stream else {
            return false;
        };
        if self.stream_pos + out.len() > stream.len() {
            return false;
        }
        out.copy_from_slice(&stream[self.stream_pos..self.stream_pos + out.len()]);
        self.stream_pos += out.len();
        true
    }

    /// 現在のレコードが圧縮されているかどうか。
    fn record_is_compressed(&self) -> bool {
        self.current_record.record_type != self.group_type_code
            && (self.current_record.flags & RECORD_FLAG_COMPRESSED) != 0
    }

    /// 圧縮レコードの展開バッファを用意する (原典の展開処理)。
    /// レコードデータの先頭 4 バイトが展開後サイズ、その後ろが zlib
    /// 圧縮データ。
    fn ensure_decompressed(&mut self) -> bool {
        if self.decompressed.is_some() {
            return true;
        }
        let Some(stream) = &self.stream else {
            return false;
        };
        let start = self.record_data_offset;
        let total = self.current_record.data_size as usize;
        if start + total > stream.len() || total < 4 {
            return false;
        }
        let uncompressed_size =
            u32::from_le_bytes(stream[start..start + 4].try_into().unwrap()) as usize;
        let compressed = &stream[start + 4..start + total];
        let mut decoder = flate2::read::ZlibDecoder::new(compressed);
        let mut buffer = Vec::with_capacity(uncompressed_size);
        if decoder.read_to_end(&mut buffer).is_err() {
            return false;
        }
        self.decompressed = Some(buffer);
        true
    }

    /// 現在のチャンクのデータを読み取る。原典の規則:
    /// - チャンクサイズが 0 なら何もせず true。
    /// - レコード内で読み進めていたら、圧縮でない場合はレコードの
    ///   データ位置へシークし直し、読み進み量を 0 に戻す。
    /// - `size_cap` が 0 でなくチャンクがそれより大きい場合、末尾に
    ///   0 を書いて `size_cap - 1` バイトだけ読み、切り捨てを診断に出す。
    /// - それ以外はチャンク全体を読む。読み切れなければ false。
    pub fn read_chunk_data(&mut self, size_cap: usize, diagnostics: &mut Vec<String>) -> Vec<u8> {
        if self.chunk_size == 0 {
            return Vec::new();
        }
        let compressed = self.record_is_compressed();
        if self.chunk_offset > 0 {
            if !compressed {
                self.stream_pos =
                    self.record_data_offset + self.record_chunk_offset + 6 + self.chunk_offset;
            }
            self.chunk_offset = 0;
        }
        let want = self.chunk_size as usize;
        if size_cap != 0 && want > size_cap {
            let take = size_cap - 1;
            let data = self.read_chunk_bytes(take);
            // 切り捨て診断: チャンク型とフォーム ID を 4 文字文字列として出す。
            let chunk_name = String::from_utf8_lossy(&self.chunk_type.to_le_bytes()).to_string();
            let form_name =
                String::from_utf8_lossy(&self.current_record.record_type.to_le_bytes())
                    .to_string();
            diagnostics.push(format!(
                "FORMS: Chunk size {} too big in chunk {}_ID in form {}_ID ({:08X}).\r\nMax size is {}, data truncated to \"{}\".\r\n",
                self.chunk_size,
                chunk_name,
                form_name,
                self.current_record.form_id,
                size_cap,
                String::from_utf8_lossy(&data),
            ));
            data
        } else {
            self.read_chunk_bytes(want)
        }
    }

    /// 現在位置からチャンクデータを `count` バイト読む (圧縮時は展開
    /// バッファから)。読み進み量を更新する。
    fn read_chunk_bytes(&mut self, count: usize) -> Vec<u8> {
        if self.record_is_compressed() {
            if !self.ensure_decompressed() {
                return Vec::new();
            }
            let buffer = self.decompressed.as_ref().unwrap();
            let start = self.record_chunk_offset + 6 + self.chunk_offset;
            let end = (start + count).min(buffer.len());
            let data = buffer[start..end].to_vec();
            self.chunk_offset += end - start;
            data
        } else {
            self.stream_pos =
                self.record_data_offset + self.record_chunk_offset + 6 + self.chunk_offset;
            let mut data = vec![0u8; count];
            if self.read_exact_from_stream(&mut data) {
                self.chunk_offset += count;
                data
            } else {
                Vec::new()
            }
        }
    }

    /// 次のチャンク (サブレコード) へ進む。原典の規則:
    /// - 制限 = レコードのデータサイズ。ただしグループでなく圧縮されて
    ///   いる場合は展開後サイズを使う。
    /// - 読み進み位置 += チャンクサイズ + 6 (チャンクヘッダー分)。
    /// - 制限以上なら現在のチャンクを空にして false。
    /// - グループ、または圧縮でない場合はストリームを
    ///   「レコードデータ位置 + 読み進み位置」へ移動する。
    /// - 読み進み量と現在のチャンクをリセットし、次のチャンクヘッダーを
    ///   読む ([`TesFile::read_chunk_header`])。
    pub fn advance_chunk(&mut self) -> bool {
        let mut limit = self.current_record.data_size as usize;
        if self.current_record.record_type != self.group_type_code
            && (self.current_record.flags & RECORD_FLAG_COMPRESSED) != 0
        {
            if self.ensure_decompressed() {
                limit = self.decompressed.as_ref().unwrap().len();
            }
        }
        self.record_chunk_offset += self.chunk_size as usize + 6;
        if self.record_chunk_offset >= limit {
            self.chunk_type = 0;
            self.chunk_size = 0;
            return false;
        }
        if self.current_record.record_type == self.group_type_code
            || (self.current_record.flags & RECORD_FLAG_COMPRESSED) == 0
        {
            self.stream_pos = self.record_data_offset + self.record_chunk_offset;
        }
        self.chunk_offset = 0;
        self.chunk_type = 0;
        self.chunk_size = 0;
        self.read_chunk_header()
    }

    /// 現在のチャンクヘッダー (型 4 バイト + サイズ 2 バイト) を読む。
    /// 原典の規則:
    /// - グループレコードの場合、または圧縮でない場合はストリームから
    ///   6 バイト読む。読めなければ現在のチャンクを空にして false。
    /// - 圧縮の場合は展開バッファの現在位置から読む。バッファが無い、
    ///   または位置が末尾以上なら現在のチャンクを空にして false。
    /// - バイトスワップ対象ファイルでは型とサイズをスワップする。
    /// - 型が "XXXX" (0x58585858) の場合は、そのチャンクデータを拡張
    ///   サイズとして読み、次のチャンクへ進んでから、現在のチャンク
    ///   サイズを拡張サイズで置き換える。
    pub fn read_chunk_header(&mut self) -> bool {
        let mut header = [0u8; 6];
        if self.current_record.record_type == self.group_type_code
            || (self.current_record.flags & RECORD_FLAG_COMPRESSED) == 0
        {
            if !self.read_exact_from_stream(&mut header) {
                self.chunk_type = 0;
                self.chunk_size = 0;
                return false;
            }
        } else {
            if !self.ensure_decompressed() {
                self.chunk_type = 0;
                self.chunk_size = 0;
                return false;
            }
            let buffer = self.decompressed.as_ref().unwrap();
            if self.record_chunk_offset + 6 > buffer.len() {
                self.chunk_type = 0;
                self.chunk_size = 0;
                return false;
            }
            header.copy_from_slice(
                &buffer[self.record_chunk_offset..self.record_chunk_offset + 6],
            );
        }
        let mut chunk_type = u32::from_le_bytes(header[0..4].try_into().unwrap());
        let mut chunk_size = u16::from_le_bytes(header[4..6].try_into().unwrap());
        if self.endian_swap {
            chunk_type = chunk_type.swap_bytes();
            chunk_size = chunk_size.swap_bytes();
        }
        self.chunk_type = chunk_type;
        self.chunk_size = chunk_size as u32;
        if chunk_type == 0x58585858 {
            // "XXXX": 拡張サイズを持つチャンク。
            let mut diagnostics = Vec::new();
            let data = self.read_chunk_data(0, &mut diagnostics);
            let mut ext_size = if data.len() >= 4 {
                u32::from_le_bytes(data[0..4].try_into().unwrap())
            } else {
                0
            };
            if self.endian_swap {
                ext_size = ext_size.swap_bytes();
            }
            self.advance_chunk();
            self.chunk_size = ext_size;
        }
        true
    }

    /// 次のレコードヘッダーを読む。原典の規則:
    /// - ストリームが無ければ false。
    /// - 24 バイト読めなければヘッダーを 0 で埋めて false。
    /// - バイトスワップ対象なら全フィールドをスワップする。
    /// - グループ型 (2 種のいずれか) でない場合、フォーム ID の最上位
    ///   バイトを所有ファイルのコンパイル添字へ書き換える: ID の指す
    ///   マスターが解決済みならそのマスターの添字、なければ自ファイル
    ///   の添字を使う。書き換え後の下位 24 ビットが 1..=0x7ff なら
    ///   最上位バイトを 0 に戻す。
    /// - データ開始位置を現在の読み取り位置に合わせる。
    pub fn read_next_record_header(&mut self, files: &[TesFile]) -> bool {
        if self.stream.is_none() {
            return false;
        }
        let mut bytes = [0u8; 24];
        if !self.read_exact_from_stream(&mut bytes) {
            self.current_record = RuntimeRecordHeader::default();
            return false;
        }
        let mut header = RuntimeRecordHeader::from_bytes(&bytes).unwrap();
        if self.endian_swap {
            header.swap_bytes();
        }
        if header.record_type != self.group_type_code
            && header.record_type != self.group_type_code_2
        {
            let master_index = ((header.form_id >> 24) as usize) + 1;
            if let Some(master) = self.master_by_index(master_index, files) {
                header.form_id =
                    ((master.compile_index as u32) << 24) | (header.form_id & 0xffffff);
            } else {
                header.form_id =
                    ((self.compile_index as u32) << 24) | (header.form_id & 0xffffff);
            }
            let low = header.form_id & 0xffffff;
            if low != 0 && low <= 0x7ff {
                header.form_id &= 0x00ff_ffff;
            }
        }
        self.current_record = header;
        self.record_data_offset = self.stream_pos;
        self.record_chunk_offset = 0;
        self.chunk_offset = 0;
        self.decompressed = None;
        true
    }

    /// 現在のレコード型のフォーム型番号を返す。現在のレコードが無ければ
    /// 次のレコードヘッダーを読み、それでも無ければ 0 を返す。
    pub fn current_record_form_type(&mut self, files: &[TesFile]) -> usize {
        if self.current_record.record_type == 0 {
            if !self.read_next_record_header(files) {
                return 0;
            }
            self.chunk_type = 0;
            self.chunk_size = 0;
            let _ = self.read_chunk_header();
        }
        form_type_index_from_code(self.current_record.record_type)
    }

    /// 次のトップレベルレコードへ進む。原典の規則:
    /// - 展開バッファ等の作業領域を破棄する。
    /// - レコードを探し、見つからなければ false。
    /// - `skip_ignored` が真の間、グループ型でも 2 番目のグループ型でも
    ///   なく「無視」フラグ (0x1000) が立っているレコードを読み飛ばす。
    ///
    /// レコード探索は現在のレコードのデータ末尾へ移動して次のヘッダーを
    /// 読むことで行う。
    pub fn advance_to_next_record(&mut self, skip_ignored: bool, files: &[TesFile]) -> bool {
        self.decompressed = None;
        let mut found = self.seek_next_record(files);
        while found
            && skip_ignored
            && self.current_record.record_type != self.group_type_code
            && self.current_record.record_type != self.group_type_code_2
            && (self.current_record.flags & RECORD_FLAG_IGNORED) != 0
        {
            found = self.seek_next_record(files);
        }
        found
    }

    /// 現在のレコードの残りを読み飛ばして次のヘッダーを読む。
    fn seek_next_record(&mut self, files: &[TesFile]) -> bool {
        if self.current_record.record_type != 0 {
            self.stream_pos = self.record_data_offset + self.current_record.data_size as usize;
        }
        self.read_next_record_header(files)
    }

    /// TES4 ヘッダーを読み込む (原典の中心関数)。戻り値: 0 = 成功、
    /// 2 = ファイルを開けなかった、11 = 先頭レコードが TES4 でない。
    ///
    /// 手順:
    /// 1. マスター一覧と DATA 一覧を空にする。
    /// 2. ストリームが無ければ開き直す (失敗したら 2)。あれば先頭へ
    ///    戻し、現在のレコード情報を消して最初のレコードを読む。
    /// 3. 読み取り位置を控え、先頭レコード型が TES4 でなければ 11。
    /// 4. チャンクを順に処理する: CNAM = 作者名 (最大 512 バイト)、
    ///    SNAM = 説明文 (同)、DATA = 8 バイト値を一覧へ追加、
    ///    MAST = マスター名を一覧へ追加してマスター数を増やす、
    ///    HEDR = ヘッダー 12 バイトを読み、必要ならスワップし、
    ///    次 ID が 0x7ff 以下なら 0x800 にし、最上位バイトを自ファイルの
    ///    コンパイル添字で置き換える。
    /// 5. TES4 レコードのフラグから、ファイルフラグの bit0 / bit4 /
    ///    bit7 を写し、フラグの最上位バイト (byte3) をファイルフラグの
    ///    最上位バイトへ OR で重ね、元の byte3 は 0 に戻す。
    /// 6. 後続のトップレベルレコードを走査する: 現在のレコードが
    ///    TES4 型の間だけ次のレコードへ進む。
    /// 7. 現在位置のレコード型が GRUP (2) か NONE (0) なら
    ///    `loaded` を真にする。
    pub fn load_header(&mut self) -> i32 {
        self.masters.clear();
        self.master_data.clear();
        if self.stream.is_none() {
            let path = self.path.clone();
            let name = self.name.clone();
            if !self.open_file(&path, &name, 0, false) {
                return 2;
            }
            let empty: &[TesFile] = &[];
            let _ = self.current_record_form_type(empty);
        } else {
            self.stream_pos = 0;
            self.current_record = RuntimeRecordHeader::default();
            self.chunk_type = 0;
            self.chunk_size = 0;
            let empty: &[TesFile] = &[];
            let _ = self.current_record_form_type(empty);
        }
        if self.current_record.record_type != form_type_code("TES4") {
            return 11;
        }
        let mut diagnostics = Vec::new();
        loop {
            match self.chunk_type {
                0x4d41_4e43 => {
                    // "CNAM"
                    let data = self.read_chunk_data(512, &mut diagnostics);
                    self.author = bytes_to_string(&data);
                }
                0x4154_4144 => {
                    // "DATA"
                    let data = self.read_chunk_data(8, &mut diagnostics);
                    let mut value = if data.len() >= 8 {
                        u64::from_le_bytes(data[0..8].try_into().unwrap())
                    } else {
                        0
                    };
                    if self.endian_swap {
                        value = value.swap_bytes();
                    }
                    self.master_data.push(value);
                }
                0x4d41_4e53 => {
                    // "SNAM"
                    let data = self.read_chunk_data(512, &mut diagnostics);
                    self.description = bytes_to_string(&data);
                }
                0x5453_414d => {
                    // "MAST"
                    let size = self.chunk_size as usize;
                    let data = self.read_chunk_data(0, &mut diagnostics);
                    let _ = size;
                    self.masters.push(bytes_to_string(&data));
                }
                0x5244_4548 => {
                    // "HEDR"
                    let data = self.read_chunk_data(12, &mut diagnostics);
                    if data.len() >= 12 {
                        let mut fields = TesFileHeaderFields {
                            version: f32::from_le_bytes(data[0..4].try_into().unwrap()),
                            num_records: u32::from_le_bytes(data[4..8].try_into().unwrap()),
                            next_object_id: u32::from_le_bytes(
                                data[8..12].try_into().unwrap(),
                            ),
                        };
                        if self.endian_swap {
                            fields.swap_bytes();
                        }
                        if fields.next_object_id <= 0x7ff {
                            fields.next_object_id = 0x800;
                        }
                        fields.next_object_id = (fields.next_object_id & 0xffffff)
                            | ((self.compile_index as u32) << 24);
                        self.header = fields;
                    }
                }
                _ => {}
            }
            if !self.advance_chunk() {
                break;
            }
        }
        let record_flags = self.current_record.flags;
        if record_flags & 1 != 0 {
            self.file_flags |= 1;
        } else {
            self.file_flags &= !1;
        }
        if record_flags & 16 != 0 {
            self.file_flags |= 16;
        } else {
            self.file_flags &= !16;
        }
        if record_flags & 128 != 0 {
            self.file_flags |= 128;
        } else {
            self.file_flags &= !128;
        }
        let top_byte = (record_flags >> 24) & 0xff;
        self.file_flags |= top_byte << 24;
        self.current_record.flags &= 0x00ff_ffff;
        let empty: &[TesFile] = &[];
        loop {
            if self.current_record.record_type == 0 {
                if !self.read_next_record_header(empty) {
                    break;
                }
                self.chunk_type = 0;
                self.chunk_size = 0;
                let _ = self.read_chunk_header();
            }
            if form_type_index_from_code(self.current_record.record_type) != 1 {
                break;
            }
            if !self.advance_to_next_record(true, empty) {
                break;
            }
        }
        let result = self.current_record_form_type(empty);
        self.loaded = result == 2 || result == 0;
        0
    }

    /// ファイルを閉じて保存を確定する。原典の規則:
    /// - 書き込み中でなく、DataHandler があり「読み込み中」フラグが
    ///   立っていなければ、そのまま true (何もしない)。
    /// - 一時作業領域を破棄し、展開バッファを解放する。
    /// - ストリームが無ければ true。
    /// - それ以外はストリームを閉じて true を返す。本移植では実ファイル
    ///   への書き戻し (".tes" 一時ファイルからの改名) は保存系の担当
    ///   なので、ここではストリームを破棄するだけに留める。
    ///
    /// `handler_loading` は DataHandler の「読み込み中」状態
    /// (None = DataHandler 無し)。
    pub fn close_file(&mut self, handler_loading: Option<bool>) -> bool {
        if !self.opened_for_save {
            if let Some(loading) = handler_loading {
                if !loading {
                    return true;
                }
            }
        }
        self.decompressed = None;
        if self.stream.is_none() {
            return true;
        }
        self.stream = None;
        self.stream_pos = 0;
        true
    }
}

/// バイト列を文字列へ変換する (末尾の NUL 以前まで、原典の文字列代入と
/// 同じ規則)。
fn bytes_to_string(data: &[u8]) -> String {
    let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    String::from_utf8_lossy(&data[..end]).into_owned()
}

// ---------------------------------------------------------------------------
// DataHandler (フォーム表とファイル一覧)
// ---------------------------------------------------------------------------

/// DataHandler の中核: プラグインファイル一覧、次のフォーム ID の
/// 割り当て、読み込み中ファイルの追跡を持つ。後続のサブシステムは
/// この表を土台にフォームを読み込む。
#[derive(Default)]
pub struct DataHandlerCore {
    /// プラグインファイル一覧 (順序がロードオーダー)。
    pub files: Vec<TesFile>,
    /// 次に割り当てるフォーム ID。
    pub next_id: u32,
    /// 現在読み込み中のファイル (ファイル一覧への添字)。
    pub current_file: Option<usize>,
    /// ID 割り当て抑制フラグ。立っている間、TESForm 生成時に ID を
    /// 割り当てない。
    pub suppress_id_allocation: bool,
    /// 読み込み中フラグ (閉じる処理の分岐に使う)。
    pub is_loading: bool,
    /// 動的 ID の再利用を止めるフラグ。立っている間、
    /// [`DataHandlerCore::recycle_dynamic_id`] は何もしない。
    pub id_recycling_disabled: bool,
    /// 外部 (セーブデータ等) で使用中の ID 集合。原典では ID の使用中
    /// 判定は「フォーム表に存在する」ことと、この外部表に存在する
    /// ことの OR で決まる。
    pub external_ids_in_use: HashSet<u32>,
    /// 診断メッセージの蓄積。
    pub diagnostics: Vec<String>,
}

impl DataHandlerCore {
    pub fn new() -> Self {
        Self::default()
    }

    /// ID が使用中かどうか: フォーム表に存在するか、外部表に存在するか。
    fn id_in_use(&self, id: u32, globals: &FormGlobals) -> bool {
        globals.lookup_form(id).is_some() || self.external_ids_in_use.contains(&id)
    }

    /// 次 ID を 1 つ進める。原典の規則: インクリメントし、下位 24 ビット
    /// が 0x7fffff 以上になったら、最上位バイトを保ったまま下位を
    /// 0x800 に戻す。
    fn advance_next_id(&mut self) {
        self.next_id = self.next_id.wrapping_add(1);
        if (self.next_id & 0xffffff) >= 0x7fffff {
            self.next_id = (self.next_id & 0xff00_0000) + 0x800;
        }
    }

    /// 次のフォーム ID を取得する。使用中の ID を飛ばし、取得した ID の
    /// 次から再開する。
    pub fn get_next_id(&mut self, globals: &FormGlobals) -> u32 {
        while self.id_in_use(self.next_id, globals) {
            self.advance_next_id();
        }
        let id = self.next_id;
        self.advance_next_id();
        id
    }

    /// 動的 ID の再利用: フォームが ID を手放したときに呼ばれ、次 ID
    /// カウンタをその ID まで巻き戻して再利用可能にする。原典の規則:
    /// - ID が 0、または最上位バイトが 0xff でない場合は何もしない。
    /// - 再利用禁止フラグが立っている場合は何もしない。
    /// - ID が現在の次 ID 以上なら何もしない。
    /// - 下位 24 ビットが 0x7ff 以下なら何もしない。
    /// - それ以外は次 ID をその ID に設定する。
    pub fn recycle_dynamic_id(&mut self, id: u32) {
        if id == 0 {
            return;
        }
        if (id & 0xff00_0000) != 0xff00_0000 {
            return;
        }
        if self.id_recycling_disabled {
            return;
        }
        if id >= self.next_id {
            return;
        }
        if (id & 0xffffff) <= 0x7ff {
            return;
        }
        self.next_id = id;
    }

    /// 名前 (大文字小文字を区別しない) でファイル一覧を引く。
    pub fn file_by_name(&self, name: &str) -> Option<usize> {
        self.files
            .iter()
            .position(|file| file.name.eq_ignore_ascii_case(name))
    }

    /// ファイル一覧を構築する。原典の手順:
    /// 1. 既存の一覧を再検証する: 各ファイルのヘッダーを読み直し、
    ///    失敗したファイルは一覧から外す。どちらの場合もファイルを
    ///    閉じる。
    /// 2. ディレクトリを "*.esm" → "*.esp" の順に走査する。サイズ 0 の
    ///    ファイルは除外。既に一覧にある名前は除外。新規ファイルは
    ///    生成して閉じ、「マスター同士 / 非マスター同士の中では
    ///    最終更新時刻の降順、マスターは非マスターより前」という位置へ
    ///    挿入する (既存要素の更新時刻と比較しながら先頭から辿り、
    ///    自分より古いか同刻の要素の直前に入る)。
    /// 3. 実ファイルが消えたエントリを一覧から外す。
    /// 4. マスターファイルについて、そのマスター群を対象ファイルの
    ///    直前へ移動する (マスターのマスター優先)。移動が起きた場合、
    ///    現在位置は移動してきたマスターを指したまま再評価される。
    /// 5. 全ファイルのマスター解決を行い、全ファイルを閉じる。
    ///
    /// 常に true を返す (原典の戻り値)。
    pub fn build_file_list(&mut self, directory: &Path) -> bool {
        // 1. 既存一覧の再検証。成否に関わらず各ファイルを閉じる。
        let mut index = 0;
        while index < self.files.len() {
            let invalid = self.files[index].load_header() != 0;
            let loading = self.is_loading;
            if invalid {
                let mut removed = self.files.remove(index);
                removed.close_file(Some(loading));
            } else {
                self.files[index].close_file(Some(loading));
                index += 1;
            }
        }

        // 2. ディレクトリ走査 (esm → esp)。
        let directory_string = directory.to_string_lossy().into_owned();
        let separator = if directory_string.ends_with(['\\', '/']) {
            ""
        } else {
            "\\"
        };
        let search_directory = format!("{}{}", directory_string, separator);
        for extension in ["esm", "esp"] {
            let mut entries: Vec<(String, u64, u64)> = Vec::new();
            if let Ok(read_dir) = std::fs::read_dir(directory) {
                for entry in read_dir.flatten() {
                    let path = entry.path();
                    let matches = path
                        .extension()
                        .map(|ext| ext.to_string_lossy().eq_ignore_ascii_case(extension))
                        .unwrap_or(false);
                    if !matches {
                        continue;
                    }
                    let Some(file_name) = path.file_name().map(|n| n.to_string_lossy().into_owned())
                    else {
                        continue;
                    };
                    let Ok(metadata) = entry.metadata() else {
                        continue;
                    };
                    let write_time = metadata
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_nanos() as u64)
                        .unwrap_or(0);
                    entries.push((file_name, metadata.len(), write_time));
                }
            }
            // 検索順序は原典では OS の列挙順。本移植では名前順に安定化する
            // (挿入規則自体は原典通りで、結果の順序は更新時刻と比較規則で
            // 決まるため、列挙順への依存は同刻同種の場合だけに残る)。
            entries.sort_by(|a, b| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase()));
            for (file_name, size, write_time) in entries {
                if size == 0 {
                    continue;
                }
                if self.file_by_name(&file_name).is_some() {
                    continue;
                }
                let (mut file, messages) = TesFile::new(&search_directory, &file_name, 0);
                self.diagnostics.extend(messages);
                file.file_size = size;
                file.last_write_time = write_time;
                let loading = self.is_loading;
                file.close_file(Some(loading));
                // 挿入位置の決定: 先頭から辿り、同種 (マスター同士 /
                // 非マスター同士) で自分の更新時刻以下の要素の直前、
                // または自分がマスターで相手が非マスターの要素の直前。
                let mut insert_at = None;
                for (position, existing) in self.files.iter().enumerate() {
                    let same_group = existing.is_master() == file.is_master();
                    if same_group {
                        // CompareFileTime(既存, 新規) >= 0 のとき直前に入る。
                        if existing.last_write_time >= write_time {
                            insert_at = Some(position);
                            break;
                        }
                    } else if file.is_master() {
                        insert_at = Some(position);
                        break;
                    }
                }
                match insert_at {
                    Some(position) => self.files.insert(position, file),
                    None => self.files.push(file),
                }
            }
        }

        // 3. 消えたファイルの除去。
        let mut index = 0;
        while index < self.files.len() {
            let full = format!("{}{}", self.files[index].path, self.files[index].name);
            if std::fs::metadata(&full).is_err() {
                self.files.remove(index);
            } else {
                index += 1;
            }
        }

        // 4. マスターの繰り上げ。原典は連結リストの「現在のノード」の
        //    位置へマスターを挿入する (一覧先頭ではない): 対象ファイルの
        //    直前に、そのマスター群が逆順に並ぶ。移動が起きた場合、
        //    現在位置は移動してきたマスターを指したまま再評価される。
        let mut index = 0;
        while index < self.files.len() {
            let mut moved = false;
            if self.files[index].is_master() {
                // まず自分のマスター解決を行う (報告なし)。
                let mut file = std::mem::take(&mut self.files[index]);
                let mut messages = Vec::new();
                file.resolve_masters(&self.files, false, &mut messages);
                self.diagnostics.extend(messages);
                self.files[index] = file;
                // 対象ファイルのマスター名を先に控える (移動で位置が
                // 変わるため、毎回名前で引き直す)。
                let master_names = self.files[index].masters.clone();
                for master_name in &master_names {
                    // 原典の存在確認は現在のノードから後方だけを辿る。
                    let found = self.files[index..]
                        .iter()
                        .position(|file| file.name.eq_ignore_ascii_case(master_name))
                        .map(|offset| index + offset);
                    if let Some(master_slot) = found {
                        let master_file = self.files.remove(master_slot);
                        self.files.insert(index, master_file);
                        moved = true;
                    }
                }
            }
            if !moved {
                index += 1;
            }
        }

        // 5. 全ファイルのマスター解決とクローズ。
        for slot in 0..self.files.len() {
            let mut file = std::mem::take(&mut self.files[slot]);
            let mut messages = Vec::new();
            file.resolve_masters(&self.files, false, &mut messages);
            self.diagnostics.extend(messages);
            self.files[slot] = file;
        }
        let loading = self.is_loading;
        for file in &mut self.files {
            file.close_file(Some(loading));
        }
        true
    }
}

// ---------------------------------------------------------------------------
// テスト
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_type_table_codes() {
        // バイナリのテーブル実データ: 添字 = 型番号、コードは名前の
        // 先頭 4 文字のリトルエンディアン詰め。
        assert_eq!(FORM_TYPE_NAMES.len(), 103);
        assert_eq!(FORM_TYPE_NAMES[0], "NONE");
        assert_eq!(FORM_TYPE_NAMES[1], "TES4");
        assert_eq!(FORM_TYPE_NAMES[42], "NPC_");
        assert_eq!(FORM_TYPE_NAMES[102], "MUSC");
        assert_eq!(form_type_code("TES4"), 0x3453_4554);
        assert_eq!(form_type_code("GRUP"), 0x5055_5247);
        assert_eq!(form_type_index_from_code(form_type_code("WEAP")), 40);
        assert_eq!(form_type_index_from_code(0xdead_beef), 0);
        // 重複コードは無い (原典の検証が無言で通る前提)。
        assert!(validate_form_type_table().is_empty());
    }

    #[test]
    fn attributes_default_and_compare() {
        let attributes = TesAttributes::new();
        assert_eq!(attributes.attributes, [5; 7]);
        let mut copy = TesAttributes::new();
        copy.copy_from(&attributes);
        assert!(!copy.differs_from(&attributes));
        copy.attributes[3] = 9;
        assert!(copy.differs_from(&attributes));
    }

    #[test]
    fn next_id_skips_in_use_and_wraps() {
        let mut globals = FormGlobals::new();
        let mut handler = DataHandlerCore::new();
        handler.next_id = 0x800;
        assert_eq!(handler.get_next_id(&globals), 0x800);
        assert_eq!(handler.next_id, 0x801);
        // 外部使用中 ID は飛ばす。
        handler.external_ids_in_use.insert(0x801);
        assert_eq!(handler.get_next_id(&globals), 0x802);
        // 下位 24 ビットが上限に達したら 0x800 へ巻き戻す。
        handler.next_id = 0x027f_ffff;
        assert_eq!(handler.get_next_id(&globals), 0x027f_ffff);
        assert_eq!(handler.next_id, 0x0200_0800);
    }

    #[test]
    fn recycle_dynamic_id_rules() {
        let mut handler = DataHandlerCore::new();
        handler.next_id = 0xff00_1000;
        // 0xff 空間の解放済み ID へ巻き戻る。
        handler.recycle_dynamic_id(0xff00_0900);
        assert_eq!(handler.next_id, 0xff00_0900);
        // 次 ID 以上の ID は巻き戻さない。
        handler.recycle_dynamic_id(0xff00_2000);
        assert_eq!(handler.next_id, 0xff00_0900);
        // 0x7ff 以下は対象外。
        handler.next_id = 0xff00_1000;
        handler.recycle_dynamic_id(0xff00_07ff);
        assert_eq!(handler.next_id, 0xff00_1000);
        // 0xff 空間でなければ対象外。
        handler.recycle_dynamic_id(0x0100_0900);
        assert_eq!(handler.next_id, 0xff00_1000);
    }

    #[test]
    fn create_and_set_form_id_registration() {
        let mut globals = FormGlobals::new();
        let mut handler = DataHandlerCore::new();
        handler.next_id = 0x0100_0000;
        let slot = globals.create_form(Some(&mut handler));
        // ハンドラから ID を受け取り、0x7ff 超なのでそのまま登録される。
        assert_eq!(globals.form(slot).form_id, 0x0100_0000);
        assert_eq!(globals.lookup_form(0x0100_0000), Some(slot));
        // ID を付け替えると旧 ID は外れ、新 ID で引ける。
        globals.set_form_id(slot, 0x0100_1234, Some(&mut handler));
        assert_eq!(globals.lookup_form(0x0100_0000), None);
        assert_eq!(globals.lookup_form(0x0100_1234), Some(slot));
        // 抑制フラグが立っている間は ID 0 のまま。
        handler.suppress_id_allocation = true;
        let slot2 = globals.create_form(Some(&mut handler));
        assert_eq!(globals.form(slot2).form_id, 0);
        assert_eq!(globals.form(slot2).flags, 8);
        assert_eq!(globals.form(slot2).form_type, 0);
    }

    #[test]
    fn altered_list_tracking() {
        let mut globals = FormGlobals::new();
        let slot = globals.create_form(None);
        globals.set_form_altered(slot, true);
        assert!(globals.form(slot).is_altered());
        assert_eq!(globals.altered_forms(), &[slot]);
        // 二重追加はしない。
        globals.set_form_altered(slot, true);
        assert_eq!(globals.altered_forms().len(), 1);
        globals.set_form_altered(slot, false);
        assert!(!globals.form(slot).is_altered());
        assert!(globals.altered_forms().is_empty());
    }

    #[test]
    fn form_add_file_rules() {
        // ファイル 0 = マスター、1 = 非マスター、2 = 非マスター (親は 1)。
        let is_master = |index: usize| index == 0;
        let parent = |index: usize| if index == 2 { Some(1) } else { None };
        let mut form = TesForm {
            form_type: 0,
            flags: 8,
            form_id: 0,
            file_list: Vec::new(),
        };
        form.add_file(Some(1), is_master, parent);
        form.add_file(Some(1), is_master, parent);
        assert_eq!(form.file_list, vec![1]);
        // 親をたどって根 (1) が入る。
        form.add_file(Some(2), is_master, parent);
        assert_eq!(form.file_list, vec![1]);
        // マスターを加えると非マスターが除かれる。
        form.add_file(Some(0), is_master, parent);
        assert_eq!(form.file_list, vec![0]);
        // None は最後の要素を取り除く。
        form.add_file(None, is_master, parent);
        assert!(form.file_list.is_empty());
    }
}


impl TesForm {
    /// The form type byte as an integer: the byte stored first in
    /// the form (the proven form layout places the type byte
    /// first, ahead of the flags word and the form ID),
    /// zero-extended to a 32-bit result.
    pub fn form_type_value(&self) -> i32 {
        self.form_type as i32
    }
}
