//! B087 バンドル: コード登録型設定オブジェクトのグローバル初期化子 31 件。
//!
//! 原典では、名前と既定値を持つ設定オブジェクトが静的オブジェクトとして
//! 並び、起動時の動的初期化子がコンストラクタを呼んで各オブジェクトを
//! 設定コレクションへ自己登録する。本バンドルは台帳 ledger-S052 の
//! 行 432–462 (29 件) と行 435・439 (INI コレクション系の重複キー行
//! 2 件) が対象である。
//!
//! コンストラクタの計算トレース (INI 系 2 行で全量が読める):
//! 1. オブジェクトの +0x08 に名前ポインタ、+0x04 に既定値を格納する
//!    (bool 型は 1 バイト格納、int 型は 4 バイト格納)。
//! 2. コレクション単一オブジェクトがまだ無ければ 0x114 バイトで生成し、
//!    +0x04 のバイトと +0x108 / +0x10c / +0x110 の各 4 バイトを 0 にする。
//! 3. コレクションの登録手続きへオブジェクト自身を渡して登録する。
//! 4. 初期化子は終了時にデストラクタ thunk を atexit 登録する。
//!
//! 名前について: INI 系 2 件はトレース内に名前文字列リテラルが残るため
//! 完全着地する。interface 系 29 件は、台帳トレースでも原典の宣言でも
//! 名前引数が記号名 (extern 宣言のみ) で文字列リテラルが残っていない。
//! そのため 29 件は型と既定値 (トレースのリテラル) を着地し、名前は
//! 行ごとの「名前シーム」として明示する部分着地とする。文字列を推測で
//! 補うことはしない。

/// 設定値の型 (コンストラクタの格納幅で区別される)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B087SettingKind {
    /// int 型: 既定値は 4 バイトで格納され、読み出しは int ポインタ経由。
    Int,
    /// bool 型: 既定値は 1 バイトで格納され、読み出しは byte ポインタ経由。
    Bool,
}

/// コード登録型設定オブジェクト (原典レイアウト +0x04 値 / +0x08 名前)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct B087RegisteredSetting {
    kind: B087SettingKind,
    default_bits: u32,
    name: Option<&'static str>,
    ledger_line: u32,
}

impl B087RegisteredSetting {
    /// 静的オブジェクトとしての構築 (型・既定値・名前・台帳行)。
    pub const fn new(
        kind: B087SettingKind,
        default_bits: u32,
        name: Option<&'static str>,
        ledger_line: u32,
    ) -> Self {
        Self { kind, default_bits, name, ledger_line }
    }

    /// 設定値の型。
    pub fn kind(&self) -> B087SettingKind { self.kind }

    /// 既定値の生ビット (bool 型は下位 1 バイトのみが格納される)。
    pub fn default_bits(&self) -> u32 { self.default_bits }

    /// int 型としての既定値 (Int 行のみ意味を持つ)。
    pub fn int_default(&self) -> i32 { self.default_bits as i32 }

    /// bool 型としての既定値 (Bool 行のみ意味を持つ。格納バイトの真偽)。
    pub fn bool_default(&self) -> bool { (self.default_bits & 0xff) != 0 }

    /// 名前文字列。記号名しか残っていない行は None (名前シーム)。
    pub fn name(&self) -> Option<&'static str> { self.name }

    /// この行の台帳 (ledger-S052) 行番号。名前シーム行の識別子を兼ねる。
    pub fn ledger_line(&self) -> u32 { self.ledger_line }
}

/// 設定コレクション単一オブジェクトのモデル。
///
/// 生成は最初の登録時に一度だけ行われ (サイズ 0x114 バイト、所定
/// フィールドの 0 初期化)、登録は渡された順に蓄積される。
#[derive(Debug)]
pub struct B087SettingCollection {
    /// 生成済みかどうか (原典の単一ポインタのヌル判定に対応)。
    created: bool,
    /// 生成サイズ (原典の確保サイズ 0x114 バイト)。
    allocation_size: usize,
    /// +0x04 のバイト (生成時に 0)。
    flag_byte: u8,
    /// +0x108 / +0x10c / +0x110 の各 4 バイト (生成時に全て 0)。
    tail_fields: [u32; 3],
    /// 登録された設定オブジェクト (登録順)。
    registered: Vec<B087RegisteredSetting>,
}

impl Default for B087SettingCollection {
    fn default() -> Self { Self::new() }
}

impl B087SettingCollection {
    /// 未生成状態のコレクション。
    pub fn new() -> Self {
        Self {
            created: false,
            allocation_size: 0,
            flag_byte: 0,
            tail_fields: [0; 3],
            registered: Vec::new(),
        }
    }

