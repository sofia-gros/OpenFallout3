//! # IMGS / IMAD レコード (イメージスペース) — Phase 10c
//!
//! 実データ (Fallout3.esm + 全 DLC、計 IMGS 74 件 / IMAD 183 件) のダンプから
//! 構造を復元した。参照: ~/workspace/openfallout3 の Phase 10c ダンプ調査。
//!
//! ## IMGS (Image Space)
//! サブレコードは EDID + DNAM のみ。DNAM は原典のパラメータブロック
//! `ImageSpaceModifierParameterData` の先頭から並ぶ f32 列で、実データでは
//! 33 / 37 / 38 ワードのいずれか。ブロックのレイアウトは f3_decomp
//! `src/bsshader/imagespacemanager_types_ImageSpaceManager.h` で確定:
//! first[15] (+0x00) / second[3] (+0x3C) / third[3] (+0x48) /
//! fourth[4] (+0x54) / colour[12] (+0x64) の計 37 f32。
//! 実データでも集合境界の指紋が一致する: 第 15〜17 要素 (second) は
//! (0.03, 0.7〜0.8, 0.2)、第 18〜20 要素 (third) は全件 (0.5, 0.5, 0.02)、
//! 第 21〜24 要素 (fourth) はほぼ全件 (53/255, 127/255, 198/255, 2.5) で、
//! 原典のコンパイル済み既定値 (同 `imagespacemanager.cpp` の
//! DAT_011ff940 への書き込み: second 0.03/0.7/0.2、third 0.5/0.5/0.02、
//! fourth 0.21/0.5/0.78/2.5) と構造が一致する。
//! 第 33 要素以降は f32 として読めない小さな整数のビット列 (GECK の
//! 未初期化残滓) であり、パラメータではないため u32 テールとして
//! そのまま保持する (colour[8..11] = フェード色は基礎 IMGS には
//! 対応する f32 が無く、原典でもフェードは修飾側のみが持つ)。
//!
//! ### 同定済み: ティント (第 29〜32 要素 = colour[4..7])
//! 原典マネージャは colour[4..6] を colour[7] で事前乗算したものを
//! ティント色、colour[7] をティント量として読み書きする
//! (`imagespacemanager.cpp` の BeginParamModifiers / Finalize)。
//! 実データでも第 29〜31 要素は [0, 1] の RGB 的値域、第 32 要素は
//! [0, 0.8] で、DefaultImageSpaceInterior は (1, 1, 1, 0) である。
//! よって名前付きアクセサのうち同定済みなのは `tint()` のみである。
//!
//! ### 未同定: first 集合 (第 0〜14 要素) の個別名
//! 従来は「GECK の Image Space ダイアログ順」という仮説で
//! eye adapt / bloom / white / saturation 等の名前付きアクセサを提供して
//! いたが、一次資料による裏付けは存在しない (原典マネージャは first
//! 集合を不透明な配列として扱い、意味付けは外部 HLSL
//! `imagespace\2x\...` 側にあって参照できない)。2026-12-14 の推測実装
//! 監査 (A1) で未同定と確定した。処置 (未同定アクセサと索引定数の撤去、
//! IAD スロットと同じ「同定されるまで評価へ混ぜない」方針への移行) は
//! 計画順の決定により Step 18 で行う。それまで現行のアクセサは残るが、
//! その名称は同定済みではない。値そのものは `fields` / `get()` で生の
//! まま参照できる。
//! 仮説として提示されていた順序 (記録として残す。同定根拠ではない):
//! 0=Eye Adapt Speed, 1=Eye Adapt Strength, 2=Bloom Blur Radius,
//! 3=Bloom Threshold, 4=Bloom Scale, 5=Bloom Threshold (Receive),
//! 6=White, 7=Sunlight Scale, 8=Sky Scale, 11=Saturation,
//! 12=Brightness, 13=Contrast。
//!
//! ## IMAD (Image Space Modifier)
//! DNAM = u32 フラグ (bit0 = アニメーション可) + f32 持続時間 + u32 配列
//! (プロパティ順のキー数。末尾領域の正確な対応付けは未同定 = 名前付きシーム
//! として生のまま保持する)。
//! プロパティブロックはキーの列: スカラーは 8 バイトキー {time, value}、
//! 色系 (TNAM / NAM3) は 20 バイトキー {time, r, g, b, amount}。
//! 同定済み: BNAM = ぼかし半径、TNAM = ティント、NAM3 = フェード。
//! 21 個の IAD スロット (\x00IAD..=0x14IAD と @IAD..=TIAD のペア) は
//! IMGS の DNAM フィールドと同順に対応する強い仮説がある (実データで
//! 値域が一致) が、未確定のためスロット番号のまま保持する。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, FourCC, SUB_BNAM, SUB_DNAM, SUB_EDID, SUB_NAM1, SUB_NAM2, SUB_NAM3, SUB_NAM4,
    SUB_RNAM, SUB_SNAM, SUB_TNAM, SUB_UNAM, SUB_VNAM, SUB_WNAM, SUB_XNAM, SUB_YNAM,
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::collections::BTreeMap;
use std::io::{self, Cursor};

