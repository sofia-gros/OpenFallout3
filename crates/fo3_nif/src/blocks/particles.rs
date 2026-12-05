//! # パーティクル・ライト・ビルボード・デカールブロック (Phase 10c)
//!
//! 参照元: `references/nifxml/nif.xml` (NiParticle / NiMain / BSParticle)。
//! レイアウトは実データ (BSA 内全 NIF) に対してブロックサイズ完全一致で検証済み:
//! 特に NiPSysData の BS202 形式は Phase 10c のプローブで 906/906 件一致を確認した
//! (ジオメトリ配列は BS202 では格納されず、フラグのみが残る)。

use crate::blocks::geometry::NiGeometry;
use crate::blocks::node::{NiAVObject, NiNode, NiObjectNET};
use crate::types::{BoundingSphere, Color3, Color4, KeyGroup, Vector3, Vector4};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Read};

fn read_bool<R: Read>(reader: &mut R) -> io::Result<bool> {
    Ok(reader.read_u8()? != 0)
}

fn read_refs<R: Read>(reader: &mut R, count: usize, what: &str) -> io::Result<Vec<i32>> {
    if count > 65536 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} count too large: {}", what, count),
        ));
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(reader.read_i32::<LittleEndian>()?);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// コントローラー基底
// ---------------------------------------------------------------------------

/// 時間コントローラ基底 (NiTimeController)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiTimeController {
    pub next_controller: i32,
    /// TimeControllerFlags (u16)
    pub flags: u16,
    pub frequency: f32,
    pub phase: f32,
    pub start_time: f32,
    pub stop_time: f32,
    pub target: i32,
}

impl NiTimeController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiTimeController {
            next_controller: reader.read_i32::<LittleEndian>()?,
            flags: reader.read_u16::<LittleEndian>()?,
            frequency: reader.read_f32::<LittleEndian>()?,
            phase: reader.read_f32::<LittleEndian>()?,
            start_time: reader.read_f32::<LittleEndian>()?,
            stop_time: reader.read_f32::<LittleEndian>()?,
            target: reader.read_i32::<LittleEndian>()?,
        })
    }
}

/// 単一インタポレータ付きコントローラ基底 (NiSingleInterpController)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiSingleInterpController {
    pub ctlr: NiTimeController,
    pub interpolator: i32,
}

impl NiSingleInterpController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiSingleInterpController {
            ctlr: NiTimeController::read(reader)?,
            interpolator: reader.read_i32::<LittleEndian>()?,
        })
    }
}

/// モディファイア名で対象を指定するインタポレータコントローラ群の共通形
/// (NiPSysModifierActiveCtlr / NiPSysEmitterSpeedCtlr /
///  NiPSysGravityStrengthCtlr / NiPSysEmitterLifeSpanCtlr /
///  NiPSysEmitterInitialRadiusCtlr / NiPSysEmitterDeclinationVarCtlr /
///  NiPSysEmitterPlanarAngleVarCtlr は全てこの形)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysTargetedInterpCtlr {
    pub ctlr: NiSingleInterpController,
    /// 対象モディファイア名 (文字列プールインデックス)
    pub modifier_name_index: u32,
}

impl NiPSysTargetedInterpCtlr {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysTargetedInterpCtlr {
            ctlr: NiSingleInterpController::read(reader)?,
            modifier_name_index: reader.read_u32::<LittleEndian>()?,
        })
    }
}

/// パーティクル更新コントローラ (インタポレータなし)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysUpdateCtlr {
    pub ctlr: NiTimeController,
}

impl NiPSysUpdateCtlr {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysUpdateCtlr {
            ctlr: NiTimeController::read(reader)?,
        })
    }
}

/// エミッタコントローラ (可視性インタポレータ付き)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysEmitterCtlr {
    pub ctlr: NiSingleInterpController,
    pub modifier_name_index: u32,
    pub visibility_interpolator: i32,
}

impl NiPSysEmitterCtlr {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Self::load_binary(reader)
    }

    /// Load body: the base (modifier-controller) load, followed by the
    /// stream-state reset. Nothing else is read by this block's load.
    fn load_binary<R: Read>(reader: &mut R) -> io::Result<Self> {
        let loaded = Self::load_binary_base(reader)?;
        reset_stream_state();
        Ok(loaded)
    }

    /// Base-class load: the single-interpolator controller part, the
    /// target modifier name, and the visibility interpolator reference,
    /// in stream order.
    fn load_binary_base<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysEmitterCtlr {
            ctlr: NiSingleInterpController::read(reader)?,
            modifier_name_index: reader.read_u32::<LittleEndian>()?,
            visibility_interpolator: reader.read_i32::<LittleEndian>()?,
        })
    }
}

/// Stream-state reset step: the plain byte reader used by the block
/// readers carries no per-stream state, so there is no state to clear
/// and no bytes are consumed; the read position is left as the base
/// load advanced it.
fn reset_stream_state() {}

/// 複数ターゲットエミッタコントローラ (BSMasterParticleSystem 用)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSPSysMultiTargetEmitterCtlr {
    pub ctlr: NiSingleInterpController,
    pub modifier_name_index: u32,
    pub visibility_interpolator: i32,
    pub max_emitters: u16,
    pub master_particle_system: i32,
}

impl BSPSysMultiTargetEmitterCtlr {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSPSysMultiTargetEmitterCtlr {
            ctlr: NiSingleInterpController::read(reader)?,
            modifier_name_index: reader.read_u32::<LittleEndian>()?,
            visibility_interpolator: reader.read_i32::<LittleEndian>()?,
            max_emitters: reader.read_u16::<LittleEndian>()?,
            master_particle_system: reader.read_i32::<LittleEndian>()?,
        })
    }
}

/// ライト色コントローラ。target_color は LightColor 列挙 (u16):
/// 0 = Diffuse, 1 = Specular (nif.xml `LightColor`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiLightColorController {
    pub ctlr: NiSingleInterpController,
    pub target_color: u16,
}

impl NiLightColorController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiLightColorController {
            ctlr: NiSingleInterpController::read(reader)?,
            target_color: reader.read_u16::<LittleEndian>()?,
        })
    }
}

/// ライト減衰 (Dimmer) コントローラ。
#[derive(Clone, Debug, PartialEq)]
pub struct NiLightDimmerController {
    pub ctlr: NiSingleInterpController,
}

impl NiLightDimmerController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiLightDimmerController {
            ctlr: NiSingleInterpController::read(reader)?,
        })
    }
}

// ---------------------------------------------------------------------------
// インタポレータとキーデータ
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct NiFloatInterpolator {
    pub value: f32,
    pub data: i32,
}

