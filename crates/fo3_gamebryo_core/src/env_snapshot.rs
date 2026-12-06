//! 環境スナップショットへのフィールドコピー (VA 00903020)。
//!
//! 根拠: 台帳 G025 行 50 のトレースと正典本体。代入の順序と出所は
//! トレースの列挙どおりに写す。注目点は正典どおりの二重代入で、
//! field88 へは fieldBC を書いた直後に fieldC0 で上書きする
//! (先の代入は観測できないが、トレースの一部として残す)。
//! 設定・モード・環境・定義への参照は必須前提 (正典も無条件に
//! 参照する) のため、モデルでは値として保持する。

/// モード (field2C のみ使用)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Mode {
    pub field2c: u32,
}

/// 入れ子設定。
#[derive(Clone, Copy, Debug, Default)]
pub struct NestedSetting {
    pub field00: f32,
    pub field04: u32,
}

/// 設定。
#[derive(Clone, Copy, Debug, Default)]
pub struct Settings {
    pub field04: f32,
    pub field68: u8,
    pub nested: NestedSetting,
}

/// 定義。
#[derive(Clone, Copy, Debug, Default)]
pub struct Definition {
    pub field24: f32,
}

/// 環境スカラー (+0x1e40 から読む 2 値)。
#[derive(Clone, Copy, Debug, Default)]
pub struct EnvScalars {
    pub field1e40: f32,
    pub field1e44: f32,
}

/// コピー元。
#[derive(Clone, Copy, Debug, Default)]
pub struct SnapshotSource {
    pub vector10: [f32; 4],
    pub field50: u64,
    pub field70: u64,
    pub field78: u64,
    pub field_a0: u8,
    pub field_a4: u32,
    pub field_b8: u8,
    pub field_bc: f32,
    pub field_c0: f32,
    pub field_c4: u8,
    pub field_c5: u8,
    pub field_c6: u8,
    pub field_c8: f32,
    pub field_cc: f32,
    pub field_d0: u8,
    pub field_d4: u32,
    pub field_d8: u32,
    pub field_dc: u8,
    pub field_1a4: f32,
    pub field_1a8: f32,
    pub field_200: f32,
    pub field_2b4: u32,
    pub field_2b8: u32,
    pub field_2c4: u8,
    pub field_2c5: u8,
    pub field_2c6: u8,
    pub field_2c7: u8,
    pub field_2d0: f32,
    pub field_2d4: f32,
    pub field_2d8: f32,
    pub field_2dc: f32,
    pub field_2e0: f32,
    pub field_2e4: f32,
    pub field_2e8: f32,
    pub field_2ec: f32,
    pub field_2f0: u32,
    pub field_2f4: u32,
    pub field_2f8: u32,
    pub field_300: u8,
    pub settings: Settings,
    pub definition: Definition,
    pub env: EnvScalars,
    /// モード参照の有無 (None なら modeValue は 3)。
    pub mode: Option<Mode>,
}

/// コピー先。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub vector10: [f32; 4],
    pub field20: u32,
    pub field24: f32,
    pub field28: u8,
    pub field30: f32,
    pub field34: f32,
    pub field38: f32,
    pub field3c: f32,
    pub field40: f32,
    pub field44: f32,
    pub field48: f32,
    pub field4c: f32,
    pub field50: f32,
    pub field54: u64,
    pub field58: u64,
    pub field5c: f32,
    pub field60: u32,
    pub field64: f32,
    pub field68: u64,
    pub field6c: u32,
    pub field70: u8,
    pub field74: f32,
    pub field78: f32,
    pub field7c: u32,
    pub field80: u32,
    pub field84: u8,
    pub field88: f32,
    pub field90: u8,
    pub field91: u8,
    pub field94: f32,
    pub field98: u32,
    pub field_a4: u8,
    pub field_a5: u8,
    pub field_a6: u8,
    pub field_a7: u8,
    pub field_a8: f32,
    pub field_ac: f32,
    pub field_b0: u32,
    pub field_b4: u8,
    pub field_b8: u32,
    pub field_bc: u8,
    pub field_bd: u8,
    pub field_be: u8,
    pub field_c0: u32,
    pub field_c4: u8,
    pub field_c8: f32,
}

