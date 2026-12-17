//! # fo3_render
//!
//! Fallout 3 (Gamebryo 2.6) 向け wgpu レンダリングコアライブラリ。
//!
//! - `vertex`: GPU 頂点レイアウト (`Vertex`)
//! - `mesh`: NIF ジオメトリから GPU バッファへの変換 (`GpuMesh`)
//! - `texture`: DDS テクスチャ読み込みと GPU アップロード (`GpuTexture`)
//! - `camera`: Z-up 座標系オービットカメラ (`OrbitCamera`)
//! - `pipeline`: wgpu パイプライン・シェーダー管理 (`RenderContext`)
//! - `scene`: NIF シーングラフトラバース & 描画ノード構築 (`RenderScene`)

pub mod animation;
pub mod blend;
pub mod camera;
pub mod collision;
pub mod controller_manager;
pub mod controller_sequence;
pub mod facegen;
pub mod geom_morpher;
pub mod gpu_skin;
pub mod image_convert;
pub mod lighting;
pub mod image_space_manager;
pub mod face_binding;
pub mod lip;
pub mod lod;
pub mod particle_gpu;
pub mod particle_mesh_emitter;
pub mod particle_system;
pub mod particles;
pub mod post;
pub mod mesh;
pub mod pipeline;
pub mod resource;
pub mod scene;
pub mod sequence;
pub mod shadow_scene;
pub mod skinning;
pub mod texture;
pub mod dds_decode;
pub mod tri;
pub mod ui;
pub mod ui_xml;
pub mod menu_tile;
pub mod rendered_view;
pub mod vertex;

pub use animation::{
    apply_clip_pose, apply_pose, AnimationClip, AnimationPlayer, BoneChannel,
    BoneTransformOverride, CycleType, SkeletonPose,
};
pub use camera::{CameraUniform, OrbitCamera};
pub use collision::{extract_collision_lines, CollisionVertex, GpuCollisionMesh, HAVOK_SCALE};
pub use controller_sequence::{
    ControllerSequence, InterpArrayItem, SequenceIdTag, SequenceRef, TextKey, TextKeyData,
};
pub use facegen::{
    apply_geometry_morph, decode_dds_to_rgba8, parse_geometry_morph, parse_geometry_regions,
    parse_texture_morph, parse_texture_records, sample_texture_delta, synthesize_head_diffuse,
    EgtRecord, FaceRegionEntry, GeometryMorph, GeometryRegions, TextureMorph, TextureRecords,
};
pub use gpu_skin::{create_gpu_skin_mesh_from_partition, GpuBonePalette};
pub use image_convert::{
    can_convert_pixel_format, convert_image_data_extended, convert_mip_level, convert_to_bump_map,
    generate_mipmaps, is_supported_destination_format, is_supported_source_format, BinaryStream,
    DevImageConverter, DdsReader, FormatPrefs, ImageProperties, ImageReader, Palette, PixelData,
    PixelFormat, PixelFormatBitLayout, SliceStream, TgaReader,
};
pub use lighting::{GpuPointLight, LightingUniform, PlacedPointLight};
pub use shadow_scene::{
    LightData, LightKind, LightList, ShadowSceneLight, ShadowSceneNode, ShadowTextureManager,
};
pub use image_space_manager::{
    apply_projected_radial_blur, apply_scan_render_states, build_partial_screen_geometry,
    camera_distance_pair, effect_slot, export_pass_values, project_point_to_screen, BoolArray,
    CachedEntry, CachedEntryMap, DepthOfFieldEffectParams, DepthRadialBlurEffectParams,
    EffectHost, EffectShaderObject, ImageSpaceGlobals, ImageSpaceManager, ModifierParameterData,
    PassExportSource, Point2, Point3, Point4, PriorityPair, PriorityRequest, ProjectionCamera,
    RadialBlurEffectParams, RenderStateGroup, RgbaColor, ScreenRect, ShaderPass,
    StrengthEffectParams, SwappableHeader,
};
pub use lip::{LipFrame, LipSync, LIP_FPS};
pub use face_binding::FaceMeshBinding;
pub use tri::{evaluate_tri_positions, parse_tri_model, FaceMorphWeights, TriModel};
pub use lod::DlodSettings;
pub use post::{ImageSpaceState, PostChain, PostParams};
pub use rendered_view::{RenderedView, RACESEX_FACE_VIEW_KEY, SPECIAL_BOOK_VIEW_KEY};
pub use mesh::GpuMesh;
pub use pipeline::RenderContext;
pub use resource::{normalize_mesh_path, normalize_texture_path, NifCache, TextureCache};
pub use scene::{
    collect_bone_world_transforms, find_attach_bone_name, recompute_bone_world_map_with_pose,
    recompute_bone_world_maps_with_pose, resolve_bone_world_transforms,
    resolve_bone_world_transforms_by_name, AnimatedRigidMesh, AnimatedSkinMesh,
    RenderActorInstance, RenderMesh, RenderScene,
};
pub use sequence::{
    blend_bone_overrides, blend_multiple_poses, blend_poses, SequenceManager, SequenceTrack,
};
pub use skinning::{apply_skinning_cpu, apply_skinning_cpu_with_bones};
pub use texture::GpuTexture;
pub use ui::{colors as ui_colors, BitmapFont, GlyphMetrics, TextBatch, UiRenderer, UiVertex};
pub use ui_xml::{
    AtlasSubTexture, ComputedLayout, ExprOp, MenuNode, MenuRuntime, MenuXmlParser, NodeType,
    TextureAtlas, TraitSource, TraitValue,
};
pub use vertex::{BonePaletteUniform, SkinnedVertex, Vertex, MAX_BONES_PER_PALETTE};
pub mod b022_grass;
pub mod b022_grass_b;

pub mod lighting_info;
