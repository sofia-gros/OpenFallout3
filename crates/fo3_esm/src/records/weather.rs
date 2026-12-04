//! # WTHR (天候) レコードパーサー (Phase 10b)
//!
//! レイアウトは実データ全数ダンプ (6 ESM, WTHR 45 件) で
//! サイズ均一性を確認し、TES5Edit 由来の fopdoc 定義と突き合わせて確定した。
//! 実測根拠の要約:
//! - WTHR の `\x00IAD`〜`\x03IAD` は時刻帯ごとの IMAD 参照。解決先が
//!   `...SunriseISFX` / `...DayISFX` / `...SunsetISFX` / `...NightISFX` と
//!   命名されていることから、添字 0..3 = 夜明け/日中/日没/夜間 が実証された。
//! - WTHR `DATA` は全 45 件 15 バイト、`NAM0` は 160 バイト
//!   (= 10 カテゴリ × 4 時刻帯 × RGBA)、`PNAM` は 64 バイト
//!   (= 4 雲レイヤー × 4 時刻帯 × RGBA) で均一。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, SUB_ANAM, SUB_BNAM, SUB_CNAM, SUB_DATA, SUB_DNAM, SUB_EDID, SUB_FNAM, SUB_IAD0,
    SUB_IAD1, SUB_IAD2, SUB_IAD3, SUB_INAM, SUB_LNAM, SUB_NAM0, SUB_ONAM, SUB_PNAM, SUB_SNAM,
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor};

/// 時刻帯。WTHR の色テーブル (NAM0 / PNAM) とイメージスペース参照
/// (`\x00IAD`〜`\x03IAD`) の列順そのもの。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeOfDay {
    /// 夜明け (添字 0)
    Sunrise = 0,
    /// 日中 (添字 1)
    Day = 1,
    /// 日没 (添字 2)
    Sunset = 2,
    /// 夜間 (添字 3)
    Night = 3,
}

impl TimeOfDay {
    /// 添字 (0..=3) から時刻帯を引く。
    pub fn from_index(index: usize) -> Option<Self> {
        Some(match index {
            0 => TimeOfDay::Sunrise,
            1 => TimeOfDay::Day,
            2 => TimeOfDay::Sunset,
            3 => TimeOfDay::Night,
            _ => return None,
        })
    }

    /// 全時刻帯 (格納順)。
    pub const ALL: [TimeOfDay; 4] = [
        TimeOfDay::Sunrise,
        TimeOfDay::Day,
        TimeOfDay::Sunset,
        TimeOfDay::Night,
    ];
}

/// NAM0 色カテゴリ数 (カテゴリ順は格納順)。
pub const COLOR_CATEGORY_COUNT: usize = 10;
/// NAM0 カテゴリ: 空 (上部)。
pub const COLOR_SKY_UPPER: usize = 0;
/// NAM0 カテゴリ: フォグ。
pub const COLOR_FOG: usize = 1;
/// NAM0 カテゴリ: 環境光。
pub const COLOR_AMBIENT: usize = 3;
/// NAM0 カテゴリ: 太陽光。
pub const COLOR_SUNLIGHT: usize = 4;
/// NAM0 カテゴリ: 太陽。
pub const COLOR_SUN: usize = 5;
/// NAM0 カテゴリ: 星。
pub const COLOR_STARS: usize = 6;
/// NAM0 カテゴリ: 空 (下部)。
pub const COLOR_SKY_LOWER: usize = 7;
/// NAM0 カテゴリ: 地平線。
pub const COLOR_HORIZON: usize = 8;

/// WTHR 分類フラグ: 晴れ。
pub const WEATHER_CLASS_PLEASANT: u8 = 0x01;
/// WTHR 分類フラグ: 曇り。
pub const WEATHER_CLASS_CLOUDY: u8 = 0x02;
/// WTHR 分類フラグ: 雨。
pub const WEATHER_CLASS_RAINY: u8 = 0x04;
/// WTHR 分類フラグ: 雪。
pub const WEATHER_CLASS_SNOWY: u8 = 0x08;

/// WTHR サウンド種別: 標準。
pub const WEATHER_SOUND_DEFAULT: u32 = 0;
/// WTHR サウンド種別: 降水。
pub const WEATHER_SOUND_PRECIPITATION: u32 = 1;
/// WTHR サウンド種別: 風。
pub const WEATHER_SOUND_WIND: u32 = 2;
/// WTHR サウンド種別: 雷。
pub const WEATHER_SOUND_THUNDER: u32 = 3;

/// WTHR のサウンドエントリ (`SNAM`: SOUN 参照 + 種別)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherSound {
    /// サウンドレコード (SOUN) の FormID
    pub sound: FormId,
    /// 種別 (WEATHER_SOUND_* のいずれか)
    pub kind: u32,
}

