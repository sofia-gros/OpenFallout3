//! # WATR (水タイプ) / PWAT (配置可能水面) レコードパーサー (Phase 10b)
//!
//! レイアウトは実データ全数ダンプ (6 ESM, WATR 62 件 / PWAT 65 件) で
//! 確認し、TES5Edit 由来の fopdoc 定義と突き合わせて確定した。
//! 実測根拠の要約:
//! - 視覚構造 (49 スロット × 4 バイト = 196 バイト) の格納先は 2 系統:
//!   `DNAM` に入るもの 50 件、`DATA` に入るもの 11 件 (186 バイト =
//!   46 スロット + 末尾 damage u16)。残り 1 件は `DNAM` 184 バイト
//!   (= 46 スロット)。46 スロット版は末尾のノイズ振幅スケール 3 値を
//!   持たない旧レイアウトで、スロット 14 (雨パラメータ) の位置が
//!   両レイアウトで一致することから前方 46 スロットは同一と確定した。
//! - `DATA` が 2 バイトのみの場合は damage u16 単体 (51 件)。
//! - `MNAM` は全件 1 バイト (0x00) = 空文字列 (マテリアル ID cstring)。
//! - `GNAM` (関連水) は全件ゼロ (エンジン未使用と fopdoc に明記)。
//! - PWAT `DNAM` は全 65 件 8 バイト = {フラグ u32, WATR FormID}。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, ObjectBounds, SUB_ANAM, SUB_DATA, SUB_DNAM, SUB_EDID, SUB_FNAM, SUB_FULL, SUB_GNAM,
    SUB_MNAM, SUB_MODL, SUB_NNAM, SUB_OBND, SUB_SNAM, SUB_XNAM,
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor};

/// WATR フラグ (`FNAM`): ダメージを与える。
pub const WATER_FLAG_CAUSES_DAMAGE: u8 = 0x01;
/// WATR フラグ (`FNAM`): 反射する。
pub const WATER_FLAG_REFLECTIVE: u8 = 0x02;

/// PWAT フラグ (`DNAM`): 反射する。
pub const PWAT_FLAG_REFLECTS: u32 = 0x0000_0001;
/// PWAT フラグ (`DNAM`): 屈折する。
pub const PWAT_FLAG_REFRACTS: u32 = 0x0000_0200;
/// PWAT フラグ (`DNAM`): 深度あり。
pub const PWAT_FLAG_DEPTH: u32 = 0x1000_0000;
/// PWAT フラグ (`DNAM`): 水中フォグなし。
pub const PWAT_FLAG_NO_UNDERWATER_FOG: u32 = 0x8000_0000;

