
// ---------------------------------------------------------------------------
// Phase 12-B additions: the remaining animation-family blocks.
// Layouts pinned from nif.xml (see per-struct citations); every layout is
// proven by exact size consumption over the full corpus (diff-harness
// nif mode, diff-harness-p12anim).
// ---------------------------------------------------------------------------

/// 可視性コントローラー。対象 NiAVObject の表示/非表示を bool インタポレータで駆動する。
///
/// 参照元: `references/nifxml/nif.xml:L3758` (`NiVisController`,
/// 継承: NiBoolInterpController -> NiSingleInterpController)。
/// `Data` フィールドは until 10.1.0.103 のため FO3 (20.2.0.7) では存在しない。
#[derive(Clone, Debug, PartialEq)]
pub struct NiVisController {
    pub ctlr: NiSingleInterpController,
}

impl NiVisController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiVisController {
            ctlr: NiSingleInterpController::read(reader)?,
        })
    }
}

/// タイムライン版 bool インタポレータ。レイアウトは `NiBoolInterpolator` と同一で、
/// 評価時にキー間の取りこぼしが無いことだけが意味的に異なる。
///
/// 参照元: `references/nifxml/nif.xml:L3287` (`NiBoolTimelineInterpolator`,
/// 継承: NiBoolInterpolator)
#[derive(Clone, Debug, PartialEq)]
pub struct NiBoolTimelineInterpolator {
    pub value: bool,
    /// キーフレームデータ (`NiBoolData`) への参照 (Ref)
    pub data: i32,
}

impl NiBoolTimelineInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let inner = NiBoolInterpolator::read(reader)?;
        Ok(NiBoolTimelineInterpolator {
            value: inner.value,
            data: inner.data,
        })
    }
}

/// Havok ブレンドコントローラー (skeleton.nif 専用)。
///
/// 参照元: `references/nifxml/nif.xml:L3927` (`bhkBlendController`,
/// 継承: NiTimeController)
#[derive(Clone, Debug, PartialEq)]
pub struct BhkBlendController {
    pub ctlr: NiTimeController,
    /// 常に 0 (nif.xml 注記)
    pub keys: u32,
}

impl BhkBlendController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BhkBlendController {
            ctlr: NiTimeController::read(reader)?,
            keys: reader.read_u32::<LittleEndian>()?,
        })
    }
}

/// Bスプラインインタポレータ基底 (NiBSplineInterpolator)。
///
/// 参照元: `references/nifxml/nif.xml:L3342` (`NiBSplineInterpolator`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NiBSplineInterpolatorBase {
    pub start_time: f32,
    pub stop_time: f32,
    /// `NiBSplineData` への参照 (Ref)
    pub spline_data: i32,
    /// `NiBSplineBasisData` への参照 (Ref)
    pub basis_data: i32,
}

impl NiBSplineInterpolatorBase {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiBSplineInterpolatorBase {
            start_time: reader.read_f32::<LittleEndian>()?,
            stop_time: reader.read_f32::<LittleEndian>()?,
            spline_data: reader.read_i32::<LittleEndian>()?,
            basis_data: reader.read_i32::<LittleEndian>()?,
        })
    }
}

/// 浮動小数点制御点を用いる Bスプライン トランスフォームインターポレーター。
///
/// 参照元: `references/nifxml/nif.xml:L4132` (`NiBSplineTransformInterpolator`,
/// 継承: NiBSplineInterpolator)
#[derive(Clone, Debug, PartialEq)]
pub struct NiBSplineTransformInterpolator {
    pub base: NiBSplineInterpolatorBase,
    /// デフォルト姿勢 / 固定トランスフォーム
    pub transform: NiQuatTransform,
    pub translation_handle: u32,
    pub rotation_handle: u32,
    pub scale_handle: u32,
}

impl NiBSplineTransformInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiBSplineTransformInterpolator {
            base: NiBSplineInterpolatorBase::read(reader)?,
            transform: NiQuatTransform::read(reader)?,
            translation_handle: reader.read_u32::<LittleEndian>()?,
            rotation_handle: reader.read_u32::<LittleEndian>()?,
            scale_handle: reader.read_u32::<LittleEndian>()?,
        })
    }
}

/// コンパクト制御点を用いる Bスプライン Point3 インターポレーター。
///
/// 参照元: `references/nifxml/nif.xml:L4126` (`NiBSplineCompPoint3Interpolator`,
/// 継承: NiBSplinePoint3Interpolator -> NiBSplineInterpolator)
#[derive(Clone, Debug, PartialEq)]
pub struct NiBSplineCompPoint3Interpolator {
    pub base: NiBSplineInterpolatorBase,
    /// カーブ未定義時の基礎値
    pub value: Vector3,
    pub handle: u32,
    pub position_offset: f32,
    pub position_half_range: f32,
}