/// WTHR のフォグパラメータ (`FNAM`: 昼夜 2 組)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherFog {
    /// 日中フォグ近距離
    pub day_near: f32,
    /// 日中フォグ遠距離
    pub day_far: f32,
    /// 夜間フォグ近距離
    pub night_near: f32,
    /// 夜間フォグ遠距離
    pub night_far: f32,
    /// 日中フォグ濃度指数
    pub day_power: f32,
    /// 夜間フォグ濃度指数
    pub night_power: f32,
}

impl WeatherFog {
    /// 昼係数 (0 = 夜、1 = 昼) で線形補間した (near, far, power) を返す。
    pub fn at(&self, day_factor: f32) -> (f32, f32, f32) {
        let t = day_factor.clamp(0.0, 1.0);
        let lerp = |night: f32, day: f32| night + (day - night) * t;
        (
            lerp(self.night_near, self.day_near),
            lerp(self.night_far, self.day_far),
            lerp(self.night_power, self.day_power),
        )
    }
}

/// WTHR のスカラーパラメータ (`DATA`: 15 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherParams {
    /// 風速
    pub wind_speed: u8,
    /// 雲速度 (下層)
    pub cloud_speed_lower: u8,
    /// 雲速度 (上層)
    pub cloud_speed_upper: u8,
    /// 天候遷移デルタ
    pub trans_delta: u8,
    /// 太陽グレア
    pub sun_glare: u8,
    /// 太陽ダメージ
    pub sun_damage: u8,
    /// 降水開始フェードイン
    pub precip_begin_fade_in: u8,
    /// 降水終了フェードアウト
    pub precip_end_fade_out: u8,
    /// 雷開始フェードイン
    pub thunder_begin_fade_in: u8,
    /// 雷終了フェードアウト
    pub thunder_end_fade_out: u8,
    /// 雷頻度
    pub thunder_frequency: u8,
    /// 分類フラグ (WEATHER_CLASS_*)
    pub classification: u8,
    /// 稲妻色 (RGB)
    pub lightning_color: [u8; 3],
}

/// 天候レコード (`WTHR`)。
#[derive(Clone, Debug, PartialEq)]
pub struct WthrRecord {
    /// 一意の FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// 時刻帯ごとのイメージスペース (IMGS) 参照 (`\x00IAD`〜`\x03IAD`)
    pub image_spaces: [Option<FormId>; 4],
    /// 雲レイヤー 0..3 のテクスチャパス (`DNAM`/`CNAM`/`ANAM`/`BNAM`)
    pub cloud_textures: [String; 4],
    /// 用途不明の 4 バイト (`LNAM`、実データでは全件 4)
    pub lnam_unknown: u32,
    /// 雲レイヤー速度の生値 (`ONAM`、レイヤーごと)
    pub cloud_speeds_raw: [u8; 4],
    /// 雲レイヤー色 (`PNAM`: [レイヤー][時刻帯] の RGBA)
    pub cloud_colors: [[[u8; 4]; 4]; 4],
    /// カテゴリ色 (`NAM0`: [カテゴリ][時刻帯] の RGBA)
    pub colors: [[[u8; 4]; 4]; COLOR_CATEGORY_COUNT],
    /// フォグパラメータ (`FNAM`)
    pub fog: WeatherFog,
    /// 未使用サブレコード (`INAM` 304 バイト) の生バイト列 (保存のみ)
    pub inam_raw: Vec<u8>,
    /// スカラーパラメータ (`DATA`)
    pub params: WeatherParams,
    /// サウンドエントリ (`SNAM`、反復可)
    pub sounds: Vec<WeatherSound>,
}

impl WthrRecord {
    /// カテゴリ × 時刻帯の色を返す (カテゴリは COLOR_* 添字)。
    pub fn color(&self, category: usize, tod: TimeOfDay) -> [u8; 4] {
        self.colors[category][tod as usize]
    }

    /// 雲レイヤー × 時刻帯の色を返す。
    pub fn cloud_color(&self, layer: usize, tod: TimeOfDay) -> [u8; 4] {
        self.cloud_colors[layer][tod as usize]
    }

    /// 雲レイヤーの速度 (生値 / 2550.0)。
    pub fn cloud_speed(&self, layer: usize) -> f32 {
        self.cloud_speeds_raw[layer] as f32 / 2550.0
    }

    /// 分類フラグ: 晴れを含むか。
    pub fn is_pleasant(&self) -> bool {
        self.params.classification & WEATHER_CLASS_PLEASANT != 0
    }

    /// 分類フラグ: 曇りを含むか。
    pub fn is_cloudy(&self) -> bool {
        self.params.classification & WEATHER_CLASS_CLOUDY != 0
    }

    /// 分類フラグ: 雨を含むか。
    pub fn is_rainy(&self) -> bool {
        self.params.classification & WEATHER_CLASS_RAINY != 0
    }

    /// 分類フラグ: 雪を含むか。
    pub fn is_snowy(&self) -> bool {
        self.params.classification & WEATHER_CLASS_SNOWY != 0
    }

