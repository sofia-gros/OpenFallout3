//! Gamebryo クラス RTTI オブジェクトの静的登録表。
//!
//! 原典では、各クラスの RTTI オブジェクト (8 バイト: +0x00 名前文字列への
//! ポインタ、+0x04 基底クラス RTTI オブジェクトへのポインタ) が静的
//! オブジェクトとして並び、起動時の初期化関数が NiRTTI コンストラクタを
//! 呼んで名前と基底へのリンクを設定する。コンストラクタ本体は名前と基底を
//! そのまま格納するだけであるため、初期化の効果はこの表と等しい。
//!
//! コンストラクタ本体の所在は実 exe が正典である: この exe では本体は
//! 0x007bb010 にあり (名前を +0x00、基底を +0x04 に格納し ret 8)、
//! 台帳 ledger-S052 が示す 0x00a7b610 にはその本体は存在しない。
//! 本モジュールのレイアウトは実 exe 側に従う。
//!
//! 本表は台帳 ledger-S052 の該当 468 行のうち、実 exe の初期化関数
//! バイト列からパラメータ (オブジェクト位置・名前・基底) を抽出できた
//! 429 行である。残り 39 行は抽出不能のため含めない (パラメータは
//! 推測しない)。429 行が参照する基底のうち台帳行ではない 3 件は、
//! .text 走査で回収した基底オブジェクトとして末尾近くに別枠で置く
//! (RTTI_OBJECTS の 429 件には数えない)。

/// クラス RTTI オブジェクト (原典レイアウト +0x00 名前 / +0x04 基底)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RttiObject {
    name: &'static str,
    base: Option<&'static RttiObject>,
}

impl RttiObject {
    /// 静的オブジェクトとしての構築 (名前と基底リンク)。
    pub const fn new(name: &'static str, base: Option<&'static RttiObject>) -> Self {
        Self { name, base }
    }

    /// クラス名 (原典 +0x00)。
    pub fn name(&self) -> &'static str { self.name }

    /// 基底クラスの RTTI オブジェクト (原典 +0x04)。無ければ None。
    pub fn base(&self) -> Option<&'static RttiObject> { self.base }

    /// 基底チェーンを辿って名前が一致するか (RTTI の kind-of 判定)。
    pub fn is_kind_of(&self, target_name: &str) -> bool {
        let mut current = Some(self);
        while let Some(object) = current {
            if object.name == target_name { return true; }
            current = object.base;
        }
        false
    }
}