impl NiBSplineCompPoint3Interpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiBSplineCompPoint3Interpolator {
            base: NiBSplineInterpolatorBase::read(reader)?,
            value: Vector3::read(reader)?,
            handle: reader.read_u32::<LittleEndian>()?,
            position_offset: reader.read_f32::<LittleEndian>()?,
            position_half_range: reader.read_f32::<LittleEndian>()?,
        })
    }
}

/// コンパクト制御点を用いる Bスプライン Float インターポレーター。
///
/// 参照元: `references/nifxml/nif.xml:L4114` (`NiBSplineCompFloatInterpolator`,
/// 継承: NiBSplineFloatInterpolator -> NiBSplineInterpolator)
#[derive(Clone, Debug, PartialEq)]
pub struct NiBSplineCompFloatInterpolator {
    pub base: NiBSplineInterpolatorBase,
    /// カーブ未定義時の基礎値
    pub value: f32,
    pub handle: u32,
    pub float_offset: f32,
    pub float_half_range: f32,
}

impl NiBSplineCompFloatInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiBSplineCompFloatInterpolator {
            base: NiBSplineInterpolatorBase::read(reader)?,
            value: reader.read_f32::<LittleEndian>()?,
            handle: reader.read_u32::<LittleEndian>()?,
            float_offset: reader.read_f32::<LittleEndian>()?,
            float_half_range: reader.read_f32::<LittleEndian>()?,
        })
    }
}

/// モーフターゲット 1 件分 (Morph 構造体)。
///
/// 参照元: `references/nifxml/nif.xml:L2253` (`Morph`)
/// FO3 (20.2.0.7) では Frame Name は文字列プールインデックス、
/// キーフレーム部 (until 10.1.0.0) と Legacy Weight (BSVER < 10) は存在しない。
#[derive(Clone, Debug, PartialEq)]
pub struct MorphTarget {
    /// フレーム名（文字列プールインデックス）
    pub frame_name_index: i32,
    /// 相対変位ベクトル列 (頂点数と同数)
    pub vectors: Vec<Vector3>,
}

impl MorphTarget {
    pub fn read<R: Read>(reader: &mut R, num_vertices: usize) -> io::Result<Self> {
        let frame_name_index = reader.read_i32::<LittleEndian>()?;
        let mut vectors = Vec::with_capacity(num_vertices);
        for _ in 0..num_vertices {
            vectors.push(Vector3::read(reader)?);
        }
        Ok(MorphTarget {
            frame_name_index,
            vectors,
        })
    }
}

/// ジオメトリモーフィングデータ。
///
/// 参照元: `references/nifxml/nif.xml:L4375` (`NiMorphData`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiMorphData {
    pub num_vertices: u32,
    /// 相対ターゲットフラグ (公式ファイルでは常に 1)
    pub relative_targets: u8,
    pub morphs: Vec<MorphTarget>,
}

impl NiMorphData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let num_morphs = reader.read_u32::<LittleEndian>()? as usize;
        let num_vertices = reader.read_u32::<LittleEndian>()?;
        let relative_targets = reader.read_u8()?;
        if num_morphs > 4096 || num_vertices > 1_000_000 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("NiMorphData counts too large: morphs={num_morphs} verts={num_vertices}"),
            ));
        }
        let mut morphs = Vec::with_capacity(num_morphs);
        for _ in 0..num_morphs {
            morphs.push(MorphTarget::read(reader, num_vertices as usize)?);
        }
        Ok(NiMorphData {
            num_vertices,
            relative_targets,
            morphs,
        })
    }
}

/// モーフインタポレータとウェイトの対応 (MorphWeight 構造体、8 バイト)。
///
/// 参照元: `references/nifxml/nif.xml:L2560` (`MorphWeight`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphWeight {
    /// インタポレータ (`NiFloatInterpolator` 等) への参照 (Ref)
    pub interpolator: i32,
    pub weight: f32,
}

impl MorphWeight {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(MorphWeight {
            interpolator: reader.read_i32::<LittleEndian>()?,
            weight: reader.read_f32::<LittleEndian>()?,
        })
    }
}

