//! # CELL レコード (セル空間定義)
//!
//! 室内セルや屋外グリッド区画を表現するセル定義レコード。
//! 参照元: `references/openmw/components/esm4/loadcell.hpp`, `loadcell.cpp`

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::records::lgtm::LgtmRecord;
use crate::types::{
    FormId, SUB_DATA, SUB_EDID, SUB_FULL, SUB_LNAM, SUB_LTMP, SUB_XCAS, SUB_XCCM, SUB_XCLC,
    SUB_XCLL, SUB_XCLR, SUB_XCLW, SUB_XCMO, SUB_XCWT, SUB_XNAM, SUB_XCIM,
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor, Read};

/// セル環境照明パラメータ (`XCLL` サブレコード: 40 バイト)。
///
/// 参照元: `references/openmw/components/esm4/lighting.hpp:L37`, `loadcell.cpp:L181-193`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellLighting {
    /// アンビエント環境光色 (RGBA 各 0..255)
    pub ambient: [u8; 4],
    /// 指向性光色 (RGBA 各 0..255)
    pub directional: [u8; 4],
    /// フォグ色 (RGBA 各 0..255)
    pub fog_color: [u8; 4],
    /// フォグ近クリップ距離 (World Units)
    pub fog_near: f32,
    /// フォグ遠クリップ距離 (World Units)
    pub fog_far: f32,
    /// 指向性光回転 (XY平面回転角)
    pub rotation_xy: i32,
    /// 指向性光回転 (Z軸回転角)
    pub rotation_z: i32,
    /// フォグ指向性フェード
    pub fog_dir_fade: f32,
    /// フォグクリッピング距離
    pub fog_clip_dist: f32,
    /// フォグ濃度指数
    pub fog_power: f32,
}

impl CellLighting {
    /// サブレコードバイナリ (40 バイト) からパースする。
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let mut ambient = [0u8; 4];
        reader.read_exact(&mut ambient)?;
        let mut directional = [0u8; 4];
        reader.read_exact(&mut directional)?;
        let mut fog_color = [0u8; 4];
        reader.read_exact(&mut fog_color)?;
        let fog_near = reader.read_f32::<LittleEndian>()?;
        let fog_far = reader.read_f32::<LittleEndian>()?;
        let rotation_xy = reader.read_i32::<LittleEndian>()?;
        let rotation_z = reader.read_i32::<LittleEndian>()?;
        let fog_dir_fade = reader.read_f32::<LittleEndian>()?;
        let fog_clip_dist = reader.read_f32::<LittleEndian>()?;
        let fog_power = reader.read_f32::<LittleEndian>()?;

        Ok(CellLighting {
            ambient,
            directional,
            fog_color,
            fog_near,
            fog_far,
            rotation_xy,
            rotation_z,
            fog_dir_fade,
            fog_clip_dist,
            fog_power,
        })
    }
}

/// LNAM 継承ビット: 環境光色をテンプレートから継承する。
pub const LNAM_INHERIT_AMBIENT: u32 = 0x001;
/// LNAM 継承ビット: 指向性光色。
pub const LNAM_INHERIT_DIRECTIONAL: u32 = 0x002;
/// LNAM 継承ビット: フォグ色。
pub const LNAM_INHERIT_FOG_COLOR: u32 = 0x004;
/// LNAM 継承ビット: フォグ近距離。
pub const LNAM_INHERIT_FOG_NEAR: u32 = 0x008;
/// LNAM 継承ビット: フォグ遠距離。
pub const LNAM_INHERIT_FOG_FAR: u32 = 0x010;
/// LNAM 継承ビット: 指向性光回転 (XY / Z 両方)。
pub const LNAM_INHERIT_ROTATION: u32 = 0x020;
/// LNAM 継承ビット: 指向性フェード (XCLL の fog_dir_fade)。
pub const LNAM_INHERIT_DIRECTIONAL_FADE: u32 = 0x040;
/// LNAM 継承ビット: フォグクリップ距離。
pub const LNAM_INHERIT_FOG_CLIP: u32 = 0x080;
/// LNAM 継承ビット: フォグ濃度指数。
pub const LNAM_INHERIT_FOG_POWER: u32 = 0x100;
/// LNAM の全ビット (LNAM 欠落時の既定 = 全て継承)。
pub const LNAM_INHERIT_ALL: u32 = 0x1FF;