impl NiFloatInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiFloatInterpolator {
            value: reader.read_f32::<LittleEndian>()?,
            data: reader.read_i32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiBoolInterpolator {
    pub value: bool,
    pub data: i32,
}

impl NiBoolInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiBoolInterpolator {
            value: read_bool(reader)?,
            data: reader.read_i32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPoint3Interpolator {
    pub value: Vector3,
    pub data: i32,
}

impl NiPoint3Interpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPoint3Interpolator {
            value: Vector3::read(reader)?,
            data: reader.read_i32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiColorInterpolator {
    pub value: Color4,
    pub data: i32,
}

impl NiColorInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiColorInterpolator {
            value: Color4::read(reader)?,
            data: reader.read_i32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiFloatData {
    pub data: KeyGroup<f32>,
}

impl NiFloatData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiFloatData {
            data: KeyGroup::<f32>::read(reader)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiBoolData {
    pub data: KeyGroup<bool>,
}

impl NiBoolData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiBoolData {
            data: KeyGroup::<bool>::read(reader)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPosData {
    pub data: KeyGroup<Vector3>,
}

impl NiPosData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPosData {
            data: KeyGroup::<Vector3>::read(reader)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiColorData {
    pub data: KeyGroup<Color4>,
}

impl NiColorData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiColorData {
            data: KeyGroup::<Color4>::read(reader)?,
        })
    }
}

// ---------------------------------------------------------------------------
// モディファイア基底とエミッタ
// ---------------------------------------------------------------------------

/// パーティクルモディファイア基底 (NiPSysModifier)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysModifier {
    /// 名前 (文字列プールインデックス)
    pub name_index: u32,
    /// NiPSysModifierOrder (u32)
    pub order: u32,
    /// 対象 NiParticleSystem へのポインタ参照
    pub target: i32,
    pub active: bool,
}

impl NiPSysModifier {
    /// 正典の IsEqual 相当: 名前・順序・有効フラグを比較する
    /// (対象システム参照は比較対象に含まない)。
    pub fn is_equal(&self, other: &Self) -> bool {
        self.name_index == other.name_index
            && self.order == other.order
            && self.active == other.active
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysModifier {
            name_index: reader.read_u32::<LittleEndian>()?,
            order: reader.read_u32::<LittleEndian>()?,
            target: reader.read_i32::<LittleEndian>()?,
            active: read_bool(reader)?,
        })
    }
}

/// エミッタ共通部 (NiPSysEmitter)。角度はラジアン。
#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysEmitterCore {
    pub modifier: NiPSysModifier,
    pub speed: f32,
    pub speed_variation: f32,
    pub declination: f32,
    pub declination_variation: f32,
    pub planar_angle: f32,
    pub planar_angle_variation: f32,
    pub initial_color: Color4,
    pub initial_radius: f32,
    pub radius_variation: f32,
    pub life_span: f32,
    pub life_span_variation: f32,
    // 注: nif.xml の "Unknown QQSpeed Floats" は QQSpeed 変種専用で、
    // FO3 (20.2.0.7) の実データには存在しない (全エミッタ種で -8 バイトを
    // 実測確認済み)。そのため読み取らない。
}

impl NiPSysEmitterCore {
    /// 正典の IsEqual 相当: モディファイア基底と全エミッタ共通値を比較する。
    pub fn is_equal(&self, other: &Self) -> bool {
        self.modifier.is_equal(&other.modifier)
            && self.speed == other.speed
            && self.speed_variation == other.speed_variation
            && self.declination == other.declination
            && self.declination_variation == other.declination_variation
            && self.planar_angle == other.planar_angle
            && self.planar_angle_variation == other.planar_angle_variation
            && self.initial_color == other.initial_color
            && self.initial_radius == other.initial_radius
            && self.radius_variation == other.radius_variation
            && self.life_span == other.life_span
            && self.life_span_variation == other.life_span_variation
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysEmitterCore {
            modifier: NiPSysModifier::read(reader)?,
            speed: reader.read_f32::<LittleEndian>()?,
            speed_variation: reader.read_f32::<LittleEndian>()?,
            declination: reader.read_f32::<LittleEndian>()?,
            declination_variation: reader.read_f32::<LittleEndian>()?,
            planar_angle: reader.read_f32::<LittleEndian>()?,
            planar_angle_variation: reader.read_f32::<LittleEndian>()?,
            initial_color: Color4::read(reader)?,
            initial_radius: reader.read_f32::<LittleEndian>()?,
            radius_variation: reader.read_f32::<LittleEndian>()?,
            life_span: reader.read_f32::<LittleEndian>()?,
            life_span_variation: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysBoxEmitter {
    pub core: NiPSysEmitterCore,
    pub emitter_object: i32,
    pub width: f32,
    pub height: f32,
    pub depth: f32,
}

/// 単一ブロックリンクの有無一致 + 解決済みサブオブジェクト一致:
/// リンク -1 が無し。両側で有無が一致しなければ不一致、両側に
/// ある場合は `sub_is_equal` が解決済みペアの一致を判定する。
fn linked_is_equal(a: i32, b: i32, sub_is_equal: &dyn Fn(i32, i32) -> bool) -> bool {
    let a_present = a >= 0;
    if a_present != (b >= 0) {
        return false;
    }
    !a_present || sub_is_equal(a, b)
}

impl NiPSysBoxEmitter {
    /// 正典の IsEqual 相当: 基底の一致、エミッタオブジェクトの
    /// 有無のみの一致 (解決済みオブジェクト自体は比較しない)、
    /// 幅・高さ・奥行きの順に比較する。
    pub fn is_equal(&self, other: &Self) -> bool {
        self.core.is_equal(&other.core)
            && (self.emitter_object >= 0) == (other.emitter_object >= 0)
            && self.width == other.width
            && self.height == other.height
            && self.depth == other.depth
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysBoxEmitter {
            core: NiPSysEmitterCore::read(reader)?,
            emitter_object: reader.read_i32::<LittleEndian>()?,
            width: reader.read_f32::<LittleEndian>()?,
            height: reader.read_f32::<LittleEndian>()?,
            depth: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysCylinderEmitter {
    pub core: NiPSysEmitterCore,
    pub emitter_object: i32,
    pub radius: f32,
    pub height: f32,
}

impl NiPSysCylinderEmitter {
    /// 正典の IsEqual 相当: 基底の一致とエミッタオブジェクトの有無
    /// (リンク -1 が無し) の一致に加えて半径と高さを比較する。
    pub fn is_equal(&self, other: &Self) -> bool {
        self.core.is_equal(&other.core)
            && (self.emitter_object >= 0) == (other.emitter_object >= 0)
            && self.radius == other.radius
            && self.height == other.height
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysCylinderEmitter {
            core: NiPSysEmitterCore::read(reader)?,
            emitter_object: reader.read_i32::<LittleEndian>()?,
            radius: reader.read_f32::<LittleEndian>()?,
            height: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysSphereEmitter {
    pub core: NiPSysEmitterCore,
    pub emitter_object: i32,
    pub radius: f32,
}

impl NiPSysSphereEmitter {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysSphereEmitter {
            core: NiPSysEmitterCore::read(reader)?,
            emitter_object: reader.read_i32::<LittleEndian>()?,
            radius: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysMeshEmitter {
    pub core: NiPSysEmitterCore,
    pub emitter_meshes: Vec<i32>,
    /// VelocityType 列挙 (u32)
    pub initial_velocity_type: u32,
    /// EmitFrom 列挙 (u32)
    pub emission_type: u32,
    pub emission_axis: Vector3,
}

impl NiPSysMeshEmitter {
    /// Canon equivalence: base equality, emitter-object presence,
    /// equal mesh count, then per mesh a presence match and the
    /// resolved sub-object equality supplied by `mesh_is_equal`
    /// (called only when both sides are present; a block link of -1
    /// is absent), then the velocity type, the emission type, and
    /// the emission axis (the canon axis compare is inverted, so
    /// equality is its negation).
    pub fn is_equal(
        &self,
        other: &Self,
        self_emitter_object_present: bool,
        other_emitter_object_present: bool,
        mesh_is_equal: &dyn Fn(i32, i32) -> bool,
    ) -> bool {
        if !self.core.is_equal(&other.core) {
            return false;
        }
        if self_emitter_object_present != other_emitter_object_present {
            return false;
        }
        if self.emitter_meshes.len() != other.emitter_meshes.len() {
            return false;
        }
        for (a, b) in self.emitter_meshes.iter().zip(other.emitter_meshes.iter()) {
            let a_present = *a >= 0;
            let b_present = *b >= 0;
            if a_present != b_present {
                return false;
            }
            if a_present && !mesh_is_equal(*a, *b) {
                return false;
            }
        }
        self.initial_velocity_type == other.initial_velocity_type
            && self.emission_type == other.emission_type
            && self.emission_axis == other.emission_axis
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let core = NiPSysEmitterCore::read(reader)?;
        let num = reader.read_u32::<LittleEndian>()? as usize;
        let emitter_meshes = read_refs(reader, num, "emitter meshes")?;
        Ok(NiPSysMeshEmitter {
            core,
            emitter_meshes,
            initial_velocity_type: reader.read_u32::<LittleEndian>()?,
            emission_type: reader.read_u32::<LittleEndian>()?,
            emission_axis: Vector3::read(reader)?,
        })
    }
}

// ---------------------------------------------------------------------------
// モディファイア群
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysAgeDeathModifier {
    pub modifier: NiPSysModifier,
    pub spawn_on_death: bool,
    pub spawn_modifier: i32,
}

impl NiPSysAgeDeathModifier {
    /// 正典の IsEqual 相当: モディファイア基底の一致、死亡時生成
    /// フラグ、生成モディファイアリンクの有無一致 + 解決済み
    /// サブオブジェクト一致 (`spawn_modifier_is_equal`) の順。
    pub fn is_equal(
        &self,
        other: &Self,
        spawn_modifier_is_equal: &dyn Fn(i32, i32) -> bool,
    ) -> bool {
        self.modifier.is_equal(&other.modifier)
            && self.spawn_on_death == other.spawn_on_death
            && linked_is_equal(
                self.spawn_modifier,
                other.spawn_modifier,
                spawn_modifier_is_equal,
            )
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysAgeDeathModifier {
            modifier: NiPSysModifier::read(reader)?,
            spawn_on_death: read_bool(reader)?,
            spawn_modifier: reader.read_i32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysPositionModifier {
    pub modifier: NiPSysModifier,
}

impl NiPSysPositionModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysPositionModifier {
            modifier: NiPSysModifier::read(reader)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysRotationModifier {
    pub modifier: NiPSysModifier,
    pub rotation_speed: f32,
    pub rotation_speed_variation: f32,
    pub rotation_angle: f32,
    pub rotation_angle_variation: f32,
    pub random_rot_speed_sign: bool,
    pub random_axis: bool,
    pub axis: Vector3,
}

impl NiPSysRotationModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysRotationModifier {
            modifier: NiPSysModifier::read(reader)?,
            rotation_speed: reader.read_f32::<LittleEndian>()?,
            rotation_speed_variation: reader.read_f32::<LittleEndian>()?,
            rotation_angle: reader.read_f32::<LittleEndian>()?,
            rotation_angle_variation: reader.read_f32::<LittleEndian>()?,
            random_rot_speed_sign: read_bool(reader)?,
            random_axis: read_bool(reader)?,
            axis: Vector3::read(reader)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysGrowFadeModifier {
    pub modifier: NiPSysModifier,
    pub grow_time: f32,
    pub grow_generation: u16,
    pub fade_time: f32,
    pub fade_generation: u16,
    /// Base Scale (FO3 世代のみ存在: since/until 20.2.0.7)
    pub base_scale: f32,
}

impl NiPSysGrowFadeModifier {
    /// 正典の IsEqual 相当: モディファイア基底の一致に続き、
    /// 成長時間、生成世代、フェード時間、基準スケール、
    /// フェード世代の順に比較する。
    pub fn is_equal(&self, other: &Self) -> bool {
        self.modifier.is_equal(&other.modifier)
            && self.grow_time == other.grow_time
            && self.grow_generation == other.grow_generation
            && self.fade_time == other.fade_time
            && self.base_scale == other.base_scale
            && self.fade_generation == other.fade_generation
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysGrowFadeModifier {
            modifier: NiPSysModifier::read(reader)?,
            grow_time: reader.read_f32::<LittleEndian>()?,
            grow_generation: reader.read_u16::<LittleEndian>()?,
            fade_time: reader.read_f32::<LittleEndian>()?,
            fade_generation: reader.read_u16::<LittleEndian>()?,
            base_scale: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysDragModifier {
    pub modifier: NiPSysModifier,
    pub drag_object: i32,
    pub drag_axis: Vector3,
    pub percentage: f32,
    pub range: f32,
    pub range_falloff: f32,
}

impl NiPSysDragModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysDragModifier {
            modifier: NiPSysModifier::read(reader)?,
            drag_object: reader.read_i32::<LittleEndian>()?,
            drag_axis: Vector3::read(reader)?,
            percentage: reader.read_f32::<LittleEndian>()?,
            range: reader.read_f32::<LittleEndian>()?,
            range_falloff: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysGravityModifier {
    pub modifier: NiPSysModifier,
    pub gravity_object: i32,
    pub gravity_axis: Vector3,
    pub decay: f32,
    pub strength: f32,
    /// ForceType 列挙 (u32): 0 = Wind, 1 = Point
    pub force_type: u32,
    pub turbulence: f32,
    pub turbulence_scale: f32,
    /// World Aligned (nif.xml: vercond !#NI_BS_LTE_16# — FO3 では存在する)
    pub world_aligned: bool,
}

impl NiPSysGravityModifier {
    /// 正典の IsEqual 相当: モディファイア基底の一致、重力
    /// オブジェクトリンクの有無一致 + 解決済みサブオブジェクト
    /// 一致 (`gravity_object_is_equal`)、重力軸、減衰、強さ、
    /// 力の種類、乱流、乱流スケール、ワールド整列の順に比較する。
    pub fn is_equal(
        &self,
        other: &Self,
        gravity_object_is_equal: &dyn Fn(i32, i32) -> bool,
    ) -> bool {
        self.modifier.is_equal(&other.modifier)
            && linked_is_equal(
                self.gravity_object,
                other.gravity_object,
                gravity_object_is_equal,
            )
            && self.gravity_axis == other.gravity_axis
            && self.decay == other.decay
            && self.strength == other.strength
            && self.force_type == other.force_type
            && self.turbulence == other.turbulence
            && self.turbulence_scale == other.turbulence_scale
            && self.world_aligned == other.world_aligned
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysGravityModifier {
            modifier: NiPSysModifier::read(reader)?,
            gravity_object: reader.read_i32::<LittleEndian>()?,
            gravity_axis: Vector3::read(reader)?,
            decay: reader.read_f32::<LittleEndian>()?,
            strength: reader.read_f32::<LittleEndian>()?,
            force_type: reader.read_u32::<LittleEndian>()?,
            turbulence: reader.read_f32::<LittleEndian>()?,
            turbulence_scale: reader.read_f32::<LittleEndian>()?,
            world_aligned: read_bool(reader)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysSpawnModifier {
    pub modifier: NiPSysModifier,
    pub num_spawn_generations: u16,
    pub percentage_spawned: f32,
    pub min_num_to_spawn: u16,
    pub max_num_to_spawn: u16,
    pub spawn_speed_variation: f32,
    pub spawn_dir_variation: f32,
    pub life_span: f32,
    pub life_span_variation: f32,
}

impl NiPSysSpawnModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysSpawnModifier {
            modifier: NiPSysModifier::read(reader)?,
            num_spawn_generations: reader.read_u16::<LittleEndian>()?,
            percentage_spawned: reader.read_f32::<LittleEndian>()?,
            min_num_to_spawn: reader.read_u16::<LittleEndian>()?,
            max_num_to_spawn: reader.read_u16::<LittleEndian>()?,
            spawn_speed_variation: reader.read_f32::<LittleEndian>()?,
            spawn_dir_variation: reader.read_f32::<LittleEndian>()?,
            life_span: reader.read_f32::<LittleEndian>()?,
            life_span_variation: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysBoundUpdateModifier {
    pub modifier: NiPSysModifier,
    pub update_skip: u16,
}

impl NiPSysBoundUpdateModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysBoundUpdateModifier {
            modifier: NiPSysModifier::read(reader)?,
            update_skip: reader.read_u16::<LittleEndian>()?,
        })
    }
}

/// 色・フェードモディファイア。パーセント系フィールドの格納順は nif.xml の
/// 定義順 (Color N End Percent が Start Percent より先) に従う。
#[derive(Clone, Debug, PartialEq)]
pub struct BSPSysSimpleColorModifier {
    pub modifier: NiPSysModifier,
    pub fade_in_percent: f32,
    pub fade_out_percent: f32,
    pub color1_end_percent: f32,
    pub color1_start_percent: f32,
    pub color2_end_percent: f32,
    pub color2_start_percent: f32,
    pub colors: [Color4; 3],
}

impl BSPSysSimpleColorModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSPSysSimpleColorModifier {
            modifier: NiPSysModifier::read(reader)?,
            fade_in_percent: reader.read_f32::<LittleEndian>()?,
            fade_out_percent: reader.read_f32::<LittleEndian>()?,
            color1_end_percent: reader.read_f32::<LittleEndian>()?,
            color1_start_percent: reader.read_f32::<LittleEndian>()?,
            color2_end_percent: reader.read_f32::<LittleEndian>()?,
            color2_start_percent: reader.read_f32::<LittleEndian>()?,
            colors: [
                Color4::read(reader)?,
                Color4::read(reader)?,
                Color4::read(reader)?,
            ],
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysBombModifier {
    pub modifier: NiPSysModifier,
    pub bomb_object: i32,
    pub bomb_axis: Vector3,
    pub decay: f32,
    pub delta_v: f32,
    /// DecayType 列挙 (u32)
    pub decay_type: u32,
    /// SymmetryType 列挙 (u32)
    pub symmetry_type: u32,
}

impl NiPSysBombModifier {
    /// 正典の IsEqual 相当: モディファイア基底の一致、爆発
    /// オブジェクトリンクの有無一致 + 解決済みサブオブジェクト
    /// 一致 (`bomb_object_is_equal`)、爆発軸、減衰、速度変化、
    /// 減衰種別、対称種別の順に比較する。
    pub fn is_equal(&self, other: &Self, bomb_object_is_equal: &dyn Fn(i32, i32) -> bool) -> bool {
        self.modifier.is_equal(&other.modifier)
            && linked_is_equal(self.bomb_object, other.bomb_object, bomb_object_is_equal)
            && self.bomb_axis == other.bomb_axis
            && self.decay == other.decay
            && self.delta_v == other.delta_v
            && self.decay_type == other.decay_type
            && self.symmetry_type == other.symmetry_type
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysBombModifier {
            modifier: NiPSysModifier::read(reader)?,
            bomb_object: reader.read_i32::<LittleEndian>()?,
            bomb_axis: Vector3::read(reader)?,
            decay: reader.read_f32::<LittleEndian>()?,
            delta_v: reader.read_f32::<LittleEndian>()?,
            decay_type: reader.read_u32::<LittleEndian>()?,
            symmetry_type: reader.read_u32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BSPSysStripUpdateModifier {
    pub modifier: NiPSysModifier,
    pub update_delta_time: f32,
}

impl BSPSysStripUpdateModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSPSysStripUpdateModifier {
            modifier: NiPSysModifier::read(reader)?,
            update_delta_time: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BSWindModifier {
    pub modifier: NiPSysModifier,
    pub strength: f32,
}

impl BSWindModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSWindModifier {
            modifier: NiPSysModifier::read(reader)?,
            strength: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BSParentVelocityModifier {
    pub modifier: NiPSysModifier,
    pub damping: f32,
}

impl BSParentVelocityModifier {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSParentVelocityModifier {
            modifier: NiPSysModifier::read(reader)?,
            damping: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysColliderManager {
    pub modifier: NiPSysModifier,
    pub collider: i32,
}

impl NiPSysColliderManager {
    /// 正典の IsEqual 相当: モディファイア基底の一致に続き、
    /// 先頭コライダリンクの有無一致 + 解決済みサブオブジェクト
    /// 一致 (`collider_is_equal`) のみを比較する。
    pub fn is_equal(&self, other: &Self, collider_is_equal: &dyn Fn(i32, i32) -> bool) -> bool {
        self.modifier.is_equal(&other.modifier)
            && linked_is_equal(self.collider, other.collider, collider_is_equal)
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysColliderManager {
            modifier: NiPSysModifier::read(reader)?,
            collider: reader.read_i32::<LittleEndian>()?,
        })
    }
}

// ---------------------------------------------------------------------------
// コライダ (NiPSysModifier ではなく NiPSysCollider 基底)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysCollider {
    pub bounce: f32,
    pub spawn_on_collide: bool,
    pub die_on_collide: bool,
    pub spawn_modifier: i32,
    pub parent: i32,
    pub next_collider: i32,
    pub collider_object: i32,
}

impl NiPSysCollider {
    /// 正典の IsEqual 相当: 反発、衝突時生成、衝突時消滅、
    /// 生成モディファイアリンクの有無一致 + 解決済み
    /// サブオブジェクト一致 (`sub_is_equal`)、管理リンクの
    /// 有無のみの一致、次コライダリンクの有無一致 + 解決済み
    /// サブオブジェクト一致の順に比較する。衝突オブジェクト
    /// リンクは比較対象に含まない。
    pub fn is_equal(&self, other: &Self, sub_is_equal: &dyn Fn(i32, i32) -> bool) -> bool {
        self.bounce == other.bounce
            && self.spawn_on_collide == other.spawn_on_collide
            && self.die_on_collide == other.die_on_collide
            && linked_is_equal(self.spawn_modifier, other.spawn_modifier, sub_is_equal)
            && (self.parent >= 0) == (other.parent >= 0)
            && linked_is_equal(self.next_collider, other.next_collider, sub_is_equal)
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysCollider {
            bounce: reader.read_f32::<LittleEndian>()?,
            spawn_on_collide: read_bool(reader)?,
            die_on_collide: read_bool(reader)?,
            spawn_modifier: reader.read_i32::<LittleEndian>()?,
            parent: reader.read_i32::<LittleEndian>()?,
            next_collider: reader.read_i32::<LittleEndian>()?,
            collider_object: reader.read_i32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysPlanarCollider {
    pub collider: NiPSysCollider,
    pub width: f32,
    pub height: f32,
    pub x_axis: Vector3,
    pub y_axis: Vector3,
}

impl NiPSysPlanarCollider {
    /// 正典の IsEqual 相当: コライダ基底の一致に続き、衝突
    /// オブジェクトリンクの有無一致 + 解決済みサブオブジェクト
    /// 一致 (`sub_is_equal`)、幅、高さ、第 1 軸、第 2 軸の順に
    /// 比較する。
    pub fn is_equal(&self, other: &Self, sub_is_equal: &dyn Fn(i32, i32) -> bool) -> bool {
        self.collider.is_equal(&other.collider, sub_is_equal)
            && linked_is_equal(
                self.collider.collider_object,
                other.collider.collider_object,
                sub_is_equal,
            )
            && self.width == other.width
            && self.height == other.height
            && self.x_axis == other.x_axis
            && self.y_axis == other.y_axis
    }

    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysPlanarCollider {
            collider: NiPSysCollider::read(reader)?,
            width: reader.read_f32::<LittleEndian>()?,
            height: reader.read_f32::<LittleEndian>()?,
            x_axis: Vector3::read(reader)?,
            y_axis: Vector3::read(reader)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysSphericalCollider {
    pub collider: NiPSysCollider,
    pub radius: f32,
}

impl NiPSysSphericalCollider {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPSysSphericalCollider {
            collider: NiPSysCollider::read(reader)?,
            radius: reader.read_f32::<LittleEndian>()?,
        })
    }
}

// ---------------------------------------------------------------------------
// パーティクルデータ (BS202 形式 — 実データで完全検証済み)
// ---------------------------------------------------------------------------

/// NiPSysData (BS202 / Fallout 3 形式)。
///
/// 重要: BS202 ではジオメトリ配列 (頂点・法線・色・UV) はファイルに格納され
/// ない。フラグと BS Max Vertices (容量) のみが残り、頂点バッファは実行時に
/// シミュレーションが生成する。Phase 10c プローブで全 906 件について
/// 「45 バイト固定部 + サブテクスチャオフセット配列」でサイズ完全一致を確認。
#[derive(Clone, Debug, PartialEq)]
pub struct NiPSysData {
    /// BS Max Vertices: パーティクル容量
    pub max_vertices: u16,
    pub has_vertices: bool,
    pub bs_data_flags: u16,
    pub has_normals: bool,
    pub bounding_sphere: BoundingSphere,
    pub has_vertex_colors: bool,
    pub has_radii: bool,
    pub num_active: u16,
    pub has_sizes: bool,
    pub has_rotations: bool,
    pub has_rotation_angles: bool,
    pub has_rotation_axes: bool,
    pub has_texture_indices: bool,
    /// 256 は「オフセットなし」のセンチネル (nif.xml 注記 + 実データ一致)
    pub num_subtexture_offsets: u16,
    pub subtexture_offsets: Vec<Vector4>,
}

impl NiPSysData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let _group_id = reader.read_i32::<LittleEndian>()?;
        let max_vertices = reader.read_u16::<LittleEndian>()?;
        let _keep_flags = reader.read_u8()?;
        let _compress_flags = reader.read_u8()?;
        let has_vertices = read_bool(reader)?;
        // BS202: 頂点配列は格納されない
        let bs_data_flags = reader.read_u16::<LittleEndian>()?;
        let has_normals = read_bool(reader)?;
        // BS202: 法線・タンジェント配列は格納されない
        let bounding_sphere = BoundingSphere::read(reader)?;
        let has_vertex_colors = read_bool(reader)?;
        // BS202: 頂点カラー・UV 配列は格納されない
        let _consistency_flags = reader.read_u16::<LittleEndian>()?;
        let _additional_data = reader.read_i32::<LittleEndian>()?;

        let has_radii = read_bool(reader)?;
        let num_active = reader.read_u16::<LittleEndian>()?;
        let has_sizes = read_bool(reader)?;
        let has_rotations = read_bool(reader)?;
        let has_rotation_angles = read_bool(reader)?;
        let has_rotation_axes = read_bool(reader)?;
        let has_texture_indices = read_bool(reader)?;
        let num_subtexture_offsets = reader.read_u16::<LittleEndian>()?;
        let stored = if num_subtexture_offsets == 256 {
            0
        } else {
            num_subtexture_offsets as usize
        };
        if stored > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("subtexture offsets too large: {}", stored),
            ));
        }
        let mut subtexture_offsets = Vec::with_capacity(stored);
        for _ in 0..stored {
            subtexture_offsets.push(Vector4::read(reader)?);
        }

        Ok(NiPSysData {
            max_vertices,
            has_vertices,
            bs_data_flags,
            has_normals,
            bounding_sphere,
            has_vertex_colors,
            has_radii,
            num_active,
            has_sizes,
            has_rotations,
            has_rotation_angles,
            has_rotation_axes,
            has_texture_indices,
            num_subtexture_offsets,
            subtexture_offsets,
        })
    }
}

/// ストリップパーティクルデータ。NiPSysData の後にストリップ描画用
/// フィールドが続く (実データ 14/14 件で末尾 11 バイトを確認)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSStripPSysData {
    pub data: NiPSysData,
    pub max_point_count: u16,
    pub start_cap_size: f32,
    pub end_cap_size: f32,
    pub do_z_prepass: bool,
}

impl BSStripPSysData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSStripPSysData {
            data: NiPSysData::read(reader)?,
            max_point_count: reader.read_u16::<LittleEndian>()?,
            start_cap_size: reader.read_f32::<LittleEndian>()?,
            end_cap_size: reader.read_f32::<LittleEndian>()?,
            do_z_prepass: read_bool(reader)?,
        })
    }
}

// ---------------------------------------------------------------------------
// パーティクルシステムノード
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct NiParticleSystem {
    pub geom: NiGeometry,
    /// true ならパーティクルはワールド空間に生まれる
    pub world_space: bool,
    pub modifiers: Vec<i32>,
}

impl NiParticleSystem {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let mut system = Self::load_binary(reader)?;
        let num = reader.read_u32::<LittleEndian>()? as usize;
        system.modifiers = read_refs(reader, num, "modifiers")?;
        Ok(system)
    }

    /// Load body: the base (geometry) load, then the world-space
    /// flag is read through the stream (one byte, advancing the
    /// read position by the amount read) and stored, and the
    /// stream state is reset. The modifier list is loaded by the
    /// separate modifier load, not by this body.
    fn load_binary<R: Read>(reader: &mut R) -> io::Result<Self> {
        let geom = NiGeometry::read(reader)?;
        let world_space = read_bool(reader)?;
        reset_stream_state();
        Ok(NiParticleSystem {
            geom,
            world_space,
            modifiers: Vec::new(),
        })
    }
}

/// ストリップパーティクルシステム。NiParticleSystem を継承する
/// (nif.xml: BSStripParticleSystem inherit=NiParticleSystem)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSStripParticleSystem {
    pub system: NiParticleSystem,
}

impl BSStripParticleSystem {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSStripParticleSystem {
            system: NiParticleSystem::read(reader)?,
        })
    }
}

/// 複数パーティクルシステムのマスター (爆発等の複合エフェクト)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSMasterParticleSystem {
    pub node: NiNode,
    pub max_emitter_objects: u16,
    pub particle_systems: Vec<i32>,
}

impl BSMasterParticleSystem {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let node = NiNode::read(reader)?;
        let max_emitter_objects = reader.read_u16::<LittleEndian>()?;
        let num = reader.read_u32::<LittleEndian>()? as usize;
        let particle_systems = read_refs(reader, num, "particle systems")?;
        Ok(BSMasterParticleSystem {
            node,
            max_emitter_objects,
            particle_systems,
        })
    }
}

// ---------------------------------------------------------------------------
// ビルボード / ライト / デカール
// ---------------------------------------------------------------------------

/// カメラ方向を向くノード。billboard_mode は BillboardMode 列挙 (u16):
/// 0 = ALWAYS_FACE_CAMERA, 1 = ROTATE_ABOUT_UP, 2 = RIGID_FACE_CAMERA,
/// 3 = ALWAYS_FACE_CENTER, 4 = RIGID_FACE_CENTER,
/// 5 = ROTATE_ABOUT_UP2, 6 = SCREEN_ALIGNED (nif.xml)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiBillboardNode {
    pub node: NiNode,
    pub billboard_mode: u16,
}

impl NiBillboardNode {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiBillboardNode {
            node: NiNode::read(reader)?,
            billboard_mode: reader.read_u16::<LittleEndian>()?,
        })
    }
}

/// 動的エフェクト基底 (NiDynamicEffect): NiAVObject の後に
/// Switch State (bool) + 影響ノード参照リストが続く。
#[derive(Clone, Debug, PartialEq)]
pub struct NiDynamicEffect {
    pub av: NiAVObject,
    pub switch_state: bool,
    pub affected_nodes: Vec<i32>,
}

impl NiDynamicEffect {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let av = NiAVObject::read(reader)?;
        let switch_state = read_bool(reader)?;
        let num = reader.read_u32::<LittleEndian>()? as usize;
        let affected_nodes = read_refs(reader, num, "affected nodes")?;
        Ok(NiDynamicEffect {
            av,
            switch_state,
            affected_nodes,
        })
    }
}

/// NIF 内ライト基底 (NiLight) の共通部。
#[derive(Clone, Debug, PartialEq)]
pub struct NiLightFields {
    pub dimmer: f32,
    pub ambient_color: Color3,
    pub diffuse_color: Color3,
    pub specular_color: Color3,
}

impl NiLightFields {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiLightFields {
            dimmer: reader.read_f32::<LittleEndian>()?,
            ambient_color: Color3::read(reader)?,
            diffuse_color: Color3::read(reader)?,
            specular_color: Color3::read(reader)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiPointLight {
    pub effect: NiDynamicEffect,
    pub light: NiLightFields,
    pub constant_attenuation: f32,
    pub linear_attenuation: f32,
    pub quadratic_attenuation: f32,
}

impl NiPointLight {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPointLight {
            effect: NiDynamicEffect::read(reader)?,
            light: NiLightFields::read(reader)?,
            constant_attenuation: reader.read_f32::<LittleEndian>()?,
            linear_attenuation: reader.read_f32::<LittleEndian>()?,
            quadratic_attenuation: reader.read_f32::<LittleEndian>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NiAmbientLight {
    pub effect: NiDynamicEffect,
    pub light: NiLightFields,
}

impl NiAmbientLight {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiAmbientLight {
            effect: NiDynamicEffect::read(reader)?,
            light: NiLightFields::read(reader)?,
        })
    }
}

/// デカール配置ベクトル群 (DecalVectorArray)。
#[derive(Clone, Debug, PartialEq)]
pub struct DecalVectorArray {
    pub points: Vec<Vector3>,
    pub normals: Vec<Vector3>,
}

impl DecalVectorArray {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let num = reader.read_u16::<LittleEndian>()? as usize;
        if num > 65536 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("decal vectors too large: {}", num),
            ));
        }
        let mut points = Vec::with_capacity(num);
        for _ in 0..num {
            points.push(Vector3::read(reader)?);
        }
        let mut normals = Vec::with_capacity(num);
        for _ in 0..num {
            normals.push(Vector3::read(reader)?);
        }
        Ok(DecalVectorArray { points, normals })
    }
}

/// デカール配置データ (壁・地面へのデカール投影用ベクトル列)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSDecalPlacementVectorExtraData {
    /// 名前 (文字列プールインデックス)
    pub name_index: u32,
    pub float_data: f32,
    pub vector_blocks: Vec<DecalVectorArray>,
}

impl BSDecalPlacementVectorExtraData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let float_data = reader.read_f32::<LittleEndian>()?;
        let num = reader.read_u16::<LittleEndian>()? as usize;
        if num > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("decal vector blocks too large: {}", num),
            ));
        }
        let mut vector_blocks = Vec::with_capacity(num);
        for _ in 0..num {
            vector_blocks.push(DecalVectorArray::read(reader)?);
        }
        Ok(BSDecalPlacementVectorExtraData {
            name_index,
            float_data,
            vector_blocks,
        })
    }
}

// ---------------------------------------------------------------------------
// 追加ノード型 (Phase 10c): 走査が子を辿れるよう NiNode 派生を型付きにする
// ---------------------------------------------------------------------------

/// 複数バウンド付きノード (カリング用)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSMultiBoundNode {
    pub node: NiNode,
    pub multi_bound: i32,
}

impl BSMultiBoundNode {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSMultiBoundNode {
            node: NiNode::read(reader)?,
            multi_bound: reader.read_i32::<LittleEndian>()?,
        })
    }
}

/// アルファソート順序付きノード。
#[derive(Clone, Debug, PartialEq)]
pub struct BSOrderedNode {
    pub node: NiNode,
    pub alpha_sort_bound: Vector4,
    pub static_bound: bool,
}

impl BSOrderedNode {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSOrderedNode {
            node: NiNode::read(reader)?,
            alpha_sort_bound: Vector4::read(reader)?,
            static_bound: read_bool(reader)?,
        })
    }
}