    /// 単一オブジェクトが生成済みかどうか。
    pub fn is_created(&self) -> bool { self.created }

    /// 生成サイズ (未生成なら 0)。
    pub fn allocation_size(&self) -> usize { self.allocation_size }

    /// コンストラクタの登録手順: 無ければ単一オブジェクトを生成し
    /// (0x114 バイト、+0x04 バイトと末尾 3 フィールドを 0 初期化)、
    /// その後にオブジェクトを登録する。生成は最初の 1 回だけ起きる。
    pub fn register(&mut self, setting: B087RegisteredSetting) {
        if !self.created {
            self.allocation_size = 0x114;
            self.flag_byte = 0;
            self.tail_fields = [0, 0, 0];
            self.created = true;
        }
        self.registered.push(setting);
    }

    /// 登録済み設定 (登録順)。
    pub fn registered(&self) -> &[B087RegisteredSetting] { &self.registered }
}

/// INI コレクション系の int 設定 (台帳行 435)。
/// 名前文字列と既定値 8 はトレースの命令列から確定したリテラル。
pub static B087_INI_NEAR_WATER_POINTS: B087RegisteredSetting =
    B087RegisteredSetting::new(B087SettingKind::Int, 8, Some("uNearWaterPoints:Water"), 435);

/// INI コレクション系の bool 設定 (台帳行 439)。
/// 名前文字列と既定値 0 はトレースの命令列から確定したリテラル。
pub static B087_INI_SHOW_LOADING_AREA_MESSAGE: B087RegisteredSetting =
    B087RegisteredSetting::new(B087SettingKind::Bool, 0, Some("bShowLoadingAreaMessage:General"), 439);

/// interface 系 int 設定 13 件 (台帳行 432, 437, 440, 441, 443–449, 460, 461)。
/// 既定値は各行トレースのリテラル。名前は記号名のみのためシーム (None)。
pub static B087_INTERFACE_INT_SETTINGS: [B087RegisteredSetting; 13] = [
    B087RegisteredSetting::new(B087SettingKind::Int, 400, None, 432),
    B087RegisteredSetting::new(B087SettingKind::Int, 8, None, 437),
    B087RegisteredSetting::new(B087SettingKind::Int, 0, None, 440),
    B087RegisteredSetting::new(B087SettingKind::Int, 1, None, 441),
    B087RegisteredSetting::new(B087SettingKind::Int, 4, None, 443),
    B087RegisteredSetting::new(B087SettingKind::Int, 4, None, 444),
    B087RegisteredSetting::new(B087SettingKind::Int, 4, None, 445),
    B087RegisteredSetting::new(B087SettingKind::Int, 5, None, 446),
    B087RegisteredSetting::new(B087SettingKind::Int, 5, None, 447),
    B087RegisteredSetting::new(B087SettingKind::Int, 5, None, 448),
    B087RegisteredSetting::new(B087SettingKind::Int, 8, None, 449),
    B087RegisteredSetting::new(B087SettingKind::Int, 30, None, 460),
    B087RegisteredSetting::new(B087SettingKind::Int, 1500, None, 461),
];

/// interface 系 bool 設定 16 件 (台帳行 433, 434, 436, 438, 442, 450–459, 462)。
/// 既定値は各行トレースのリテラル。名前は記号名のみのためシーム (None)。
pub static B087_INTERFACE_BOOL_SETTINGS: [B087RegisteredSetting; 16] = [
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 433),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 434),
    B087RegisteredSetting::new(B087SettingKind::Bool, 0, None, 436),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 438),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 442),
    B087RegisteredSetting::new(B087SettingKind::Bool, 0, None, 450),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 451),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 452),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 453),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 454),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 455),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 456),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 457),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 458),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 459),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 462),
];

