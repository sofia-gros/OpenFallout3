//! Gamebryo 2.6 / Fallout 3 追加コントローラ・補間器・ノード NIF ブロック定義。
//!
//! 参照:
//! - Fallout 3 NIF v20.2.0.7 (`user_ver=11`, `user_ver2=34`)
//! - `OpenFallout3-source/src/gamebryo2.2/corelibs/nianimation/`

use crate::blocks::particles::{NiSingleInterpController, NiTimeController};
use crate::types::{read_sized_string, Vector3};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Read};

/// マテリアル色アニメーションコントローラ (`NiMaterialColorController`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiMaterialColorController {
    pub base: NiSingleInterpController,
    /// 対象色チャネル (0=Ambient, 1=Diffuse, 2=Specular, 3=SelfIllum)
    pub target_color: u16,
}

impl NiMaterialColorController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let base = NiSingleInterpController::read(reader)?;
        let target_color = reader.read_u16::<LittleEndian>()?;
        Ok(Self { base, target_color })
    }
}

/// UV 変換アニメーションコントローラ (`NiTextureTransformController`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiTextureTransformController {
    pub base: NiSingleInterpController,
    pub shader_map: bool,
    pub texture_slot: u32,
    pub operation: u32,
}

impl NiTextureTransformController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let base = NiSingleInterpController::read(reader)?;
        let shader_map = reader.read_u8()? != 0;
        let texture_slot = reader.read_u32::<LittleEndian>()?;
        let operation = reader.read_u32::<LittleEndian>()?;
        Ok(Self {
            base,
            shader_map,
            texture_slot,
            operation,
        })
    }
}

/// 浮動小数点エクストラデータコントローラ (`NiFloatExtraDataController`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiFloatExtraDataController {
    pub base: NiSingleInterpController,
    pub extra_data_index: u32,
}

impl NiFloatExtraDataController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let base = NiSingleInterpController::read(reader)?;
        let extra_data_index = reader.read_u32::<LittleEndian>()?;
        Ok(Self {
            base,
            extra_data_index,
        })
    }
}

/// シーケンス統括マネージャ (`NiControllerManager`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiControllerManager {
    pub ctlr: NiTimeController,
    pub cumulative: bool,
    pub controller_sequences: Vec<i32>,
    pub object_palette: i32,
}

impl NiControllerManager {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let ctlr = NiTimeController::read(reader)?;
        let cumulative = reader.read_u8()? != 0;
        let count = reader.read_u32::<LittleEndian>()? as usize;
        if count > 4096 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "NiControllerManager count"));
        }
        let mut controller_sequences = Vec::with_capacity(count);
        for _ in 0..count {
            controller_sequences.push(reader.read_i32::<LittleEndian>()?);
        }
        let object_palette = reader.read_i32::<LittleEndian>()?;
        Ok(Self {
            ctlr,
            cumulative,
            controller_sequences,
            object_palette,
        })
    }
}

/// ノード名→ブロック参照パレット (`NiDefaultAVObjectPalette`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiDefaultAVObjectPalette {
    pub scene: i32,
    pub objs: Vec<(String, i32)>,
}

impl NiDefaultAVObjectPalette {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let scene = reader.read_i32::<LittleEndian>()?;
        let count = reader.read_u32::<LittleEndian>()? as usize;
        if count > 8192 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "NiDefaultAVObjectPalette count"));
        }
        let mut objs = Vec::with_capacity(count);
        for _ in 0..count {
            let name = read_sized_string(reader)?;
            let av_obj = reader.read_i32::<LittleEndian>()?;
            objs.push((name, av_obj));
        }
        Ok(Self { scene, objs })
    }
}

/// 真偽タイムライン補間器 (`NiBoolTimelineInterpolator`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiBoolTimelineInterpolator {
    pub value: u8,
    pub data: i32,
}

impl NiBoolTimelineInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let value = reader.read_u8()?;
        let data = reader.read_i32::<LittleEndian>()?;
        Ok(Self { value, data })
    }
}

/// パス沿い移動補間器 (`NiPathInterpolator`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiPathInterpolator {
    pub flags: u16,
    pub bank_dir: i32,
    pub max_bank_angle: f32,
    pub smoothing: f32,
    pub follow_axis: i16,
    pub path_data: i32,
    pub percent_data: i32,
}

impl NiPathInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let flags = reader.read_u16::<LittleEndian>()?;
        let bank_dir = reader.read_i32::<LittleEndian>()?;
        let max_bank_angle = reader.read_f32::<LittleEndian>()?;
        let smoothing = reader.read_f32::<LittleEndian>()?;
        let follow_axis = reader.read_i16::<LittleEndian>()?;
        let path_data = reader.read_i32::<LittleEndian>()?;
        let percent_data = reader.read_i32::<LittleEndian>()?;
        Ok(Self {
            flags,
            bank_dir,
            max_bank_angle,
            smoothing,
            follow_axis,
            path_data,
            percent_data,
        })
    }
}

/// 圧縮 B-Spline 浮動小数補間器 (`NiBSplineCompFloatInterpolator`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiBSplineCompFloatInterpolator {
    pub start_time: f32,
    pub stop_time: f32,
    pub spline_data: i32,
    pub basis_data: i32,
    pub value: f32,
    pub offset: u32,
    pub bias: f32,
    pub multiplier: f32,
}