/// セル定義レコード (`CELL`)。
#[derive(Clone, Debug, PartialEq)]
pub struct CellRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// ゲーム内表示名 (FULL)
    pub full_name: Option<String>,
    /// セルフラグ (DATA: 0x0001 = Interior, 0x0002 = HasWater 等)
    pub cell_flags: u16,
    /// 室外セルのグリッド座標 (XCLC: X, Y)
    pub grid: Option<(i32, i32)>,
    /// セル環境照明 (XCLL)
    pub lighting: Option<CellLighting>,
    /// ライティングテンプレート参照 FormID (LTMP)
    pub lighting_template: Option<FormId>,
    /// ライティングテンプレートフラグ (LNAM)
    pub lighting_template_flags: Option<u32>,
    /// 土地非表示フラグ (XCLC 第 3 フィールド、クアッド 1..4 のビット)
    pub force_hide_land: u32,
    /// 水面の高さ (XCLW)
    pub water_height: Option<f32>,
    /// 水ノイズテクスチャパス (XNAM)
    pub water_noise_texture: Option<String>,
    /// 所属リージョン (REGN) の FormID 列 (XCLR)
    pub regions: Vec<FormId>,
    /// 気候 (CLMT) 参照 (XCCM)
    pub climate: Option<FormId>,
    /// 水タイプ (WATR) 参照 (XCWT)
    pub water_type: Option<FormId>,
    /// イメージスペース参照 FormID (XCIM, Phase 10c)
    pub image_space: Option<FormId>,
    /// 音楽タイプ (MUSC) 参照 FormID (XCMO, Phase 11b)
    pub music_type: Option<FormId>,
    /// 音響空間 (ASPC) 参照 FormID (XCAS, Phase 11b)
    pub acoustic_space: Option<FormId>,
}

impl CellRecord {
    /// 室内セル（Interior）かどうか。
    pub fn is_interior(&self) -> bool {
        (self.cell_flags & 0x0001) != 0
    }

    /// 「公共の場所」フラグ (DATA ビット 0x0020)。
    ///
    /// 実データ相関 (Phase 11b): XCMO=DefaultPublic のセル 45 件中 18 件、
    /// XCMO=DefaultDungeon のセル 234 件中 5 件、XCMO 無しの内装セル
    /// 135 件中 14 件がこのビットを持つ。XCMO が無い場合の音楽デフォルト
    /// 判定 (公共→Public / 内装→Dungeon / 屋外→Explore) に使う。
    pub fn is_public_area(&self) -> bool {
        (self.cell_flags & 0x0020) != 0
    }

    /// ライティングテンプレートを適用した実効照明を返す。
    ///
    /// セルが LTMP でテンプレートを参照し、そのテンプレートが解決できた
    /// 場合、LNAM 継承マスクのビットが立ったフィールドをテンプレート側の
    /// 値で置き換える。LNAM が無い場合は全フィールド継承として扱う。
    /// テンプレート参照が無い、または未解決の場合はセル自身の XCLL を
    /// そのまま返す。
    pub fn effective_lighting(&self, template: Option<&LgtmRecord>) -> Option<CellLighting> {
        let (Some(_), Some(template)) = (self.lighting_template, template) else {
            return self.lighting;
        };
        let t = template.lighting;
        let Some(o) = self.lighting else {
            return Some(t);
        };
        let mask = self.lighting_template_flags.unwrap_or(LNAM_INHERIT_ALL);
        let pick = |bit: u32| mask & bit != 0;
        Some(CellLighting {
            ambient: if pick(LNAM_INHERIT_AMBIENT) { t.ambient } else { o.ambient },
            directional: if pick(LNAM_INHERIT_DIRECTIONAL) {
                t.directional
            } else {
                o.directional
            },
            fog_color: if pick(LNAM_INHERIT_FOG_COLOR) {
                t.fog_color
            } else {
                o.fog_color
            },
            fog_near: if pick(LNAM_INHERIT_FOG_NEAR) { t.fog_near } else { o.fog_near },
            fog_far: if pick(LNAM_INHERIT_FOG_FAR) { t.fog_far } else { o.fog_far },
            rotation_xy: if pick(LNAM_INHERIT_ROTATION) {
                t.rotation_xy
            } else {
                o.rotation_xy
            },
            rotation_z: if pick(LNAM_INHERIT_ROTATION) {
                t.rotation_z
            } else {
                o.rotation_z
            },
            fog_dir_fade: if pick(LNAM_INHERIT_DIRECTIONAL_FADE) {
                t.fog_dir_fade
            } else {
                o.fog_dir_fade
            },
            fog_clip_dist: if pick(LNAM_INHERIT_FOG_CLIP) {
                t.fog_clip_dist
            } else {
                o.fog_clip_dist
            },
            fog_power: if pick(LNAM_INHERIT_FOG_POWER) {
                t.fog_power
            } else {
                o.fog_power
            },
        })
    }