/// 本バンドルの設定初期化子 31 件 (台帳行の昇順)。
pub static B087_ALL_SETTINGS: [B087RegisteredSetting; 31] = [
    B087RegisteredSetting::new(B087SettingKind::Int, 400, None, 432),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 433),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 434),
    B087_INI_NEAR_WATER_POINTS,
    B087RegisteredSetting::new(B087SettingKind::Bool, 0, None, 436),
    B087RegisteredSetting::new(B087SettingKind::Int, 8, None, 437),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 438),
    B087_INI_SHOW_LOADING_AREA_MESSAGE,
    B087RegisteredSetting::new(B087SettingKind::Int, 0, None, 440),
    B087RegisteredSetting::new(B087SettingKind::Int, 1, None, 441),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 442),
    B087RegisteredSetting::new(B087SettingKind::Int, 4, None, 443),
    B087RegisteredSetting::new(B087SettingKind::Int, 4, None, 444),
    B087RegisteredSetting::new(B087SettingKind::Int, 4, None, 445),
    B087RegisteredSetting::new(B087SettingKind::Int, 5, None, 446),
    B087RegisteredSetting::new(B087SettingKind::Int, 5, None, 447),
    B087RegisteredSetting::new(B087SettingKind::Int, 5, None, 448),
    B087RegisteredSetting::new(B087SettingKind::Int, 8, None, 449),
    B087RegisteredSetting::new(B087SettingKind::Bool, 0, None, 450),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 451),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 452),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 453),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 454),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 455),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 456),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 457),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 458),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 459),
    B087RegisteredSetting::new(B087SettingKind::Int, 30, None, 460),
    B087RegisteredSetting::new(B087SettingKind::Int, 1500, None, 461),
    B087RegisteredSetting::new(B087SettingKind::Bool, 1, None, 462),
];

/// 本バンドルの設定初期化子 31 件を台帳順に全て登録する。
pub fn register_b087_settings(collection: &mut B087SettingCollection) {
    for setting in &B087_ALL_SETTINGS {
        collection.register(*setting);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b087_ini_settings_carry_literal_names_and_defaults() {
        assert_eq!(B087_INI_NEAR_WATER_POINTS.name(), Some("uNearWaterPoints:Water"));
        assert_eq!(B087_INI_NEAR_WATER_POINTS.kind(), B087SettingKind::Int);
        assert_eq!(B087_INI_NEAR_WATER_POINTS.int_default(), 8);
        assert_eq!(B087_INI_SHOW_LOADING_AREA_MESSAGE.name(), Some("bShowLoadingAreaMessage:General"));
        assert_eq!(B087_INI_SHOW_LOADING_AREA_MESSAGE.kind(), B087SettingKind::Bool);
        assert!(!B087_INI_SHOW_LOADING_AREA_MESSAGE.bool_default());
    }

    #[test]
    fn b087_interface_int_defaults_match_trace_literals() {
        let defaults: Vec<i32> = B087_INTERFACE_INT_SETTINGS.iter().map(|s| s.int_default()).collect();
        assert_eq!(defaults, vec![400, 8, 0, 1, 4, 4, 4, 5, 5, 5, 8, 30, 1500]);
        assert!(B087_INTERFACE_INT_SETTINGS.iter().all(|s| s.kind() == B087SettingKind::Int));
        // 名前は全件シーム (None) であること。
        assert!(B087_INTERFACE_INT_SETTINGS.iter().all(|s| s.name().is_none()));
    }

    #[test]
    fn b087_interface_bool_defaults_match_trace_literals() {
        let defaults: Vec<bool> = B087_INTERFACE_BOOL_SETTINGS.iter().map(|s| s.bool_default()).collect();
        assert_eq!(
            defaults,
            vec![true, true, false, true, true, false, true, true, true, true, true, true, true, true, true, true]
        );
        assert!(B087_INTERFACE_BOOL_SETTINGS.iter().all(|s| s.kind() == B087SettingKind::Bool));
    }

    #[test]
    fn b087_collection_is_created_once_on_first_registration() {
        let mut collection = B087SettingCollection::new();
        assert!(!collection.is_created());
        collection.register(B087_INI_NEAR_WATER_POINTS);
        assert!(collection.is_created());
        assert_eq!(collection.allocation_size(), 0x114);
        collection.register(B087_INI_SHOW_LOADING_AREA_MESSAGE);
        // 2 回目の登録では再生成されない (登録だけが増える)。
        assert_eq!(collection.allocation_size(), 0x114);
        assert_eq!(collection.registered().len(), 2);
    }

    #[test]
    fn b087_register_all_lands_thirty_one_in_ledger_order() {
        let mut collection = B087SettingCollection::new();
        register_b087_settings(&mut collection);
        assert_eq!(collection.registered().len(), 31);
        let lines: Vec<u32> = collection.registered().iter().map(|s| s.ledger_line()).collect();
        let expected: Vec<u32> = (432..=462).collect();
        assert_eq!(lines, expected);
        // 型別の内訳: int 14 件 (interface 13 + INI 1)、bool 17 件 (interface 16 + INI 1)。
        let ints = collection.registered().iter().filter(|s| s.kind() == B087SettingKind::Int).count();
        let bools = collection.registered().iter().filter(|s| s.kind() == B087SettingKind::Bool).count();
        assert_eq!((ints, bools), (14, 17));
    }
}
