//! 追加 Havok (`bhk*`) NIF ブロック定義。
//!
//! 参照:
//! - Fallout 3 NIF v20.2.0.7 (`user_ver=11`, `user_ver2=34`)
//! - `bhkPrismaticConstraint`, `bhkMalleableConstraint`, `bhkBreakableConstraint`,
//!   `bhkLiquidAction`, `bhkOrientHingedBodyAction`, `bhkBlendController`,
//!   `bhkAabbPhantom`, `bhkPCollisionObject`, `bhkPoseArray`,
//!   `bhkRagdollTemplate`, `bhkRagdollTemplateData`

use crate::blocks::bhk::BhkCollisionObject;
use crate::blocks::bhk_constraints::BhkConstraintHeader;
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Read};

fn read_vec4<R: Read>(reader: &mut R) -> io::Result<[f32; 4]> {
    Ok([
        reader.read_f32::<LittleEndian>()?,
        reader.read_f32::<LittleEndian>()?,
        reader.read_f32::<LittleEndian>()?,
        reader.read_f32::<LittleEndian>()?,
    ])
}

/// 直動スライダ拘束 (`bhkPrismaticConstraint`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkPrismaticConstraint {
    pub header: BhkConstraintHeader,
    pub sliding_a: [f32; 4],
    pub rotation_a: [f32; 4],
    pub plane_a: [f32; 4],
    pub pivot_a: [f32; 4],
    pub sliding_b: [f32; 4],
    pub rotation_b: [f32; 4],
    pub plane_b: [f32; 4],
    pub pivot_b: [f32; 4],
    pub min_distance: f32,
    pub max_distance: f32,
    pub friction: f32,
}

impl BhkPrismaticConstraint {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            header: BhkConstraintHeader::read(reader)?,
            sliding_a: read_vec4(reader)?,
            rotation_a: read_vec4(reader)?,
            plane_a: read_vec4(reader)?,
            pivot_a: read_vec4(reader)?,
            sliding_b: read_vec4(reader)?,
            rotation_b: read_vec4(reader)?,
            plane_b: read_vec4(reader)?,
            pivot_b: read_vec4(reader)?,
            min_distance: reader.read_f32::<LittleEndian>()?,
            max_distance: reader.read_f32::<LittleEndian>()?,
            friction: reader.read_f32::<LittleEndian>()?,
        })
    }
}

/// 柔軟拘束 (`bhkMalleableConstraint`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkMalleableConstraint {
    pub header: BhkConstraintHeader,
    pub constraint_type: u32,
    pub entity_a: i32,
    pub entity_b: i32,
    pub priority: u32,
    pub tail: Vec<u8>,
}

impl BhkMalleableConstraint {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let header = BhkConstraintHeader::read(reader)?;
        let constraint_type = reader.read_u32::<LittleEndian>()?;
        let entity_a = reader.read_i32::<LittleEndian>()?;
        let entity_b = reader.read_i32::<LittleEndian>()?;
        let priority = reader.read_u32::<LittleEndian>()?;
        let mut tail = Vec::new();
        reader.read_to_end(&mut tail)?;
        Ok(Self {
            header,
            constraint_type,
            entity_a,
            entity_b,
            priority,
            tail,
        })
    }
}

/// 破壊可能拘束 (`bhkBreakableConstraint`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkBreakableConstraint {
    pub header: BhkConstraintHeader,
    pub tail: Vec<u8>,
}

impl BhkBreakableConstraint {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let header = BhkConstraintHeader::read(reader)?;
        let mut tail = Vec::new();
        reader.read_to_end(&mut tail)?;
        Ok(Self { header, tail })
    }
}

/// AABB センサファントム (`bhkAabbPhantom`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkAabbPhantom {
    pub unused_bytes: [u8; 8],
    pub aabb_min: [f32; 4],
    pub aabb_max: [f32; 4],
}

impl BhkAabbPhantom {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let mut unused_bytes = [0u8; 8];
        reader.read_exact(&mut unused_bytes)?;
        let aabb_min = read_vec4(reader)?;
        let aabb_max = read_vec4(reader)?;
        Ok(Self {
            unused_bytes,
            aabb_min,
            aabb_max,
        })
    }
}

/// 物理コリジョンオブジェクト派生 (`bhkPCollisionObject`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkPCollisionObject {
    pub base: BhkCollisionObject,
}

impl BhkPCollisionObject {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            base: BhkCollisionObject::read(reader)?,
        })
    }
}

/// 液体浮力アクション (`bhkLiquidAction`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkLiquidAction {
    pub user_data: u32,
    pub unknown_int_1: u32,
    pub unknown_int_2: u32,
    pub initial_stick_force: f32,
    pub stick_strength: f32,
    pub neighbor_distance: f32,
    pub neighbor_strength: f32,
}

impl BhkLiquidAction {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            user_data: reader.read_u32::<LittleEndian>()?,
            unknown_int_1: reader.read_u32::<LittleEndian>()?,
            unknown_int_2: reader.read_u32::<LittleEndian>()?,
            initial_stick_force: reader.read_f32::<LittleEndian>()?,
            stick_strength: reader.read_f32::<LittleEndian>()?,
            neighbor_distance: reader.read_f32::<LittleEndian>()?,
            neighbor_strength: reader.read_f32::<LittleEndian>()?,
        })
    }
}

/// ヒンジ姿勢制御アクション (`bhkOrientHingedBodyAction`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkOrientHingedBodyAction {
    pub body: i32,
    pub unknown_int_1: u32,
    pub unknown_int_2: u32,
    pub hinge_axis_ls: [f32; 4],
    pub forward_ls: [f32; 4],
    pub strength: f32,
    pub damping: f32,
}

impl BhkOrientHingedBodyAction {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let body = reader.read_i32::<LittleEndian>()?;
        let unknown_int_1 = reader.read_u32::<LittleEndian>()?;
        let unknown_int_2 = reader.read_u32::<LittleEndian>()?;
        let mut _pad = [0u8; 8];
        let _ = reader.read(&mut _pad);
        let hinge_axis_ls = read_vec4(reader)?;
        let forward_ls = read_vec4(reader)?;
        let strength = reader.read_f32::<LittleEndian>()?;
        let damping = reader.read_f32::<LittleEndian>()?;
        Ok(Self {
            body,
            unknown_int_1,
            unknown_int_2,
            hinge_axis_ls,
            forward_ls,
            strength,
            damping,
        })
    }
}

/// Havok ブレンドコントローラ (`bhkBlendController`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkBlendController {
    pub keys: u32,
}

impl BhkBlendController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            keys: reader.read_u32::<LittleEndian>()?,
        })
    }
}

/// ポーズ配列・ラグドールテンプレート系 (`bhkPoseArray`, `bhkRagdollTemplate`, `bhkRagdollTemplateData`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkRawTypedBlock {
    pub raw: Vec<u8>,
}

impl BhkRawTypedBlock {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let mut raw = Vec::new();
        reader.read_to_end(&mut raw)?;
        Ok(Self { raw })
    }
}