/// VA 00903020 本体: トレースの代入順序そのままにコピーする。
pub fn va_00903020_snapshot(src: &SnapshotSource, out: &mut Snapshot) {
    out.vector10 = src.vector10;
    out.field20 = src.field_2f8;
    out.field30 = src.field_2d0;
    out.field34 = src.field_2d4;
    out.field38 = src.field_2d8;
    out.field3c = src.field_2dc;
    out.field40 = src.field_2e0;
    out.field44 = src.field_2e4;
    out.field48 = src.field_2e8;
    out.field4c = src.field_2ec;
    out.field50 = src.settings.field04;
    out.field54 = src.field70;
    out.field58 = src.field78;
    let mode_value: u32 = match &src.mode {
        Some(m) => m.field2c,
        None => 3,
    };
    out.field28 = mode_value as u8;
    out.field5c = src.env.field1e40;
    out.field64 = src.env.field1e44;
    out.field88 = src.field_bc;
    out.field88 = src.field_c0;
    out.field90 = src.field_c4;
    out.field68 = src.field50;
    out.field6c = src.field_2f0;
    out.field60 = src.field_2f4;
    out.field70 = src.field_300;
    out.field24 = src.field_200;
    out.field74 = src.field_1a4;
    out.field78 = src.field_1a8;
    out.field7c = src.field_2b4;
    out.field80 = src.field_2b8;
    out.field84 = src.field_2c4;
    out.field_a4 = src.field_2c5;
    out.field_a5 = src.field_2c6;
    out.field_a6 = src.field_2c7;
    out.field94 = src.settings.nested.field00;
    out.field98 = src.settings.nested.field04;
    out.field91 = src.settings.field68;
    out.field_a7 = src.field_c6;
    out.field_ac = src.field_cc;
    out.field_b4 = src.field_d0;
    out.field_b0 = src.field_d4;
    out.field_b8 = src.field_d8;
    out.field_a8 = src.field_c8;
    out.field_bc = src.field_c5;
    out.field_bd = src.field_dc;
    out.field_c8 = src.definition.field24;
    out.field_be = src.field_b8;
    out.field_c4 = src.field_a0;
    out.field_c0 = src.field_a4;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_source() -> SnapshotSource {
        let mut s = SnapshotSource::default();
        s.vector10 = [1.0, 2.0, 3.0, 4.0];
        s.field_2f8 = 0x2f8;
        s.field_2d0 = 10.0;
        s.field_2ec = 19.0;
        s.settings.field04 = 20.0;
        s.field70 = 0x70;
        s.field78 = 0x78;
        s.mode = None;
        s.env = EnvScalars { field1e40: 30.0, field1e44: 31.0 };
        s.field_bc = 40.0;
        s.field_c0 = 41.0;
        s.field_c4 = 0xc4;
        s.field50 = 0x50;
        s.field_2f0 = 0x2f0;
        s.field_2f4 = 0x2f4;
        s.field_300 = 0x7f;
        s.field_200 = 50.0;
        s.definition.field24 = 60.0;
        s.field_a0 = 0xa0;
        s.field_a4 = 0xa4;
        s
    }

    #[test]
    fn snapshot_copies_in_order() {
        let src = sample_source();
        let mut out = Snapshot::default();
        va_00903020_snapshot(&src, &mut out);
        assert_eq!(out.vector10, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(out.field20, 0x2f8);
        assert_eq!(out.field30, 10.0);
        assert_eq!(out.field4c, 19.0);
        assert_eq!(out.field50, 20.0);
        assert_eq!(out.field54, 0x70);
        assert_eq!(out.field28, 3);
        assert_eq!(out.field5c, 30.0);
        assert_eq!(out.field64, 31.0);
        // 二重代入: 最終値は field_c0 側。
        assert_eq!(out.field88, 41.0);
        assert_eq!(out.field90, 0xc4);
        assert_eq!(out.field68, 0x50);
        assert_eq!(out.field70, 0x7f);
        assert_eq!(out.field24, 50.0);
        assert_eq!(out.field_c8, 60.0);
        assert_eq!(out.field_c4, 0xa0);
        assert_eq!(out.field_c0, 0xa4);
    }

    #[test]
    fn snapshot_mode_value_truncates() {
        let mut src = sample_source();
        src.mode = Some(Mode { field2c: 0x1_02 });
        let mut out = Snapshot::default();
        va_00903020_snapshot(&src, &mut out);
        assert_eq!(out.field28, 0x02);
    }
}
