//! Havok 物理コンストレイント (拘束ジョイント) NIF ブロック定義。
//!
//! 参照:
//! - Fallout 3 NIF v20.2.0.7 (`user_ver=11`, `user_ver2=34`)
//! - `OpenFallout3-source/src/havok/physics/dynamics/constraint/bilateral/`
//!   (`hkphingeconstraintdata.cpp`, `hkplimitedhingeconstraintdata.cpp`, `hkpragdollconstraintdata.cpp`)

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

/// `bhkConstraint` 共通ヘッダ (接続剛体ブロック参照リスト + 優先度)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkConstraintHeader {
    /// 拘束対象の `bhkRigidBody` ブロック参照 (通常 2 件: [body_a, body_b])
    pub entities: Vec<i32>,
    /// コンストレイント優先度 (1=PSI, 3=TOI)
    pub priority: u32,
}

impl BhkConstraintHeader {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let num_entities = reader.read_u32::<LittleEndian>()? as usize;
        if num_entities > 16 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "bhkConstraint num_entities out of range",
            ));
        }
        let mut entities = Vec::with_capacity(num_entities);
        for _ in 0..num_entities {
            entities.push(reader.read_i32::<LittleEndian>()?);
        }
        let priority = reader.read_u32::<LittleEndian>()?;
        Ok(Self { entities, priority })
    }
}

/// 無制限ヒンジ拘束 (`bhkHingeConstraint`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkHingeConstraint {
    pub header: BhkConstraintHeader,
    pub pivot_a: [f32; 4],
    pub perp_2_axle_in_a1: [f32; 4],
    pub perp_2_axle_in_a2: [f32; 4],
    pub pivot_b: [f32; 4],
    pub axle_b: [f32; 4],
}

impl BhkHingeConstraint {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let header = BhkConstraintHeader::read(reader)?;
        let pivot_a = read_vec4(reader)?;
        let perp_2_axle_in_a1 = read_vec4(reader)?;
        let perp_2_axle_in_a2 = read_vec4(reader)?;
        let pivot_b = read_vec4(reader)?;
        let axle_b = read_vec4(reader)?;
        Ok(Self {
            header,
            pivot_a,
            perp_2_axle_in_a1,
            perp_2_axle_in_a2,
            pivot_b,
            axle_b,
        })
    }
}

/// 角度制限付きヒンジ拘束 (`bhkLimitedHingeConstraint` — 肘・膝・ドア丁番等)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkLimitedHingeConstraint {
    pub header: BhkConstraintHeader,
    pub axle_a: [f32; 4],
    pub perp_2_axle_in_a1: [f32; 4],
    pub perp_2_axle_in_a2: [f32; 4],
    pub pivot_a: [f32; 4],
    pub axle_b: [f32; 4],
    pub perp_2_axle_in_b1: [f32; 4],
    pub perp_2_axle_in_b2: [f32; 4],
    pub pivot_b: [f32; 4],
    pub min_angle: f32,
    pub max_angle: f32,
    pub max_friction: f32,
}

impl BhkLimitedHingeConstraint {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let header = BhkConstraintHeader::read(reader)?;
        let axle_a = read_vec4(reader)?;
        let perp_2_axle_in_a1 = read_vec4(reader)?;
        let perp_2_axle_in_a2 = read_vec4(reader)?;
        let pivot_a = read_vec4(reader)?;
        let axle_b = read_vec4(reader)?;
        let perp_2_axle_in_b1 = read_vec4(reader)?;
        let perp_2_axle_in_b2 = read_vec4(reader)?;
        let pivot_b = read_vec4(reader)?;
        let min_angle = reader.read_f32::<LittleEndian>()?;
        let max_angle = reader.read_f32::<LittleEndian>()?;
        let max_friction = reader.read_f32::<LittleEndian>()?;
        Ok(Self {
            header,
            axle_a,
            perp_2_axle_in_a1,
            perp_2_axle_in_a2,
            pivot_a,
            axle_b,
            perp_2_axle_in_b1,
            perp_2_axle_in_b2,
            pivot_b,
            min_angle,
            max_angle,
            max_friction,
        })
    }
}

/// ラグドール円錐/捻り制限拘束 (`bhkRagdollConstraint` — 肩・股関節・背骨・首等)。
#[derive(Clone, Debug, PartialEq)]
pub struct BhkRagdollConstraint {
    pub header: BhkConstraintHeader,
    pub twist_a: [f32; 4],
    pub plane_a: [f32; 4],
    pub motor_a: [f32; 4],
    pub pivot_a: [f32; 4],
    pub twist_b: [f32; 4],
    pub plane_b: [f32; 4],
    pub motor_b: [f32; 4],
    pub pivot_b: [f32; 4],
    pub cone_max_angle: f32,
    pub plane_min_angle: f32,
    pub plane_max_angle: f32,
    pub twist_min_angle: f32,
    pub twist_max_angle: f32,
    pub max_friction: f32,
}

impl BhkRagdollConstraint {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let header = BhkConstraintHeader::read(reader)?;
        let twist_a = read_vec4(reader)?;
        let plane_a = read_vec4(reader)?;
        let motor_a = read_vec4(reader)?;
        let pivot_a = read_vec4(reader)?;
        let twist_b = read_vec4(reader)?;
        let plane_b = read_vec4(reader)?;
        let motor_b = read_vec4(reader)?;
        let pivot_b = read_vec4(reader)?;
        let cone_max_angle = reader.read_f32::<LittleEndian>()?;
        let plane_min_angle = reader.read_f32::<LittleEndian>()?;
        let plane_max_angle = reader.read_f32::<LittleEndian>()?;
        let twist_min_angle = reader.read_f32::<LittleEndian>()?;
        let twist_max_angle = reader.read_f32::<LittleEndian>()?;
        let max_friction = reader.read_f32::<LittleEndian>()?;
        Ok(Self {
            header,
            twist_a,
            plane_a,
            motor_a,
            pivot_a,
            twist_b,
            plane_b,
            motor_b,
            pivot_b,
            cone_max_angle,
            plane_min_angle,
            plane_max_angle,
            twist_min_angle,
            twist_max_angle,
            max_friction,
        })
    }
}