    /// サブレコード列から CellRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut cell_flags = 0u16;
        let mut grid = None;
        let mut lighting = None;
        let mut lighting_template = None;
        let mut lighting_template_flags = None;
        let mut force_hide_land = 0u32;
        let mut water_height = None;
        let mut water_noise_texture = None;
        let mut regions = Vec::new();
        let mut climate = None;
        let mut water_type = None;
        let mut image_space = None;
        let mut music_type = None;
        let mut acoustic_space = None;

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => {
                    edid = sub.as_string();
                }
                SUB_FULL => {
                    full_name = Some(sub.as_string());
                }
                SUB_DATA => {
                    if sub.data.len() >= 2 {
                        let mut cursor = Cursor::new(&sub.data);
                        cell_flags = cursor.read_u16::<LittleEndian>()?;
                    } else if sub.data.len() == 1 {
                        cell_flags = sub.data[0] as u16;
                    }
                }
                SUB_XCLC => {
                    if sub.data.len() >= 8 {
                        let mut cursor = Cursor::new(&sub.data);
                        let x = cursor.read_i32::<LittleEndian>()?;
                        let y = cursor.read_i32::<LittleEndian>()?;
                        grid = Some((x, y));
                        if sub.data.len() >= 12 {
                            force_hide_land = cursor.read_u32::<LittleEndian>()?;
                        }
                    }
                }
                SUB_XCLL => {
                    if sub.data.len() >= 40 {
                        let mut cursor = Cursor::new(&sub.data);
                        if let Ok(lgt) = CellLighting::read(&mut cursor) {
                            lighting = Some(lgt);
                        }
                    }
                }
                SUB_LTMP => {
                    if sub.data.len() >= 4 {
                        let mut cursor = Cursor::new(&sub.data);
                        lighting_template = Some(FormId(cursor.read_u32::<LittleEndian>()?));
                    }
                }
                SUB_XCIM => {
                    if sub.data.len() >= 4 {
                        let mut cursor = Cursor::new(&sub.data);
                        image_space = Some(FormId(cursor.read_u32::<LittleEndian>()?));
                    }
                }
                SUB_LNAM => {
                    if sub.data.len() >= 4 {
                        let mut cursor = Cursor::new(&sub.data);
                        lighting_template_flags = Some(cursor.read_u32::<LittleEndian>()?);
                    }
                }
                SUB_XCLW => {
                    if sub.data.len() >= 4 {
                        water_height = Some(sub.as_f32()?);
                    }
                }
                SUB_XNAM => {
                    water_noise_texture = Some(sub.as_string());
                }
                SUB_XCLR => {
                    if sub.data.len() % 4 != 0 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "CELL XCLR must be a multiple of 4",
                        ));
                    }
                    let mut cursor = Cursor::new(&sub.data);
                    for _ in 0..sub.data.len() / 4 {
                        regions.push(FormId(cursor.read_u32::<LittleEndian>()?));
                    }
                }
                SUB_XCCM => {
                    if sub.data.len() >= 4 {
                        climate = Some(sub.as_form_id()?);
                    }
                }
                SUB_XCMO => {
                    if sub.data.len() >= 4 {
                        music_type = Some(sub.as_form_id()?);
                    }
                }
                SUB_XCAS => {
                    if sub.data.len() >= 4 {
                        acoustic_space = Some(sub.as_form_id()?);
                    }
                }
                SUB_XCWT => {
                    if sub.data.len() >= 4 {
                        water_type = Some(sub.as_form_id()?);
                    }
                }
                _ => {}
            }
        }

        Ok(CellRecord {
            form_id: header.form_id,
            edid,
            full_name,
            cell_flags,
            grid,
            lighting,
            lighting_template,
            lighting_template_flags,
            force_hide_land,
            water_height,
            water_noise_texture,
            regions,
            climate,
            water_type,
            image_space,
            music_type,
            acoustic_space,
        })
    }
}