/// 初期化関数 0x00c8da80 / オブジェクト 0x0106fd00。
pub static BS_SPLATTER_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("BSSplatterExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00c8f180 / オブジェクト 0x0107000c。
pub static BGS_DECAL_NODE_RTTI: RttiObject = RttiObject::new("BGSDecalNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00c8f350 / オブジェクト 0x01070040。
pub static BS_ANIM_GROUP_SEQUENCE_RTTI: RttiObject = RttiObject::new("BSAnimGroupSequence", Some(&NI_CONTROLLER_SEQUENCE_RTTI));

/// 初期化関数 0x00c8f880 / オブジェクト 0x010701bc。
pub static BGS_ADDON_NODE_SOUND_HANDLE_EXTRA_RTTI: RttiObject = RttiObject::new("BGSAddonNodeSoundHandleExtra", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00cde230 / オブジェクト 0x0107397c。
pub static BS_FACE_GEN_ANIMATION_DATA_RTTI: RttiObject = RttiObject::new("BSFaceGenAnimationData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00cdf610 / オブジェクト 0x01073b60。
pub static BS_FACE_GEN_MODEL_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("BSFaceGenModelExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00cdf6d0 / オブジェクト 0x01073b8c。
pub static BS_FACE_GEN_BASE_MORPH_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("BSFaceGenBaseMorphExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00cdf6f0 / オブジェクト 0x01073b80。
pub static BS_FACE_GEN_MORPH_DATA_RTTI: RttiObject = RttiObject::new("BSFaceGenMorphData", None);

/// 初期化関数 0x00cdf710 / オブジェクト 0x01073ba0。
pub static BS_FACE_GEN_MORPH_DATA_HEAD_RTTI: RttiObject = RttiObject::new("BSFaceGenMorphDataHead", Some(&BS_FACE_GEN_MORPH_DATA_RTTI));

/// 初期化関数 0x00cdf730 / オブジェクト 0x01073b94。
pub static BS_FACE_GEN_MORPH_DATA_HAIR_RTTI: RttiObject = RttiObject::new("BSFaceGenMorphDataHair", Some(&BS_FACE_GEN_MORPH_DATA_RTTI));

/// 初期化関数 0x00cdf900 / オブジェクト 0x01073bd4。
pub static BS_FACE_GEN_NI_NODE_RTTI: RttiObject = RttiObject::new("BSFaceGenNiNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00ce0350 / オブジェクト 0x01073d6c。
pub static BS_TREE_NODE_RTTI: RttiObject = RttiObject::new("BSTreeNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00ce3830 / オブジェクト 0x01074300。
pub static BSTE_CREATE_TASK_RTTI: RttiObject = RttiObject::new("BSTECreateTask", Some(&NI_TASK_RTTI));

/// 初期化関数 0x00ce38e0 / オブジェクト 0x0107431c。
pub static BS_TEMP_EFFECT_RTTI: RttiObject = RttiObject::new("BSTempEffect", None);

/// 初期化関数 0x00ce3ab0 / オブジェクト 0x0107434c。
pub static BS_TEMP_EFFECT_DEBRIS_RTTI: RttiObject = RttiObject::new("BSTempEffectDebris", Some(&BS_TEMP_EFFECT_RTTI));

/// 初期化関数 0x00ce3c90 / オブジェクト 0x010743ac。
pub static BS_TEMP_EFFECT_GEOMETRY_DECAL_RTTI: RttiObject = RttiObject::new("BSTempEffectGeometryDecal", Some(&BS_TEMP_EFFECT_RTTI));

/// 初期化関数 0x00ce3e60 / オブジェクト 0x01074418。
pub static BS_TEMP_EFFECT_PARTICLE_RTTI: RttiObject = RttiObject::new("BSTempEffectParticle", Some(&BS_TEMP_EFFECT_RTTI));

/// 初期化関数 0x00ce4040 / オブジェクト 0x01074474。
pub static BS_TEMP_EFFECT_SIMPLE_DECAL_RTTI: RttiObject = RttiObject::new("BSTempEffectSimpleDecal", Some(&BS_TEMP_EFFECT_RTTI));

/// 初期化関数 0x00cef410 / オブジェクト 0x010786b4。
pub static MAGIC_HIT_EFFECT_RTTI: RttiObject = RttiObject::new("MagicHitEffect", Some(&BS_TEMP_EFFECT_RTTI));

/// 初期化関数 0x00cef630 / オブジェクト 0x01078708。
pub static MAGIC_MODEL_HIT_EFFECT_RTTI: RttiObject = RttiObject::new("MagicModelHitEffect", Some(&MAGIC_HIT_EFFECT_RTTI));

/// 初期化関数 0x00cef9b0 / オブジェクト 0x010787c4。
pub static MAGIC_SHADER_HIT_EFFECT_RTTI: RttiObject = RttiObject::new("MagicShaderHitEffect", Some(&MAGIC_HIT_EFFECT_RTTI));

/// 初期化関数 0x00cf5750 / オブジェクト 0x0107a6e0。
pub static SCENE_GRAPH_RTTI: RttiObject = RttiObject::new("SceneGraph", Some(&BS_SCENE_GRAPH_RTTI));

/// 初期化関数 0x00cf72b0 / オブジェクト 0x0107b2d0。
pub static BS_DOOR_HAVOK_CONTROLLER_RTTI: RttiObject = RttiObject::new("BSDoorHavokController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00cf7480 / オブジェクト 0x0107b324。
pub static BS_PLAYER_DISTANCE_CHECK_CONTROLLER_RTTI: RttiObject = RttiObject::new("BSPlayerDistanceCheckController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00cffd10 / オブジェクト 0x0108ec3c。
pub static NI_COLLISION_DATA_RTTI: RttiObject = RttiObject::new("NiCollisionData", Some(&NI_COLLISION_OBJECT_RTTI));

/// 初期化関数 0x00cffd30 / オブジェクト 0x0108ec84。
pub static NI_OBJECT_NET_RTTI: RttiObject = RttiObject::new("NiObjectNET", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00cffd80 / オブジェクト 0x0108ed88。
pub static NI_OBJECT_RTTI: RttiObject = RttiObject::new("NiObject", None);

/// 初期化関数 0x00cffda0 / オブジェクト 0x0108ed90。
pub static NI_PROPERTY_RTTI: RttiObject = RttiObject::new("NiProperty", Some(&NI_OBJECT_NET_RTTI));

/// 初期化関数 0x00cffdc0 / オブジェクト 0x0108ed9c。
pub static NI_ALPHA_PROPERTY_RTTI: RttiObject = RttiObject::new("NiAlphaProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00cffdf0 / オブジェクト 0x0108edc0。
pub static NI_AV_OBJECT_RTTI: RttiObject = RttiObject::new("NiAVObject", Some(&NI_OBJECT_NET_RTTI));

/// 初期化関数 0x00cffe20 / オブジェクト 0x0108ee0c。
pub static NI_TEXTURE_RTTI: RttiObject = RttiObject::new("NiTexture", Some(&NI_OBJECT_NET_RTTI));

/// 初期化関数 0x00cffeb0 / オブジェクト 0x0108f058。
pub static NI_RENDERER_RTTI: RttiObject = RttiObject::new("NiRenderer", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00cffee0 / オブジェクト 0x0108f0a0。
pub static NI_VERTEX_COLOR_PROPERTY_RTTI: RttiObject = RttiObject::new("NiVertexColorProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00cfff10 / オブジェクト 0x0108f0ac。
pub static NI_Z_BUFFER_PROPERTY_RTTI: RttiObject = RttiObject::new("NiZBufferProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00cfffa0 / オブジェクト 0x0108f200。
pub static NI_NODE_RTTI: RttiObject = RttiObject::new("NiNode", Some(&NI_AV_OBJECT_RTTI));

/// 初期化関数 0x00cfffc0 / オブジェクト 0x0108f20c。
pub static NI_SOURCE_TEXTURE_RTTI: RttiObject = RttiObject::new("NiSourceTexture", Some(&NI_TEXTURE_RTTI));

/// 初期化関数 0x00cfffe0 / オブジェクト 0x0108f214。
pub static NI_SOURCE_CUBE_MAP_RTTI: RttiObject = RttiObject::new("NiSourceCubeMap", Some(&NI_SOURCE_TEXTURE_RTTI));

/// 初期化関数 0x00d00000 / オブジェクト 0x0108f284。
pub static NI_GEOMETRY_DATA_RTTI: RttiObject = RttiObject::new("NiGeometryData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00040 / オブジェクト 0x0108f380。
pub static NI_DYNAMIC_EFFECT_RTTI: RttiObject = RttiObject::new("NiDynamicEffect", Some(&NI_AV_OBJECT_RTTI));

/// 初期化関数 0x00d00060 / オブジェクト 0x0108f388。
pub static NI_CULLING_PROCESS_RTTI: RttiObject = RttiObject::new("NiCullingProcess", None);

/// 初期化関数 0x00d00080 / オブジェクト 0x0108f398。
pub static NI_TEXTURING_PROPERTY_RTTI: RttiObject = RttiObject::new("NiTexturingProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00d00100 / オブジェクト 0x0108f3cc。
pub static BS_DISMEMBER_SKIN_INSTANCE_RTTI: RttiObject = RttiObject::new("BSDismemberSkinInstance", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00170 / オブジェクト 0x0108f3ec。
pub static NI_TIME_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiTimeController", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00190 / オブジェクト 0x0108f3f4。
pub static NI_DEFAULT_AV_OBJECT_PALETTE_RTTI: RttiObject = RttiObject::new("NiDefaultAVObjectPalette", Some(&NI_AV_OBJECT_PALETTE_RTTI));

/// 初期化関数 0x00d001d0 / オブジェクト 0x0108f400。
pub static NI_STENCIL_PROPERTY_RTTI: RttiObject = RttiObject::new("NiStencilProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00d00200 / オブジェクト 0x0108f40c。
pub static NI_CAMERA_RTTI: RttiObject = RttiObject::new("NiCamera", Some(&NI_AV_OBJECT_RTTI));

/// 初期化関数 0x00d00220 / オブジェクト 0x0108f414。
pub static NI_TRI_STRIPS_RTTI: RttiObject = RttiObject::new("NiTriStrips", Some(&NI_TRI_BASED_GEOM_RTTI));

/// 初期化関数 0x00d00240 / オブジェクト 0x0108f41c。
pub static NI_LIGHT_RTTI: RttiObject = RttiObject::new("NiLight", Some(&NI_DYNAMIC_EFFECT_RTTI));

/// 初期化関数 0x00d00260 / オブジェクト 0x0108f424。
pub static NI_ADDITIONAL_GEOMETRY_DATA_RTTI: RttiObject = RttiObject::new("NiAdditionalGeometryData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00280 / オブジェクト 0x0108f42c。
pub static NI_STRING_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiStringExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d002a0 / オブジェクト 0x0108f440。
pub static NI_TRI_SHAPE_RTTI: RttiObject = RttiObject::new("NiTriShape", Some(&NI_TRI_BASED_GEOM_RTTI));

/// 初期化関数 0x00d002c0 / オブジェクト 0x0108f448。
pub static NI_LINES_RTTI: RttiObject = RttiObject::new("NiLines", Some(&NI_GEOMETRY_RTTI));

/// 初期化関数 0x00d002e0 / オブジェクト 0x0108f45c。
pub static NI_MATERIAL_PROPERTY_RTTI: RttiObject = RttiObject::new("NiMaterialProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00d00310 / オブジェクト 0x0108f468。
pub static NI_DIRECTIONAL_LIGHT_RTTI: RttiObject = RttiObject::new("NiDirectionalLight", Some(&NI_LIGHT_RTTI));

/// 初期化関数 0x00d00330 / オブジェクト 0x0108f470。
pub static NI_TRI_STRIPS_DATA_RTTI: RttiObject = RttiObject::new("NiTriStripsData", Some(&NI_TRI_BASED_GEOM_DATA_RTTI));

/// 初期化関数 0x00d00360 / オブジェクト 0x0108f480。
pub static NI_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiExtraData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00380 / オブジェクト 0x0108f488。
pub static NI_TRI_SHAPE_DATA_RTTI: RttiObject = RttiObject::new("NiTriShapeData", Some(&NI_TRI_BASED_GEOM_DATA_RTTI));

/// 初期化関数 0x00d003a0 / オブジェクト 0x0108f490。
pub static NI_PIXEL_DATA_RTTI: RttiObject = RttiObject::new("NiPixelData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d003c0 / オブジェクト 0x0108f498。
pub static NI_POINT_LIGHT_RTTI: RttiObject = RttiObject::new("NiPointLight", Some(&NI_LIGHT_RTTI));

/// 初期化関数 0x00d003e0 / オブジェクト 0x0108f4a0。
pub static NI_BILLBOARD_NODE_RTTI: RttiObject = RttiObject::new("NiBillboardNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d00400 / オブジェクト 0x0108f4b0。
pub static NI_BINARY_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiBinaryExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00420 / オブジェクト 0x0108f4b8。
pub static BS_PACKED_ADDITIONAL_GEOMETRY_DATA_RTTI: RttiObject = RttiObject::new("BSPackedAdditionalGeometryData", Some(&NI_ADDITIONAL_GEOMETRY_DATA_RTTI));

/// 初期化関数 0x00d00440 / オブジェクト 0x0108f4c4。
pub static NI_RENDERED_TEXTURE_RTTI: RttiObject = RttiObject::new("NiRenderedTexture", Some(&NI_TEXTURE_RTTI));

/// 初期化関数 0x00d00460 / オブジェクト 0x0108f4cc。
pub static NI_COLLISION_OBJECT_RTTI: RttiObject = RttiObject::new("NiCollisionObject", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00480 / オブジェクト 0x0108f4d4。
pub static NI_GEOMETRY_RTTI: RttiObject = RttiObject::new("NiGeometry", Some(&NI_AV_OBJECT_RTTI));

/// 初期化関数 0x00d004a0 / オブジェクト 0x010904e8。
pub static NI_TRI_SHAPE_DYNAMIC_DATA_RTTI: RttiObject = RttiObject::new("NiTriShapeDynamicData", Some(&NI_TRI_SHAPE_DATA_RTTI));

/// 初期化関数 0x00d004c0 / オブジェクト 0x010904f0。
pub static NI_TASK_RTTI: RttiObject = RttiObject::new("NiTask", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d004e0 / オブジェクト 0x01090500。
pub static NI_PARALLEL_UPDATE_TASK_MANAGER_RTTI: RttiObject = RttiObject::new("NiParallelUpdateTaskManager", Some(&NI_TASK_MANAGER_RTTI));

/// 初期化関数 0x00d00500 / オブジェクト 0x01090508。
pub static NI_PARALLEL_UPDATE_TASK_MANAGER__SIGNAL_TASK_RTTI: RttiObject = RttiObject::new("NiParallelUpdateTaskManager::SignalTask", Some(&NI_TASK_RTTI));

/// 初期化関数 0x00d00520 / オブジェクト 0x01090510。
pub static NI_SKIN_PARTITION_RTTI: RttiObject = RttiObject::new("NiSkinPartition", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00540 / オブジェクト 0x01090518。
pub static NI_SKIN_INSTANCE_RTTI: RttiObject = RttiObject::new("NiSkinInstance", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00560 / オブジェクト 0x01090520。
pub static NI_SKIN_DATA_RTTI: RttiObject = RttiObject::new("NiSkinData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00580 / オブジェクト 0x01090528。
pub static BS_RESIZABLE_TRI_SHAPE_RTTI: RttiObject = RttiObject::new("BSResizableTriShape", Some(&NI_TRI_SHAPE_RTTI));

/// 初期化関数 0x00d005a0 / オブジェクト 0x01090534。
pub static BS_SEGMENTED_TRI_SHAPE_RTTI: RttiObject = RttiObject::new("BSSegmentedTriShape", Some(&NI_TRI_SHAPE_RTTI));

/// 初期化関数 0x00d005c0 / オブジェクト 0x0109053c。
pub static NI_SCREEN_ELEMENTS_DATA_RTTI: RttiObject = RttiObject::new("NiScreenElementsData", Some(&NI_TRI_SHAPE_DATA_RTTI));

/// 初期化関数 0x00d005e0 / オブジェクト 0x01090544。
pub static NI_SCREEN_ELEMENTS_RTTI: RttiObject = RttiObject::new("NiScreenElements", Some(&NI_TRI_SHAPE_RTTI));

/// 初期化関数 0x00d00600 / オブジェクト 0x0109054c。
pub static NI_SWITCH_NODE_RTTI: RttiObject = RttiObject::new("NiSwitchNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d00620 / オブジェクト 0x01090554。
pub static NI_PARTICLES_RTTI: RttiObject = RttiObject::new("NiParticles", Some(&NI_GEOMETRY_RTTI));

/// 初期化関数 0x00d00640 / オブジェクト 0x0109055c。
pub static NI_VERT_WEIGHTS_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiVertWeightsExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d006d0 / オブジェクト 0x0109056c。
pub static NI_AV_OBJECT_PALETTE_RTTI: RttiObject = RttiObject::new("NiAVObjectPalette", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d006f0 / オブジェクト 0x01090574。
pub static NI_TRI_BASED_GEOM_RTTI: RttiObject = RttiObject::new("NiTriBasedGeom", Some(&NI_GEOMETRY_RTTI));

/// 初期化関数 0x00d00710 / オブジェクト 0x0109057c。
pub static NI_LINES_DATA_RTTI: RttiObject = RttiObject::new("NiLinesData", Some(&NI_GEOMETRY_DATA_RTTI));

/// 初期化関数 0x00d00730 / オブジェクト 0x01090584。
pub static NI_TRI_BASED_GEOM_DATA_RTTI: RttiObject = RttiObject::new("NiTriBasedGeomData", Some(&NI_GEOMETRY_DATA_RTTI));

/// 初期化関数 0x00d00750 / オブジェクト 0x01090608。
pub static NI_PALETTE_RTTI: RttiObject = RttiObject::new("NiPalette", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00790 / オブジェクト 0x01090700。
pub static NI2_D_BUFFER_RTTI: RttiObject = RttiObject::new("Ni2DBuffer", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d007b0 / オブジェクト 0x01090708。
pub static NI_SHADER_RTTI: RttiObject = RttiObject::new("NiShader", None);

/// 初期化関数 0x00d007d0 / オブジェクト 0x01090710。
pub static NI_SHADER__NI_SHADER_INSTANCE_DESCRIPTOR_RTTI: RttiObject = RttiObject::new("NiShader::NiShaderInstanceDescriptor", None);

/// 初期化関数 0x00d007f0 / オブジェクト 0x01090718。
pub static NI_TASK_MANAGER_RTTI: RttiObject = RttiObject::new("NiTaskManager", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00810 / オブジェクト 0x01090720。
pub static NI_PARTICLES_DATA_RTTI: RttiObject = RttiObject::new("NiParticlesData", Some(&NI_GEOMETRY_DATA_RTTI));

/// 初期化関数 0x00d00830 / オブジェクト 0x01090830。
pub static NI_MATERIAL_RTTI: RttiObject = RttiObject::new("NiMaterial", None);

/// 初期化関数 0x00d00860 / オブジェクト 0x0109084c。
pub static NI_SCREEN_GEOMETRY_DATA_RTTI: RttiObject = RttiObject::new("NiScreenGeometryData", Some(&NI_TRI_SHAPE_DATA_RTTI));

/// 初期化関数 0x00d00880 / オブジェクト 0x01090854。
pub static NI_SCREEN_GEOMETRY_RTTI: RttiObject = RttiObject::new("NiScreenGeometry", Some(&NI_TRI_SHAPE_RTTI));

/// 初期化関数 0x00d008a0 / オブジェクト 0x0109085c。
pub static NI_SCREEN_POLYGON_RTTI: RttiObject = RttiObject::new("NiScreenPolygon", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d008c0 / オブジェクト 0x01090864。
pub static NI_SCREEN_SPACE_CAMERA_RTTI: RttiObject = RttiObject::new("NiScreenSpaceCamera", Some(&NI_CAMERA_RTTI));

/// 初期化関数 0x00d008e0 / オブジェクト 0x0109087c。
pub static NI_VECTOR_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiVectorExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00900 / オブジェクト 0x01090884。
pub static NI_TRI_STRIPS_DYNAMIC_DATA_RTTI: RttiObject = RttiObject::new("NiTriStripsDynamicData", Some(&NI_TRI_STRIPS_DATA_RTTI));

/// 初期化関数 0x00d00920 / オブジェクト 0x0109088c。
pub static NI_TEXTURE_EFFECT_RTTI: RttiObject = RttiObject::new("NiTextureEffect", Some(&NI_DYNAMIC_EFFECT_RTTI));

/// 初期化関数 0x00d00970 / オブジェクト 0x010908a4。
pub static NI_SWITCH_STRING_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiSwitchStringExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00990 / オブジェクト 0x010908ac。
pub static NI_STRINGS_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiStringsExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d009b0 / オブジェクト 0x010908b4。
pub static NI_SPOT_LIGHT_RTTI: RttiObject = RttiObject::new("NiSpotLight", Some(&NI_POINT_LIGHT_RTTI));

/// 初期化関数 0x00d009d0 / オブジェクト 0x010908bc。
pub static NI_SPECULAR_PROPERTY_RTTI: RttiObject = RttiObject::new("NiSpecularProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00d00a00 / オブジェクト 0x010908c8。
pub static NI_SORT_ADJUST_NODE_RTTI: RttiObject = RttiObject::new("NiSortAdjustNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d00a20 / オブジェクト 0x010908d0。
pub static NI_SHADE_PROPERTY_RTTI: RttiObject = RttiObject::new("NiShadeProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00d00a50 / オブジェクト 0x010908dc。
pub static NI_SCREEN_TEXTURE_RTTI: RttiObject = RttiObject::new("NiScreenTexture", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00a70 / オブジェクト 0x010908e4。
pub static NI_SCREEN_LOD_DATA_RTTI: RttiObject = RttiObject::new("NiScreenLODData", Some(&NI_LOD_DATA_RTTI));

/// 初期化関数 0x00d00a90 / オブジェクト 0x010908ec。
pub static NI_RANGE_LOD_DATA_RTTI: RttiObject = RttiObject::new("NiRangeLODData", Some(&NI_LOD_DATA_RTTI));

/// 初期化関数 0x00d00ab0 / オブジェクト 0x010908f8。
pub static NI_PERSISTENT_SRC_TEXTURE_RENDERER_DATA_RTTI: RttiObject = RttiObject::new("NiPersistentSrcTextureRendererData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00ad0 / オブジェクト 0x01090900。
pub static NI_PARTICLE_MESHES_DATA_RTTI: RttiObject = RttiObject::new("NiParticleMeshesData", Some(&NI_PARTICLES_DATA_RTTI));

/// 初期化関数 0x00d00af0 / オブジェクト 0x01090908。
pub static NI_PARTICLE_MESHES_RTTI: RttiObject = RttiObject::new("NiParticleMeshes", Some(&NI_PARTICLES_RTTI));

/// 初期化関数 0x00d00b10 / オブジェクト 0x01090910。
pub static NI_LOD_NODE_RTTI: RttiObject = RttiObject::new("NiLODNode", Some(&NI_SWITCH_NODE_RTTI));

/// 初期化関数 0x00d00b30 / オブジェクト 0x01090918。
pub static NI_INTEGERS_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiIntegersExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00b50 / オブジェクト 0x01090920。
pub static NI_INTEGER_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiIntegerExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00b70 / オブジェクト 0x01090928。
pub static NI_FOG_PROPERTY_RTTI: RttiObject = RttiObject::new("NiFogProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00d00ba0 / オブジェクト 0x01090934。
pub static NI_FLOATS_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiFloatsExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00bc0 / オブジェクト 0x0109093c。
pub static NI_FLOAT_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiFloatExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00be0 / オブジェクト 0x01090944。
pub static NI_DITHER_PROPERTY_RTTI: RttiObject = RttiObject::new("NiDitherProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00d00c10 / オブジェクト 0x01090950。
pub static NI_COLOR_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiColorExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00c30 / オブジェクト 0x01090958。
pub static NI_BSP_NODE_RTTI: RttiObject = RttiObject::new("NiBSPNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d00c50 / オブジェクト 0x01090960。
pub static NI_BOOLEAN_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiBooleanExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d00c70 / オブジェクト 0x01090968。
pub static NI_CULLING_PROPERTY_RTTI: RttiObject = RttiObject::new("NiCullingProperty", Some(&NI_PROPERTY_RTTI));

/// 初期化関数 0x00d00ca0 / オブジェクト 0x01090974。
pub static NI_AMBIENT_LIGHT_RTTI: RttiObject = RttiObject::new("NiAmbientLight", Some(&NI_LIGHT_RTTI));

/// 初期化関数 0x00d00cc0 / オブジェクト 0x0109097c。
pub static NI_ALPHA_ACCUMULATOR_RTTI: RttiObject = RttiObject::new("NiAlphaAccumulator", Some(&NI_BACK_TO_FRONT_ACCUMULATOR_RTTI));

/// 初期化関数 0x00d00d10 / オブジェクト 0x01090a44。
pub static NI_DEPTH_STENCIL_BUFFER_RTTI: RttiObject = RttiObject::new("NiDepthStencilBuffer", Some(&NI2_D_BUFFER_RTTI));

/// 初期化関数 0x00d00d30 / オブジェクト 0x01090a50。
pub static NI_SINGLE_SHADER_MATERIAL_RTTI: RttiObject = RttiObject::new("NiSingleShaderMaterial", Some(&NI_MATERIAL_RTTI));

/// 初期化関数 0x00d00d50 / オブジェクト 0x01090a58。
pub static NI_LOD_DATA_RTTI: RttiObject = RttiObject::new("NiLODData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00d70 / オブジェクト 0x01090a60。
pub static NI_BACK_TO_FRONT_ACCUMULATOR_RTTI: RttiObject = RttiObject::new("NiBackToFrontAccumulator", Some(&NI_ACCUMULATOR_RTTI));

/// 初期化関数 0x00d00d90 / オブジェクト 0x01090a68。
pub static NI_ACCUMULATOR_RTTI: RttiObject = RttiObject::new("NiAccumulator", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d00e30 / オブジェクト 0x0109130c。
pub static NI_DX9_RENDERER_RTTI: RttiObject = RttiObject::new("NiDX9Renderer", Some(&NI_RENDERER_RTTI));

/// 初期化関数 0x00d00e90 / オブジェクト 0x0109181c。
pub static NI_DX92_D_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX92DBufferData", None);

/// 初期化関数 0x00d00eb0 / オブジェクト 0x01091824。
pub static NI_DX9_TEXTURE_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9TextureBufferData", Some(&NI_DX92_D_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d00ed0 / オブジェクト 0x0109182c。
pub static NI_DX9_DEPTH_STENCIL_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9DepthStencilBufferData", Some(&NI_DX92_D_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d00ef0 / オブジェクト 0x01091834。
pub static NI_DX9_IMPLICIT_DEPTH_STENCIL_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9ImplicitDepthStencilBufferData", Some(&NI_DX9_DEPTH_STENCIL_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d00f10 / オブジェクト 0x0109183c。
pub static NI_DX9_DIRECT3_D_DEPTH_STENCIL_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9Direct3DDepthStencilBufferData", Some(&NI_DX9_DEPTH_STENCIL_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d00f30 / オブジェクト 0x01091844。
pub static NI_DX9_ADDITIONAL_DEPTH_STENCIL_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9AdditionalDepthStencilBufferData", Some(&NI_DX9_DEPTH_STENCIL_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d00f80 / オブジェクト 0x01091858。
pub static NI_DX9_ONSCREEN_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9OnscreenBufferData", Some(&NI_DX92_D_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d00fa0 / オブジェクト 0x01091860。
pub static NI_DX9_IMPLICIT_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9ImplicitBufferData", Some(&NI_DX9_ONSCREEN_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d00fc0 / オブジェクト 0x01091868。
pub static NI_DX9_SWAP_CHAIN_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9SwapChainBufferData", Some(&NI_DX9_ONSCREEN_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d00fe0 / オブジェクト 0x01091870。
pub static NI_DX9_SWAP_CHAIN_DEPTH_STENCIL_BUFFER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9SwapChainDepthStencilBufferData", Some(&NI_DX9_DEPTH_STENCIL_BUFFER_DATA_RTTI));

/// 初期化関数 0x00d01020 / オブジェクト 0x0109190c。
pub static NI_D3_D_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiD3DController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d01040 / オブジェクト 0x01091914。
pub static NI_DX9_FRAGMENT_SHADER_RTTI: RttiObject = RttiObject::new("NiDX9FragmentShader", Some(&NI_D3_D_SHADER_RTTI));

/// 初期化関数 0x00d01060 / オブジェクト 0x01091944。
pub static NI_DX9_DIRECT3_D_TEXTURE_RTTI: RttiObject = RttiObject::new("NiDX9Direct3DTexture", Some(&NI_TEXTURE_RTTI));

/// 初期化関数 0x00d01080 / オブジェクト 0x0109194c。
pub static NI_DX9_ERROR_SHADER_RTTI: RttiObject = RttiObject::new("NiDX9ErrorShader", Some(&NI_D3_D_SHADER_RTTI));

/// 初期化関数 0x00d010a0 / オブジェクト 0x01091954。
pub static NI_D3_D_SHADER_INTERFACE_RTTI: RttiObject = RttiObject::new("NiD3DShaderInterface", Some(&NI_SHADER_RTTI));

/// 初期化関数 0x00d010c0 / オブジェクト 0x0109195c。
pub static NI_DX9_PERSISTENT_SRC_TEXTURE_RENDERER_DATA_RTTI: RttiObject = RttiObject::new("NiDX9PersistentSrcTextureRendererData", Some(&NI_PERSISTENT_SRC_TEXTURE_RENDERER_DATA_RTTI));

/// 初期化関数 0x00d01110 / オブジェクト 0x01091988。
pub static NI_D3_D_SHADER_RTTI: RttiObject = RttiObject::new("NiD3DShader", Some(&NI_D3_D_SHADER_INTERFACE_RTTI));

/// 初期化関数 0x00d01130 / オブジェクト 0x01091b14。
pub static NI_D3_D_SHADER_CONSTANT_MAP_RTTI: RttiObject = RttiObject::new("NiD3DShaderConstantMap", None);

/// 初期化関数 0x00d01150 / オブジェクト 0x01091c80。
pub static NI_D3_DHLSL_PIXEL_SHADER_RTTI: RttiObject = RttiObject::new("NiD3DHLSLPixelShader", Some(&NI_D3_D_PIXEL_SHADER_RTTI));

/// 初期化関数 0x00d01170 / オブジェクト 0x01091c88。
pub static NI_D3_DHLSL_VERTEX_SHADER_RTTI: RttiObject = RttiObject::new("NiD3DHLSLVertexShader", Some(&NI_D3_D_VERTEX_SHADER_RTTI));

/// 初期化関数 0x00d01190 / オブジェクト 0x01091cb8。
pub static NI_D3_D_SHADER_PROGRAM_RTTI: RttiObject = RttiObject::new("NiD3DShaderProgram", Some(&NI_GPU_PROGRAM_RTTI));

/// 初期化関数 0x00d011b0 / オブジェクト 0x01091cc0。
pub static NI_D3_D_PIXEL_SHADER_RTTI: RttiObject = RttiObject::new("NiD3DPixelShader", Some(&NI_D3_D_SHADER_PROGRAM_RTTI));

/// 初期化関数 0x00d011d0 / オブジェクト 0x01091cc8。
pub static NI_D3_D_VERTEX_SHADER_RTTI: RttiObject = RttiObject::new("NiD3DVertexShader", Some(&NI_D3_D_SHADER_PROGRAM_RTTI));

/// 初期化関数 0x00d012a0 / オブジェクト 0x01091ef4。
pub static NI_INTERP_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiInterpController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d012c0 / オブジェクト 0x01091f04。
pub static NI_CONTROLLER_MANAGER_RTTI: RttiObject = RttiObject::new("NiControllerManager", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d012e0 / オブジェクト 0x01091f0c。
pub static NI_MULTI_TARGET_TRANSFORM_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiMultiTargetTransformController", Some(&NI_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01300 / オブジェクト 0x01091f2c。
pub static NI_CONTROLLER_SEQUENCE_RTTI: RttiObject = RttiObject::new("NiControllerSequence", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01350 / オブジェクト 0x01091f44。
pub static NI_TRANSFORM_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiTransformController", Some(&NI_SINGLE_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01370 / オブジェクト 0x01091f54。
pub static NI_BLEND_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBlendInterpolator", Some(&NI_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01390 / オブジェクト 0x01091f5c。
pub static NI_SINGLE_INTERP_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiSingleInterpController", Some(&NI_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d013b0 / オブジェクト 0x01091f64。
pub static NI_BLEND_ACCUM_TRANSFORM_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBlendAccumTransformInterpolator", Some(&NI_BLEND_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d013d0 / オブジェクト 0x01091f6c。
pub static BS_MULTI_TARGET_TREAD_TRANSF_CONTROLLER_RTTI: RttiObject = RttiObject::new("BSMultiTargetTreadTransfController", Some(&NI_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d013f0 / オブジェクト 0x01091f78。
pub static NI_GEOM_MORPHER_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiGeomMorpherController", Some(&NI_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01410 / オブジェクト 0x01091f80。
pub static NI_FLOAT_DATA_RTTI: RttiObject = RttiObject::new("NiFloatData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01430 / オブジェクト 0x01091f88。
pub static NI_COLOR_DATA_RTTI: RttiObject = RttiObject::new("NiColorData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01450 / オブジェクト 0x01091f90。
pub static NI_FLOAT_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiFloatInterpolator", Some(&NI_KEY_BASED_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01470 / オブジェクト 0x01091f98。
pub static NI_KEY_BASED_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiKeyBasedInterpolator", Some(&NI_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01490 / オブジェクト 0x01092688。
pub static NI_COLOR_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiColorInterpolator", Some(&NI_KEY_BASED_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d014b0 / オブジェクト 0x01092698。
pub static NI_PATH_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiPathInterpolator", Some(&NI_KEY_BASED_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d014d0 / オブジェクト 0x010926a0。
pub static NI_TRANSFORM_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiTransformInterpolator", Some(&NI_KEY_BASED_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d014f0 / オブジェクト 0x010926a8。
pub static NI_BLEND_FLOAT_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBlendFloatInterpolator", Some(&NI_BLEND_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01510 / オブジェクト 0x010926b4。
pub static NI_BLEND_TRANSFORM_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBlendTransformInterpolator", Some(&NI_BLEND_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01530 / オブジェクト 0x010926bc。
pub static NI_FLOAT_EXTRA_DATA_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiFloatExtraDataController", Some(&NI_EXTRA_DATA_CONTROLLER_RTTI));

/// 初期化関数 0x00d01550 / オブジェクト 0x010926c4。
pub static NI_MORPH_DATA_RTTI: RttiObject = RttiObject::new("NiMorphData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d015c0 / オブジェクト 0x01092708。
pub static BS_FRUSTUM_FOV_CONTROLLER_RTTI: RttiObject = RttiObject::new("BSFrustumFOVController", Some(&NI_FLOAT_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d015e0 / オブジェクト 0x01092710。
pub static BS_BLEND_TREAD_TRANSF_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("BSBlendTreadTransfInterpolator", Some(&NI_BLEND_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01600 / オブジェクト 0x01092718。
pub static BS_TREAD_TRANSF_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("BSTreadTransfInterpolator", Some(&NI_KEY_BASED_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01620 / オブジェクト 0x01092720。
pub static BS_ROT_ACCUM_TRANSF_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("BSRotAccumTransfInterpolator", Some(&NI_TRANSFORM_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01640 / オブジェクト 0x01092728。
pub static BS_LOOK_IK_NOTE_RTTI: RttiObject = RttiObject::new("BSLookIKNote", Some(&BS_ANIM_NOTE_RTTI));

/// 初期化関数 0x00d01660 / オブジェクト 0x01092730。
pub static BS_GRAB_IK_NOTE_RTTI: RttiObject = RttiObject::new("BSGrabIKNote", Some(&BS_ANIM_NOTE_RTTI));

/// 初期化関数 0x00d01680 / オブジェクト 0x01092738。
pub static BS_ANIM_NOTE_RTTI: RttiObject = RttiObject::new("BSAnimNote", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d016a0 / オブジェクト 0x01092740。
pub static BS_ANIM_NOTES_RTTI: RttiObject = RttiObject::new("BSAnimNotes", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d016c0 / オブジェクト 0x01092748。
pub static NI_VIS_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiVisController", Some(&NI_BOOL_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d016e0 / オブジェクト 0x01092750。
pub static NI_UV_DATA_RTTI: RttiObject = RttiObject::new("NiUVData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01700 / オブジェクト 0x01092758。
pub static NI_UV_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiUVController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d01720 / オブジェクト 0x01092760。
pub static NI_TEXTURE_TRANSFORM_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiTextureTransformController", Some(&NI_FLOAT_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01740 / オブジェクト 0x01092768。
pub static NI_TEXT_KEY_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("NiTextKeyExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d01760 / オブジェクト 0x01092770。
pub static NI_STRING_PALETTE_RTTI: RttiObject = RttiObject::new("NiStringPalette", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01780 / オブジェクト 0x01092778。
pub static NI_SEQUENCE_STREAM_HELPER_RTTI: RttiObject = RttiObject::new("NiSequenceStreamHelper", Some(&NI_OBJECT_NET_RTTI));

/// 初期化関数 0x00d017a0 / オブジェクト 0x01092788。
pub static NI_SEQUENCE_RTTI: RttiObject = RttiObject::new("NiSequence", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d017c0 / オブジェクト 0x01092790。
pub static NI_ROT_DATA_RTTI: RttiObject = RttiObject::new("NiRotData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d017e0 / オブジェクト 0x01092798。
pub static NI_ROLL_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiRollController", Some(&NI_FLOAT_CONTROLLER_RTTI));

/// 初期化関数 0x00d01800 / オブジェクト 0x010927a0。
pub static NI_QUATERNION_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiQuaternionInterpolator", Some(&NI_KEY_BASED_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01820 / オブジェクト 0x010927a8。
pub static NI_POS_DATA_RTTI: RttiObject = RttiObject::new("NiPosData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01840 / オブジェクト 0x010927b0。
pub static NI_POINT3_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiPoint3Interpolator", Some(&NI_KEY_BASED_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01860 / オブジェクト 0x010927c0。
pub static NI_PATH_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiPathController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d01880 / オブジェクト 0x010927c8。
pub static NI_MATERIAL_COLOR_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiMaterialColorController", Some(&NI_POINT3_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d018a0 / オブジェクト 0x010927d0。
pub static NI_LOOK_AT_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiLookAtInterpolator", Some(&NI_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d018c0 / オブジェクト 0x010927d8。
pub static NI_LOOK_AT_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiLookAtController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d018e0 / オブジェクト 0x010927e0。
pub static NI_LIGHT_DIMMER_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiLightDimmerController", Some(&NI_FLOAT_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01900 / オブジェクト 0x010927e8。
pub static NI_LIGHT_COLOR_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiLightColorController", Some(&NI_POINT3_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01920 / オブジェクト 0x010927f4。
pub static NI_KEYFRAME_MANAGER_RTTI: RttiObject = RttiObject::new("NiKeyframeManager", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d01940 / オブジェクト 0x010927fc。
pub static NI_TRANSFORM_DATA_RTTI: RttiObject = RttiObject::new("NiTransformData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01960 / オブジェクト 0x01092804。
pub static NI_FLOATS_EXTRA_DATA_POINT3_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiFloatsExtraDataPoint3Controller", Some(&NI_EXTRA_DATA_CONTROLLER_RTTI));

/// 初期化関数 0x00d01980 / オブジェクト 0x0109280c。
pub static NI_FLOATS_EXTRA_DATA_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiFloatsExtraDataController", Some(&NI_EXTRA_DATA_CONTROLLER_RTTI));

/// 初期化関数 0x00d019a0 / オブジェクト 0x01092814。
pub static NI_FLIP_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiFlipController", Some(&NI_FLOAT_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d019c0 / オブジェクト 0x0109281c。
pub static NI_COLOR_EXTRA_DATA_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiColorExtraDataController", Some(&NI_EXTRA_DATA_CONTROLLER_RTTI));

/// 初期化関数 0x00d01a30 / オブジェクト 0x01092824。
pub static NI_B_SPLINE_TRANSFORM_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplineTransformInterpolator", Some(&NI_B_SPLINE_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01a50 / オブジェクト 0x01092834。
pub static NI_B_SPLINE_POINT3_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplinePoint3Interpolator", Some(&NI_B_SPLINE_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01a70 / オブジェクト 0x0109283c。
pub static NI_B_SPLINE_FLOAT_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplineFloatInterpolator", Some(&NI_B_SPLINE_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01ae0 / オブジェクト 0x01092844。
pub static NI_B_SPLINE_COMP_TRANSFORM_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplineCompTransformInterpolator", Some(&NI_B_SPLINE_TRANSFORM_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01b00 / オブジェクト 0x01092854。
pub static NI_B_SPLINE_COMP_POINT3_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplineCompPoint3Interpolator", Some(&NI_B_SPLINE_POINT3_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01b20 / オブジェクト 0x0109285c。
pub static NI_B_SPLINE_COMP_FLOAT_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplineCompFloatInterpolator", Some(&NI_B_SPLINE_FLOAT_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01b40 / オブジェクト 0x01092864。
pub static NI_B_SPLINE_COMP_COLOR_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplineCompColorInterpolator", Some(&NI_B_SPLINE_COLOR_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01b60 / オブジェクト 0x0109286c。
pub static NI_B_SPLINE_COLOR_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplineColorInterpolator", Some(&NI_B_SPLINE_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01b80 / オブジェクト 0x01092874。
pub static NI_B_SPLINE_DATA_RTTI: RttiObject = RttiObject::new("NiBSplineData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01ba0 / オブジェクト 0x0109287c。
pub static NI_B_SPLINE_BASIS_DATA_RTTI: RttiObject = RttiObject::new("NiBSplineBasisData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01bc0 / オブジェクト 0x01092884。
pub static NI_BOOL_TIMELINE_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBoolTimelineInterpolator", Some(&NI_BOOL_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01be0 / オブジェクト 0x0109288c。
pub static NI_BOOL_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBoolInterpolator", Some(&NI_KEY_BASED_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01c00 / オブジェクト 0x01092894。
pub static NI_BOOL_DATA_RTTI: RttiObject = RttiObject::new("NiBoolData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01c20 / オブジェクト 0x0109289c。
pub static NI_BONE_LOD_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiBoneLODController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d01c40 / オブジェクト 0x010928a4。
pub static NI_BLEND_QUATERNION_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBlendQuaternionInterpolator", Some(&NI_BLEND_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01c60 / オブジェクト 0x010928ac。
pub static NI_BLEND_POINT3_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBlendPoint3Interpolator", Some(&NI_BLEND_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01c80 / オブジェクト 0x010928b4。
pub static NI_BLEND_COLOR_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBlendColorInterpolator", Some(&NI_BLEND_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01ca0 / オブジェクト 0x010928bc。
pub static NI_BLEND_BOOL_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBlendBoolInterpolator", Some(&NI_BLEND_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01cc0 / オブジェクト 0x010928c4。
pub static NI_ALPHA_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiAlphaController", Some(&NI_FLOAT_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01ce0 / オブジェクト 0x01092900。
pub static NI_GEOM_MORPHER_UPDATE_TASK_RTTI: RttiObject = RttiObject::new("NiGeomMorpherUpdateTask", Some(&NI_TASK_RTTI));

/// 初期化関数 0x00d01d30 / オブジェクト 0x01092a00。
pub static NI_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiInterpolator", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d01d80 / オブジェクト 0x01092a18。
pub static NI_EXTRA_DATA_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiExtraDataController", Some(&NI_SINGLE_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01da0 / オブジェクト 0x01092a20。
pub static NI_FLOAT_INTERP_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiFloatInterpController", Some(&NI_SINGLE_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01dc0 / オブジェクト 0x01092a28。
pub static NI_BOOL_INTERP_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiBoolInterpController", Some(&NI_SINGLE_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01de0 / オブジェクト 0x01092a30。
pub static NI_FLOAT_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiFloatController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d01e00 / オブジェクト 0x01092a38。
pub static NI_POINT3_INTERP_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiPoint3InterpController", Some(&NI_SINGLE_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d01e20 / オブジェクト 0x01092a40。
pub static NI_B_SPLINE_INTERPOLATOR_RTTI: RttiObject = RttiObject::new("NiBSplineInterpolator", Some(&NI_INTERPOLATOR_RTTI));

/// 初期化関数 0x00d01e40 / オブジェクト 0x01092a48。
pub static BHK_COLLISION_OBJECT_RTTI: RttiObject = RttiObject::new("bhkCollisionObject", Some(&BHK_NI_COLLISION_OBJECT_RTTI));

/// 初期化関数 0x00d01f60 / オブジェクト 0x010f2ad4。
pub static BHK_WORLD_RTTI: RttiObject = RttiObject::new("bhkWorld", Some(&BHK_REF_OBJECT_RTTI));

/// 初期化関数 0x00d020c0 / オブジェクト 0x010f2c30。
pub static BHK_NI_COLLISION_OBJECT_RTTI: RttiObject = RttiObject::new("bhkNiCollisionObject", Some(&NI_COLLISION_OBJECT_RTTI));

/// 初期化関数 0x00d02940 / オブジェクト 0x010f2ee0。
pub static BHK_BLEND_COLLISION_OBJECT_RTTI: RttiObject = RttiObject::new("bhkBlendCollisionObject", Some(&BHK_COLLISION_OBJECT_RTTI));

/// 初期化関数 0x00d02980 / オブジェクト 0x010f317c。
pub static BHK_SHAPE_RTTI: RttiObject = RttiObject::new("bhkShape", Some(&BHK_SERIALIZABLE_RTTI));

/// 初期化関数 0x00d029a0 / オブジェクト 0x010f3184。
pub static BHK_REF_OBJECT_RTTI: RttiObject = RttiObject::new("bhkRefObject", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d029c0 / オブジェクト 0x010f318c。
pub static BHK_SERIALIZABLE_RTTI: RttiObject = RttiObject::new("bhkSerializable", Some(&BHK_REF_OBJECT_RTTI));

/// 初期化関数 0x00d02a00 / オブジェクト 0x010f31b0。
pub static BHK_ACTION_RTTI: RttiObject = RttiObject::new("bhkAction", Some(&BHK_SERIALIZABLE_RTTI));

/// 初期化関数 0x00d02a20 / オブジェクト 0x010f31bc。
pub static BHK_UNARY_ACTION_RTTI: RttiObject = RttiObject::new("bhkUnaryAction", Some(&BHK_ACTION_RTTI));

/// 初期化関数 0x00d02a40 / オブジェクト 0x010f31c8。
pub static BHK_MOUSE_SPRING_ACTION_RTTI: RttiObject = RttiObject::new("bhkMouseSpringAction", Some(&BHK_UNARY_ACTION_RTTI));

/// 初期化関数 0x00d02a60 / オブジェクト 0x010f31d0。
pub static BHK_P_COLLISION_OBJECT_RTTI: RttiObject = RttiObject::new("bhkPCollisionObject", Some(&BHK_NI_COLLISION_OBJECT_RTTI));

/// 初期化関数 0x00d02a80 / オブジェクト 0x010f31dc。
pub static BHK_WORLD_OBJECT_RTTI: RttiObject = RttiObject::new("bhkWorldObject", Some(&BHK_SERIALIZABLE_RTTI));

/// 初期化関数 0x00d02aa0 / オブジェクト 0x010f31e4。
pub static WEAPON_OBJECT_RTTI: RttiObject = RttiObject::new("WeaponObject", Some(&BHK_BLEND_COLLISION_OBJECT_RTTI));

/// 初期化関数 0x00d02ac0 / オブジェクト 0x010f31f0。
pub static BHK_BINARY_ACTION_RTTI: RttiObject = RttiObject::new("bhkBinaryAction", Some(&BHK_ACTION_RTTI));

/// 初期化関数 0x00d02ae0 / オブジェクト 0x010f31fc。
pub static BHK_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkConstraint", Some(&BHK_SERIALIZABLE_RTTI));

/// 初期化関数 0x00d02b00 / オブジェクト 0x010f3208。
pub static BHK_LIST_SHAPE_RTTI: RttiObject = RttiObject::new("bhkListShape", Some(&BHK_SHAPE_COLLECTION_RTTI));

/// 初期化関数 0x00d02b20 / オブジェクト 0x010f3214。
pub static BHK_TRANSFORM_SHAPE_RTTI: RttiObject = RttiObject::new("bhkTransformShape", Some(&BHK_SHAPE_RTTI));

/// 初期化関数 0x00d02b40 / オブジェクト 0x010f3220。
pub static BHK_RIGID_BODY_RTTI: RttiObject = RttiObject::new("bhkRigidBody", Some(&BHK_ENTITY_RTTI));

/// 初期化関数 0x00d02b60 / オブジェクト 0x010f3228。
pub static BHK_BLEND_COLLISION_OBJECT_ADD_ROTATION_RTTI: RttiObject = RttiObject::new("bhkBlendCollisionObjectAddRotation", Some(&BHK_BLEND_COLLISION_OBJECT_RTTI));

/// 初期化関数 0x00d02b90 / オブジェクト 0x010f3234。
pub static BHK_WORLD_M_RTTI: RttiObject = RttiObject::new("bhkWorldM", Some(&BHK_WORLD_RTTI));

/// 初期化関数 0x00d02bd0 / オブジェクト 0x010f3244。
pub static BHK_ENTITY_RTTI: RttiObject = RttiObject::new("bhkEntity", Some(&BHK_WORLD_OBJECT_RTTI));

/// 初期化関数 0x00d02bf0 / オブジェクト 0x010f3250。
pub static BHK_PHANTOM_RTTI: RttiObject = RttiObject::new("bhkPhantom", Some(&BHK_WORLD_OBJECT_RTTI));

/// 初期化関数 0x00d02c10 / オブジェクト 0x010f325c。
pub static BHK_SPHERE_REP_SHAPE_RTTI: RttiObject = RttiObject::new("bhkSphereRepShape", Some(&BHK_SHAPE_RTTI));

/// 初期化関数 0x00d02c30 / オブジェクト 0x010f3268。
pub static BHK_CONVEX_SHAPE_RTTI: RttiObject = RttiObject::new("bhkConvexShape", Some(&BHK_SPHERE_REP_SHAPE_RTTI));

/// 初期化関数 0x00d02c50 / オブジェクト 0x010f3274。
pub static BHK_SHAPE_PHANTOM_RTTI: RttiObject = RttiObject::new("bhkShapePhantom", Some(&BHK_PHANTOM_RTTI));

/// 初期化関数 0x00d02c90 / オブジェクト 0x010f3298。
pub static BHK_AABB_PHANTOM_RTTI: RttiObject = RttiObject::new("bhkAabbPhantom", Some(&BHK_PHANTOM_RTTI));

/// 初期化関数 0x00d02cb0 / オブジェクト 0x010f32a4。
pub static BHK_SIMPLE_SHAPE_PHANTOM_RTTI: RttiObject = RttiObject::new("bhkSimpleShapePhantom", Some(&BHK_SHAPE_PHANTOM_RTTI));

/// 初期化関数 0x00d02cd0 / オブジェクト 0x010f32b0。
pub static BHK_SPHERE_SHAPE_RTTI: RttiObject = RttiObject::new("bhkSphereShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d02cf0 / オブジェクト 0x010f32b8。
pub static HK_PACKED_NI_TRI_STRIPS_DATA_RTTI: RttiObject = RttiObject::new("hkPackedNiTriStripsData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d02d10 / オブジェクト 0x010f32c4。
pub static BHK_BV_TREE_SHAPE_RTTI: RttiObject = RttiObject::new("bhkBvTreeShape", Some(&BHK_SHAPE_RTTI));

/// 初期化関数 0x00d02d30 / オブジェクト 0x010f32d0。
pub static BHK_PACKED_NI_TRI_STRIPS_SHAPE_RTTI: RttiObject = RttiObject::new("bhkPackedNiTriStripsShape", Some(&BHK_SHAPE_COLLECTION_RTTI));

/// 初期化関数 0x00d02d50 / オブジェクト 0x010f32dc。
pub static BHK_NI_TRI_STRIPS_SHAPE_RTTI: RttiObject = RttiObject::new("bhkNiTriStripsShape", Some(&BHK_SHAPE_COLLECTION_RTTI));

/// 初期化関数 0x00d02d80 / オブジェクト 0x010f32f0。
pub static BHK_BOX_SHAPE_RTTI: RttiObject = RttiObject::new("bhkBoxShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d02da0 / オブジェクト 0x010f32f8。
pub static BHK_BLEND_CONTROLLER_RTTI: RttiObject = RttiObject::new("bhkBlendController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d02e50 / オブジェクト 0x010f332c。
pub static BHK_AVOID_BOX_RTTI: RttiObject = RttiObject::new("bhkAvoidBox", Some(&BHK_AABB_PHANTOM_RTTI));

/// 初期化関数 0x00d02e70 / オブジェクト 0x010f3338。
pub static BHK_MALLEABLE_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkMalleableConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d02e90 / オブジェクト 0x010f3344。
pub static BHK_LIMITED_HINGE_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkLimitedHingeConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d02eb0 / オブジェクト 0x010f3350。
pub static BHK_CAPSULE_SHAPE_RTTI: RttiObject = RttiObject::new("bhkCapsuleShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d02ed0 / オブジェクト 0x010f335c。
pub static BHK_TRI_SAMPLED_HEIGHT_FIELD_BV_TREE_SHAPE_RTTI: RttiObject = RttiObject::new("bhkTriSampledHeightFieldBvTreeShape", Some(&BHK_BV_TREE_SHAPE_RTTI));

/// 初期化関数 0x00d03040 / オブジェクト 0x010f33b4。
pub static BHK_RIGID_BODY_T_RTTI: RttiObject = RttiObject::new("bhkRigidBodyT", Some(&BHK_RIGID_BODY_RTTI));

/// 初期化関数 0x00d03060 / オブジェクト 0x010f33bc。
pub static BHK_SP_COLLISION_OBJECT_RTTI: RttiObject = RttiObject::new("bhkSPCollisionObject", Some(&BHK_P_COLLISION_OBJECT_RTTI));

/// 初期化関数 0x00d03080 / オブジェクト 0x010f33c8。
pub static BHK_MULTI_SPHERE_SHAPE_RTTI: RttiObject = RttiObject::new("bhkMultiSphereShape", Some(&BHK_SPHERE_REP_SHAPE_RTTI));

/// 初期化関数 0x00d030a0 / オブジェクト 0x010f33d4。
pub static BHK_CHARACTER_PROXY_RTTI: RttiObject = RttiObject::new("bhkCharacterProxy", Some(&BHK_SERIALIZABLE_RTTI));

/// 初期化関数 0x00d030c0 / オブジェクト 0x010f33dc。
pub static BHK_FORCE_CONTROLLER_RTTI: RttiObject = RttiObject::new("bhkForceController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d030e0 / オブジェクト 0x010f33e8。
pub static BHK_ORIENT_HINGED_BODY_ACTION_RTTI: RttiObject = RttiObject::new("bhkOrientHingedBodyAction", Some(&BHK_UNARY_ACTION_RTTI));

/// 初期化関数 0x00d03100 / オブジェクト 0x010f33f0。
pub static BHK_RAGDOLL_TEMPLATE_DATA_RTTI: RttiObject = RttiObject::new("bhkRagdollTemplateData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d03120 / オブジェクト 0x010f33f8。
pub static BHK_RAGDOLL_TEMPLATE_RTTI: RttiObject = RttiObject::new("bhkRagdollTemplate", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d03160 / オブジェクト 0x010f3410。
pub static BHK_LIQUID_ACTION_RTTI: RttiObject = RttiObject::new("bhkLiquidAction", Some(&BHK_UNARY_ACTION_RTTI));

/// 初期化関数 0x00d031c0 / オブジェクト 0x010f3424。
pub static BHK_HINGE_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkHingeConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d031e0 / オブジェクト 0x010f3430。
pub static BHK_COLLISION_BOX_RTTI: RttiObject = RttiObject::new("bhkCollisionBox", Some(&BHK_SIMPLE_SHAPE_PHANTOM_RTTI));

/// 初期化関数 0x00d7d870 / オブジェクト 0x01169140。
pub static BHK_POSE_ARRAY_RTTI: RttiObject = RttiObject::new("bhkPoseArray", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d7d890 / オブジェクト 0x01169148。
pub static BHK_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("bhkExtraData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d7d8b0 / オブジェクト 0x01169154。
pub static BHK_CACHING_SHAPE_PHANTOM_RTTI: RttiObject = RttiObject::new("bhkCachingShapePhantom", Some(&BHK_SHAPE_PHANTOM_RTTI));

/// 初期化関数 0x00d7d8d0 / オブジェクト 0x01169160。
pub static BHK_SPRING_ACTION_RTTI: RttiObject = RttiObject::new("bhkSpringAction", Some(&BHK_BINARY_ACTION_RTTI));

/// 初期化関数 0x00d7d8f0 / オブジェクト 0x0116916c。
pub static BHK_MOTOR_ACTION_RTTI: RttiObject = RttiObject::new("bhkMotorAction", Some(&BHK_UNARY_ACTION_RTTI));

/// 初期化関数 0x00d7d910 / オブジェクト 0x01169178。
pub static BHK_DASHPOT_ACTION_RTTI: RttiObject = RttiObject::new("bhkDashpotAction", Some(&BHK_BINARY_ACTION_RTTI));

/// 初期化関数 0x00d7d930 / オブジェクト 0x01169184。
pub static BHK_ANGULAR_DASHPOT_ACTION_RTTI: RttiObject = RttiObject::new("bhkAngularDashpotAction", Some(&BHK_BINARY_ACTION_RTTI));

/// 初期化関数 0x00d7d950 / オブジェクト 0x01169190。
pub static BHK_BREAKABLE_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkBreakableConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7d970 / オブジェクト 0x0116919c。
pub static BHK_WHEEL_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkWheelConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7d990 / オブジェクト 0x011691a8。
pub static BHK_STIFF_SPRING_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkStiffSpringConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7d9b0 / オブジェクト 0x011691b4。
pub static BHK_RAGDOLL_LIMITS_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkRagdollLimitsConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7d9d0 / オブジェクト 0x011691c0。
pub static BHK_RAGDOLL_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkRagdollConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7d9f0 / オブジェクト 0x011691cc。
pub static BHK_PRISMATIC_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkPrismaticConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7da10 / オブジェクト 0x011691d8。
pub static BHK_FIXED_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkFixedConstraint", Some(&BHK_GENERIC_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7da30 / オブジェクト 0x011691e4。
pub static BHK_HINGE_LIMITS_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkHingeLimitsConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7da50 / オブジェクト 0x011691f0。
pub static BHK_BALL_SOCKET_CONSTRAINT_CHAIN_RTTI: RttiObject = RttiObject::new("bhkBallSocketConstraintChain", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7da70 / オブジェクト 0x011691fc。
pub static BHK_BALL_AND_SOCKET_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkBallAndSocketConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7da90 / オブジェクト 0x01169208。
pub static BHK_MOPP_BV_TREE_SHAPE_RTTI: RttiObject = RttiObject::new("bhkMoppBvTreeShape", Some(&BHK_BV_TREE_SHAPE_RTTI));

/// 初期化関数 0x00d7dab0 / オブジェクト 0x01169214。
pub static BHK_TRIANGLE_SHAPE_RTTI: RttiObject = RttiObject::new("bhkTriangleShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d7dad0 / オブジェクト 0x01169220。
pub static BHK_PLANE_SHAPE_RTTI: RttiObject = RttiObject::new("bhkPlaneShape", Some(&BHK_HEIGHT_FIELD_SHAPE_RTTI));

/// 初期化関数 0x00d7daf0 / オブジェクト 0x0116922c。
pub static BHK_EXTENDED_MESH_SHAPE_RTTI: RttiObject = RttiObject::new("bhkExtendedMeshShape", Some(&BHK_SHAPE_COLLECTION_RTTI));

/// 初期化関数 0x00d7db10 / オブジェクト 0x01169234。
pub static BHK_EXTENDED_MESH_SHAPE_DATA_RTTI: RttiObject = RttiObject::new("bhkExtendedMeshShapeData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d7db30 / オブジェクト 0x01169240。
pub static BHK_CYLINDER_SHAPE_RTTI: RttiObject = RttiObject::new("bhkCylinderShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d7db50 / オブジェクト 0x0116924c。
pub static BHK_CONVEX_VERTICES_SHAPE_RTTI: RttiObject = RttiObject::new("bhkConvexVerticesShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d7db70 / オブジェクト 0x01169258。
pub static BHK_CONVEX_TRANSFORM_SHAPE_RTTI: RttiObject = RttiObject::new("bhkConvexTransformShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d7db90 / オブジェクト 0x01169260。
pub static BHK_CONVEX_SWEEP_SHAPE_RTTI: RttiObject = RttiObject::new("bhkConvexSweepShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d7dbb0 / オブジェクト 0x0116926c。
pub static BHK_CONVEX_LIST_SHAPE_RTTI: RttiObject = RttiObject::new("bhkConvexListShape", Some(&BHK_CONVEX_SHAPE_RTTI));

/// 初期化関数 0x00d7dc70 / オブジェクト 0x011692b4。
pub static BHK_SHAPE_COLLECTION_RTTI: RttiObject = RttiObject::new("bhkShapeCollection", Some(&BHK_SHAPE_RTTI));

/// 初期化関数 0x00d7dc90 / オブジェクト 0x011692bc。
pub static BHK_CHAR_CONTROLLER_SHAPE_RTTI: RttiObject = RttiObject::new("bhkCharControllerShape", Some(&BHK_CONVEX_VERTICES_SHAPE_RTTI));

/// 初期化関数 0x00d7dcb0 / オブジェクト 0x011692c4。
pub static BHK_POSITION_CONSTRAINT_MOTOR_RTTI: RttiObject = RttiObject::new("bhkPositionConstraintMotor", None);

/// 初期化関数 0x00d7dcd0 / オブジェクト 0x011692cc。
pub static BHK_VELOCITY_CONSTRAINT_MOTOR_RTTI: RttiObject = RttiObject::new("bhkVelocityConstraintMotor", None);

/// 初期化関数 0x00d7dcf0 / オブジェクト 0x011692d4。
pub static BHK_SPRING_DAMPER_CONSTRAINT_MOTOR_RTTI: RttiObject = RttiObject::new("bhkSpringDamperConstraintMotor", None);

/// 初期化関数 0x00d7e3f0 / オブジェクト 0x011697b8。
pub static BHK_GENERIC_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkGenericConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7e410 / オブジェクト 0x011697c4。
pub static BHK_CONSTRAINT_CHAIN_RTTI: RttiObject = RttiObject::new("bhkConstraintChain", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d7e430 / オブジェクト 0x011697d0。
pub static BHK_HEIGHT_FIELD_SHAPE_RTTI: RttiObject = RttiObject::new("bhkHeightFieldShape", Some(&BHK_SHAPE_RTTI));

/// 初期化関数 0x00d81990 / オブジェクト 0x0116bf38。
pub static BHK_POINT_TO_PATH_CONSTRAINT_RTTI: RttiObject = RttiObject::new("bhkPointToPathConstraint", Some(&BHK_CONSTRAINT_RTTI));

/// 初期化関数 0x00d829d0 / オブジェクト 0x0116d108。
pub static BS_OCCLUSION_PLANE_RTTI: RttiObject = RttiObject::new("BSOcclusionPlane", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d829f0 / オブジェクト 0x0116d114。
pub static BS_MULTI_BOUND_RTTI: RttiObject = RttiObject::new("BSMultiBound", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d82a10 / オブジェクト 0x0116d11c。
pub static BS_MULTI_BOUND_OBB_RTTI: RttiObject = RttiObject::new("BSMultiBoundOBB", Some(&BS_MULTI_BOUND_AABB_RTTI));

/// 初期化関数 0x00d82a30 / オブジェクト 0x0116d124。
pub static BS_MULTI_BOUND_AABB_RTTI: RttiObject = RttiObject::new("BSMultiBoundAABB", Some(&BS_MULTI_BOUND_SHAPE_RTTI));

/// 初期化関数 0x00d82a50 / オブジェクト 0x0116d12c。
pub static BS_MULTI_BOUND_ROOM_RTTI: RttiObject = RttiObject::new("BSMultiBoundRoom", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d82b10 / オブジェクト 0x0116d6e4。
pub static BSX_FLAGS_RTTI: RttiObject = RttiObject::new("BSXFlags", Some(&NI_INTEGER_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d82b30 / オブジェクト 0x0116d6ec。
pub static BS_VALUE_NODE_RTTI: RttiObject = RttiObject::new("BSValueNode", Some(&BS_NI_NODE_RTTI));

/// 初期化関数 0x00d82b50 / オブジェクト 0x0116d6f8。
pub static BS_TEMP_NODE_MANAGER_RTTI: RttiObject = RttiObject::new("BSTempNodeManager", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d82b70 / オブジェクト 0x0116d700。
pub static BS_TEMP_NODE_RTTI: RttiObject = RttiObject::new("BSTempNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d82b90 / オブジェクト 0x0116d70c。
pub static BS_RANGE_NODE_RTTI: RttiObject = RttiObject::new("BSRangeNode", Some(&BS_NI_NODE_RTTI));

/// 初期化関数 0x00d82bb0 / オブジェクト 0x0116d718。
pub static BS_MULTI_BOUND_NODE_RTTI: RttiObject = RttiObject::new("BSMultiBoundNode", Some(&BS_NI_NODE_RTTI));

/// 初期化関数 0x00d82bd0 / オブジェクト 0x0116d720。
pub static BS_WIND_MODIFIER_RTTI: RttiObject = RttiObject::new("BSWindModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d82c40 / オブジェクト 0x0116d760。
pub static BS_BLAST_NODE_RTTI: RttiObject = RttiObject::new("BSBlastNode", Some(&BS_RANGE_NODE_RTTI));

/// 初期化関数 0x00d82c60 / オブジェクト 0x0116d768。
pub static BS_DEBRIS_NODE_RTTI: RttiObject = RttiObject::new("BSDebrisNode", Some(&BS_RANGE_NODE_RTTI));

/// 初期化関数 0x00d82c80 / オブジェクト 0x0116d770。
pub static BS_DAMAGE_STAGE_RTTI: RttiObject = RttiObject::new("BSDamageStage", Some(&BS_RANGE_NODE_RTTI));

/// 初期化関数 0x00d82ca0 / オブジェクト 0x0116d988。
pub static BS_CULLING_PROCESS_RTTI: RttiObject = RttiObject::new("BSCullingProcess", Some(&NI_CULLING_PROCESS_RTTI));

/// 初期化関数 0x00d82cc0 / オブジェクト 0x0116d990。
pub static BS_MULTI_BOUND_SHAPE_RTTI: RttiObject = RttiObject::new("BSMultiBoundShape", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d82ce0 / オブジェクト 0x0116d998。
pub static BS_MULTI_BOUND_SPHERE_RTTI: RttiObject = RttiObject::new("BSMultiBoundSphere", Some(&BS_MULTI_BOUND_SHAPE_RTTI));

/// 初期化関数 0x00d82d00 / オブジェクト 0x0116d9a0。
pub static BS_PORTAL_RTTI: RttiObject = RttiObject::new("BSPortal", Some(&BS_OCCLUSION_PLANE_RTTI));

/// 初期化関数 0x00d82d20 / オブジェクト 0x0116d9a8。
pub static BS_PORTAL_SHARED_NODE_RTTI: RttiObject = RttiObject::new("BSPortalSharedNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d82d40 / オブジェクト 0x0116d9b0。
pub static BS_PARTICLE_SYSTEM_MANAGER_RTTI: RttiObject = RttiObject::new("BSParticleSystemManager", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d82ee0 / オブジェクト 0x0116da20。
pub static BS_SCENE_GRAPH_RTTI: RttiObject = RttiObject::new("BSSceneGraph", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d82f80 / オブジェクト 0x0116da58。
pub static NI_BS_BONE_LOD_CONTROLLER_RTTI: RttiObject = RttiObject::new("NiBSBoneLODController", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d82fa0 / オブジェクト 0x0116da64。
pub static BS_FURNITURE_MARKER_RTTI: RttiObject = RttiObject::new("BSFurnitureMarker", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d82fc0 / オブジェクト 0x0116da84。
pub static BS_BOUND_RTTI: RttiObject = RttiObject::new("BSBound", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d83000 / オブジェクト 0x0116db0c。
pub static BSP_SYS_MULTI_TARGET_EMITTER_CTLR_RTTI: RttiObject = RttiObject::new("BSPSysMultiTargetEmitterCtlr", Some(&NI_P_SYS_EMITTER_CTLR_RTTI));

/// 初期化関数 0x00d83020 / オブジェクト 0x0116db14。
pub static BS_SCISSOR_TRI_SHAPE_RTTI: RttiObject = RttiObject::new("BSScissorTriShape", Some(&NI_TRI_SHAPE_RTTI));

/// 初期化関数 0x00d83040 / オブジェクト 0x0116eb3c。
pub static BS_NI_NODE_RTTI: RttiObject = RttiObject::new("BSNiNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d83060 / オブジェクト 0x0116eb44。
pub static BSP_SYS_STRIP_UPDATE_MODIFIER_RTTI: RttiObject = RttiObject::new("BSPSysStripUpdateModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83080 / オブジェクト 0x0116eb4c。
pub static BSP_SYS_SIMPLE_COLOR_MODIFIER_RTTI: RttiObject = RttiObject::new("BSPSysSimpleColorModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d830a0 / オブジェクト 0x0116eb54。
pub static BS_MULTI_BOUND_CAPSULE_RTTI: RttiObject = RttiObject::new("BSMultiBoundCapsule", Some(&BS_MULTI_BOUND_SHAPE_RTTI));

/// 初期化関数 0x00d830c0 / オブジェクト 0x0116eb5c。
pub static BS_MASTER_PARTICLE_SYSTEM_RTTI: RttiObject = RttiObject::new("BSMasterParticleSystem", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d830e0 / オブジェクト 0x0116eb68。
pub static BSW_ARRAY_RTTI: RttiObject = RttiObject::new("BSWArray", Some(&NI_INTEGERS_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d83100 / オブジェクト 0x0116eb74。
pub static BSP_SYS_ARRAY_EMITTER_RTTI: RttiObject = RttiObject::new("BSPSysArrayEmitter", Some(&NI_P_SYS_VOLUME_EMITTER_RTTI));

/// 初期化関数 0x00d83120 / オブジェクト 0x0116eb7c。
pub static P_ARRAY_POINT_RTTI: RttiObject = RttiObject::new("PArrayPoint", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d83140 / オブジェクト 0x0116eb8c。
pub static BS_PARENT_VELOCITY_MODIFIER_RTTI: RttiObject = RttiObject::new("BSParentVelocityModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83160 / オブジェクト 0x0116eb98。
pub static BS_DECAL_PLACEMENT_VECTOR_EXTRA_DATA_RTTI: RttiObject = RttiObject::new("BSDecalPlacementVectorExtraData", Some(&NI_INTEGER_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d83180 / オブジェクト 0x0116eba0。
pub static BS_REFERENCE_RTTI: RttiObject = RttiObject::new("BSReference", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d831a0 / オブジェクト 0x0116eba8。
pub static BS_NODE_REFERENCES_RTTI: RttiObject = RttiObject::new("BSNodeReferences", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d831c0 / オブジェクト 0x0116ebb4。
pub static BS_TEXTURE_DATA_RTTI: RttiObject = RttiObject::new("BSTextureData", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d831e0 / オブジェクト 0x0116ebc0。
pub static BS_ATTACH_POINTS_RTTI: RttiObject = RttiObject::new("BSAttachPoints", Some(&NI_EXTRA_DATA_RTTI));

/// 初期化関数 0x00d83200 / オブジェクト 0x0116ebd8。
pub static NI_PARTICLE_SYSTEM_RTTI: RttiObject = RttiObject::new("NiParticleSystem", Some(&NI_PARTICLES_RTTI));

/// 初期化関数 0x00d83220 / オブジェクト 0x0116ebe0。
pub static NI_P_SYS_EMITTER_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysEmitterCtlr", Some(&NI_P_SYS_MODIFIER_CTLR_RTTI));

/// 初期化関数 0x00d83240 / オブジェクト 0x0116ebf8。
pub static NI_P_SYS_MESH_EMITTER_RTTI: RttiObject = RttiObject::new("NiPSysMeshEmitter", Some(&NI_P_SYS_EMITTER_RTTI));

/// 初期化関数 0x00d83260 / オブジェクト 0x0116ec00。
pub static NI_P_SYS_CYLINDER_EMITTER_RTTI: RttiObject = RttiObject::new("NiPSysCylinderEmitter", Some(&NI_P_SYS_VOLUME_EMITTER_RTTI));

/// 初期化関数 0x00d83280 / オブジェクト 0x0116ec08。
pub static NI_P_SYS_SPHERE_EMITTER_RTTI: RttiObject = RttiObject::new("NiPSysSphereEmitter", Some(&NI_P_SYS_VOLUME_EMITTER_RTTI));

/// 初期化関数 0x00d832a0 / オブジェクト 0x0116ec10。
pub static NI_P_SYS_BOX_EMITTER_RTTI: RttiObject = RttiObject::new("NiPSysBoxEmitter", Some(&NI_P_SYS_VOLUME_EMITTER_RTTI));

/// 初期化関数 0x00d832c0 / オブジェクト 0x0116ec18。
pub static NI_P_SYS_MESH_UPDATE_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysMeshUpdateModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d832e0 / オブジェクト 0x0116ec28。
pub static NI_P_SYS_ROTATION_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysRotationModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83300 / オブジェクト 0x0116ec30。
pub static NI_MESH_PARTICLE_SYSTEM_RTTI: RttiObject = RttiObject::new("NiMeshParticleSystem", Some(&NI_PARTICLE_SYSTEM_RTTI));

/// 初期化関数 0x00d83320 / オブジェクト 0x0116ec38。
pub static NI_P_SYS_EMITTER_RTTI: RttiObject = RttiObject::new("NiPSysEmitter", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83340 / オブジェクト 0x0116ec40。
pub static NI_P_SYS_GRAVITY_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysGravityModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83360 / オブジェクト 0x0116ec48。
pub static NI_P_SYS_SPAWN_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysSpawnModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83380 / オブジェクト 0x0116ec50。
pub static NI_P_SYS_DATA_RTTI: RttiObject = RttiObject::new("NiPSysData", Some(&NI_PARTICLES_DATA_RTTI));

/// 初期化関数 0x00d833a0 / オブジェクト 0x0116ec58。
pub static BS_STRIP_PARTICLE_SYSTEM_RTTI: RttiObject = RttiObject::new("BSStripParticleSystem", Some(&NI_PARTICLE_SYSTEM_RTTI));

/// 初期化関数 0x00d833c0 / オブジェクト 0x0116ec60。
pub static BS_STRIP_P_SYS_DATA_RTTI: RttiObject = RttiObject::new("BSStripPSysData", Some(&NI_P_SYS_DATA_RTTI));

/// 初期化関数 0x00d833e0 / オブジェクト 0x0116ec68。
pub static NI_P_SYS_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysModifier", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d83400 / オブジェクト 0x0116ec70。
pub static NI_P_SYS_VOLUME_EMITTER_RTTI: RttiObject = RttiObject::new("NiPSysVolumeEmitter", Some(&NI_P_SYS_EMITTER_RTTI));

/// 初期化関数 0x00d83420 / オブジェクト 0x0116ec78。
pub static NI_P_SYS_MODIFIER_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysModifierCtlr", Some(&NI_SINGLE_INTERP_CONTROLLER_RTTI));

/// 初期化関数 0x00d83440 / オブジェクト 0x0116ec80。
pub static NI_P_SYS_UPDATE_TASK_RTTI: RttiObject = RttiObject::new("NiPSysUpdateTask", Some(&NI_TASK_RTTI));

/// 初期化関数 0x00d83490 / オブジェクト 0x0116ed80。
pub static NI_P_SYS_VORTEX_FIELD_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysVortexFieldModifier", Some(&NI_P_SYS_FIELD_MODIFIER_RTTI));

/// 初期化関数 0x00d834b0 / オブジェクト 0x0116ed88。
pub static NI_P_SYS_UPDATE_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysUpdateCtlr", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d834d0 / オブジェクト 0x0116ed90。
pub static NI_P_SYS_TURBULENCE_FIELD_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysTurbulenceFieldModifier", Some(&NI_P_SYS_FIELD_MODIFIER_RTTI));

/// 初期化関数 0x00d834f0 / オブジェクト 0x0116ed98。
pub static NI_P_SYS_SPHERICAL_COLLIDER_RTTI: RttiObject = RttiObject::new("NiPSysSphericalCollider", Some(&NI_P_SYS_COLLIDER_RTTI));

/// 初期化関数 0x00d83510 / オブジェクト 0x0116eda0。
pub static NI_P_SYS_RESET_ON_LOOP_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysResetOnLoopCtlr", Some(&NI_TIME_CONTROLLER_RTTI));

/// 初期化関数 0x00d83530 / オブジェクト 0x0116eda8。
pub static NI_P_SYS_RADIAL_FIELD_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysRadialFieldModifier", Some(&NI_P_SYS_FIELD_MODIFIER_RTTI));

/// 初期化関数 0x00d83550 / オブジェクト 0x0116edb0。
pub static NI_P_SYS_POSITION_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysPositionModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83570 / オブジェクト 0x0116edc0。
pub static NI_P_SYS_PLANAR_COLLIDER_RTTI: RttiObject = RttiObject::new("NiPSysPlanarCollider", Some(&NI_P_SYS_COLLIDER_RTTI));

/// 初期化関数 0x00d83590 / オブジェクト 0x0116edc8。
pub static NI_P_SYS_MODIFIER_ACTIVE_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysModifierActiveCtlr", Some(&NI_P_SYS_MODIFIER_BOOL_CTLR_RTTI));

/// 初期化関数 0x00d835b0 / オブジェクト 0x0116edd0。
pub static NI_P_SYS_INITIAL_ROT_SPEED_VAR_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysInitialRotSpeedVarCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d835d0 / オブジェクト 0x0116edd8。
pub static NI_P_SYS_INITIAL_ROT_SPEED_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysInitialRotSpeedCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d835f0 / オブジェクト 0x0116ede0。
pub static NI_P_SYS_INITIAL_ROT_ANGLE_VAR_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysInitialRotAngleVarCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83610 / オブジェクト 0x0116ede8。
pub static NI_P_SYS_INITIAL_ROT_ANGLE_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysInitialRotAngleCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83630 / オブジェクト 0x0116edf0。
pub static NI_P_SYS_GROW_FADE_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysGrowFadeModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83650 / オブジェクト 0x0116edf8。
pub static NI_P_SYS_GRAVITY_STRENGTH_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysGravityStrengthCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83670 / オブジェクト 0x0116ee00。
pub static NI_P_SYS_GRAVITY_FIELD_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysGravityFieldModifier", Some(&NI_P_SYS_FIELD_MODIFIER_RTTI));

/// 初期化関数 0x00d83690 / オブジェクト 0x0116ee08。
pub static NI_P_SYS_FIELD_MAX_DISTANCE_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysFieldMaxDistanceCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d836b0 / オブジェクト 0x0116ee10。
pub static NI_P_SYS_FIELD_MAGNITUDE_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysFieldMagnitudeCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d836d0 / オブジェクト 0x0116ee18。
pub static NI_P_SYS_FIELD_ATTENUATION_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysFieldAttenuationCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d836f0 / オブジェクト 0x0116ee20。
pub static NI_P_SYS_EMITTER_SPEED_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysEmitterSpeedCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83710 / オブジェクト 0x0116ee28。
pub static NI_P_SYS_EMITTER_PLANAR_ANGLE_VAR_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysEmitterPlanarAngleVarCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83730 / オブジェクト 0x0116ee30。
pub static NI_P_SYS_EMITTER_PLANAR_ANGLE_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysEmitterPlanarAngleCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83750 / オブジェクト 0x0116ee38。
pub static NI_P_SYS_EMITTER_LIFE_SPAN_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysEmitterLifeSpanCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83770 / オブジェクト 0x0116ee40。
pub static NI_P_SYS_EMITTER_INITIAL_RADIUS_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysEmitterInitialRadiusCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83790 / オブジェクト 0x0116ee48。
pub static NI_P_SYS_EMITTER_DECLINATION_VAR_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysEmitterDeclinationVarCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d837b0 / オブジェクト 0x0116ee50。
pub static NI_P_SYS_EMITTER_DECLINATION_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysEmitterDeclinationCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d837d0 / オブジェクト 0x0116ee58。
pub static NI_P_SYS_EMITTER_CTLR_DATA_RTTI: RttiObject = RttiObject::new("NiPSysEmitterCtlrData", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d837f0 / オブジェクト 0x0116ee60。
pub static NI_P_SYS_DRAG_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysDragModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83810 / オブジェクト 0x0116ee68。
pub static NI_P_SYS_DRAG_FIELD_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysDragFieldModifier", Some(&NI_P_SYS_FIELD_MODIFIER_RTTI));

/// 初期化関数 0x00d83830 / オブジェクト 0x0116ee70。
pub static NI_P_SYS_COLOR_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysColorModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83850 / オブジェクト 0x0116ee78。
pub static NI_P_SYS_COLLIDER_MANAGER_RTTI: RttiObject = RttiObject::new("NiPSysColliderManager", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83870 / オブジェクト 0x0116ee80。
pub static NI_P_SYS_BOUND_UPDATE_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysBoundUpdateModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83890 / オブジェクト 0x0116ee88。
pub static NI_P_SYS_BOMB_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysBombModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d838b0 / オブジェクト 0x0116ee90。
pub static NI_P_SYS_AGE_DEATH_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysAgeDeathModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d838d0 / オブジェクト 0x0116ee98。
pub static NI_P_SYS_AIR_FIELD_SPREAD_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysAirFieldSpreadCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d838f0 / オブジェクト 0x0116eea0。
pub static NI_P_SYS_AIR_FIELD_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysAirFieldModifier", Some(&NI_P_SYS_FIELD_MODIFIER_RTTI));

/// 初期化関数 0x00d83910 / オブジェクト 0x0116eea8。
pub static NI_P_SYS_AIR_FIELD_INHERIT_VELOCITY_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysAirFieldInheritVelocityCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83930 / オブジェクト 0x0116eeb0。
pub static NI_P_SYS_AIR_FIELD_AIR_FRICTION_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysAirFieldAirFrictionCtlr", Some(&NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI));

/// 初期化関数 0x00d83950 / オブジェクト 0x0116eeb8。
pub static NI_MESH_P_SYS_DATA_RTTI: RttiObject = RttiObject::new("NiMeshPSysData", Some(&NI_P_SYS_DATA_RTTI));

/// 初期化関数 0x00d83970 / オブジェクト 0x0116eec0。
pub static NI_P_SYS_FIELD_MODIFIER_RTTI: RttiObject = RttiObject::new("NiPSysFieldModifier", Some(&NI_P_SYS_MODIFIER_RTTI));

/// 初期化関数 0x00d83990 / オブジェクト 0x0116eec8。
pub static NI_P_SYS_COLLIDER_RTTI: RttiObject = RttiObject::new("NiPSysCollider", Some(&NI_OBJECT_RTTI));

/// 初期化関数 0x00d839b0 / オブジェクト 0x0116eed0。
pub static NI_P_SYS_MODIFIER_BOOL_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysModifierBoolCtlr", Some(&NI_P_SYS_MODIFIER_CTLR_RTTI));

/// 初期化関数 0x00d839d0 / オブジェクト 0x0116eed8。
pub static NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI: RttiObject = RttiObject::new("NiPSysModifierFloatCtlr", Some(&NI_P_SYS_MODIFIER_CTLR_RTTI));

/// 初期化関数 0x00d839f0 / オブジェクト 0x0116eeec。
pub static BS_FADE_NODE_RTTI: RttiObject = RttiObject::new("BSFadeNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d83a70 / オブジェクト 0x0116ef1c。
pub static DISTANT_LOD_SHADER_PROPERTY_RTTI: RttiObject = RttiObject::new("DistantLODShaderProperty", Some(&BS_SHADER_LIGHTING_PROPERTY_RTTI));

/// 初期化関数 0x00d83db0 / オブジェクト 0x0116f448。
pub static TALL_GRASS_SHADER_PROPERTY_RTTI: RttiObject = RttiObject::new("TallGrassShaderProperty", Some(&BS_SHADER_LIGHTING_PROPERTY_RTTI));

/// 初期化関数 0x00d83dd0 / オブジェクト 0x0116fc60。
pub static SHADOW_SCENE_NODE_RTTI: RttiObject = RttiObject::new("ShadowSceneNode", Some(&NI_NODE_RTTI));

/// 初期化関数 0x00d83e10 / オブジェクト 0x0116fd88。
pub static BS_SHADER_ACCUMULATOR_RTTI: RttiObject = RttiObject::new("BSShaderAccumulator", Some(&NI_ALPHA_ACCUMULATOR_RTTI));

/// 初期化関数 0x00d83e40 / オブジェクト 0x0116fd98。
pub static BS_SHADER_PP_LIGHTING_PROPERTY_RTTI: RttiObject = RttiObject::new("BSShaderPPLightingProperty", Some(&BS_SHADER_LIGHTING_PROPERTY_RTTI));

/// 初期化関数 0x00d83e60 / オブジェクト 0x0116fda0。
pub static WATER_SHADER_PROPERTY_RTTI: RttiObject = RttiObject::new("WaterShaderProperty", Some(&BS_SHADER_PROPERTY_RTTI));

/// 初期化関数 0x00d865a0 / オブジェクト 0x0117a600。
pub static NI_GPU_PROGRAM_CACHE_RTTI: RttiObject = RttiObject::new("NiGPUProgramCache", None);


/// 回収基底オブジェクト (台帳行ではない): 初期化関数 0x00d865e0 / オブジェクト 0x0117a610。
pub static NI_GPU_PROGRAM_RTTI: RttiObject = RttiObject::new("NiGPUProgram", None);

/// 回収基底オブジェクト (台帳行ではない): 初期化関数 0x00d83f20 / オブジェクト 0x011702e0。
pub static BS_SHADER_LIGHTING_PROPERTY_RTTI: RttiObject = RttiObject::new("BSShaderLightingProperty", Some(&BS_SHADER_PROPERTY_RTTI));

/// 回収基底オブジェクト (台帳行ではない): 初期化関数 0x00d84690 / オブジェクト 0x011761e4。
pub static BS_SHADER_PROPERTY_RTTI: RttiObject = RttiObject::new("BSShaderProperty", Some(&NI_SHADE_PROPERTY_RTTI));

/// 初期化関数のアドレス順に並べた全 RTTI オブジェクト (429 件)。
pub static RTTI_OBJECTS: &[&RttiObject] = &[
    &BS_SPLATTER_EXTRA_DATA_RTTI,
    &BGS_DECAL_NODE_RTTI,
    &BS_ANIM_GROUP_SEQUENCE_RTTI,
    &BGS_ADDON_NODE_SOUND_HANDLE_EXTRA_RTTI,
    &BS_FACE_GEN_ANIMATION_DATA_RTTI,
    &BS_FACE_GEN_MODEL_EXTRA_DATA_RTTI,
    &BS_FACE_GEN_BASE_MORPH_EXTRA_DATA_RTTI,
    &BS_FACE_GEN_MORPH_DATA_RTTI,
    &BS_FACE_GEN_MORPH_DATA_HEAD_RTTI,
    &BS_FACE_GEN_MORPH_DATA_HAIR_RTTI,
    &BS_FACE_GEN_NI_NODE_RTTI,
    &BS_TREE_NODE_RTTI,
    &BSTE_CREATE_TASK_RTTI,
    &BS_TEMP_EFFECT_RTTI,
    &BS_TEMP_EFFECT_DEBRIS_RTTI,
    &BS_TEMP_EFFECT_GEOMETRY_DECAL_RTTI,
    &BS_TEMP_EFFECT_PARTICLE_RTTI,
    &BS_TEMP_EFFECT_SIMPLE_DECAL_RTTI,
    &MAGIC_HIT_EFFECT_RTTI,
    &MAGIC_MODEL_HIT_EFFECT_RTTI,
    &MAGIC_SHADER_HIT_EFFECT_RTTI,
    &SCENE_GRAPH_RTTI,
    &BS_DOOR_HAVOK_CONTROLLER_RTTI,
    &BS_PLAYER_DISTANCE_CHECK_CONTROLLER_RTTI,
    &NI_COLLISION_DATA_RTTI,
    &NI_OBJECT_NET_RTTI,
    &NI_OBJECT_RTTI,
    &NI_PROPERTY_RTTI,
    &NI_ALPHA_PROPERTY_RTTI,
    &NI_AV_OBJECT_RTTI,
    &NI_TEXTURE_RTTI,
    &NI_RENDERER_RTTI,
    &NI_VERTEX_COLOR_PROPERTY_RTTI,
    &NI_Z_BUFFER_PROPERTY_RTTI,
    &NI_NODE_RTTI,
    &NI_SOURCE_TEXTURE_RTTI,
    &NI_SOURCE_CUBE_MAP_RTTI,
    &NI_GEOMETRY_DATA_RTTI,
    &NI_DYNAMIC_EFFECT_RTTI,
    &NI_CULLING_PROCESS_RTTI,
    &NI_TEXTURING_PROPERTY_RTTI,
    &BS_DISMEMBER_SKIN_INSTANCE_RTTI,
    &NI_TIME_CONTROLLER_RTTI,
    &NI_DEFAULT_AV_OBJECT_PALETTE_RTTI,
    &NI_STENCIL_PROPERTY_RTTI,
    &NI_CAMERA_RTTI,
    &NI_TRI_STRIPS_RTTI,
    &NI_LIGHT_RTTI,
    &NI_ADDITIONAL_GEOMETRY_DATA_RTTI,
    &NI_STRING_EXTRA_DATA_RTTI,
    &NI_TRI_SHAPE_RTTI,
    &NI_LINES_RTTI,
    &NI_MATERIAL_PROPERTY_RTTI,
    &NI_DIRECTIONAL_LIGHT_RTTI,
    &NI_TRI_STRIPS_DATA_RTTI,
    &NI_EXTRA_DATA_RTTI,
    &NI_TRI_SHAPE_DATA_RTTI,
    &NI_PIXEL_DATA_RTTI,
    &NI_POINT_LIGHT_RTTI,
    &NI_BILLBOARD_NODE_RTTI,
    &NI_BINARY_EXTRA_DATA_RTTI,
    &BS_PACKED_ADDITIONAL_GEOMETRY_DATA_RTTI,
    &NI_RENDERED_TEXTURE_RTTI,
    &NI_COLLISION_OBJECT_RTTI,
    &NI_GEOMETRY_RTTI,
    &NI_TRI_SHAPE_DYNAMIC_DATA_RTTI,
    &NI_TASK_RTTI,
    &NI_PARALLEL_UPDATE_TASK_MANAGER_RTTI,
    &NI_PARALLEL_UPDATE_TASK_MANAGER__SIGNAL_TASK_RTTI,
    &NI_SKIN_PARTITION_RTTI,
    &NI_SKIN_INSTANCE_RTTI,
    &NI_SKIN_DATA_RTTI,
    &BS_RESIZABLE_TRI_SHAPE_RTTI,
    &BS_SEGMENTED_TRI_SHAPE_RTTI,
    &NI_SCREEN_ELEMENTS_DATA_RTTI,
    &NI_SCREEN_ELEMENTS_RTTI,
    &NI_SWITCH_NODE_RTTI,
    &NI_PARTICLES_RTTI,
    &NI_VERT_WEIGHTS_EXTRA_DATA_RTTI,
    &NI_AV_OBJECT_PALETTE_RTTI,
    &NI_TRI_BASED_GEOM_RTTI,
    &NI_LINES_DATA_RTTI,
    &NI_TRI_BASED_GEOM_DATA_RTTI,
    &NI_PALETTE_RTTI,
    &NI2_D_BUFFER_RTTI,
    &NI_SHADER_RTTI,
    &NI_SHADER__NI_SHADER_INSTANCE_DESCRIPTOR_RTTI,
    &NI_TASK_MANAGER_RTTI,
    &NI_PARTICLES_DATA_RTTI,
    &NI_MATERIAL_RTTI,
    &NI_SCREEN_GEOMETRY_DATA_RTTI,
    &NI_SCREEN_GEOMETRY_RTTI,
    &NI_SCREEN_POLYGON_RTTI,
    &NI_SCREEN_SPACE_CAMERA_RTTI,
    &NI_VECTOR_EXTRA_DATA_RTTI,
    &NI_TRI_STRIPS_DYNAMIC_DATA_RTTI,
    &NI_TEXTURE_EFFECT_RTTI,
    &NI_SWITCH_STRING_EXTRA_DATA_RTTI,
    &NI_STRINGS_EXTRA_DATA_RTTI,
    &NI_SPOT_LIGHT_RTTI,
    &NI_SPECULAR_PROPERTY_RTTI,
    &NI_SORT_ADJUST_NODE_RTTI,
    &NI_SHADE_PROPERTY_RTTI,
    &NI_SCREEN_TEXTURE_RTTI,
    &NI_SCREEN_LOD_DATA_RTTI,
    &NI_RANGE_LOD_DATA_RTTI,
    &NI_PERSISTENT_SRC_TEXTURE_RENDERER_DATA_RTTI,
    &NI_PARTICLE_MESHES_DATA_RTTI,
    &NI_PARTICLE_MESHES_RTTI,
    &NI_LOD_NODE_RTTI,
    &NI_INTEGERS_EXTRA_DATA_RTTI,
    &NI_INTEGER_EXTRA_DATA_RTTI,
    &NI_FOG_PROPERTY_RTTI,
    &NI_FLOATS_EXTRA_DATA_RTTI,
    &NI_FLOAT_EXTRA_DATA_RTTI,
    &NI_DITHER_PROPERTY_RTTI,
    &NI_COLOR_EXTRA_DATA_RTTI,
    &NI_BSP_NODE_RTTI,
    &NI_BOOLEAN_EXTRA_DATA_RTTI,
    &NI_CULLING_PROPERTY_RTTI,
    &NI_AMBIENT_LIGHT_RTTI,
    &NI_ALPHA_ACCUMULATOR_RTTI,
    &NI_DEPTH_STENCIL_BUFFER_RTTI,
    &NI_SINGLE_SHADER_MATERIAL_RTTI,
    &NI_LOD_DATA_RTTI,
    &NI_BACK_TO_FRONT_ACCUMULATOR_RTTI,
    &NI_ACCUMULATOR_RTTI,
    &NI_DX9_RENDERER_RTTI,
    &NI_DX92_D_BUFFER_DATA_RTTI,
    &NI_DX9_TEXTURE_BUFFER_DATA_RTTI,
    &NI_DX9_DEPTH_STENCIL_BUFFER_DATA_RTTI,
    &NI_DX9_IMPLICIT_DEPTH_STENCIL_BUFFER_DATA_RTTI,
    &NI_DX9_DIRECT3_D_DEPTH_STENCIL_BUFFER_DATA_RTTI,
    &NI_DX9_ADDITIONAL_DEPTH_STENCIL_BUFFER_DATA_RTTI,
    &NI_DX9_ONSCREEN_BUFFER_DATA_RTTI,
    &NI_DX9_IMPLICIT_BUFFER_DATA_RTTI,
    &NI_DX9_SWAP_CHAIN_BUFFER_DATA_RTTI,
    &NI_DX9_SWAP_CHAIN_DEPTH_STENCIL_BUFFER_DATA_RTTI,
    &NI_D3_D_CONTROLLER_RTTI,
    &NI_DX9_FRAGMENT_SHADER_RTTI,
    &NI_DX9_DIRECT3_D_TEXTURE_RTTI,
    &NI_DX9_ERROR_SHADER_RTTI,
    &NI_D3_D_SHADER_INTERFACE_RTTI,
    &NI_DX9_PERSISTENT_SRC_TEXTURE_RENDERER_DATA_RTTI,
    &NI_D3_D_SHADER_RTTI,
    &NI_D3_D_SHADER_CONSTANT_MAP_RTTI,
    &NI_D3_DHLSL_PIXEL_SHADER_RTTI,
    &NI_D3_DHLSL_VERTEX_SHADER_RTTI,
    &NI_D3_D_SHADER_PROGRAM_RTTI,
    &NI_D3_D_PIXEL_SHADER_RTTI,
    &NI_D3_D_VERTEX_SHADER_RTTI,
    &NI_INTERP_CONTROLLER_RTTI,
    &NI_CONTROLLER_MANAGER_RTTI,
    &NI_MULTI_TARGET_TRANSFORM_CONTROLLER_RTTI,
    &NI_CONTROLLER_SEQUENCE_RTTI,
    &NI_TRANSFORM_CONTROLLER_RTTI,
    &NI_BLEND_INTERPOLATOR_RTTI,
    &NI_SINGLE_INTERP_CONTROLLER_RTTI,
    &NI_BLEND_ACCUM_TRANSFORM_INTERPOLATOR_RTTI,
    &BS_MULTI_TARGET_TREAD_TRANSF_CONTROLLER_RTTI,
    &NI_GEOM_MORPHER_CONTROLLER_RTTI,
    &NI_FLOAT_DATA_RTTI,
    &NI_COLOR_DATA_RTTI,
    &NI_FLOAT_INTERPOLATOR_RTTI,
    &NI_KEY_BASED_INTERPOLATOR_RTTI,
    &NI_COLOR_INTERPOLATOR_RTTI,
    &NI_PATH_INTERPOLATOR_RTTI,
    &NI_TRANSFORM_INTERPOLATOR_RTTI,
    &NI_BLEND_FLOAT_INTERPOLATOR_RTTI,
    &NI_BLEND_TRANSFORM_INTERPOLATOR_RTTI,
    &NI_FLOAT_EXTRA_DATA_CONTROLLER_RTTI,
    &NI_MORPH_DATA_RTTI,
    &BS_FRUSTUM_FOV_CONTROLLER_RTTI,
    &BS_BLEND_TREAD_TRANSF_INTERPOLATOR_RTTI,
    &BS_TREAD_TRANSF_INTERPOLATOR_RTTI,
    &BS_ROT_ACCUM_TRANSF_INTERPOLATOR_RTTI,
    &BS_LOOK_IK_NOTE_RTTI,
    &BS_GRAB_IK_NOTE_RTTI,
    &BS_ANIM_NOTE_RTTI,
    &BS_ANIM_NOTES_RTTI,
    &NI_VIS_CONTROLLER_RTTI,
    &NI_UV_DATA_RTTI,
    &NI_UV_CONTROLLER_RTTI,
    &NI_TEXTURE_TRANSFORM_CONTROLLER_RTTI,
    &NI_TEXT_KEY_EXTRA_DATA_RTTI,
    &NI_STRING_PALETTE_RTTI,
    &NI_SEQUENCE_STREAM_HELPER_RTTI,
    &NI_SEQUENCE_RTTI,
    &NI_ROT_DATA_RTTI,
    &NI_ROLL_CONTROLLER_RTTI,
    &NI_QUATERNION_INTERPOLATOR_RTTI,
    &NI_POS_DATA_RTTI,
    &NI_POINT3_INTERPOLATOR_RTTI,
    &NI_PATH_CONTROLLER_RTTI,
    &NI_MATERIAL_COLOR_CONTROLLER_RTTI,
    &NI_LOOK_AT_INTERPOLATOR_RTTI,
    &NI_LOOK_AT_CONTROLLER_RTTI,
    &NI_LIGHT_DIMMER_CONTROLLER_RTTI,
    &NI_LIGHT_COLOR_CONTROLLER_RTTI,
    &NI_KEYFRAME_MANAGER_RTTI,
    &NI_TRANSFORM_DATA_RTTI,
    &NI_FLOATS_EXTRA_DATA_POINT3_CONTROLLER_RTTI,
    &NI_FLOATS_EXTRA_DATA_CONTROLLER_RTTI,
    &NI_FLIP_CONTROLLER_RTTI,
    &NI_COLOR_EXTRA_DATA_CONTROLLER_RTTI,
    &NI_B_SPLINE_TRANSFORM_INTERPOLATOR_RTTI,
    &NI_B_SPLINE_POINT3_INTERPOLATOR_RTTI,
    &NI_B_SPLINE_FLOAT_INTERPOLATOR_RTTI,
    &NI_B_SPLINE_COMP_TRANSFORM_INTERPOLATOR_RTTI,
    &NI_B_SPLINE_COMP_POINT3_INTERPOLATOR_RTTI,
    &NI_B_SPLINE_COMP_FLOAT_INTERPOLATOR_RTTI,
    &NI_B_SPLINE_COMP_COLOR_INTERPOLATOR_RTTI,
    &NI_B_SPLINE_COLOR_INTERPOLATOR_RTTI,
    &NI_B_SPLINE_DATA_RTTI,
    &NI_B_SPLINE_BASIS_DATA_RTTI,
    &NI_BOOL_TIMELINE_INTERPOLATOR_RTTI,
    &NI_BOOL_INTERPOLATOR_RTTI,
    &NI_BOOL_DATA_RTTI,
    &NI_BONE_LOD_CONTROLLER_RTTI,
    &NI_BLEND_QUATERNION_INTERPOLATOR_RTTI,
    &NI_BLEND_POINT3_INTERPOLATOR_RTTI,
    &NI_BLEND_COLOR_INTERPOLATOR_RTTI,
    &NI_BLEND_BOOL_INTERPOLATOR_RTTI,
    &NI_ALPHA_CONTROLLER_RTTI,
    &NI_GEOM_MORPHER_UPDATE_TASK_RTTI,
    &NI_INTERPOLATOR_RTTI,
    &NI_EXTRA_DATA_CONTROLLER_RTTI,
    &NI_FLOAT_INTERP_CONTROLLER_RTTI,
    &NI_BOOL_INTERP_CONTROLLER_RTTI,
    &NI_FLOAT_CONTROLLER_RTTI,
    &NI_POINT3_INTERP_CONTROLLER_RTTI,
    &NI_B_SPLINE_INTERPOLATOR_RTTI,
    &BHK_COLLISION_OBJECT_RTTI,
    &BHK_WORLD_RTTI,
    &BHK_NI_COLLISION_OBJECT_RTTI,
    &BHK_BLEND_COLLISION_OBJECT_RTTI,
    &BHK_SHAPE_RTTI,
    &BHK_REF_OBJECT_RTTI,
    &BHK_SERIALIZABLE_RTTI,
    &BHK_ACTION_RTTI,
    &BHK_UNARY_ACTION_RTTI,
    &BHK_MOUSE_SPRING_ACTION_RTTI,
    &BHK_P_COLLISION_OBJECT_RTTI,
    &BHK_WORLD_OBJECT_RTTI,
    &WEAPON_OBJECT_RTTI,
    &BHK_BINARY_ACTION_RTTI,
    &BHK_CONSTRAINT_RTTI,
    &BHK_LIST_SHAPE_RTTI,
    &BHK_TRANSFORM_SHAPE_RTTI,
    &BHK_RIGID_BODY_RTTI,
    &BHK_BLEND_COLLISION_OBJECT_ADD_ROTATION_RTTI,
    &BHK_WORLD_M_RTTI,
    &BHK_ENTITY_RTTI,
    &BHK_PHANTOM_RTTI,
    &BHK_SPHERE_REP_SHAPE_RTTI,
    &BHK_CONVEX_SHAPE_RTTI,
    &BHK_SHAPE_PHANTOM_RTTI,
    &BHK_AABB_PHANTOM_RTTI,
    &BHK_SIMPLE_SHAPE_PHANTOM_RTTI,
    &BHK_SPHERE_SHAPE_RTTI,
    &HK_PACKED_NI_TRI_STRIPS_DATA_RTTI,
    &BHK_BV_TREE_SHAPE_RTTI,
    &BHK_PACKED_NI_TRI_STRIPS_SHAPE_RTTI,
    &BHK_NI_TRI_STRIPS_SHAPE_RTTI,
    &BHK_BOX_SHAPE_RTTI,
    &BHK_BLEND_CONTROLLER_RTTI,
    &BHK_AVOID_BOX_RTTI,
    &BHK_MALLEABLE_CONSTRAINT_RTTI,
    &BHK_LIMITED_HINGE_CONSTRAINT_RTTI,
    &BHK_CAPSULE_SHAPE_RTTI,
    &BHK_TRI_SAMPLED_HEIGHT_FIELD_BV_TREE_SHAPE_RTTI,
    &BHK_RIGID_BODY_T_RTTI,
    &BHK_SP_COLLISION_OBJECT_RTTI,
    &BHK_MULTI_SPHERE_SHAPE_RTTI,
    &BHK_CHARACTER_PROXY_RTTI,
    &BHK_FORCE_CONTROLLER_RTTI,
    &BHK_ORIENT_HINGED_BODY_ACTION_RTTI,
    &BHK_RAGDOLL_TEMPLATE_DATA_RTTI,
    &BHK_RAGDOLL_TEMPLATE_RTTI,
    &BHK_LIQUID_ACTION_RTTI,
    &BHK_HINGE_CONSTRAINT_RTTI,
    &BHK_COLLISION_BOX_RTTI,
    &BHK_POSE_ARRAY_RTTI,
    &BHK_EXTRA_DATA_RTTI,
    &BHK_CACHING_SHAPE_PHANTOM_RTTI,
    &BHK_SPRING_ACTION_RTTI,
    &BHK_MOTOR_ACTION_RTTI,
    &BHK_DASHPOT_ACTION_RTTI,
    &BHK_ANGULAR_DASHPOT_ACTION_RTTI,
    &BHK_BREAKABLE_CONSTRAINT_RTTI,
    &BHK_WHEEL_CONSTRAINT_RTTI,
    &BHK_STIFF_SPRING_CONSTRAINT_RTTI,
    &BHK_RAGDOLL_LIMITS_CONSTRAINT_RTTI,
    &BHK_RAGDOLL_CONSTRAINT_RTTI,
    &BHK_PRISMATIC_CONSTRAINT_RTTI,
    &BHK_FIXED_CONSTRAINT_RTTI,
    &BHK_HINGE_LIMITS_CONSTRAINT_RTTI,
    &BHK_BALL_SOCKET_CONSTRAINT_CHAIN_RTTI,
    &BHK_BALL_AND_SOCKET_CONSTRAINT_RTTI,
    &BHK_MOPP_BV_TREE_SHAPE_RTTI,
    &BHK_TRIANGLE_SHAPE_RTTI,
    &BHK_PLANE_SHAPE_RTTI,
    &BHK_EXTENDED_MESH_SHAPE_RTTI,
    &BHK_EXTENDED_MESH_SHAPE_DATA_RTTI,
    &BHK_CYLINDER_SHAPE_RTTI,
    &BHK_CONVEX_VERTICES_SHAPE_RTTI,
    &BHK_CONVEX_TRANSFORM_SHAPE_RTTI,
    &BHK_CONVEX_SWEEP_SHAPE_RTTI,
    &BHK_CONVEX_LIST_SHAPE_RTTI,
    &BHK_SHAPE_COLLECTION_RTTI,
    &BHK_CHAR_CONTROLLER_SHAPE_RTTI,
    &BHK_POSITION_CONSTRAINT_MOTOR_RTTI,
    &BHK_VELOCITY_CONSTRAINT_MOTOR_RTTI,
    &BHK_SPRING_DAMPER_CONSTRAINT_MOTOR_RTTI,
    &BHK_GENERIC_CONSTRAINT_RTTI,
    &BHK_CONSTRAINT_CHAIN_RTTI,
    &BHK_HEIGHT_FIELD_SHAPE_RTTI,
    &BHK_POINT_TO_PATH_CONSTRAINT_RTTI,
    &BS_OCCLUSION_PLANE_RTTI,
    &BS_MULTI_BOUND_RTTI,
    &BS_MULTI_BOUND_OBB_RTTI,
    &BS_MULTI_BOUND_AABB_RTTI,
    &BS_MULTI_BOUND_ROOM_RTTI,
    &BSX_FLAGS_RTTI,
    &BS_VALUE_NODE_RTTI,
    &BS_TEMP_NODE_MANAGER_RTTI,
    &BS_TEMP_NODE_RTTI,
    &BS_RANGE_NODE_RTTI,
    &BS_MULTI_BOUND_NODE_RTTI,
    &BS_WIND_MODIFIER_RTTI,
    &BS_BLAST_NODE_RTTI,
    &BS_DEBRIS_NODE_RTTI,
    &BS_DAMAGE_STAGE_RTTI,
    &BS_CULLING_PROCESS_RTTI,
    &BS_MULTI_BOUND_SHAPE_RTTI,
    &BS_MULTI_BOUND_SPHERE_RTTI,
    &BS_PORTAL_RTTI,
    &BS_PORTAL_SHARED_NODE_RTTI,
    &BS_PARTICLE_SYSTEM_MANAGER_RTTI,
    &BS_SCENE_GRAPH_RTTI,
    &NI_BS_BONE_LOD_CONTROLLER_RTTI,
    &BS_FURNITURE_MARKER_RTTI,
    &BS_BOUND_RTTI,
    &BSP_SYS_MULTI_TARGET_EMITTER_CTLR_RTTI,
    &BS_SCISSOR_TRI_SHAPE_RTTI,
    &BS_NI_NODE_RTTI,
    &BSP_SYS_STRIP_UPDATE_MODIFIER_RTTI,
    &BSP_SYS_SIMPLE_COLOR_MODIFIER_RTTI,
    &BS_MULTI_BOUND_CAPSULE_RTTI,
    &BS_MASTER_PARTICLE_SYSTEM_RTTI,
    &BSW_ARRAY_RTTI,
    &BSP_SYS_ARRAY_EMITTER_RTTI,
    &P_ARRAY_POINT_RTTI,
    &BS_PARENT_VELOCITY_MODIFIER_RTTI,
    &BS_DECAL_PLACEMENT_VECTOR_EXTRA_DATA_RTTI,
    &BS_REFERENCE_RTTI,
    &BS_NODE_REFERENCES_RTTI,
    &BS_TEXTURE_DATA_RTTI,
    &BS_ATTACH_POINTS_RTTI,
    &NI_PARTICLE_SYSTEM_RTTI,
    &NI_P_SYS_EMITTER_CTLR_RTTI,
    &NI_P_SYS_MESH_EMITTER_RTTI,
    &NI_P_SYS_CYLINDER_EMITTER_RTTI,
    &NI_P_SYS_SPHERE_EMITTER_RTTI,
    &NI_P_SYS_BOX_EMITTER_RTTI,
    &NI_P_SYS_MESH_UPDATE_MODIFIER_RTTI,
    &NI_P_SYS_ROTATION_MODIFIER_RTTI,
    &NI_MESH_PARTICLE_SYSTEM_RTTI,
    &NI_P_SYS_EMITTER_RTTI,
    &NI_P_SYS_GRAVITY_MODIFIER_RTTI,
    &NI_P_SYS_SPAWN_MODIFIER_RTTI,
    &NI_P_SYS_DATA_RTTI,
    &BS_STRIP_PARTICLE_SYSTEM_RTTI,
    &BS_STRIP_P_SYS_DATA_RTTI,
    &NI_P_SYS_MODIFIER_RTTI,
    &NI_P_SYS_VOLUME_EMITTER_RTTI,
    &NI_P_SYS_MODIFIER_CTLR_RTTI,
    &NI_P_SYS_UPDATE_TASK_RTTI,
    &NI_P_SYS_VORTEX_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_UPDATE_CTLR_RTTI,
    &NI_P_SYS_TURBULENCE_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_SPHERICAL_COLLIDER_RTTI,
    &NI_P_SYS_RESET_ON_LOOP_CTLR_RTTI,
    &NI_P_SYS_RADIAL_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_POSITION_MODIFIER_RTTI,
    &NI_P_SYS_PLANAR_COLLIDER_RTTI,
    &NI_P_SYS_MODIFIER_ACTIVE_CTLR_RTTI,
    &NI_P_SYS_INITIAL_ROT_SPEED_VAR_CTLR_RTTI,
    &NI_P_SYS_INITIAL_ROT_SPEED_CTLR_RTTI,
    &NI_P_SYS_INITIAL_ROT_ANGLE_VAR_CTLR_RTTI,
    &NI_P_SYS_INITIAL_ROT_ANGLE_CTLR_RTTI,
    &NI_P_SYS_GROW_FADE_MODIFIER_RTTI,
    &NI_P_SYS_GRAVITY_STRENGTH_CTLR_RTTI,
    &NI_P_SYS_GRAVITY_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_FIELD_MAX_DISTANCE_CTLR_RTTI,
    &NI_P_SYS_FIELD_MAGNITUDE_CTLR_RTTI,
    &NI_P_SYS_FIELD_ATTENUATION_CTLR_RTTI,
    &NI_P_SYS_EMITTER_SPEED_CTLR_RTTI,
    &NI_P_SYS_EMITTER_PLANAR_ANGLE_VAR_CTLR_RTTI,
    &NI_P_SYS_EMITTER_PLANAR_ANGLE_CTLR_RTTI,
    &NI_P_SYS_EMITTER_LIFE_SPAN_CTLR_RTTI,
    &NI_P_SYS_EMITTER_INITIAL_RADIUS_CTLR_RTTI,
    &NI_P_SYS_EMITTER_DECLINATION_VAR_CTLR_RTTI,
    &NI_P_SYS_EMITTER_DECLINATION_CTLR_RTTI,
    &NI_P_SYS_EMITTER_CTLR_DATA_RTTI,
    &NI_P_SYS_DRAG_MODIFIER_RTTI,
    &NI_P_SYS_DRAG_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_COLOR_MODIFIER_RTTI,
    &NI_P_SYS_COLLIDER_MANAGER_RTTI,
    &NI_P_SYS_BOUND_UPDATE_MODIFIER_RTTI,
    &NI_P_SYS_BOMB_MODIFIER_RTTI,
    &NI_P_SYS_AGE_DEATH_MODIFIER_RTTI,
    &NI_P_SYS_AIR_FIELD_SPREAD_CTLR_RTTI,
    &NI_P_SYS_AIR_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_AIR_FIELD_INHERIT_VELOCITY_CTLR_RTTI,
    &NI_P_SYS_AIR_FIELD_AIR_FRICTION_CTLR_RTTI,
    &NI_MESH_P_SYS_DATA_RTTI,
    &NI_P_SYS_FIELD_MODIFIER_RTTI,
    &NI_P_SYS_COLLIDER_RTTI,
    &NI_P_SYS_MODIFIER_BOOL_CTLR_RTTI,
    &NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI,
    &BS_FADE_NODE_RTTI,
    &DISTANT_LOD_SHADER_PROPERTY_RTTI,
    &TALL_GRASS_SHADER_PROPERTY_RTTI,
    &SHADOW_SCENE_NODE_RTTI,
    &BS_SHADER_ACCUMULATOR_RTTI,
    &BS_SHADER_PP_LIGHTING_PROPERTY_RTTI,
    &WATER_SHADER_PROPERTY_RTTI,
    &NI_GPU_PROGRAM_CACHE_RTTI,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtti_object_count_matches_extracted_census() {
        assert_eq!(RTTI_OBJECTS.len(), 429);
    }

    #[test]
    fn rtti_names_are_unique() {
        for (index, object) in RTTI_OBJECTS.iter().enumerate() {
            assert!(RTTI_OBJECTS[..index].iter().all(|other| other.name() != object.name()));
        }
    }
}
