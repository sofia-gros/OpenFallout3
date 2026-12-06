//! 武器レコードの読み込みの下書き。種別 0x28 チェックの後、初期化と
//! リセットを行い、タグごとにフォーム参照・モデルパス・データ部を読み込む。
//! 下位ローダ（モデル・アイコン・破壊・テクスチャ等）はイベントシーム。

/// 武器読み込み用ファイルシーム。
pub trait WeaponFile {
    /// レコード種別。
    fn record_type(&mut self) -> u32;
    /// 次のタグ（0 で終了）。
    fn next_tag(&mut self) -> u32;
    /// チャンクサイズ相当の値。
    fn chunk_len(&self) -> u32;
    /// バージョン。
    fn version(&self) -> u32;
    /// エンディアン変換が必要か。
    fn swapped(&self) -> bool;
    /// フォーム参照を 1 つ読む。
    fn read_form(&mut self) -> u32;
    /// 短整数を読む。
    fn read_short(&mut self) -> u16;
    /// バイト列を読む（上限付き）。
    fn read_bytes(&mut self, limit: u32) -> Vec<u8>;
    /// データ部を読む（0x88 バイトモデルへ）。
    fn read_data(&mut self) -> [u8; 0x88];
    /// 次チャンクへ進めるか。
    fn advance(&mut self) -> bool;
}

/// 武器データ部（0x88 バイト）の関心フィールド。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponData {
    /// 攻撃種別相当（オフセット不定のためモデル値として保持）。
    pub attack: u32,
    /// 浮動小数フィールド 1（初期値 0.1）。
    pub field_174: f32,
    /// 浮動小数フィールド 2（初期値 0.5）。
    pub field_178: f32,
    /// 個数相当（0 以下なら 1 に直す）。
    pub field_168: i32,
    /// アニメーション種別（範囲外なら 0xff）。
    pub animation: u32,
    /// 検証対象 1（無効なら 45）。
    pub field_15c: u32,
    /// 検証対象 2（無効かつ -1 でなければ -1）。
    pub field_16c: i32,
    /// 発射数（0 なら 1）。
    pub shots: u32,
    /// 種別（13 以上なら無効として処理される）。
    pub kind: u32,
}

impl Default for WeaponData {
    fn default() -> Self {
        Self {
            attack: 0,
            field_174: 0.1,
            field_178: 0.5,
            field_168: 0,
            animation: 0,
            field_15c: 0,
            field_16c: 0,
            shots: 0,
            kind: 0,
        }
    }
}

/// 武器レコードの状態モデル。
#[derive(Debug, Default)]
pub struct WeaponState {
    /// フォーム参照フィールド群（名前はオフセット由来の仮称）。
    pub form_fields: Vec<(u32, u32)>,
    /// 列挙値フィールド（3 超で 1 に丸める対象）。
    pub enum_field_208: u32,
    /// 短整数フィールド。
    pub short_field_7c: u16,
    /// データ部。
    pub data: WeaponData,
    /// クリティカル部（16 バイト）。
    pub critical: [u8; 16],
}

/// データ部の検証・補正。読み込み直後に適用される規則を着地する。
/// バージョン分岐で攻撃種別への加算量が変わる点も含む。
pub fn fixup_weapon_data(d: &mut WeaponData, version: u32, valid_attack: bool, valid_actor_value: bool) {
    if version < 12 {
        if d.attack < 0x8a && d.attack >= 0x38 {
            d.attack += 0x12;
        }
        if d.attack < 0x8a && d.attack >= 0x56 {
            d.attack += 6;
        }
    } else if version < 14 {
        if d.attack < 0x8a && d.attack >= 0x56 {
            d.attack += 6;
        }
    }
    if d.field_168 <= 0 {
        d.field_168 = 1;
    }
    if d.animation < 0xab || (d.animation > 0xad && d.animation != 0xff) {
        d.animation = 0xff;
    }
    if !valid_attack {
        d.field_15c = 45;
    }
    if !valid_actor_value && d.field_16c != -1 {
        d.field_16c = -1;
    }
}

