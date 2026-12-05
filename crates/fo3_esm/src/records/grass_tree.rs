//! # GRAS (草) / TREE (木) レコードパーサー (Phase 10b)
//!
//! レイアウトは実データ全数ダンプ (6 ESM, GRAS 16 件 / TREE 9 件) で
//! 確認し、TES5Edit 由来の fopdoc 定義と突き合わせて確定した。
//! 実測根拠の要約:
//! - GRAS `DATA` は全件 32 バイト。density (u8) / min slope / max slope /
//!   未使用 / 水面からの距離 amount (u16) / 未使用 / 水面タイプ (u32,
//!   列挙 0..7 の範囲内) / position range / height range / color range /
//!   wave period (各 f32) / flags (u8、全件 0x06) / 未使用 3 バイト
//!   (本編 ESM では 0xCD ジャンクが残る)。
//! - TREE `SNAM` は SpeedTree シードの u32 配列 (1〜5 個)。
//!   `CNAM` は全件 32 バイトで、6 番目のスロットは i32 の
//!   影半径 (512 / 128 / 64 の 2 の冪) として読むと全件整合する。
//!   `BNAM` はビルボード寸法 {幅 f32, 高さ f32}。
//! - TREE の `MODL` は .spt (SpeedTree) ファイルへのパス。ファイル
//!   形式自体の解釈はレンダラーレーン (Phase 10c) の領分で、
//!   ここではレコード側のパラメータのみをモデル化する (seam)。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, ObjectBounds, SUB_BNAM, SUB_CNAM, SUB_DATA, SUB_EDID, SUB_ICON, SUB_MICO, SUB_MODL,
    SUB_OBND, SUB_SNAM,
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor};

/// GRAS フラグ: 頂点ライティング。
pub const GRASS_FLAG_VERTEX_LIGHTING: u8 = 0x01;
/// GRAS フラグ: 一様スケーリング。
pub const GRASS_FLAG_UNIFORM_SCALING: u8 = 0x02;
/// GRAS フラグ: 斜面に合わせる。
pub const GRASS_FLAG_FIT_TO_SLOPE: u8 = 0x04;

/// GRAS の水面タイプ (Units From Water Type) の最大値。
/// 0 = Above-AtLeast, 1 = Above-AtMost, 2 = Below-AtLeast,
/// 3 = Below-AtMost, 4 = Either-AtLeast, 5 = Either-AtMost,
/// 6 = Either-AtMostAbove, 7 = Either-AtMostBelow。
pub const GRASS_WATER_TYPE_MAX: u32 = 7;

/// 草レコード (`GRAS`)。
#[derive(Clone, Debug, PartialEq)]
pub struct GrasRecord {
    /// 一意の FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// オブジェクト境界 (`OBND`)
    pub bounds: ObjectBounds,
    /// モデルパス (`MODL`)
    pub model: String,
    /// 密度 (`DATA`)
    pub density: u8,
    /// 最小斜度
    pub min_slope: u8,
    /// 最大斜度
    pub max_slope: u8,
    /// 水面からの距離 (単位)
    pub water_amount: u16,
    /// 水面タイプ (列挙 0..7)
    pub water_type: u32,
    /// 位置ばらつき範囲
    pub position_range: f32,
    /// 高さばらつき範囲
    pub height_range: f32,
    /// 色ばらつき範囲
    pub color_range: f32,
    /// 波周期 (風揺れ)
    pub wave_period: f32,
    /// フラグ (GRASS_FLAG_*)
    pub flags: u8,
}

impl GrasRecord {
    /// サブレコード列から GrasRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut bounds = ObjectBounds::default();
        let mut model = String::new();
        let mut data: Option<&[u8]> = None;
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_OBND => bounds = sub.as_bounds()?,
                SUB_MODL => model = sub.as_string(),
                SUB_DATA => data = Some(&sub.data),
                _ => {}
            }
        }
        let d = data.ok_or_else(|| invalid("GRAS record without DATA"))?;
        if d.len() != 32 {
            return Err(invalid("GRAS DATA must be 32 bytes"));
        }
        let mut c = Cursor::new(d);
        let density = c.read_u8()?;
        let min_slope = c.read_u8()?;
        let max_slope = c.read_u8()?;
        let _unused_3 = c.read_u8()?;
        let water_amount = c.read_u16::<LittleEndian>()?;
        let _unused_6 = c.read_u16::<LittleEndian>()?;
        let water_type = c.read_u32::<LittleEndian>()?;
        let position_range = c.read_f32::<LittleEndian>()?;
        let height_range = c.read_f32::<LittleEndian>()?;
        let color_range = c.read_f32::<LittleEndian>()?;
        let wave_period = c.read_f32::<LittleEndian>()?;
        let flags = c.read_u8()?;
        Ok(Self {
            form_id: header.form_id,
            edid,
            bounds,
            model,
            density,
            min_slope,
            max_slope,
            water_amount,
            water_type,
            position_range,
            height_range,
            color_range,
            wave_period,
            flags,
        })
    }
}