/// WATR の視覚パラメータ構造 (DNAM 196 バイト / 旧版 184 バイト、
/// または DATA 186 バイト版の中身)。
///
/// 先頭 16 バイトは fopdoc では「unknown」とされるが、実データの値は
/// (3.0, 90.0, 0.2, 0.25) のように風速・風向・波高・波頻度の並びと
/// 整合するため `legacy_head` として f32 × 4 で保持する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterVisualData {
    /// 先頭 4 値 (風/波系とみられる旧フィールド)
    pub legacy_head: [f32; 4],
    /// 太陽光パワー
    pub sun_power: f32,
    /// 反射率
    pub reflectivity_amount: f32,
    /// フレネル量
    pub fresnel_amount: f32,
    /// 未使用 4 バイト (生保持)
    pub unused_after_fresnel: [u8; 4],
    /// 水上フォグ近距離
    pub above_water_fog_near: f32,
    /// 水上フォグ遠距離
    pub above_water_fog_far: f32,
    /// 浅い水の色 (RGBA)
    pub shallow_color: [u8; 4],
    /// 深い水の色 (RGBA)
    pub deep_color: [u8; 4],
    /// 反射色 (RGBA)
    pub reflection_color: [u8; 4],
    /// 未使用 4 バイト (生保持)
    pub unused_after_colors: [u8; 4],
    /// 雨シミュレータ: 力
    pub rain_force: f32,
    /// 雨シミュレータ: 速度
    pub rain_velocity: f32,
    /// 雨シミュレータ: 減衰距離
    pub rain_falloff: f32,
    /// 雨シミュレータ: 減衰係数
    pub rain_dampener: f32,
    /// 変位シミュレータ: 開始サイズ
    pub displacement_starting_size: f32,
    /// 変位シミュレータ: 力
    pub displacement_force: f32,
    /// 変位シミュレータ: 速度
    pub displacement_velocity: f32,
    /// 変位シミュレータ: 減衰距離
    pub displacement_falloff: f32,
    /// 変位シミュレータ: 減衰係数
    pub displacement_dampener: f32,
    /// 雨シミュレータ: 開始サイズ
    pub rain_starting_size: f32,
    /// ノイズ法線のスケール
    pub noise_scale: f32,
    /// ノイズレイヤー 1..3 の風向 (度)
    pub noise_wind_directions: [f32; 3],
    /// ノイズレイヤー 1..3 の風速
    pub noise_wind_speeds: [f32; 3],
    /// 法線の深度減衰開始
    pub depth_falloff_start: f32,
    /// 法線の深度減衰終了
    pub depth_falloff_end: f32,
    /// 水上フォグ量
    pub above_water_fog_amount: f32,
    /// 法線 UV スケール
    pub normals_uv_scale: f32,
    /// 水中フォグ量
    pub under_water_fog_amount: f32,
    /// 水中フォグ近距離
    pub under_water_fog_near: f32,
    /// 水中フォグ遠距離
    pub under_water_fog_far: f32,
    /// 歪み量
    pub distortion_amount: f32,
    /// 光沢度
    pub shininess: f32,
    /// 反射 HDR 乗数
    pub reflection_hdr_multiplier: f32,
    /// 光源半径
    pub light_radius: f32,
    /// 光源輝度
    pub light_brightness: f32,
    /// ノイズレイヤー 1..3 の UV スケール
    pub noise_uv_scales: [f32; 3],
    /// ノイズレイヤー 1..3 の振幅スケール (旧レイアウトでは欠落し 0)
    pub noise_amplitude_scales: [f32; 3],
}

impl WaterVisualData {
    /// バイト列 (184 または 196 バイト) からパースする。
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        if data.len() != 184 && data.len() != 196 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "WATR visual data must be 184 or 196 bytes",
            ));
        }
        let mut c = Cursor::new(data);
        let mut f = [0f32; 49];
        for slot in f.iter_mut().take(data.len() / 4) {
            *slot = c.read_f32::<LittleEndian>()?;
        }
        let raw4 = |off: usize| -> [u8; 4] {
            let mut b = [0u8; 4];
            b.copy_from_slice(&data[off..off + 4]);
            b
        };
        Ok(Self {
            legacy_head: [f[0], f[1], f[2], f[3]],
            sun_power: f[4],
            reflectivity_amount: f[5],
            fresnel_amount: f[6],
            unused_after_fresnel: raw4(28),
            above_water_fog_near: f[8],
            above_water_fog_far: f[9],
            shallow_color: raw4(40),
            deep_color: raw4(44),
            reflection_color: raw4(48),
            unused_after_colors: raw4(52),
            rain_force: f[14],
            rain_velocity: f[15],
            rain_falloff: f[16],
            rain_dampener: f[17],
            displacement_starting_size: f[18],
            displacement_force: f[19],
            displacement_velocity: f[20],
            displacement_falloff: f[21],
            displacement_dampener: f[22],
            rain_starting_size: f[23],
            noise_scale: f[24],
            noise_wind_directions: [f[25], f[26], f[27]],
            noise_wind_speeds: [f[28], f[29], f[30]],
            depth_falloff_start: f[31],
            depth_falloff_end: f[32],
            above_water_fog_amount: f[33],
            normals_uv_scale: f[34],
            under_water_fog_amount: f[35],
            under_water_fog_near: f[36],
            under_water_fog_far: f[37],
            distortion_amount: f[38],
            shininess: f[39],
            reflection_hdr_multiplier: f[40],
            light_radius: f[41],
            light_brightness: f[42],
            noise_uv_scales: [f[43], f[44], f[45]],
            noise_amplitude_scales: [f[46], f[47], f[48]],
        })
    }
}