/// 武器レコードを読む。戻り値 false は種別不一致。
/// ループ後の後処理: 発射数が 0 なら 1、種別が 13 以上なら警告シーム後に
/// 種別を 0 にして true を返す。
pub fn load_weapon(
    file: &mut dyn WeaponFile,
    state: &mut WeaponState,
    events: &mut Vec<String>,
) -> bool {
    if file.record_type() != 0x28 {
        return false;
    }
    events.push("initialize".into());
    events.push("reset:0".into());
    let mut tag = file.next_tag();
    while tag != 0 {
        match tag {
            // モデルパス系: チャンク長があればバッファを読み、無ければ空パスを設定。
            0x314d_414e | 0x3244_4f4d | 0x3444_4f4d | 0x3344_4f4d => {
                let slot = match tag {
                    0x314d_414e | 0x3244_4f4d => "model_18c",
                    0x3444_4f4d => "model_1bc",
                    _ => "model_1a4",
                };
                if file.chunk_len() > 0 {
                    let buf = file.read_bytes(0);
                    events.push(format!("{slot}:read:{}", buf.len()));
                }
                events.push(format!("{slot}:set_path"));
            }
            // フォーム参照系: 値を読み対応フィールドへ。
            0x304d_414e | 0x364d_414e | 0x384d_414e | 0x374d_414e | 0x394d_414e | 0x4453_4645
            | 0x4952_4353 | 0x4c50_4552 | 0x4c50_4942 | 0x4d41_4e59 | 0x4d41_4e5a | 0x4d41_4e46
            | 0x4d41_4e57 | 0x4d41_4e49 | 0x4d41_4e53 | 0x4d41_4e58 | 0x4d41_4e54 | 0x4d41_4e55
            | 0x5059_5445 | 0x4d41_4e45 | 0x4d54_4945 => {
                let v = file.read_form();
                state.form_fields.push((tag, v));
                if tag == 0x4952_4353 {
                    events.push("fix_script".into());
                }
            }
            0x4d41_4e56 => {
                let v = file.read_form();
                state.enum_field_208 = if v > 3 { 1 } else { v };
            }
            0x4d41_4e41 | 0x544d_4145 => {
                state.short_field_7c = file.read_short();
            }
            0x4154_4144 => events.push("load_common_data".into()),
            0x444e_424f => events.push("load_bounds_e0".into()),
            0x4449_4445 => {
                let buf = file.read_bytes(0x200);
                events.push(format!("set_editor:{}", buf.len()));
            }
            0x4c4c_5546 => events.push("load_full_name".into()),
            0x4d41_4e44 => {
                let raw = file.read_data();
                // データ部の検証はシーム側の数値モデルへ委譲する表現として、
                // 先頭 4 バイトを攻撃種別として取り込み補正を適用する。
                state.data.attack = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
                if file.swapped() {
                    state.data.attack = state.data.attack.swap_bytes();
                }
                state.data.field_174 = 0.1;
                state.data.field_178 = 0.5;
                fixup_weapon_data(&mut state.data, file.version(), true, true);
                events.push("load_data_block".into());
            }
            0x4d41_4e4e => {
                let buf = file.read_bytes(0);
                events.push(format!("set_sound_path:{}", buf.len()));
            }
            0x4f43_494d => events.push("load_small_icon".into()),
            0x4e4f_4349 => events.push("load_icon".into()),
            0x5432_4f4d => events.push("load_model_texture:18c".into()),
            0x5433_4f4d => events.push("load_model_texture:1a4".into()),
            0x5434_4f4d => events.push("load_model_texture:1bc".into()),
            0x5344_4f4d => events.push("load_model_textures".into()),
            0x4444_4f4d | 0x4453_4f4d | 0x4c44_4f4d | 0x5444_4f4d => {
                events.push("load_model_at_0x3c".into())
            }
            0x5444_5243 => {
                let raw = file.read_bytes(0x10);
                state.critical[..raw.len().min(16)].copy_from_slice(&raw[..raw.len().min(16)]);
                events.push("load_critical".into());
            }
            0x4454_5344 | 0x5453_4544 => events.push("load_destructible".into()),
            _ => {}
        }
        if !file.advance() {
            break;
        }
        tag = file.next_tag();
    }
    if state.data.shots == 0 {
        state.data.shots = 1;
    }
    if state.data.kind >= 13 {
        events.push("warn_invalid_type".into());
        state.data.kind = 0;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        ty: u32,
        tags: Vec<u32>,
        ti: usize,
        form: u32,
    }
    impl WeaponFile for Fake {
        fn record_type(&mut self) -> u32 { self.ty }
        fn next_tag(&mut self) -> u32 {
            let r = self.tags.get(self.ti).copied().unwrap_or(0);
            self.ti += 1;
            r
        }
        fn chunk_len(&self) -> u32 { 0 }
        fn version(&self) -> u32 { 20 }
        fn swapped(&self) -> bool { false }
        fn read_form(&mut self) -> u32 { self.form }
        fn read_short(&mut self) -> u16 { 7 }
        fn read_bytes(&mut self, _l: u32) -> Vec<u8> { vec![1, 2, 3] }
        fn read_data(&mut self) -> [u8; 0x88] { [0; 0x88] }
        fn advance(&mut self) -> bool { true }
    }

    #[test]
    fn type_gate_and_form_fields() {
        let mut st = WeaponState::default();
        let mut ev = Vec::new();
        assert!(!load_weapon(&mut Fake { ty: 1, tags: vec![], ti: 0, form: 9 }, &mut st, &mut ev));
        assert!(load_weapon(&mut Fake { ty: 0x28, tags: vec![0x304d_414e, 0x4d41_4e56], ti: 0, form: 9 }, &mut st, &mut ev));
        assert_eq!(st.form_fields, vec![(0x304d_414e, 9)]);
        assert_eq!(st.enum_field_208, 1); // 9 > 3 なので 1
        assert_eq!(st.data.shots, 1);
    }

    #[test]
    fn data_fixup_rules() {
        let mut d = WeaponData { attack: 0x50, field_168: 0, animation: 0x10, field_15c: 1, field_16c: 5, ..Default::default() };
        fixup_weapon_data(&mut d, 10, false, false);
        // 0x50 + 0x12 = 0x62 は 0x56 以上なのでさらに +6。
        assert_eq!(d.attack, 0x50 + 0x12 + 6);
        assert_eq!(d.field_168, 1);
        assert_eq!(d.animation, 0xff);
        assert_eq!(d.field_15c, 45);
        assert_eq!(d.field_16c, -1);
    }
}