/// 木レコード (`TREE`)。SpeedTree のレコード側パラメータ。
#[derive(Clone, Debug, PartialEq)]
pub struct TreeRecord {
    /// 一意の FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// オブジェクト境界 (`OBND`)
    pub bounds: ObjectBounds,
    /// SpeedTree ファイルパス (`MODL`、.spt)
    pub model: String,
    /// 葉テクスチャパス (`ICON`)
    pub icon: String,
    /// 小アイコン (`MICO`)
    pub mico: Option<String>,
    /// SpeedTree シード列 (`SNAM`)
    pub seeds: Vec<u32>,
    /// 葉の曲率 (`CNAM`)
    pub leaf_curvature: f32,
    /// 葉角度の最小値
    pub min_leaf_angle: f32,
    /// 葉角度の最大値
    pub max_leaf_angle: f32,
    /// 枝の減光値
    pub branch_dimming: f32,
    /// 葉の減光値
    pub leaf_dimming: f32,
    /// 影半径
    pub shadow_radius: i32,
    /// 揺れ速度 (Rock)
    pub rock_speed: f32,
    /// 揺れ速度 (Rustle)
    pub rustle_speed: f32,
    /// ビルボード幅 (`BNAM`)
    pub billboard_width: f32,
    /// ビルボード高さ (`BNAM`)
    pub billboard_height: f32,
}

impl TreeRecord {
    /// サブレコード列から TreeRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut bounds = ObjectBounds::default();
        let mut model = String::new();
        let mut icon = String::new();
        let mut mico = None;
        let mut seeds = Vec::new();
        let mut cnam: Option<&[u8]> = None;
        let mut bnam: Option<&[u8]> = None;
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_OBND => bounds = sub.as_bounds()?,
                SUB_MODL => model = sub.as_string(),
                SUB_ICON => icon = sub.as_string(),
                SUB_MICO => mico = Some(sub.as_string()),
                SUB_SNAM => {
                    if sub.data.len() % 4 != 0 {
                        return Err(invalid("TREE SNAM must be a multiple of 4"));
                    }
                    let mut c = Cursor::new(&sub.data);
                    for _ in 0..sub.data.len() / 4 {
                        seeds.push(c.read_u32::<LittleEndian>()?);
                    }
                }
                SUB_CNAM => cnam = Some(&sub.data),
                SUB_BNAM => bnam = Some(&sub.data),
                _ => {}
            }
        }
        let cnam = cnam.ok_or_else(|| invalid("TREE record without CNAM"))?;
        if cnam.len() != 32 {
            return Err(invalid("TREE CNAM must be 32 bytes"));
        }
        let mut c = Cursor::new(cnam);
        let leaf_curvature = c.read_f32::<LittleEndian>()?;
        let min_leaf_angle = c.read_f32::<LittleEndian>()?;
        let max_leaf_angle = c.read_f32::<LittleEndian>()?;
        let branch_dimming = c.read_f32::<LittleEndian>()?;
        let leaf_dimming = c.read_f32::<LittleEndian>()?;
        let shadow_radius = c.read_i32::<LittleEndian>()?;
        let rock_speed = c.read_f32::<LittleEndian>()?;
        let rustle_speed = c.read_f32::<LittleEndian>()?;
        let (mut billboard_width, mut billboard_height) = (0.0f32, 0.0f32);
        if let Some(b) = bnam {
            if b.len() < 8 {
                return Err(invalid("TREE BNAM too small"));
            }
            let mut c = Cursor::new(b);
            billboard_width = c.read_f32::<LittleEndian>()?;
            billboard_height = c.read_f32::<LittleEndian>()?;
        }
        Ok(Self {
            form_id: header.form_id,
            edid,
            bounds,
            model,
            icon,
            mico,
            seeds,
            leaf_curvature,
            min_leaf_angle,
            max_leaf_angle,
            branch_dimming,
            leaf_dimming,
            shadow_radius,
            rock_speed,
            rustle_speed,
            billboard_width,
            billboard_height,
        })
    }
}

fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}