/// IMGS DNAM の f32 フィールド数。
pub const IMGS_FIELD_COUNT: usize = 33;

// IMGS DNAM フィールド索引 (GECK ダイアログ順の仮説)。
pub const IMGS_EYE_ADAPT_SPEED: usize = 0;
pub const IMGS_EYE_ADAPT_STRENGTH: usize = 1;
pub const IMGS_BLOOM_BLUR_RADIUS: usize = 2;
pub const IMGS_BLOOM_THRESHOLD: usize = 3;
pub const IMGS_BLOOM_SCALE: usize = 4;
pub const IMGS_BLOOM_THRESHOLD_RECEIVE: usize = 5;
pub const IMGS_WHITE: usize = 6;
pub const IMGS_SUNLIGHT_SCALE: usize = 7;
pub const IMGS_SKY_SCALE: usize = 8;
// 原典 ImageSpaceManager (`src/bsshader/imagespacemanager.cpp:978-989`) で確定:
// colour[0..3] (DNAM[25..28]) = Saturation (1.0), ContrastPivot (0.5), Contrast (1.0), Brightness (1.0)
// colour[4..7] (DNAM[29..32]) = Tint R, G, B, Amount
pub const IMGS_SATURATION: usize = 25;
pub const IMGS_CONTRAST_PIVOT: usize = 26;
pub const IMGS_CONTRAST: usize = 27;
pub const IMGS_BRIGHTNESS: usize = 28;
pub const IMGS_TINT_R: usize = 29;
pub const IMGS_TINT_G: usize = 30;
pub const IMGS_TINT_B: usize = 31;
pub const IMGS_TINT_AMOUNT: usize = 32;

/// イメージスペース定義レコード (`IMGS`)。
#[derive(Clone, Debug, PartialEq)]
pub struct ImgsRecord {
    pub form_id: FormId,
    pub edid: String,
    /// DNAM の 33 f32 パラメータ (不足分は 0 埋め)
    pub fields: [f32; IMGS_FIELD_COUNT],
    /// 33 フィールドの後に続く u32 テール (実データでは 0 / 4 / 5 ワード)
    pub dnam_tail: Vec<u32>,
}

impl ImgsRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut fields = [0.0f32; IMGS_FIELD_COUNT];
        let mut dnam_tail = Vec::new();
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_DNAM => {
                    let words = sub.data.len() / 4;
                    let mut cursor = Cursor::new(&sub.data);
                    let mut raw = Vec::with_capacity(words);
                    for _ in 0..words {
                        raw.push(cursor.read_u32::<LittleEndian>()?);
                    }
                    // 実データ実測 (Fallout3.esm):
                    // - 37/38 ワード版 (DefaultImageSpaceInterior 等): first[15] (0..14),
                    //   second[3] (15..17), third[3] (18..20), fourth[4] (21..24), colour[0..7] (25..32)
                    // - 33 ワード版 (VaultImageSpace01 等): first[14] (0..13) の直後に
                    //   second[3] (14..16), third[3] (17..19), fourth[4] (20..23), colour[0..7] (24..31)
                    // が並ぶため、first[14] = 1.0 を補って 15..32 へ正規化配置する。
                    if words == 33 {
                        for i in 0..14 {
                            fields[i] = f32::from_bits(raw[i]);
                        }
                        fields[14] = 1.0;
                        for i in 14..32 {
                            fields[i + 1] = f32::from_bits(raw[i]);
                        }
                        dnam_tail.push(raw[32]);
                    } else {
                        for (i, &w) in raw.iter().enumerate() {
                            if i < IMGS_FIELD_COUNT {
                                fields[i] = f32::from_bits(w);
                            } else {
                                dnam_tail.push(w);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(ImgsRecord {
            form_id: header.form_id,
            edid,
            fields,
            dnam_tail,
        })
    }

    pub fn get(&self, index: usize) -> f32 {
        self.fields[index]
    }

    pub fn eye_adapt_speed(&self) -> f32 {
        self.get(IMGS_EYE_ADAPT_SPEED)
    }
    pub fn eye_adapt_strength(&self) -> f32 {
        self.get(IMGS_EYE_ADAPT_STRENGTH)
    }
    pub fn bloom_blur_radius(&self) -> f32 {
        self.get(IMGS_BLOOM_BLUR_RADIUS)
    }
    pub fn bloom_threshold(&self) -> f32 {
        self.get(IMGS_BLOOM_THRESHOLD)
    }
    pub fn bloom_scale(&self) -> f32 {
        self.get(IMGS_BLOOM_SCALE)
    }
    pub fn white(&self) -> f32 {
        self.get(IMGS_WHITE)
    }
    pub fn saturation(&self) -> f32 {
        self.get(IMGS_SATURATION)
    }
    pub fn contrast_pivot(&self) -> f32 {
        let v = self.get(IMGS_CONTRAST_PIVOT);
        if v > 0.0 { v } else { 0.5 }
    }
    pub fn brightness(&self) -> f32 {
        self.get(IMGS_BRIGHTNESS)
    }
    pub fn contrast(&self) -> f32 {
        self.get(IMGS_CONTRAST)
    }
    /// (r, g, b, amount)
    pub fn tint(&self) -> (f32, f32, f32, f32) {
        (
            self.get(IMGS_TINT_R),
            self.get(IMGS_TINT_G),
            self.get(IMGS_TINT_B),
            self.get(IMGS_TINT_AMOUNT),
        )
    }
}

/// IMAD のスカラーキーフレーム (8 バイト)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImadScalarKey {
    /// 0.0..=1.0 に正規化された時刻 (持続時間に対する割合)
    pub time: f32,
    pub value: f32,
}

/// IMAD の色キーフレーム (20 バイト)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImadColorKey {
    pub time: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub amount: f32,
}