/// 値付きノード (スクリプト/アニメーション連動)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSValueNode {
    pub node: NiNode,
    pub value: u32,
    /// BSValueNodeFlags (u8)
    pub value_node_flags: u8,
}

impl BSValueNode {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSValueNode {
            node: NiNode::read(reader)?,
            value: reader.read_u32::<LittleEndian>()?,
            value_node_flags: reader.read_u8()?,
        })
    }
}

/// 破片・爆発系ノードの共通尾部 (Min/Max/Current)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSBlastNode {
    pub node: NiNode,
    pub min: u8,
    pub max: u8,
    pub current: u8,
}

impl BSBlastNode {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSBlastNode {
            node: NiNode::read(reader)?,
            min: reader.read_u8()?,
            max: reader.read_u8()?,
            current: reader.read_u8()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BSDebrisNode {
    pub node: NiNode,
    pub min: u8,
    pub max: u8,
    pub current: u8,
}

impl BSDebrisNode {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSDebrisNode {
            node: NiNode::read(reader)?,
            min: reader.read_u8()?,
            max: reader.read_u8()?,
            current: reader.read_u8()?,
        })
    }
}

/// セグメント化された三角形シェイプのセグメント記述 (FO3 形式)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSGeometrySegmentData {
    pub flags: u8,
    pub start_index: u32,
    pub num_primitives: u32,
}