/// 水タイプ レコード (`WATR`)。
#[derive(Clone, Debug, PartialEq)]
pub struct WatrRecord {
    /// 一意の FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// 表示名 (`FULL`)
    pub full_name: Option<String>,
    /// ノイズテクスチャパス (`NNAM`)
    pub noise_texture: String,
    /// 不透明度 (`ANAM`)
    pub opacity: u8,
    /// フラグ (`FNAM`、WATER_FLAG_*)
    pub flags: u8,
    /// マテリアル ID (`MNAM`、実データでは空文字列)
    pub material_id: String,
    /// サウンド (SOUN) 参照 (`SNAM`)
    pub sound: Option<FormId>,
    /// アクター効果 (SPEL) 参照 (`XNAM`)
    pub actor_effect: Option<FormId>,
    /// 視覚パラメータ (`DNAM` または長い `DATA`)
    pub visuals: Option<WaterVisualData>,
    /// ダメージ (`DATA` 2 バイト版、または長い `DATA` の末尾)
    pub damage: u16,
    /// 関連水 (`GNAM`: 日中 / 夜間 / 水中。実データでは全件 0)
    pub related: [FormId; 3],
}

impl WatrRecord {
    /// ダメージを与える水か。
    pub fn causes_damage(&self) -> bool {
        self.flags & WATER_FLAG_CAUSES_DAMAGE != 0
    }

    /// 反射する水か。
    pub fn is_reflective(&self) -> bool {
        self.flags & WATER_FLAG_REFLECTIVE != 0
    }

    /// サブレコード列から WatrRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut noise_texture = String::new();
        let mut opacity = 0u8;
        let mut flags = 0u8;
        let mut material_id = String::new();
        let mut sound = None;
        let mut actor_effect = None;
        let mut visuals = None;
        let mut damage = 0u16;
        let mut related = [FormId(0); 3];

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_FULL => full_name = Some(sub.as_string()),
                SUB_NNAM => noise_texture = sub.as_string(),
                SUB_ANAM => {
                    if !sub.data.is_empty() {
                        opacity = sub.data[0];
                    }
                }
                SUB_FNAM => {
                    if !sub.data.is_empty() {
                        flags = sub.data[0];
                    }
                }
                SUB_MNAM => material_id = sub.as_string(),
                SUB_SNAM => sound = Some(sub.as_form_id()?),
                SUB_XNAM => actor_effect = Some(sub.as_form_id()?),
                SUB_DNAM => visuals = Some(WaterVisualData::parse(&sub.data)?),
                SUB_DATA => {
                    if sub.data.len() == 2 {
                        damage = sub.as_u16()?;
                    } else if sub.data.len() == 186 {
                        visuals = Some(WaterVisualData::parse(&sub.data[..184])?);
                        let mut c = Cursor::new(&sub.data[184..]);
                        damage = c.read_u16::<LittleEndian>()?;
                    } else {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "WATR DATA must be 2 or 186 bytes",
                        ));
                    }
                }
                SUB_GNAM => {
                    if sub.data.len() < 12 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "WATR GNAM too small",
                        ));
                    }
                    let mut c = Cursor::new(&sub.data);
                    for slot in related.iter_mut() {
                        *slot = FormId(c.read_u32::<LittleEndian>()?);
                    }
                }
                _ => {}
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            full_name,
            noise_texture,
            opacity,
            flags,
            material_id,
            sound,
            actor_effect,
            visuals,
            damage,
            related,
        })
    }
}

/// 配置可能水面レコード (`PWAT`)。
#[derive(Clone, Debug, PartialEq)]
pub struct PwatRecord {
    /// 一意の FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// オブジェクト境界 (`OBND`)
    pub bounds: ObjectBounds,
    /// モデルパス (`MODL`)
    pub model: String,
    /// 反射/屈折フラグ (`DNAM` 前半、PWAT_FLAG_*)
    pub flags: u32,
    /// 水タイプ (WATR) の FormID (`DNAM` 後半)
    pub water: FormId,
}

impl PwatRecord {
    /// サブレコード列から PwatRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut bounds = ObjectBounds::default();
        let mut model = String::new();
        let mut flags = 0u32;
        let mut water = FormId(0);

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_OBND => bounds = sub.as_bounds()?,
                SUB_MODL => model = sub.as_string(),
                SUB_DNAM => {
                    if sub.data.len() < 8 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "PWAT DNAM too small",
                        ));
                    }
                    let mut c = Cursor::new(&sub.data);
                    flags = c.read_u32::<LittleEndian>()?;
                    water = FormId(c.read_u32::<LittleEndian>()?);
                }
                _ => {}
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            bounds,
            model,
            flags,
            water,
        })
    }
}