fn parse_scalar_keys(data: &[u8]) -> Vec<ImadScalarKey> {
    let mut out = Vec::with_capacity(data.len() / 8);
    let mut cursor = Cursor::new(data);
    while cursor.position() + 8 <= data.len() as u64 {
        let time = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
        let value = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
        out.push(ImadScalarKey { time, value });
    }
    out
}

fn parse_color_keys(data: &[u8]) -> Vec<ImadColorKey> {
    let mut out = Vec::with_capacity(data.len() / 20);
    let mut cursor = Cursor::new(data);
    while cursor.position() + 20 <= data.len() as u64 {
        let time = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
        let r = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
        let g = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
        let b = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
        let amount = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
        out.push(ImadColorKey {
            time,
            r,
            g,
            b,
            amount,
        });
    }
    out
}

/// イメージスペース修飾レコード (`IMAD`)。
#[derive(Clone, Debug, PartialEq)]
pub struct ImadRecord {
    pub form_id: FormId,
    pub edid: String,
    /// DNAM フラグ bit0: 時間でアニメーションする
    pub animatable: bool,
    /// DNAM フラグ全体 (未同定ビット保持用)
    pub dnam_flags: u32,
    /// 効果の持続時間 (秒)
    pub duration: f32,
    /// DNAM の flags+duration 以降の u32 配列 (プロパティ順キー数。
    /// 末尾領域の正確な意味は未同定 = 名前付きシーム)
    pub dnam_counts: Vec<u32>,
    /// BNAM: ぼかし半径キー列 (同定済み)
    pub blur_radius: Vec<ImadScalarKey>,
    /// TNAM: ティントキー列 (同定済み)
    pub tint: Vec<ImadColorKey>,
    /// NAM3: フェードキー列 (同定済み)
    pub fade: Vec<ImadColorKey>,
    /// その他の名前付きスカラープロパティ (VNAM / RNAM / SNAM / UNAM /
    /// NAM1 / NAM2 / WNAM / XNAM / YNAM / NAM4)。意味は未同定 = シーム。
    pub scalar_props: BTreeMap<String, Vec<ImadScalarKey>>,
    /// IAD スロット 0..=20 のキー列 (IMGS フィールドとの対応は仮説 = シーム)
    pub iad_slots: Vec<Vec<ImadScalarKey>>,
}