impl BSGeometrySegmentData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSGeometrySegmentData {
            flags: reader.read_u8()?,
            start_index: reader.read_u32::<LittleEndian>()?,
            num_primitives: reader.read_u32::<LittleEndian>()?,
        })
    }
}

/// セグメント化された三角形シェイプ (身体部位分割など)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSSegmentedTriShape {
    pub geom: NiGeometry,
    pub segments: Vec<BSGeometrySegmentData>,
}

impl BSSegmentedTriShape {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let geom = NiGeometry::read(reader)?;
        let num = reader.read_u32::<LittleEndian>()? as usize;
        if num > 65536 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("segments too large: {}", num),
            ));
        }
        let mut segments = Vec::with_capacity(num);
        for _ in 0..num {
            segments.push(BSGeometrySegmentData::read(reader)?);
        }
        Ok(BSSegmentedTriShape { geom, segments })
    }
}

/// フォグプロパティ (FO3 全体で 1 件のみ出現)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiFogProperty {
    pub net: NiObjectNET,
    /// FogFlags (u16)
    pub flags: u16,
    pub fog_depth: f32,
    pub fog_color: Color3,
}

impl NiFogProperty {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiFogProperty {
            net: NiObjectNET::read(reader)?,
            flags: reader.read_u16::<LittleEndian>()?,
            fog_depth: reader.read_f32::<LittleEndian>()?,
            fog_color: Color3::read(reader)?,
        })
    }
}

