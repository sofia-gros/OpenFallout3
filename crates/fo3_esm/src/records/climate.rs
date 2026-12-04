//! # CLMT (気候) レコードパーサー (Phase 10b)
//!
//! レイアウトは実データ全数ダンプ (6 ESM, CLMT 29 件) で確認した。
//! 実測根拠の要約:
//! - `WLST` は 28 件全てが 12 バイト (= 1 エントリ)。chance は 100 が
//!   27 件、99 が 1 件。GLOB 参照は全件 0。WLST を持たない CLMT が 1 件。
//! - `TNAM` の時刻 4 フィールドは全 29 件で 144 未満かつ
//!   begin < end の順序を満たす → 10 分単位 (値 / 6 = 時) と整合する。
//!   volatility は全件 0。月相周期は 131 が大半 (63 / 3 も各 1 件)。

use crate::header::RecordHeader;
use crate::records::weather::TimeOfDay;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, SUB_EDID, SUB_FNAM, SUB_GNAM, SUB_MODL, SUB_TNAM, SUB_WLST,
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor};

/// CLMT の天候エントリ (`WLST` の 12 バイト要素)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherChance {
    /// 天候レコード (WTHR) の FormID
    pub weather: FormId,
    /// 選択確率 (パーセント相当。実データでは 99〜100)
    pub chance: i32,
    /// 確率を上書きするグローバル変数 (GLOB) の FormID。0 = なし。
    /// 非 0 の場合、実行時はその GLOB の現在値が chance の代わりに使われる
    /// (実データでは全件 0)。
    pub global: FormId,
}

/// 気候レコード (`CLMT`)。
#[derive(Clone, Debug, PartialEq)]
pub struct ClmtRecord {
    /// 一意の FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// 天候リスト (`WLST`)
    pub weather_list: Vec<WeatherChance>,
    /// 太陽テクスチャパス (`FNAM`)
    pub sun_texture: String,
    /// 太陽グレアテクスチャパス (`GNAM`)
    pub sun_glare_texture: String,
    /// モデルパス (`MODL`。実データでは星空 NIF)
    pub model: String,
    /// 夜明け開始 (TNAM、10 分単位)
    pub sunrise_begin: u8,
    /// 夜明け終了 (TNAM、10 分単位)
    pub sunrise_end: u8,
    /// 日没開始 (TNAM、10 分単位)
    pub sunset_begin: u8,
    /// 日没終了 (TNAM、10 分単位)
    pub sunset_end: u8,
    /// 変動性 (TNAM、実データでは全件 0)
    pub volatility: u8,
    /// 月相周期 (TNAM 生値。単位は未確定のため変換しない)
    pub moon_phase_length: u8,
}

impl ClmtRecord {
    /// 夜明け開始時刻 (時)。TNAM は 10 分単位のため / 6.0。
    pub fn sunrise_begin_hours(&self) -> f32 {
        self.sunrise_begin as f32 / 6.0
    }

    /// 夜明け終了時刻 (時)。
    pub fn sunrise_end_hours(&self) -> f32 {
        self.sunrise_end as f32 / 6.0
    }

    /// 日没開始時刻 (時)。
    pub fn sunset_begin_hours(&self) -> f32 {
        self.sunset_begin as f32 / 6.0
    }

    /// 日没終了時刻 (時)。
    pub fn sunset_end_hours(&self) -> f32 {
        self.sunset_end as f32 / 6.0
    }

    /// ゲーム内時刻 (時, 0..24) が属する時刻帯を返す。
    /// 区間は [夜明け開始, 夜明け終了) = Sunrise、[夜明け終了, 日没開始) =
    /// Day、[日没開始, 日没終了) = Sunset、それ以外 = Night。
    pub fn phase_at(&self, hour: f32) -> TimeOfDay {
        let h = hour.rem_euclid(24.0);
        if h >= self.sunrise_begin_hours() && h < self.sunrise_end_hours() {
            TimeOfDay::Sunrise
        } else if h >= self.sunrise_end_hours() && h < self.sunset_begin_hours() {
            TimeOfDay::Day
        } else if h >= self.sunset_begin_hours() && h < self.sunset_end_hours() {
            TimeOfDay::Sunset
        } else {
            TimeOfDay::Night
        }
    }

    /// WLST の chance 合計。
    pub fn total_chance(&self) -> i32 {
        self.weather_list.iter().map(|e| e.chance).sum()
    }

    /// 天候の選択分布: (WTHR FormID, 確率) の列。確率は chance / 100。
    /// 合計が 1 未満の場合、残りは「天候を変更しない」確率に相当する。
    pub fn weather_distribution(&self) -> Vec<(FormId, f64)> {
        self.weather_list
            .iter()
            .map(|e| (e.weather, e.chance as f64 / 100.0))
            .collect()
    }

    /// 一様乱数 roll (0..1) から天候を選ぶ。累積 chance / 100 を超えた
    /// 場合は None (= 天候を変更しない)。
    pub fn pick_weather(&self, roll: f64) -> Option<FormId> {
        let mut acc = 0.0f64;
        for e in &self.weather_list {
            acc += e.chance as f64 / 100.0;
            if roll < acc {
                return Some(e.weather);
            }
        }
        None
    }

    /// サブレコード列から ClmtRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut weather_list = Vec::new();
        let mut sun_texture = String::new();
        let mut sun_glare_texture = String::new();
        let mut model = String::new();
        let (mut sunrise_begin, mut sunrise_end, mut sunset_begin, mut sunset_end) =
            (0u8, 0u8, 0u8, 0u8);
        let mut volatility = 0u8;
        let mut moon_phase_length = 0u8;

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_WLST => {
                    if sub.data.len() % 12 != 0 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "CLMT WLST must be a multiple of 12",
                        ));
                    }
                    let mut c = Cursor::new(&sub.data);
                    for _ in 0..sub.data.len() / 12 {
                        weather_list.push(WeatherChance {
                            weather: FormId(c.read_u32::<LittleEndian>()?),
                            chance: c.read_i32::<LittleEndian>()?,
                            global: FormId(c.read_u32::<LittleEndian>()?),
                        });
                    }
                }
                SUB_FNAM => sun_texture = sub.as_string(),
                SUB_GNAM => sun_glare_texture = sub.as_string(),
                SUB_MODL => model = sub.as_string(),
                SUB_TNAM => {
                    if sub.data.len() < 6 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "CLMT TNAM too small",
                        ));
                    }
                    sunrise_begin = sub.data[0];
                    sunrise_end = sub.data[1];
                    sunset_begin = sub.data[2];
                    sunset_end = sub.data[3];
                    volatility = sub.data[4];
                    moon_phase_length = sub.data[5];
                }
                _ => {}
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            weather_list,
            sun_texture,
            sun_glare_texture,
            model,
            sunrise_begin,
            sunrise_end,
            sunset_begin,
            sunset_end,
            volatility,
            moon_phase_length,
        })
    }
}
