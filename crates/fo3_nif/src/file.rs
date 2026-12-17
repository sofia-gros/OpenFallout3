//! # NIF ファイル全体パーサー (NifFile)
//!
//! ヘッダーおよび全ブロックを安全にデシリアライズします。
//! 各ブロックは `block_sizes` に基づいて厳密に区切られてパースされるため、
//! 未対応ブロックが存在しても後続ブロックがずれることなく安全に読み切れます。

use crate::blocks::*;
use crate::header::{NifError, NifHeader};
use std::io::{BufRead, Cursor};

/// 完全な NIF ファイル表現構造体。
#[derive(Clone, Debug)]
pub struct NifFile {
    /// NIF ヘッダー
    pub header: NifHeader,
    /// ファイル内に含まれる全ブロックのリスト
    pub blocks: Vec<NifBlock>,
}

impl NifFile {
    /// バッファリーダーから NIF ファイル全体を読み込む。
    pub fn read<R: BufRead>(reader: &mut R) -> Result<Self, NifError> {
        let header = NifHeader::read(reader)?;
        let num_blocks = header.num_blocks as usize;
        let mut blocks = Vec::with_capacity(num_blocks);

        for i in 0..num_blocks {
            let block_type_idx = header.block_type_indices[i] as usize;
            let block_type_name = &header.block_types[block_type_idx];
            let block_size = header.block_sizes[i] as usize;

            // 各ブロックの生バイト列を厳密に block_size 分だけ読み込む
            let mut block_bytes = vec![0u8; block_size];
            reader.read_exact(&mut block_bytes)?;

            let mut cursor = Cursor::new(&block_bytes);

            let block = match block_type_name.as_str() {
                "NiNode" => match NiNode::read(&mut cursor) {
                    Ok(node) => NifBlock::NiNode(node),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSFadeNode" => match BSFadeNode::read(&mut cursor) {
                    Ok(node) => NifBlock::BSFadeNode(node),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiTriShape" => match NiTriShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::NiTriShape(shape),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiTriShapeData" => match NiTriShapeData::read(&mut cursor) {
                    Ok(data) => NifBlock::NiTriShapeData(data),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiTriStrips" => match NiTriStrips::read(&mut cursor) {
                    Ok(strips) => NifBlock::NiTriStrips(strips),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiTriStripsData" => match NiTriStripsData::read(&mut cursor) {
                    Ok(data) => NifBlock::NiTriStripsData(data),
                    Err(e) => {
                        eprintln!("[DEBUG] NiTriStripsDataパースエラー: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "BSShaderPPLightingProperty" => match BSShaderPPLightingProperty::read(&mut cursor)
                {
                    Ok(prop) => NifBlock::BSShaderPPLightingProperty(prop),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSShaderNoLightingProperty" => match BSShaderNoLightingProperty::read(&mut cursor)
                {
                    Ok(prop) => NifBlock::BSShaderNoLightingProperty(prop),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSShaderTextureSet" => match BSShaderTextureSet::read(&mut cursor) {
                    Ok(set) => NifBlock::BSShaderTextureSet(set),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiMaterialProperty" => match NiMaterialProperty::read(&mut cursor) {
                    Ok(mat) => NifBlock::NiMaterialProperty(mat),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiAlphaProperty" => match NiAlphaProperty::read(&mut cursor) {
                    Ok(alpha) => NifBlock::NiAlphaProperty(alpha),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiTexturingProperty" => match NiTexturingProperty::read(&mut cursor) {
                    Ok(prop) => NifBlock::NiTexturingProperty(prop),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiSourceTexture" => match NiSourceTexture::read(&mut cursor) {
                    Ok(tex) => NifBlock::NiSourceTexture(tex),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiStencilProperty" => match NiStencilProperty::read(&mut cursor) {
                    Ok(sten) => NifBlock::NiStencilProperty(sten),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSXFlags" => match BSXFlags::read(&mut cursor) {
                    Ok(flags) => NifBlock::BSXFlags(flags),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiStringExtraData" => match NiStringExtraData::read(&mut cursor) {
                    Ok(extra) => NifBlock::NiStringExtraData(extra),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiIntegerExtraData" => match NiIntegerExtraData::read(&mut cursor) {
                    Ok(extra) => NifBlock::NiIntegerExtraData(extra),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiFloatExtraData" => match NiFloatExtraData::read(&mut cursor) {
                    Ok(extra) => NifBlock::NiFloatExtraData(extra),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSBound" => match BSBound::read(&mut cursor) {
                    Ok(bound) => NifBlock::BSBound(bound),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "bhkCollisionObject" => match BhkCollisionObject::read(&mut cursor) {
                    Ok(obj) => NifBlock::BhkCollisionObject(obj),
                    Err(e) => {
                        eprintln!("[WARN] bhkCollisionObjectパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkSPCollisionObject" => match BhkCollisionObject::read(&mut cursor) {
                    Ok(obj) => NifBlock::BhkSPCollisionObject(obj),
                    Err(e) => {
                        eprintln!("[WARN] bhkSPCollisionObjectパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkRigidBody" => match BhkRigidBody::read(&mut cursor) {
                    Ok(body) => NifBlock::BhkRigidBody(body),
                    Err(e) => {
                        eprintln!("[WARN] bhkRigidBodyパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkRigidBodyT" => match BhkRigidBody::read(&mut cursor) {
                    Ok(body) => NifBlock::BhkRigidBodyT(body),
                    Err(e) => {
                        eprintln!("[WARN] bhkRigidBodyTパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkMoppBvTreeShape" => match BhkMoppBvTreeShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkMoppBvTreeShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkMoppBvTreeShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkPackedNiTriStripsShape" => match BhkPackedNiTriStripsShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkPackedNiTriStripsShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkPackedNiTriStripsShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkNiTriStripsShape" => match BhkNiTriStripsShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkNiTriStripsShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkNiTriStripsShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "hkPackedNiTriStripsData" => match HkPackedNiTriStripsData::read(&mut cursor) {
                    Ok(data) => NifBlock::HkPackedNiTriStripsData(data),
                    Err(e) => {
                        eprintln!("[WARN] hkPackedNiTriStripsDataパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkBoxShape" => match BhkBoxShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkBoxShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkBoxShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkSphereShape" => match BhkSphereShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkSphereShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkSphereShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkCapsuleShape" => match BhkCapsuleShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkCapsuleShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkCapsuleShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkConvexVerticesShape" => match BhkConvexVerticesShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkConvexVerticesShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkConvexVerticesShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkConvexTransformShape" => match BhkConvexTransformShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkConvexTransformShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkConvexTransformShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkTransformShape" => match BhkTransformShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkTransformShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkTransformShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkConvexListShape" => match BhkConvexListShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkConvexListShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkConvexListShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkListShape" => match BhkListShape::read(&mut cursor) {
                    Ok(shape) => NifBlock::BhkListShape(shape),
                    Err(e) => {
                        eprintln!("[WARN] bhkListShapeパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkSimpleShapePhantom" => match BhkSimpleShapePhantom::read(&mut cursor) {
                    Ok(phantom) => NifBlock::BhkSimpleShapePhantom(phantom),
                    Err(e) => {
                        eprintln!("[WARN] bhkSimpleShapePhantomパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "bhkBlendCollisionObject" => match BhkBlendCollisionObject::read(&mut cursor) {
                    Ok(obj) => NifBlock::BhkBlendCollisionObject(obj),
                    Err(e) => {
                        eprintln!("[WARN] bhkBlendCollisionObjectパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiSkinData" => match NiSkinData::read(&mut cursor) {
                    Ok(data) => NifBlock::NiSkinData(data),
                    Err(e) => {
                        eprintln!("[WARN] NiSkinDataパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiSkinInstance" => match NiSkinInstance::read(&mut cursor) {
                    Ok(inst) => NifBlock::NiSkinInstance(inst),
                    Err(e) => {
                        eprintln!("[WARN] NiSkinInstanceパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiSkinPartition" => match NiSkinPartition::read(&mut cursor) {
                    Ok(part) => NifBlock::NiSkinPartition(part),
                    Err(e) => {
                        eprintln!("[WARN] NiSkinPartitionパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "BSDismemberSkinInstance" => match BSDismemberSkinInstance::read(&mut cursor) {
                    Ok(inst) => NifBlock::BSDismemberSkinInstance(inst),
                    Err(e) => {
                        eprintln!("[WARN] BSDismemberSkinInstanceパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiStringPalette" => match NiStringPalette::read(&mut cursor) {
                    Ok(pal) => NifBlock::NiStringPalette(pal),
                    Err(e) => {
                        eprintln!("[WARN] NiStringPaletteパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiTransformInterpolator" | "BSRotAccumTransfInterpolator" => {
                    match NiTransformInterpolator::read(&mut cursor) {
                        Ok(interp) => NifBlock::NiTransformInterpolator(interp),
                        Err(e) => {
                            eprintln!("[WARN] NiTransformInterpolatorパース失敗: {:?}", e);
                            NifBlock::Unknown {
                                type_name: block_type_name.clone(),
                                data: block_bytes,
                            }
                        }
                    }
                }
                "NiTransformController" => match NiTransformController::read(&mut cursor) {
                    Ok(ctrl) => NifBlock::NiTransformController(ctrl),
                    Err(e) => {
                        eprintln!("[WARN] NiTransformControllerパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiTransformData" => match NiTransformData::read(&mut cursor) {
                    Ok(data) => NifBlock::NiTransformData(data),
                    Err(e) => {
                        eprintln!("[WARN] NiTransformDataパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiControllerSequence" => match NiControllerSequence::read(&mut cursor) {
                    Ok(seq) => NifBlock::NiControllerSequence(seq),
                    Err(e) => {
                        eprintln!("[WARN] NiControllerSequenceパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiBSplineBasisData" => match NiBSplineBasisData::read(&mut cursor) {
                    Ok(b) => NifBlock::NiBSplineBasisData(b),
                    Err(e) => {
                        eprintln!("[WARN] NiBSplineBasisDataパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiBSplineData" => match NiBSplineData::read(&mut cursor) {
                    Ok(d) => NifBlock::NiBSplineData(d),
                    Err(e) => {
                        eprintln!("[WARN] NiBSplineDataパース失敗: {:?}", e);
                        NifBlock::Unknown {
                            type_name: block_type_name.clone(),
                            data: block_bytes,
                        }
                    }
                },
                "NiBSplineCompTransformInterpolator" => {
                    match NiBSplineCompTransformInterpolator::read(&mut cursor) {
                        Ok(interp) => NifBlock::NiBSplineCompTransformInterpolator(interp),
                        Err(e) => {
                            eprintln!(
                                "[WARN] NiBSplineCompTransformInterpolatorパース失敗: {:?}",
                                e
                            );
                            NifBlock::Unknown {
                                type_name: block_type_name.clone(),
                                data: block_bytes,
                            }
                        }
                    }
                }

                "NiParticleSystem" => match NiParticleSystem::read(&mut cursor) {
                    Ok(b) => NifBlock::NiParticleSystem(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSStripParticleSystem" => match BSStripParticleSystem::read(&mut cursor) {
                    Ok(b) => NifBlock::BSStripParticleSystem(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSMasterParticleSystem" => match BSMasterParticleSystem::read(&mut cursor) {
                    Ok(b) => NifBlock::BSMasterParticleSystem(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysData" => match NiPSysData::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysData(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSStripPSysData" => match BSStripPSysData::read(&mut cursor) {
                    Ok(b) => NifBlock::BSStripPSysData(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysBoxEmitter" => match NiPSysBoxEmitter::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysBoxEmitter(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysCylinderEmitter" => match NiPSysCylinderEmitter::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysCylinderEmitter(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysSphereEmitter" => match NiPSysSphereEmitter::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysSphereEmitter(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysMeshEmitter" => match NiPSysMeshEmitter::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysMeshEmitter(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysAgeDeathModifier" => match NiPSysAgeDeathModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysAgeDeathModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysPositionModifier" => match NiPSysPositionModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysPositionModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysRotationModifier" => match NiPSysRotationModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysRotationModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysGrowFadeModifier" => match NiPSysGrowFadeModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysGrowFadeModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysDragModifier" => match NiPSysDragModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysDragModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysGravityModifier" => match NiPSysGravityModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysGravityModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysSpawnModifier" => match NiPSysSpawnModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysSpawnModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysBoundUpdateModifier" => match NiPSysBoundUpdateModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysBoundUpdateModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSPSysSimpleColorModifier" => match BSPSysSimpleColorModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::BSPSysSimpleColorModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysBombModifier" => match NiPSysBombModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysBombModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSPSysStripUpdateModifier" => match BSPSysStripUpdateModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::BSPSysStripUpdateModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSWindModifier" => match BSWindModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::BSWindModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSParentVelocityModifier" => match BSParentVelocityModifier::read(&mut cursor) {
                    Ok(b) => NifBlock::BSParentVelocityModifier(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysColliderManager" => match NiPSysColliderManager::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysColliderManager(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysPlanarCollider" => match NiPSysPlanarCollider::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysPlanarCollider(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysSphericalCollider" => match NiPSysSphericalCollider::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysSphericalCollider(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysUpdateCtlr" => match NiPSysUpdateCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysUpdateCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysEmitterCtlr" => match NiPSysEmitterCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysEmitterCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysModifierActiveCtlr" => match NiPSysTargetedInterpCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysModifierActiveCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysEmitterSpeedCtlr" => match NiPSysTargetedInterpCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysEmitterSpeedCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysGravityStrengthCtlr" => match NiPSysTargetedInterpCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysGravityStrengthCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysEmitterLifeSpanCtlr" => match NiPSysTargetedInterpCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysEmitterLifeSpanCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysEmitterInitialRadiusCtlr" => match NiPSysTargetedInterpCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysEmitterInitialRadiusCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysEmitterDeclinationVarCtlr" => match NiPSysTargetedInterpCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysEmitterDeclinationVarCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPSysEmitterPlanarAngleVarCtlr" => match NiPSysTargetedInterpCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPSysEmitterPlanarAngleVarCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSPSysMultiTargetEmitterCtlr" => match BSPSysMultiTargetEmitterCtlr::read(&mut cursor) {
                    Ok(b) => NifBlock::BSPSysMultiTargetEmitterCtlr(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiLightColorController" => match NiLightColorController::read(&mut cursor) {
                    Ok(b) => NifBlock::NiLightColorController(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiLightDimmerController" => match NiLightDimmerController::read(&mut cursor) {
                    Ok(b) => NifBlock::NiLightDimmerController(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiFloatInterpolator" => match NiFloatInterpolator::read(&mut cursor) {
                    Ok(b) => NifBlock::NiFloatInterpolator(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiBlendFloatInterpolator" => match NiBlendFloatInterpolator::read(&mut cursor) {
                    Ok(b) => NifBlock::NiBlendFloatInterpolator(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiBlendBoolInterpolator" => match NiBlendBoolInterpolator::read(&mut cursor) {
                    Ok(b) => NifBlock::NiBlendBoolInterpolator(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiBlendPoint3Interpolator" => match NiBlendPoint3Interpolator::read(&mut cursor) {
                    Ok(b) => NifBlock::NiBlendPoint3Interpolator(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiBoolInterpolator" => match NiBoolInterpolator::read(&mut cursor) {
                    Ok(b) => NifBlock::NiBoolInterpolator(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPoint3Interpolator" => match NiPoint3Interpolator::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPoint3Interpolator(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiColorInterpolator" => match NiColorInterpolator::read(&mut cursor) {
                    Ok(b) => NifBlock::NiColorInterpolator(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiFloatData" => match NiFloatData::read(&mut cursor) {
                    Ok(b) => NifBlock::NiFloatData(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiBoolData" => match NiBoolData::read(&mut cursor) {
                    Ok(b) => NifBlock::NiBoolData(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPosData" => match NiPosData::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPosData(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiColorData" => match NiColorData::read(&mut cursor) {
                    Ok(b) => NifBlock::NiColorData(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiBillboardNode" => match NiBillboardNode::read(&mut cursor) {
                    Ok(b) => NifBlock::NiBillboardNode(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiPointLight" => match NiPointLight::read(&mut cursor) {
                    Ok(b) => NifBlock::NiPointLight(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiAmbientLight" => match NiAmbientLight::read(&mut cursor) {
                    Ok(b) => NifBlock::NiAmbientLight(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSDecalPlacementVectorExtraData" => match BSDecalPlacementVectorExtraData::read(&mut cursor) {
                    Ok(b) => NifBlock::BSDecalPlacementVectorExtraData(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSMultiBoundNode" => match BSMultiBoundNode::read(&mut cursor) {
                    Ok(b) => NifBlock::BSMultiBoundNode(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSOrderedNode" => match BSOrderedNode::read(&mut cursor) {
                    Ok(b) => NifBlock::BSOrderedNode(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSValueNode" => match BSValueNode::read(&mut cursor) {
                    Ok(b) => NifBlock::BSValueNode(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSBlastNode" => match BSBlastNode::read(&mut cursor) {
                    Ok(b) => NifBlock::BSBlastNode(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSDebrisNode" => match BSDebrisNode::read(&mut cursor) {
                    Ok(b) => NifBlock::BSDebrisNode(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "BSSegmentedTriShape" => match BSSegmentedTriShape::read(&mut cursor) {
                    Ok(b) => NifBlock::BSSegmentedTriShape(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                "NiFogProperty" => match NiFogProperty::read(&mut cursor) {
                    Ok(b) => NifBlock::NiFogProperty(b),
                    Err(_) => NifBlock::Unknown {
                        type_name: block_type_name.clone(),
                        data: block_bytes,
                    },
                },
                _ => NifBlock::Unknown {
                    type_name: block_type_name.clone(),
                    data: block_bytes,
                },
            };

            blocks.push(block);
        }

        Ok(NifFile { header, blocks })
    }

    /// インデックス番号から文字列プール内の文字列を取得する。
    pub fn get_string(&self, index: u32) -> Option<&str> {
        self.header.strings.get(index as usize).map(|s| s.as_str())
    }
}