// ---------------------------------------------------------------------------
// Blend interpolators (NiBlendInterpolator family, BS202 layout).
// When the Manager Controlled flag (bit 0) is set, only the header and the
// stored value are serialized; the child items are attached at runtime.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct InterpBlendItem {
    pub interpolator: i32,
    pub weight: f32,
    pub normalized_weight: f32,
    pub priority: u8,
    pub ease_spinner: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NiBlendCore {
    pub flags: u8,
    pub weight_threshold: f32,
    pub items: Vec<InterpBlendItem>,
}

fn read_blend_core<R: Read>(reader: &mut R) -> io::Result<NiBlendCore> {
    let flags = reader.read_u8()?;
    let array_size = reader.read_u8()? as usize;
    let weight_threshold = reader.read_f32::<LittleEndian>()?;
    let mut items = Vec::new();
    if flags & 1 == 0 {
        let _interp_count = reader.read_u8()?;
        let _single_index = reader.read_u8()?;
        let _high_priority = reader.read_i8()?;
        let _next_high_priority = reader.read_i8()?;
        let _single_time = reader.read_f32::<LittleEndian>()?;
        let _high_weights_sum = reader.read_f32::<LittleEndian>()?;
        let _next_high_weights_sum = reader.read_f32::<LittleEndian>()?;
        let _high_ease_spinner = reader.read_f32::<LittleEndian>()?;
        for _ in 0..array_size {
            items.push(InterpBlendItem {
                interpolator: reader.read_i32::<LittleEndian>()?,
                weight: reader.read_f32::<LittleEndian>()?,
                normalized_weight: reader.read_f32::<LittleEndian>()?,
                priority: reader.read_u8()?,
                ease_spinner: reader.read_f32::<LittleEndian>()?,
            });
        }
    }
    Ok(NiBlendCore { flags, weight_threshold, items })
}

