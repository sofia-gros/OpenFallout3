//! REATK-R3: 原典ファイル f3blk_00500000 系の2行の下書き。
//! 根拠: f3_decomp の当該本体（台帳トレースと一致を確認済み）。
//! 依存先はこのクローンに Rust 記号として実在しないため named seam（クロージャ）にする。

/// キーが非ゼロかつ対象オブジェクトが存在する場合だけ参照表を引き、
/// 結果を倍精度へ変換して書き込む。戻り値は常時 true。
/// 参照表引きは seam（元の移植済み呼び先）。
pub fn query_value(key: i32, table: Option<&dyn Fn(i32) -> i32>, result: &mut f64) -> bool {
    if key != 0 {
        if let Some(lookup) = table {
            *result = lookup(key) as f64;
        }
    }
    true
}

/// 大域値レコードの下書き。基底部の構築は既定値（seam）として扱い、
/// 本体が明示する代入だけを再現する: value=0.0、format='s'、type=6。
#[derive(Clone, Debug, Default)]
pub struct GlobalValue {
    /// 種別タグ（本体が 6 を代入）
    pub type_tag: u8,
    /// 不明フィールド 0x05
    pub unk05: u8,
    /// 不明フィールド 0x06
    pub unk06: u16,
    /// 不明フィールド 0x08
    pub unk08: i32,
    /// 不明フィールド 0x0c
    pub unk0c: i32,
    /// 不明フィールド 0x10
    pub unk10: i32,
    /// 不明フィールド 0x14
    pub unk14: i32,
    /// 名前文字列のデータ有無は持たず長さだけをモデル化する
    pub name_length: u16,
    /// 名前文字列の容量
    pub name_capacity: u16,
    /// 書式文字（本体が 's' を代入）
    pub format: u8,
    /// 不明フィールド 0x21
    pub unk21: u8,
    /// 不明フィールド 0x22
    pub unk22: u16,
    /// 値（本体が 0.0 を代入）
    pub value: f32,
}

impl GlobalValue {
    /// 本体の構築手順: 基底・名前は既定（ゼロ）で用意し、
    /// その後に value、format、type の順で代入する。
    pub fn new_global() -> Self {
        let mut g = Self::default();
        g.value = 0.0;
        g.format = b's';
        g.type_tag = 6;
        g
    }
}