/// ジオメトリモーフィングコントローラー。
///
/// 参照元: `references/nifxml/nif.xml:L3624` (`NiGeomMorpherController`,
/// 継承: NiInterpController -> NiTimeController)
/// FO3 (20.2.0.7) では Interpolators 配列 (until 20.0.0.5) は無く、
/// Interpolator Weights (since 20.1.0.3) のみが存在する。
#[derive(Clone, Debug, PartialEq)]
pub struct NiGeomMorpherController {
    pub ctlr: NiTimeController,
    /// GeomMorpherFlags (u16): bit0 = 法線更新有効
    pub morpher_flags: u16,
    /// `NiMorphData` への参照 (Ref)
    pub data: i32,
    pub always_update: u8,
    pub interpolator_weights: Vec<MorphWeight>,
}

impl NiGeomMorpherController {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        // NiTimeController 基底 (NiInterpController は FO3 バージョンでは追加フィールドなし)
        let ctlr = NiTimeController::read(reader)?;
        let morpher_flags = reader.read_u16::<LittleEndian>()?;
        let data = reader.read_i32::<LittleEndian>()?;
        let always_update = reader.read_u8()?;
        let num_interpolators = reader.read_u32::<LittleEndian>()? as usize;
        if num_interpolators > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("NiGeomMorpherController interpolators too large: {num_interpolators}"),
            ));
        }
        let mut interpolator_weights = Vec::with_capacity(num_interpolators);
        for _ in 0..num_interpolators {
            interpolator_weights.push(MorphWeight::read(reader)?);
        }
        Ok(NiGeomMorpherController {
            ctlr,
            morpher_flags,
            data,
            always_update,
            interpolator_weights,
        })
    }
}

/// パスインタポレータ。オブジェクトを定義済みスプラインパスに沿って移動させる。
///
/// 参照元: `references/nifxml/nif.xml:L3270` (`NiPathInterpolator`,
/// 継承: NiKeyBasedInterpolator)
#[derive(Clone, Debug, PartialEq)]
pub struct NiPathInterpolator {
    /// PathFlags (u16): bit1 CurveTypeOpen, bit3 Bank, bit4 ConstantVelocity, bit5 Follow
    pub flags: u16,
    /// バンク方向 (-1 / 1)
    pub bank_dir: i32,
    /// 最大バンク角 (ラジアン)
    pub max_bank_angle: f32,
    pub smoothing: f32,
    /// 追従軸 (0=X, 1=Y, 2=Z)
    pub follow_axis: i16,
    /// パス位置データ (`NiPosData`) への参照 (Ref)
    pub path_data: i32,
    /// パーセントデータ (`NiFloatData`) への参照 (Ref)
    pub percent_data: i32,
}

impl NiPathInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(NiPathInterpolator {
            flags: reader.read_u16::<LittleEndian>()?,
            bank_dir: reader.read_i32::<LittleEndian>()?,
            max_bank_angle: reader.read_f32::<LittleEndian>()?,
            smoothing: reader.read_f32::<LittleEndian>()?,
            follow_axis: reader.read_i16::<LittleEndian>()?,
            path_data: reader.read_i32::<LittleEndian>()?,
            percent_data: reader.read_i32::<LittleEndian>()?,
        })
    }
}

/// トレッド変換 1 件分 (BSTreadTransform 構造体、68 バイト)。
///
/// 参照元: `references/nifxml/nif.xml:L6857` (`BSTreadTransform`)
#[derive(Clone, Debug, PartialEq)]
pub struct BSTreadTransform {
    /// 対象ノード名（文字列プールインデックス）
    pub name_index: i32,
    pub transform_1: NiQuatTransform,
    pub transform_2: NiQuatTransform,
}

impl BSTreadTransform {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(BSTreadTransform {
            name_index: reader.read_i32::<LittleEndian>()?,
            transform_1: NiQuatTransform::read(reader)?,
            transform_2: NiQuatTransform::read(reader)?,
        })
    }
}

/// トレッド (履帯) 変換インタポレータ。FloatData の値で Transform 1 / 2 間を補間する。
///
/// 参照元: `references/nifxml/nif.xml:L6864` (`BSTreadTransfInterpolator`)
#[derive(Clone, Debug, PartialEq)]
pub struct BSTreadTransfInterpolator {
    pub tread_transforms: Vec<BSTreadTransform>,
    /// 駆動スカラ (`NiFloatData`) への参照 (Ref)
    pub data: i32,
}

impl BSTreadTransfInterpolator {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let num = reader.read_u32::<LittleEndian>()? as usize;
        if num > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("BSTreadTransfInterpolator count too large: {num}"),
            ));
        }
        let mut tread_transforms = Vec::with_capacity(num);
        for _ in 0..num {
            tread_transforms.push(BSTreadTransform::read(reader)?);
        }
        let data = reader.read_i32::<LittleEndian>()?;
        Ok(BSTreadTransfInterpolator {
            tread_transforms,
            data,
        })
    }
}