#[derive(Debug, Clone, PartialEq)]
pub struct NiBlendFloatInterpolator {
    pub blend: NiBlendCore,
    pub value: f32,
}

impl NiBlendFloatInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self { blend: read_blend_core(reader)?, value: reader.read_f32::<LittleEndian>()? })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NiBlendBoolInterpolator {
    pub blend: NiBlendCore,
    pub value: bool,
}

impl NiBlendBoolInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self { blend: read_blend_core(reader)?, value: read_bool(reader)? })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NiBlendPoint3Interpolator {
    pub blend: NiBlendCore,
    pub value: Vector3,
}

impl NiBlendPoint3Interpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self { blend: read_blend_core(reader)?, value: Vector3::read(reader)? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modifier(target: i32) -> NiPSysModifier {
        NiPSysModifier {
            name_index: 7,
            order: 3,
            target,
            active: true,
        }
    }

    fn always_equal(_a: i32, _b: i32) -> bool {
        true
    }

    fn never_equal(_a: i32, _b: i32) -> bool {
        false
    }

    fn grow_fade(target: i32) -> NiPSysGrowFadeModifier {
        NiPSysGrowFadeModifier {
            modifier: modifier(target),
            grow_time: 1.5,
            grow_generation: 2,
            fade_time: 0.5,
            fade_generation: 4,
            base_scale: 0.25,
        }
    }