impl ImadRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut dnam_flags = 0u32;
        let mut duration = 0.0f32;
        let mut dnam_counts = Vec::new();
        let mut blur_radius = Vec::new();
        let mut tint = Vec::new();
        let mut fade = Vec::new();
        let mut scalar_props: BTreeMap<String, Vec<ImadScalarKey>> = BTreeMap::new();
        let mut iad_slots: Vec<Vec<ImadScalarKey>> = vec![Vec::new(); 21];

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_DNAM => {
                    let mut cursor = Cursor::new(&sub.data);
                    if sub.data.len() >= 8 {
                        dnam_flags = cursor.read_u32::<LittleEndian>()?;
                        duration = cursor.read_f32::<LittleEndian>()?;
                        while cursor.position() + 4 <= sub.data.len() as u64 {
                            dnam_counts.push(cursor.read_u32::<LittleEndian>()?);
                        }
                    }
                }
                SUB_BNAM => blur_radius = parse_scalar_keys(&sub.data),
                SUB_TNAM => tint = parse_color_keys(&sub.data),
                SUB_NAM3 => fade = parse_color_keys(&sub.data),
                SUB_VNAM | SUB_RNAM | SUB_SNAM | SUB_UNAM | SUB_NAM1 | SUB_NAM2 | SUB_WNAM
                | SUB_XNAM | SUB_YNAM | SUB_NAM4 => {
                    scalar_props.insert(
                        sub.type_id.as_str().to_string(),
                        parse_scalar_keys(&sub.data),
                    );
                }
                other => {
                    // IAD スロット: [\x00..=\x14, 'I', 'A', 'D'] と
                    // [0x40..=0x54, 'I', 'A', 'D'] のペアで現れる。
                    let b = other.0;
                    if b[1] == b'I' && b[2] == b'A' && b[3] == b'D' {
                        let slot = if b[0] <= 0x14 {
                            Some(b[0] as usize)
                        } else if (0x40..=0x54).contains(&b[0]) {
                            Some((b[0] - 0x40) as usize)
                        } else {
                            None
                        };
                        if let Some(slot) = slot {
                            let keys = parse_scalar_keys(&sub.data);
                            if !keys.is_empty() {
                                iad_slots[slot] = keys;
                            }
                        }
                    }
                }
            }
        }
        Ok(ImadRecord {
            form_id: header.form_id,
            edid,
            animatable: dnam_flags & 1 != 0,
            dnam_flags,
            duration,
            dnam_counts,
            blur_radius,
            tint,
            fade,
            scalar_props,
            iad_slots,
        })
    }
}

/// FourCC ヘルパ (コンパイル時チェック用に公開)。
pub fn iad_slot_fourccs(slot: u8) -> (FourCC, FourCC) {
    (
        FourCC([slot, b'I', b'A', b'D']),
        FourCC([0x40 + slot, b'I', b'A', b'D']),
    )
}

fn sample_scalar_keys(keys: &[ImadScalarKey], u: f32) -> Option<f32> {
    if keys.is_empty() {
        return None;
    }
    if u <= keys[0].time {
        return Some(keys[0].value);
    }
    for w in keys.windows(2) {
        if u <= w[1].time {
            let (t0, v0) = (w[0].time, w[0].value);
            let (t1, v1) = (w[1].time, w[1].value);
            if t1 <= t0 {
                return Some(v1);
            }
            return Some(v0 + (v1 - v0) * (u - t0) / (t1 - t0));
        }
    }
    keys.last().map(|k| k.value)
}

fn sample_color_keys(keys: &[ImadColorKey], u: f32) -> Option<[f32; 4]> {
    if keys.is_empty() {
        return None;
    }
    let at = |k: &ImadColorKey| [k.r, k.g, k.b, k.amount];
    if u <= keys[0].time {
        return Some(at(&keys[0]));
    }
    for w in keys.windows(2) {
        if u <= w[1].time {
            let (t0, t1) = (w[0].time, w[1].time);
            if t1 <= t0 {
                return Some(at(&w[1]));
            }
            let f = (u - t0) / (t1 - t0);
            let a = at(&w[0]);
            let b = at(&w[1]);
            return Some([
                a[0] + (b[0] - a[0]) * f,
                a[1] + (b[1] - a[1]) * f,
                a[2] + (b[2] - a[2]) * f,
                a[3] + (b[3] - a[3]) * f,
            ]);
        }
    }
    keys.last().map(at)
}

impl ImadRecord {
    /// BNAM ブラー半径を正規化時刻 u でサンプルする。
    pub fn sample_blur(&self, u: f32) -> Option<f32> {
        sample_scalar_keys(&self.blur_radius, u)
    }
    /// TNAM ティントを正規化時刻 u でサンプルする。
    pub fn sample_tint(&self, u: f32) -> Option<[f32; 4]> {
        sample_color_keys(&self.tint, u)
    }
    /// NAM3 フェードを正規化時刻 u でサンプルする。
    pub fn sample_fade(&self, u: f32) -> Option<[f32; 4]> {
        sample_color_keys(&self.fade, u)
    }
    /// RNAM ラジアルブラー強度を正規化時刻 u でサンプルする (07節 U2/U3 是正)。
    pub fn sample_radial_blur(&self, u: f32) -> Option<f32> {
        self.scalar_props
            .get("RNAM")
            .and_then(|keys| sample_scalar_keys(keys, u))
    }
    /// IAD スロットを正規化時刻 u でサンプルする。
    pub fn sample_iad(&self, slot: usize, u: f32) -> Option<f32> {
        self.iad_slots
            .get(slot)
            .and_then(|keys| sample_scalar_keys(keys, u))
    }
}