    /// サブレコード列から WthrRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut image_spaces: [Option<FormId>; 4] = [None; 4];
        let mut cloud_textures: [String; 4] = Default::default();
        let mut lnam_unknown = 0u32;
        let mut cloud_speeds_raw = [0u8; 4];
        let mut cloud_colors = [[[0u8; 4]; 4]; 4];
        let mut colors = [[[0u8; 4]; 4]; COLOR_CATEGORY_COUNT];
        let mut fog = WeatherFog {
            day_near: 0.0,
            day_far: 0.0,
            night_near: 0.0,
            night_far: 0.0,
            day_power: 0.0,
            night_power: 0.0,
        };
        let mut inam_raw = Vec::new();
        let mut params = WeatherParams {
            wind_speed: 0,
            cloud_speed_lower: 0,
            cloud_speed_upper: 0,
            trans_delta: 0,
            sun_glare: 0,
            sun_damage: 0,
            precip_begin_fade_in: 0,
            precip_end_fade_out: 0,
            thunder_begin_fade_in: 0,
            thunder_end_fade_out: 0,
            thunder_frequency: 0,
            classification: 0,
            lightning_color: [0; 3],
        };
        let mut sounds = Vec::new();

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_IAD0 => image_spaces[0] = Some(sub.as_form_id()?),
                SUB_IAD1 => image_spaces[1] = Some(sub.as_form_id()?),
                SUB_IAD2 => image_spaces[2] = Some(sub.as_form_id()?),
                SUB_IAD3 => image_spaces[3] = Some(sub.as_form_id()?),
                SUB_DNAM => cloud_textures[0] = sub.as_string(),
                SUB_CNAM => cloud_textures[1] = sub.as_string(),
                SUB_ANAM => cloud_textures[2] = sub.as_string(),
                SUB_BNAM => cloud_textures[3] = sub.as_string(),
                SUB_LNAM => lnam_unknown = sub.as_u32()?,
                SUB_ONAM => {
                    if sub.data.len() < 4 {
                        return Err(invalid("WTHR ONAM too small"));
                    }
                    cloud_speeds_raw.copy_from_slice(&sub.data[..4]);
                }
                SUB_PNAM => {
                    if sub.data.len() != 64 {
                        return Err(invalid("WTHR PNAM must be 64 bytes"));
                    }
                    for layer in 0..4 {
                        for tod in 0..4 {
                            let off = layer * 16 + tod * 4;
                            cloud_colors[layer][tod]
                                .copy_from_slice(&sub.data[off..off + 4]);
                        }
                    }
                }
                SUB_NAM0 => {
                    if sub.data.len() != 160 {
                        return Err(invalid("WTHR NAM0 must be 160 bytes"));
                    }
                    for cat in 0..COLOR_CATEGORY_COUNT {
                        for tod in 0..4 {
                            let off = cat * 16 + tod * 4;
                            colors[cat][tod].copy_from_slice(&sub.data[off..off + 4]);
                        }
                    }
                }
                SUB_FNAM => {
                    if sub.data.len() != 24 {
                        return Err(invalid("WTHR FNAM must be 24 bytes"));
                    }
                    let mut c = Cursor::new(&sub.data);
                    fog = WeatherFog {
                        day_near: c.read_f32::<LittleEndian>()?,
                        day_far: c.read_f32::<LittleEndian>()?,
                        night_near: c.read_f32::<LittleEndian>()?,
                        night_far: c.read_f32::<LittleEndian>()?,
                        day_power: c.read_f32::<LittleEndian>()?,
                        night_power: c.read_f32::<LittleEndian>()?,
                    };
                }
                SUB_INAM => inam_raw = sub.data.clone(),
                SUB_DATA => {
                    if sub.data.len() != 15 {
                        return Err(invalid("WTHR DATA must be 15 bytes"));
                    }
                    let d = &sub.data;
                    params = WeatherParams {
                        wind_speed: d[0],
                        cloud_speed_lower: d[1],
                        cloud_speed_upper: d[2],
                        trans_delta: d[3],
                        sun_glare: d[4],
                        sun_damage: d[5],
                        precip_begin_fade_in: d[6],
                        precip_end_fade_out: d[7],
                        thunder_begin_fade_in: d[8],
                        thunder_end_fade_out: d[9],
                        thunder_frequency: d[10],
                        classification: d[11],
                        lightning_color: [d[12], d[13], d[14]],
                    };
                }
                SUB_SNAM => {
                    if sub.data.len() % 8 != 0 {
                        return Err(invalid("WTHR SNAM must be a multiple of 8"));
                    }
                    let mut c = Cursor::new(&sub.data);
                    for _ in 0..sub.data.len() / 8 {
                        sounds.push(WeatherSound {
                            sound: FormId(c.read_u32::<LittleEndian>()?),
                            kind: c.read_u32::<LittleEndian>()?,
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            image_spaces,
            cloud_textures,
            lnam_unknown,
            cloud_speeds_raw,
            cloud_colors,
            colors,
            fog,
            inam_raw,
            params,
            sounds,
        })
    }
}

fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