    #[test]
    fn grow_fade_is_equal_excludes_target() {
        let a = grow_fade(10);
        let mut b = grow_fade(99);
        assert!(a.is_equal(&b));
        b.base_scale = 0.5;
        assert!(!a.is_equal(&b));
        b.base_scale = 0.25;
        b.fade_generation = 9;
        assert!(!a.is_equal(&b));
    }

    fn emitter_core(target: i32) -> NiPSysEmitterCore {
        NiPSysEmitterCore {
            modifier: modifier(target),
            speed: 1.0,
            speed_variation: 0.1,
            declination: 0.2,
            declination_variation: 0.3,
            planar_angle: 0.4,
            planar_angle_variation: 0.5,
            initial_color: Color4 {
                r: 1.0,
                g: 0.5,
                b: 0.25,
                a: 1.0,
            },
            initial_radius: 0.6,
            radius_variation: 0.7,
            life_span: 2.0,
            life_span_variation: 0.8,
        }
    }

    fn box_emitter(target: i32, emitter_object: i32) -> NiPSysBoxEmitter {
        NiPSysBoxEmitter {
            core: emitter_core(target),
            emitter_object,
            width: 1.0,
            height: 2.0,
            depth: 3.0,
        }
    }

    #[test]
    fn box_emitter_is_equal_compares_emitter_object_presence_only() {
        let a = box_emitter(10, 5);
        let mut b = box_emitter(99, 42);
        assert!(a.is_equal(&b));
        b.emitter_object = -1;
        assert!(!a.is_equal(&b));
        b = box_emitter(10, -1);
        let c = box_emitter(20, -1);
        assert!(b.is_equal(&c));
        b.width = 9.0;
        assert!(!b.is_equal(&c));
    }