impl NiBSplineCompFloatInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            start_time: reader.read_f32::<LittleEndian>()?,
            stop_time: reader.read_f32::<LittleEndian>()?,
            spline_data: reader.read_i32::<LittleEndian>()?,
            basis_data: reader.read_i32::<LittleEndian>()?,
            value: reader.read_f32::<LittleEndian>()?,
            offset: reader.read_u32::<LittleEndian>()?,
            bias: reader.read_f32::<LittleEndian>()?,
            multiplier: reader.read_f32::<LittleEndian>()?,
        })
    }
}

/// 圧縮 B-Spline 3D 点補間器 (`NiBSplineCompPoint3Interpolator`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiBSplineCompPoint3Interpolator {
    pub start_time: f32,
    pub stop_time: f32,
    pub spline_data: i32,
    pub basis_data: i32,
    pub value: Vector3,
    pub offset: u32,
    pub bias: f32,
    pub multiplier: f32,
}

impl NiBSplineCompPoint3Interpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            start_time: reader.read_f32::<LittleEndian>()?,
            stop_time: reader.read_f32::<LittleEndian>()?,
            spline_data: reader.read_i32::<LittleEndian>()?,
            basis_data: reader.read_i32::<LittleEndian>()?,
            value: Vector3::read(reader)?,
            offset: reader.read_u32::<LittleEndian>()?,
            bias: reader.read_f32::<LittleEndian>()?,
            multiplier: reader.read_f32::<LittleEndian>()?,
        })
    }
}

/// ジオメトリモーフコントローラ (`NiGeomMorpherController`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiGeomMorpherController {
    pub ctlr: NiTimeController,
    pub morpher_flags: u16,
    pub data: i32,
    pub always_update: bool,
    pub interpolator_weights: Vec<(i32, f32)>,
}

impl NiGeomMorpherController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let ctlr = NiTimeController::read(reader)?;
        let morpher_flags = reader.read_u16::<LittleEndian>()?;
        let data = reader.read_i32::<LittleEndian>()?;
        let always_update = reader.read_u8()? != 0;
        let count = reader.read_u32::<LittleEndian>()? as usize;
        if count > 4096 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "NiGeomMorpherController count"));
        }
        let mut interpolator_weights = Vec::with_capacity(count);
        for _ in 0..count {
            let interp = reader.read_i32::<LittleEndian>()?;
            let weight = reader.read_f32::<LittleEndian>()?;
            interpolator_weights.push((interp, weight));
        }
        Ok(Self {
            ctlr,
            morpher_flags,
            data,
            always_update,
            interpolator_weights,
        })
    }
}

/// 頂点モーフターゲットデータ (`NiMorphData`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiMorphData {
    pub num_morphs: u32,
    pub num_vertices: u32,
    pub relative_targets: u8,
    pub morph_names: Vec<u32>,
    pub morph_vectors: Vec<Vec<Vector3>>,
}

impl NiMorphData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let num_morphs = reader.read_u32::<LittleEndian>()?;
        let num_vertices = reader.read_u32::<LittleEndian>()?;
        let relative_targets = reader.read_u8()?;
        if num_morphs > 512 || num_vertices > 65_536 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "NiMorphData bounds"));
        }
        let mut morph_names = Vec::with_capacity(num_morphs as usize);
        let mut morph_vectors = Vec::with_capacity(num_morphs as usize);
        for _ in 0..num_morphs {
            // NIF v20.2.0.7 (Fallout 3) 実測: Morph エントリは frame_name (4B) +
            // vectors[num_vertices] (12B * N) のみで、legacy_weight / num_keys は無い
            // (BirthdayCake01FX.NIF: 9+3*(4+519*12)=18705B, skeleton.nif: 9+31*(4+3*12)=1249B)。
            let frame_name = reader.read_u32::<LittleEndian>()?;
            let mut vecs = Vec::with_capacity(num_vertices as usize);
            for _ in 0..num_vertices {
                vecs.push(Vector3::read(reader)?);
            }
            morph_names.push(frame_name);
            morph_vectors.push(vecs);
        }
        Ok(Self {
            num_morphs,
            num_vertices,
            relative_targets,
            morph_names,
            morph_vectors,
        })
    }
}

/// 整数配列エクストラデータ (`BSWArray`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSWArray {
    pub name_index: u32,
    pub data: Vec<i32>,
}

impl BSWArray {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let count = reader.read_u32::<LittleEndian>()? as usize;
        if count > 65_536 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "BSWArray count"));
        }
        let mut data = Vec::with_capacity(count);
        for _ in 0..count {
            data.push(reader.read_i32::<LittleEndian>()?);
        }
        Ok(Self { name_index, data })
    }
}

/// 汎用型付き NIF ブロックペイロード (`BSAnimNotes` / `BSDamageStage` / `BSTreadTransfInterpolator` / `NiAdditionalGeometryData` 用)。
#[derive(Clone, Debug, PartialEq)]
pub struct RawTypedBlock {
    pub raw: Vec<u8>,
}

impl RawTypedBlock {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let mut raw = Vec::new();
        reader.read_to_end(&mut raw)?;
        Ok(Self { raw })
    }
}