    fn age_death(target: i32, spawn_modifier: i32) -> NiPSysAgeDeathModifier {
        NiPSysAgeDeathModifier {
            modifier: modifier(target),
            spawn_on_death: true,
            spawn_modifier,
        }
    }

    #[test]
    fn age_death_is_equal_resolves_spawn_modifier() {
        let a = age_death(10, 5);
        let mut b = age_death(99, 42);
        assert!(a.is_equal(&b, &always_equal));
        assert!(!a.is_equal(&b, &never_equal));
        b.spawn_modifier = -1;
        assert!(!a.is_equal(&b, &always_equal));
        b = age_death(10, -1);
        assert!(b.is_equal(&age_death(30, -1), &never_equal));
        b.spawn_on_death = false;
        assert!(!b.is_equal(&age_death(30, -1), &always_equal));
    }

    fn gravity(target: i32, gravity_object: i32) -> NiPSysGravityModifier {
        NiPSysGravityModifier {
            modifier: modifier(target),
            gravity_object,
            gravity_axis: Vector3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            },
            decay: 0.1,
            strength: 9.8,
            force_type: 1,
            turbulence: 0.2,
            turbulence_scale: 0.3,
            world_aligned: false,
        }
    }

    #[test]
    fn gravity_is_equal_resolves_gravity_object_and_excludes_target() {
        let a = gravity(10, 5);
        let mut b = gravity(99, 42);
        assert!(a.is_equal(&b, &always_equal));
        assert!(!a.is_equal(&b, &never_equal));
        b.gravity_object = -1;
        assert!(!a.is_equal(&b, &always_equal));
        b = gravity(10, 5);
        b.strength = 1.0;
        assert!(!a.is_equal(&b, &always_equal));
    }

    fn bomb(target: i32, bomb_object: i32) -> NiPSysBombModifier {
        NiPSysBombModifier {
            modifier: modifier(target),
            bomb_object,
            bomb_axis: Vector3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            decay: 0.4,
            delta_v: 2.5,
            decay_type: 0,
            symmetry_type: 1,
        }
    }

    #[test]
    fn bomb_is_equal_resolves_bomb_object_and_excludes_target() {
        let a = bomb(10, 5);
        let mut b = bomb(99, 42);
        assert!(a.is_equal(&b, &always_equal));
        assert!(!a.is_equal(&b, &never_equal));
        b.bomb_object = -1;
        assert!(!a.is_equal(&b, &always_equal));
        b = bomb(10, 5);
        b.decay = 9.0;
        assert!(!a.is_equal(&b, &always_equal));
    }

    fn collider_manager(target: i32, collider: i32) -> NiPSysColliderManager {
        NiPSysColliderManager {
            modifier: modifier(target),
            collider,
        }
    }

    #[test]
    fn collider_manager_is_equal_resolves_first_collider_and_excludes_target() {
        let a = collider_manager(10, 5);
        let mut b = collider_manager(99, 42);
        assert!(a.is_equal(&b, &always_equal));
        assert!(!a.is_equal(&b, &never_equal));
        b.collider = -1;
        assert!(!a.is_equal(&b, &always_equal));
        assert!(collider_manager(1, -1).is_equal(&collider_manager(2, -1), &never_equal));
    }

    fn collider() -> NiPSysCollider {
        NiPSysCollider {
            bounce: 0.5,
            spawn_on_collide: true,
            die_on_collide: false,
            spawn_modifier: 5,
            parent: 6,
            next_collider: 7,
            collider_object: 8,
        }
    }

    #[test]
    fn collider_is_equal_uses_presence_for_manager_and_skips_collider_object() {
        let a = collider();
        let mut b = collider();
        b.spawn_modifier = 50;
        b.parent = 60;
        b.next_collider = 70;
        b.collider_object = 80;
        assert!(a.is_equal(&b, &always_equal));
        assert!(!a.is_equal(&b, &never_equal));
        b.collider_object = -1;
        assert!(a.is_equal(&b, &always_equal));
        b.parent = -1;
        assert!(!a.is_equal(&b, &always_equal));
        b = collider();
        b.bounce = 1.5;
        assert!(!a.is_equal(&b, &always_equal));
    }

    fn planar() -> NiPSysPlanarCollider {
        NiPSysPlanarCollider {
            collider: collider(),
            width: 2.0,
            height: 3.0,
            x_axis: Vector3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            y_axis: Vector3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        }
    }

    #[test]
    fn planar_collider_is_equal_resolves_collider_object() {
        let a = planar();
        let mut b = planar();
        b.collider.spawn_modifier = 50;
        b.collider.parent = 60;
        b.collider.next_collider = 70;
        b.collider.collider_object = 80;
        assert!(a.is_equal(&b, &always_equal));
        assert!(!a.is_equal(&b, &never_equal));
        b.collider.collider_object = -1;
        assert!(!a.is_equal(&b, &always_equal));
        b = planar();
        b.width = 9.0;
        assert!(!a.is_equal(&b, &always_equal));
    }
}
