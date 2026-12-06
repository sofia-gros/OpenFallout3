//! ゲームシステム初期化: ゲーム描画まわりの基盤を一度だけ立ち上げる
//! 初期化本体。実行済みフラグが立っていれば何もせずに戻り、立って
//! いなければフラグを立ててから、サブシステム初期化の呼び出し列、
//! 大域バウンドの初期化、そして 76 クラスの生成関数登録を、この順で
//! 行う。
//!
//! 登録はクラス名文字列をキー、生成関数を値として、大域レジストリ
//! (文字列キーのハッシュ表) へ登録する。生成関数はクラス毎に別行の
//! 担当であり、本モジュールは登録の順序と対応関係だけを持つ。
//! サブシステム初期化の呼び出し先も別行の担当のため、名前つきフック
//! (シーム) として外に出す。呼び出し列の中には本体が戻り命令 1 個
//! だけの空の初期化ステップが 2 回現れる。

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::stream::{register_object_loader, ObjectFactory};

/// 初期化が済んだかどうかを示す大域フラグ。最初の一回だけ本体が走る。
static GAME_SYSTEMS_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// 複製元の大域バウンド (4 ワード)。先頭 3 ワードだけが複製される。
pub static SOURCE_BOUND_WORDS: [AtomicU32; 4] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];

/// 複製先の大域バウンド (4 ワード)。先頭 3 ワードは複製元から写され、
/// 第 4 ワードは浮動小数点の 0.0 が格納される。
pub static GLOBAL_BOUND_WORDS: [AtomicU32; 4] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];

/// サブシステム初期化の呼び出し先フック群。呼び出しの順序は
/// `initialize_game_systems` の本体が決める。
pub struct GameSystemInitHooks {
    /// 固定ロックプール表を初期化する (大きな固定オブジェクトを生成し、大域スロットへ格納する)。
    pub initialize_lock_pool_table: fn(),
    /// 三角関数表を初期化する (定数倍と零値から表を埋める)。
    pub initialize_trig_tables: fn(),
    /// 136 エントリ × 8 バイトの固定エントリ表を確保し、エントリ毎の初期化コールバックで埋める。
    pub initialize_fixed_entry_table: fn(),
    /// 固定文字列群を文字列テーブルへ登録する (先頭は投影光源の名前)。
    pub intern_fixed_strings: fn(),
    /// 既定のアルファプロパティを生成する。
    pub create_default_alpha_property: fn(),
    /// 既定のフォグプロパティを生成する (色成分は大域既定値から複製される)。
    pub create_default_fog_property: fn(),
    /// 既定のマテリアルプロパティを生成する。
    pub create_default_material_property: fn(),
    /// 既定のシェードプロパティを生成する。
    pub create_default_shade_property: fn(),
    /// 二段構成の表初期化を行う (前段を呼んでから後段へ進む)。
    pub run_paired_table_init: fn(),
    /// 既定のステンシルプロパティを生成する。
    pub create_default_stencil_property: fn(),
    /// 既定のテクスチャプロパティを生成する。
    pub create_default_texturing_property: fn(),
    /// 既定のカリングプロパティを生成する (フラグ語の 1 ビットを落とす)。
    pub create_default_culling_property: fn(),
    /// 画像変換オブジェクトを生成する (1920 バイトの作業領域を持つ)。
    pub create_image_converter: fn(),
    /// クラス名 → 生成関数のハッシュ表 (バケット 59) を生成し、大域レジストリへ格納する。登録呼び出しはこの後にのみ行われる。
    pub create_factory_registry: fn(),
    /// プールから 24 バイトの領域を確保し、全て零で埋める。
    pub create_zeroed_pooled_block: fn(),
    /// 17 ワードの定数表を大域領域へ複製する。
    pub copy_default_word_table: fn(),
    /// 取得関数を呼び、その戻り値を大域スロットへ格納する。
    pub install_queried_global: fn(),
    /// 単一シェーダ材料ライブラリの名前を文字列テーブルへ登録し、結果を大域スロットへ格納する。
    pub register_shader_material_library_name: fn(),
    /// 材料名 → 材料の固定文字列ハッシュ表 (バケット 37) を生成し、関連フラグを落とす。
    pub create_material_name_map: fn(),
}

/// 登録される生成関数の集合。フィールドは生成関数 1 個につき 1 つで、
/// 同じ生成関数が複数のクラス名に登録される場合はフィールドを共有する
/// (自動法線パーティクルと回転パーティクルは通常パーティクルと、
/// クラスタアキュムレータはアルファアキュムレータと、衝突スイッチは
/// ノードと、それぞれ生成関数を共有する)。
pub struct ClassFactorySet {
    /// 「bs_packed_additional_geometry_data」を生成する関数。
    pub bs_packed_additional_geometry_data: ObjectFactory,
    /// 「ni_additional_geometry_data」を生成する関数。
    pub ni_additional_geometry_data: ObjectFactory,
    /// 「ni_alpha_accumulator」を生成する関数。
    pub ni_alpha_accumulator: ObjectFactory,
    /// 「ni_alpha_property」を生成する関数。
    pub ni_alpha_property: ObjectFactory,
    /// 「ni_ambient_light」を生成する関数。
    pub ni_ambient_light: ObjectFactory,
    /// 「ni_culling_property」を生成する関数。
    pub ni_culling_property: ObjectFactory,
    /// 「ni_particles」を生成する関数。
    pub ni_particles: ObjectFactory,
    /// 「ni_particles_data」を生成する関数。
    pub ni_particles_data: ObjectFactory,
    /// 「ni_billboard_node」を生成する関数。
    pub ni_billboard_node: ObjectFactory,
    /// 「ni_binary_extra_data」を生成する関数。
    pub ni_binary_extra_data: ObjectFactory,
    /// 「ni_boolean_extra_data」を生成する関数。
    pub ni_boolean_extra_data: ObjectFactory,
    /// 「ni_bsp_node」を生成する関数。
    pub ni_bsp_node: ObjectFactory,
    /// 「ni_camera」を生成する関数。
    pub ni_camera: ObjectFactory,
    /// 「ni_node」を生成する関数。
    pub ni_node: ObjectFactory,
    /// 「ni_color_extra_data」を生成する関数。
    pub ni_color_extra_data: ObjectFactory,
    /// 「ni_default_av_object_palette」を生成する関数。
    pub ni_default_av_object_palette: ObjectFactory,
    /// 「ni_directional_light」を生成する関数。
    pub ni_directional_light: ObjectFactory,
    /// 「ni_dither_property」を生成する関数。
    pub ni_dither_property: ObjectFactory,
    /// 「ni_extra_data」を生成する関数。
    pub ni_extra_data: ObjectFactory,
    /// 「ni_float_extra_data」を生成する関数。
    pub ni_float_extra_data: ObjectFactory,
    /// 「ni_floats_extra_data」を生成する関数。
    pub ni_floats_extra_data: ObjectFactory,
    /// 「ni_fog_property」を生成する関数。
    pub ni_fog_property: ObjectFactory,
    /// 「ni_integer_extra_data」を生成する関数。
    pub ni_integer_extra_data: ObjectFactory,
    /// 「ni_integers_extra_data」を生成する関数。
    pub ni_integers_extra_data: ObjectFactory,
    /// 「ni_lod_node」を生成する関数。
    pub ni_lod_node: ObjectFactory,
    /// 「ni_lines」を生成する関数。
    pub ni_lines: ObjectFactory,
    /// 「ni_lines_data」を生成する関数。
    pub ni_lines_data: ObjectFactory,
    /// 「ni_material_property」を生成する関数。
    pub ni_material_property: ObjectFactory,
    /// 「ni_palette」を生成する関数。
    pub ni_palette: ObjectFactory,
    /// 「ni_particle_meshes」を生成する関数。
    pub ni_particle_meshes: ObjectFactory,
    /// 「ni_particle_meshes_data」を生成する関数。
    pub ni_particle_meshes_data: ObjectFactory,
    /// 「ni_persistent_src_texture_renderer_data」を生成する関数。
    pub ni_persistent_src_texture_renderer_data: ObjectFactory,
    /// 「ni_pixel_data」を生成する関数。
    pub ni_pixel_data: ObjectFactory,
    /// 「ni_point_light」を生成する関数。
    pub ni_point_light: ObjectFactory,
    /// 「ni_range_lod_data」を生成する関数。
    pub ni_range_lod_data: ObjectFactory,
    /// 「ni_rotating_particles_data」を生成する関数。
    pub ni_rotating_particles_data: ObjectFactory,
    /// 「ni_screen_lod_data」を生成する関数。
    pub ni_screen_lod_data: ObjectFactory,
    /// 「ni_screen_elements」を生成する関数。
    pub ni_screen_elements: ObjectFactory,
    /// 「ni_screen_elements_data」を生成する関数。
    pub ni_screen_elements_data: ObjectFactory,
    /// 「ni_screen_texture」を生成する関数。
    pub ni_screen_texture: ObjectFactory,
    /// 「ni_shade_property」を生成する関数。
    pub ni_shade_property: ObjectFactory,
    /// 「ni_skin_data」を生成する関数。
    pub ni_skin_data: ObjectFactory,
    /// 「ni_skin_instance」を生成する関数。
    pub ni_skin_instance: ObjectFactory,
    /// 「bs_dismember_skin_instance」を生成する関数。
    pub bs_dismember_skin_instance: ObjectFactory,
    /// 「ni_skin_partition」を生成する関数。
    pub ni_skin_partition: ObjectFactory,
    /// 「ni_sort_adjust_node」を生成する関数。
    pub ni_sort_adjust_node: ObjectFactory,
    /// 「ni_source_texture」を生成する関数。
    pub ni_source_texture: ObjectFactory,
    /// 「ni_source_cube_map」を生成する関数。
    pub ni_source_cube_map: ObjectFactory,
    /// 「ni_specular_property」を生成する関数。
    pub ni_specular_property: ObjectFactory,
    /// 「ni_spot_light」を生成する関数。
    pub ni_spot_light: ObjectFactory,
    /// 「ni_stencil_property」を生成する関数。
    pub ni_stencil_property: ObjectFactory,
    /// 「ni_string_extra_data」を生成する関数。
    pub ni_string_extra_data: ObjectFactory,
    /// 「ni_strings_extra_data」を生成する関数。
    pub ni_strings_extra_data: ObjectFactory,
    /// 「ni_switch_node」を生成する関数。
    pub ni_switch_node: ObjectFactory,
    /// 「ni_switch_string_extra_data」を生成する関数。
    pub ni_switch_string_extra_data: ObjectFactory,
    /// 「ni_texture_effect」を生成する関数。
    pub ni_texture_effect: ObjectFactory,
    /// 「ni_texturing_property」を生成する関数。
    pub ni_texturing_property: ObjectFactory,
    /// 「ni_tri_shape」を生成する関数。
    pub ni_tri_shape: ObjectFactory,
    /// 「bs_segmented_tri_shape」を生成する関数。
    pub bs_segmented_tri_shape: ObjectFactory,
    /// 「ni_tri_shape_data」を生成する関数。
    pub ni_tri_shape_data: ObjectFactory,
    /// 「ni_tri_shape_dynamic_data」を生成する関数。
    pub ni_tri_shape_dynamic_data: ObjectFactory,
    /// 「ni_tri_strips」を生成する関数。
    pub ni_tri_strips: ObjectFactory,
    /// 「ni_tri_strips_data」を生成する関数。
    pub ni_tri_strips_data: ObjectFactory,
    /// 「ni_tri_strips_dynamic_data」を生成する関数。
    pub ni_tri_strips_dynamic_data: ObjectFactory,
    /// 「ni_vector_extra_data」を生成する関数。
    pub ni_vector_extra_data: ObjectFactory,
    /// 「ni_vertex_color_property」を生成する関数。
    pub ni_vertex_color_property: ObjectFactory,
    /// 「ni_vert_weights_extra_data」を生成する関数。
    pub ni_vert_weights_extra_data: ObjectFactory,
    /// 「ni_screen_space_camera」を生成する関数。
    pub ni_screen_space_camera: ObjectFactory,
    /// 「ni_screen_geometry」を生成する関数。
    pub ni_screen_geometry: ObjectFactory,
    /// 「ni_screen_geometry_data」を生成する関数。
    pub ni_screen_geometry_data: ObjectFactory,
    /// 「ni_screen_polygon」を生成する関数。
    pub ni_screen_polygon: ObjectFactory,
}

/// 本体が戻り命令 1 個だけの空の初期化ステップ。呼んでも何も起きないが、
/// 呼び出し列の位置を保つためにそのまま呼ぶ。
fn empty_init_step() {}

/// ゲームシステムを初期化する。二度目以降の呼び出しは何もしない。
pub fn initialize_game_systems(hooks: &GameSystemInitHooks, factories: &ClassFactorySet) {
    if GAME_SYSTEMS_INITIALIZED.swap(true, Ordering::SeqCst) {
        return;
    }
    (hooks.initialize_lock_pool_table)();
    (hooks.initialize_trig_tables)();
    (hooks.initialize_fixed_entry_table)();
    (hooks.intern_fixed_strings)();
    (hooks.create_default_alpha_property)();
    (hooks.create_default_fog_property)();
    (hooks.create_default_material_property)();
    empty_init_step();
    (hooks.create_default_shade_property)();
    (hooks.run_paired_table_init)();
    (hooks.create_default_stencil_property)();
    (hooks.create_default_texturing_property)();
    (hooks.create_default_culling_property)();
    GLOBAL_BOUND_WORDS[3].store(0.0f32.to_bits(), Ordering::SeqCst);
    for i in 0..3 {
        let word = SOURCE_BOUND_WORDS[i].load(Ordering::SeqCst);
        GLOBAL_BOUND_WORDS[i].store(word, Ordering::SeqCst);
    }
    (hooks.create_image_converter)();
    (hooks.create_factory_registry)();
    register_object_loader("BSPackedAdditionalGeometryData", factories.bs_packed_additional_geometry_data);
    register_object_loader("NiAdditionalGeometryData", factories.ni_additional_geometry_data);
    register_object_loader("NiAlphaAccumulator", factories.ni_alpha_accumulator);
    register_object_loader("NiAlphaProperty", factories.ni_alpha_property);
    register_object_loader("NiAmbientLight", factories.ni_ambient_light);
    register_object_loader("NiCullingProperty", factories.ni_culling_property);
    register_object_loader("NiAutoNormalParticles", factories.ni_particles);
    register_object_loader("NiAutoNormalParticlesData", factories.ni_particles_data);
    register_object_loader("NiBillboardNode", factories.ni_billboard_node);
    register_object_loader("NiBinaryExtraData", factories.ni_binary_extra_data);
    register_object_loader("NiBooleanExtraData", factories.ni_boolean_extra_data);
    register_object_loader("NiBSPNode", factories.ni_bsp_node);
    register_object_loader("NiCamera", factories.ni_camera);
    register_object_loader("NiClusterAccumulator", factories.ni_alpha_accumulator);
    register_object_loader("NiCollisionSwitch", factories.ni_node);
    register_object_loader("NiColorExtraData", factories.ni_color_extra_data);
    register_object_loader("NiDefaultAVObjectPalette", factories.ni_default_av_object_palette);
    register_object_loader("NiDirectionalLight", factories.ni_directional_light);
    register_object_loader("NiDitherProperty", factories.ni_dither_property);
    register_object_loader("NiExtraData", factories.ni_extra_data);
    register_object_loader("NiFloatExtraData", factories.ni_float_extra_data);
    register_object_loader("NiFloatsExtraData", factories.ni_floats_extra_data);
    register_object_loader("NiFogProperty", factories.ni_fog_property);
    register_object_loader("NiIntegerExtraData", factories.ni_integer_extra_data);
    register_object_loader("NiIntegersExtraData", factories.ni_integers_extra_data);
    register_object_loader("NiLODNode", factories.ni_lod_node);
    register_object_loader("NiLines", factories.ni_lines);
    register_object_loader("NiLinesData", factories.ni_lines_data);
    register_object_loader("NiMaterialProperty", factories.ni_material_property);
    register_object_loader("NiNode", factories.ni_node);
    register_object_loader("NiPalette", factories.ni_palette);
    register_object_loader("NiParticleMeshes", factories.ni_particle_meshes);
    register_object_loader("NiParticleMeshesData", factories.ni_particle_meshes_data);
    register_object_loader("NiParticles", factories.ni_particles);
    register_object_loader("NiParticlesData", factories.ni_particles_data);
    register_object_loader("NiPersistentSrcTextureRendererData", factories.ni_persistent_src_texture_renderer_data);
    register_object_loader("NiPixelData", factories.ni_pixel_data);
    register_object_loader("NiPointLight", factories.ni_point_light);
    register_object_loader("NiRangeLODData", factories.ni_range_lod_data);
    register_object_loader("NiRotatingParticles", factories.ni_particles);
    register_object_loader("NiRotatingParticlesData", factories.ni_rotating_particles_data);
    register_object_loader("NiScreenLODData", factories.ni_screen_lod_data);
    register_object_loader("NiScreenElements", factories.ni_screen_elements);
    register_object_loader("NiScreenElementsData", factories.ni_screen_elements_data);
    register_object_loader("NiScreenTexture", factories.ni_screen_texture);
    register_object_loader("NiShadeProperty", factories.ni_shade_property);
    register_object_loader("NiSkinData", factories.ni_skin_data);
    register_object_loader("NiSkinInstance", factories.ni_skin_instance);
    register_object_loader("BSDismemberSkinInstance", factories.bs_dismember_skin_instance);
    register_object_loader("NiSkinPartition", factories.ni_skin_partition);
    register_object_loader("NiSortAdjustNode", factories.ni_sort_adjust_node);
    register_object_loader("NiSourceTexture", factories.ni_source_texture);
    register_object_loader("NiSourceCubeMap", factories.ni_source_cube_map);
    register_object_loader("NiSpecularProperty", factories.ni_specular_property);
    register_object_loader("NiSpotLight", factories.ni_spot_light);
    register_object_loader("NiStencilProperty", factories.ni_stencil_property);
    register_object_loader("NiStringExtraData", factories.ni_string_extra_data);
    register_object_loader("NiStringsExtraData", factories.ni_strings_extra_data);
    register_object_loader("NiSwitchNode", factories.ni_switch_node);
    register_object_loader("NiSwitchStringExtraData", factories.ni_switch_string_extra_data);
    register_object_loader("NiTextureEffect", factories.ni_texture_effect);
    register_object_loader("NiTexturingProperty", factories.ni_texturing_property);
    register_object_loader("NiTriShape", factories.ni_tri_shape);
    register_object_loader("BSSegmentedTriShape", factories.bs_segmented_tri_shape);
    register_object_loader("NiTriShapeData", factories.ni_tri_shape_data);
    register_object_loader("NiTriShapeDynamicData", factories.ni_tri_shape_dynamic_data);
    register_object_loader("NiTriStrips", factories.ni_tri_strips);
    register_object_loader("NiTriStripsData", factories.ni_tri_strips_data);
    register_object_loader("NiTriStripsDynamicData", factories.ni_tri_strips_dynamic_data);
    register_object_loader("NiVectorExtraData", factories.ni_vector_extra_data);
    register_object_loader("NiVertexColorProperty", factories.ni_vertex_color_property);
    register_object_loader("NiVertWeightsExtraData", factories.ni_vert_weights_extra_data);
    register_object_loader("NiScreenSpaceCamera", factories.ni_screen_space_camera);
    register_object_loader("NiScreenGeometry", factories.ni_screen_geometry);
    register_object_loader("NiScreenGeometryData", factories.ni_screen_geometry_data);
    register_object_loader("NiScreenPolygon", factories.ni_screen_polygon);
    (hooks.create_zeroed_pooled_block)();
    (hooks.copy_default_word_table)();
    (hooks.install_queried_global)();
    empty_init_step();
    (hooks.register_shader_material_library_name)();
    (hooks.create_material_name_map)();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::{registry, LinkedPairObject};
    use std::cell::RefCell;
    use std::rc::Rc;

    thread_local! {
        static HOOK_CALLS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    macro_rules! hook_fns {
        ($($name:ident),*) => {
            $(fn $name() { HOOK_CALLS.with(|c| c.borrow_mut().push(stringify!($name))); })*
        };
    }
    hook_fns!(h_initialize_lock_pool_table, h_initialize_trig_tables, h_initialize_fixed_entry_table, h_intern_fixed_strings, h_create_default_alpha_property, h_create_default_fog_property, h_create_default_material_property, h_create_default_shade_property, h_run_paired_table_init, h_create_default_stencil_property, h_create_default_texturing_property, h_create_default_culling_property, h_create_image_converter, h_create_factory_registry, h_create_zeroed_pooled_block, h_copy_default_word_table, h_install_queried_global, h_register_shader_material_library_name, h_create_material_name_map);

    macro_rules! factory_fns {
        ($($name:ident),*) => {
            $(fn $name() -> crate::stream::SharedObject { Rc::new(RefCell::new(LinkedPairObject::new())) })*
        };
    }
    factory_fns!(f_bs_packed_additional_geometry_data, f_ni_additional_geometry_data, f_ni_alpha_accumulator, f_ni_alpha_property, f_ni_ambient_light, f_ni_culling_property, f_ni_particles, f_ni_particles_data, f_ni_billboard_node, f_ni_binary_extra_data, f_ni_boolean_extra_data, f_ni_bsp_node, f_ni_camera, f_ni_node, f_ni_color_extra_data, f_ni_default_av_object_palette, f_ni_directional_light, f_ni_dither_property, f_ni_extra_data, f_ni_float_extra_data, f_ni_floats_extra_data, f_ni_fog_property, f_ni_integer_extra_data, f_ni_integers_extra_data, f_ni_lod_node, f_ni_lines, f_ni_lines_data, f_ni_material_property, f_ni_palette, f_ni_particle_meshes, f_ni_particle_meshes_data, f_ni_persistent_src_texture_renderer_data, f_ni_pixel_data, f_ni_point_light, f_ni_range_lod_data, f_ni_rotating_particles_data, f_ni_screen_lod_data, f_ni_screen_elements, f_ni_screen_elements_data, f_ni_screen_texture, f_ni_shade_property, f_ni_skin_data, f_ni_skin_instance, f_bs_dismember_skin_instance, f_ni_skin_partition, f_ni_sort_adjust_node, f_ni_source_texture, f_ni_source_cube_map, f_ni_specular_property, f_ni_spot_light, f_ni_stencil_property, f_ni_string_extra_data, f_ni_strings_extra_data, f_ni_switch_node, f_ni_switch_string_extra_data, f_ni_texture_effect, f_ni_texturing_property, f_ni_tri_shape, f_bs_segmented_tri_shape, f_ni_tri_shape_data, f_ni_tri_shape_dynamic_data, f_ni_tri_strips, f_ni_tri_strips_data, f_ni_tri_strips_dynamic_data, f_ni_vector_extra_data, f_ni_vertex_color_property, f_ni_vert_weights_extra_data, f_ni_screen_space_camera, f_ni_screen_geometry, f_ni_screen_geometry_data, f_ni_screen_polygon);

    fn make_hooks() -> GameSystemInitHooks {
        GameSystemInitHooks {
            initialize_lock_pool_table: h_initialize_lock_pool_table,
            initialize_trig_tables: h_initialize_trig_tables,
            initialize_fixed_entry_table: h_initialize_fixed_entry_table,
            intern_fixed_strings: h_intern_fixed_strings,
            create_default_alpha_property: h_create_default_alpha_property,
            create_default_fog_property: h_create_default_fog_property,
            create_default_material_property: h_create_default_material_property,
            create_default_shade_property: h_create_default_shade_property,
            run_paired_table_init: h_run_paired_table_init,
            create_default_stencil_property: h_create_default_stencil_property,
            create_default_texturing_property: h_create_default_texturing_property,
            create_default_culling_property: h_create_default_culling_property,
            create_image_converter: h_create_image_converter,
            create_factory_registry: h_create_factory_registry,
            create_zeroed_pooled_block: h_create_zeroed_pooled_block,
            copy_default_word_table: h_copy_default_word_table,
            install_queried_global: h_install_queried_global,
            register_shader_material_library_name: h_register_shader_material_library_name,
            create_material_name_map: h_create_material_name_map,
        }
    }

    fn make_factories() -> ClassFactorySet {
        ClassFactorySet {
            bs_packed_additional_geometry_data: f_bs_packed_additional_geometry_data,
            ni_additional_geometry_data: f_ni_additional_geometry_data,
            ni_alpha_accumulator: f_ni_alpha_accumulator,
            ni_alpha_property: f_ni_alpha_property,
            ni_ambient_light: f_ni_ambient_light,
            ni_culling_property: f_ni_culling_property,
            ni_particles: f_ni_particles,
            ni_particles_data: f_ni_particles_data,
            ni_billboard_node: f_ni_billboard_node,
            ni_binary_extra_data: f_ni_binary_extra_data,
            ni_boolean_extra_data: f_ni_boolean_extra_data,
            ni_bsp_node: f_ni_bsp_node,
            ni_camera: f_ni_camera,
            ni_node: f_ni_node,
            ni_color_extra_data: f_ni_color_extra_data,
            ni_default_av_object_palette: f_ni_default_av_object_palette,
            ni_directional_light: f_ni_directional_light,
            ni_dither_property: f_ni_dither_property,
            ni_extra_data: f_ni_extra_data,
            ni_float_extra_data: f_ni_float_extra_data,
            ni_floats_extra_data: f_ni_floats_extra_data,
            ni_fog_property: f_ni_fog_property,
            ni_integer_extra_data: f_ni_integer_extra_data,
            ni_integers_extra_data: f_ni_integers_extra_data,
            ni_lod_node: f_ni_lod_node,
            ni_lines: f_ni_lines,
            ni_lines_data: f_ni_lines_data,
            ni_material_property: f_ni_material_property,
            ni_palette: f_ni_palette,
            ni_particle_meshes: f_ni_particle_meshes,
            ni_particle_meshes_data: f_ni_particle_meshes_data,
            ni_persistent_src_texture_renderer_data: f_ni_persistent_src_texture_renderer_data,
            ni_pixel_data: f_ni_pixel_data,
            ni_point_light: f_ni_point_light,
            ni_range_lod_data: f_ni_range_lod_data,
            ni_rotating_particles_data: f_ni_rotating_particles_data,
            ni_screen_lod_data: f_ni_screen_lod_data,
            ni_screen_elements: f_ni_screen_elements,
            ni_screen_elements_data: f_ni_screen_elements_data,
            ni_screen_texture: f_ni_screen_texture,
            ni_shade_property: f_ni_shade_property,
            ni_skin_data: f_ni_skin_data,
            ni_skin_instance: f_ni_skin_instance,
            bs_dismember_skin_instance: f_bs_dismember_skin_instance,
            ni_skin_partition: f_ni_skin_partition,
            ni_sort_adjust_node: f_ni_sort_adjust_node,
            ni_source_texture: f_ni_source_texture,
            ni_source_cube_map: f_ni_source_cube_map,
            ni_specular_property: f_ni_specular_property,
            ni_spot_light: f_ni_spot_light,
            ni_stencil_property: f_ni_stencil_property,
            ni_string_extra_data: f_ni_string_extra_data,
            ni_strings_extra_data: f_ni_strings_extra_data,
            ni_switch_node: f_ni_switch_node,
            ni_switch_string_extra_data: f_ni_switch_string_extra_data,
            ni_texture_effect: f_ni_texture_effect,
            ni_texturing_property: f_ni_texturing_property,
            ni_tri_shape: f_ni_tri_shape,
            bs_segmented_tri_shape: f_bs_segmented_tri_shape,
            ni_tri_shape_data: f_ni_tri_shape_data,
            ni_tri_shape_dynamic_data: f_ni_tri_shape_dynamic_data,
            ni_tri_strips: f_ni_tri_strips,
            ni_tri_strips_data: f_ni_tri_strips_data,
            ni_tri_strips_dynamic_data: f_ni_tri_strips_dynamic_data,
            ni_vector_extra_data: f_ni_vector_extra_data,
            ni_vertex_color_property: f_ni_vertex_color_property,
            ni_vert_weights_extra_data: f_ni_vert_weights_extra_data,
            ni_screen_space_camera: f_ni_screen_space_camera,
            ni_screen_geometry: f_ni_screen_geometry,
            ni_screen_geometry_data: f_ni_screen_geometry_data,
            ni_screen_polygon: f_ni_screen_polygon,
        }
    }

    #[test]
    fn initializes_once_registers_all_classes_and_copies_bound() {
        SOURCE_BOUND_WORDS[0].store(0x3F80_0000, Ordering::SeqCst);
        SOURCE_BOUND_WORDS[1].store(0x4000_0000, Ordering::SeqCst);
        SOURCE_BOUND_WORDS[2].store(0x4040_0000, Ordering::SeqCst);
        SOURCE_BOUND_WORDS[3].store(0xDEAD_BEEF, Ordering::SeqCst);
        let hooks = make_hooks();
        let factories = make_factories();
        initialize_game_systems(&hooks, &factories);
        HOOK_CALLS.with(|c| {
            assert_eq!(*c.borrow(), vec![
                "h_initialize_lock_pool_table",
                "h_initialize_trig_tables",
                "h_initialize_fixed_entry_table",
                "h_intern_fixed_strings",
                "h_create_default_alpha_property",
                "h_create_default_fog_property",
                "h_create_default_material_property",
                "h_create_default_shade_property",
                "h_run_paired_table_init",
                "h_create_default_stencil_property",
                "h_create_default_texturing_property",
                "h_create_default_culling_property",
                "h_create_image_converter",
                "h_create_factory_registry",
                "h_create_zeroed_pooled_block",
                "h_copy_default_word_table",
                "h_install_queried_global",
                "h_register_shader_material_library_name",
                "h_create_material_name_map",
            ]);
        });
        assert_eq!(GLOBAL_BOUND_WORDS[0].load(Ordering::SeqCst), 0x3F80_0000);
        assert_eq!(GLOBAL_BOUND_WORDS[1].load(Ordering::SeqCst), 0x4000_0000);
        assert_eq!(GLOBAL_BOUND_WORDS[2].load(Ordering::SeqCst), 0x4040_0000);
        assert_eq!(GLOBAL_BOUND_WORDS[3].load(Ordering::SeqCst), 0);
        {
            let reg = registry().lock().unwrap();
            assert_eq!(reg.loaders.get("BSPackedAdditionalGeometryData").map(|g| *g as usize), Some(factories.bs_packed_additional_geometry_data as usize), "BSPackedAdditionalGeometryData");
            assert_eq!(reg.loaders.get("NiAdditionalGeometryData").map(|g| *g as usize), Some(factories.ni_additional_geometry_data as usize), "NiAdditionalGeometryData");
            assert_eq!(reg.loaders.get("NiAlphaAccumulator").map(|g| *g as usize), Some(factories.ni_alpha_accumulator as usize), "NiAlphaAccumulator");
            assert_eq!(reg.loaders.get("NiAlphaProperty").map(|g| *g as usize), Some(factories.ni_alpha_property as usize), "NiAlphaProperty");
            assert_eq!(reg.loaders.get("NiAmbientLight").map(|g| *g as usize), Some(factories.ni_ambient_light as usize), "NiAmbientLight");
            assert_eq!(reg.loaders.get("NiCullingProperty").map(|g| *g as usize), Some(factories.ni_culling_property as usize), "NiCullingProperty");
            assert_eq!(reg.loaders.get("NiAutoNormalParticles").map(|g| *g as usize), Some(factories.ni_particles as usize), "NiAutoNormalParticles");
            assert_eq!(reg.loaders.get("NiAutoNormalParticlesData").map(|g| *g as usize), Some(factories.ni_particles_data as usize), "NiAutoNormalParticlesData");
            assert_eq!(reg.loaders.get("NiBillboardNode").map(|g| *g as usize), Some(factories.ni_billboard_node as usize), "NiBillboardNode");
            assert_eq!(reg.loaders.get("NiBinaryExtraData").map(|g| *g as usize), Some(factories.ni_binary_extra_data as usize), "NiBinaryExtraData");
            assert_eq!(reg.loaders.get("NiBooleanExtraData").map(|g| *g as usize), Some(factories.ni_boolean_extra_data as usize), "NiBooleanExtraData");
            assert_eq!(reg.loaders.get("NiBSPNode").map(|g| *g as usize), Some(factories.ni_bsp_node as usize), "NiBSPNode");
            assert_eq!(reg.loaders.get("NiCamera").map(|g| *g as usize), Some(factories.ni_camera as usize), "NiCamera");
            assert_eq!(reg.loaders.get("NiClusterAccumulator").map(|g| *g as usize), Some(factories.ni_alpha_accumulator as usize), "NiClusterAccumulator");
            assert_eq!(reg.loaders.get("NiCollisionSwitch").map(|g| *g as usize), Some(factories.ni_node as usize), "NiCollisionSwitch");
            assert_eq!(reg.loaders.get("NiColorExtraData").map(|g| *g as usize), Some(factories.ni_color_extra_data as usize), "NiColorExtraData");
            assert_eq!(reg.loaders.get("NiDefaultAVObjectPalette").map(|g| *g as usize), Some(factories.ni_default_av_object_palette as usize), "NiDefaultAVObjectPalette");
            assert_eq!(reg.loaders.get("NiDirectionalLight").map(|g| *g as usize), Some(factories.ni_directional_light as usize), "NiDirectionalLight");
            assert_eq!(reg.loaders.get("NiDitherProperty").map(|g| *g as usize), Some(factories.ni_dither_property as usize), "NiDitherProperty");
            assert_eq!(reg.loaders.get("NiExtraData").map(|g| *g as usize), Some(factories.ni_extra_data as usize), "NiExtraData");
            assert_eq!(reg.loaders.get("NiFloatExtraData").map(|g| *g as usize), Some(factories.ni_float_extra_data as usize), "NiFloatExtraData");
            assert_eq!(reg.loaders.get("NiFloatsExtraData").map(|g| *g as usize), Some(factories.ni_floats_extra_data as usize), "NiFloatsExtraData");
            assert_eq!(reg.loaders.get("NiFogProperty").map(|g| *g as usize), Some(factories.ni_fog_property as usize), "NiFogProperty");
            assert_eq!(reg.loaders.get("NiIntegerExtraData").map(|g| *g as usize), Some(factories.ni_integer_extra_data as usize), "NiIntegerExtraData");
            assert_eq!(reg.loaders.get("NiIntegersExtraData").map(|g| *g as usize), Some(factories.ni_integers_extra_data as usize), "NiIntegersExtraData");
            assert_eq!(reg.loaders.get("NiLODNode").map(|g| *g as usize), Some(factories.ni_lod_node as usize), "NiLODNode");
            assert_eq!(reg.loaders.get("NiLines").map(|g| *g as usize), Some(factories.ni_lines as usize), "NiLines");
            assert_eq!(reg.loaders.get("NiLinesData").map(|g| *g as usize), Some(factories.ni_lines_data as usize), "NiLinesData");
            assert_eq!(reg.loaders.get("NiMaterialProperty").map(|g| *g as usize), Some(factories.ni_material_property as usize), "NiMaterialProperty");
            assert_eq!(reg.loaders.get("NiNode").map(|g| *g as usize), Some(factories.ni_node as usize), "NiNode");
            assert_eq!(reg.loaders.get("NiPalette").map(|g| *g as usize), Some(factories.ni_palette as usize), "NiPalette");
            assert_eq!(reg.loaders.get("NiParticleMeshes").map(|g| *g as usize), Some(factories.ni_particle_meshes as usize), "NiParticleMeshes");
            assert_eq!(reg.loaders.get("NiParticleMeshesData").map(|g| *g as usize), Some(factories.ni_particle_meshes_data as usize), "NiParticleMeshesData");
            assert_eq!(reg.loaders.get("NiParticles").map(|g| *g as usize), Some(factories.ni_particles as usize), "NiParticles");
            assert_eq!(reg.loaders.get("NiParticlesData").map(|g| *g as usize), Some(factories.ni_particles_data as usize), "NiParticlesData");
            assert_eq!(reg.loaders.get("NiPersistentSrcTextureRendererData").map(|g| *g as usize), Some(factories.ni_persistent_src_texture_renderer_data as usize), "NiPersistentSrcTextureRendererData");
            assert_eq!(reg.loaders.get("NiPixelData").map(|g| *g as usize), Some(factories.ni_pixel_data as usize), "NiPixelData");
            assert_eq!(reg.loaders.get("NiPointLight").map(|g| *g as usize), Some(factories.ni_point_light as usize), "NiPointLight");
            assert_eq!(reg.loaders.get("NiRangeLODData").map(|g| *g as usize), Some(factories.ni_range_lod_data as usize), "NiRangeLODData");
            assert_eq!(reg.loaders.get("NiRotatingParticles").map(|g| *g as usize), Some(factories.ni_particles as usize), "NiRotatingParticles");
            assert_eq!(reg.loaders.get("NiRotatingParticlesData").map(|g| *g as usize), Some(factories.ni_rotating_particles_data as usize), "NiRotatingParticlesData");
            assert_eq!(reg.loaders.get("NiScreenLODData").map(|g| *g as usize), Some(factories.ni_screen_lod_data as usize), "NiScreenLODData");
            assert_eq!(reg.loaders.get("NiScreenElements").map(|g| *g as usize), Some(factories.ni_screen_elements as usize), "NiScreenElements");
            assert_eq!(reg.loaders.get("NiScreenElementsData").map(|g| *g as usize), Some(factories.ni_screen_elements_data as usize), "NiScreenElementsData");
            assert_eq!(reg.loaders.get("NiScreenTexture").map(|g| *g as usize), Some(factories.ni_screen_texture as usize), "NiScreenTexture");
            assert_eq!(reg.loaders.get("NiShadeProperty").map(|g| *g as usize), Some(factories.ni_shade_property as usize), "NiShadeProperty");
            assert_eq!(reg.loaders.get("NiSkinData").map(|g| *g as usize), Some(factories.ni_skin_data as usize), "NiSkinData");
            assert_eq!(reg.loaders.get("NiSkinInstance").map(|g| *g as usize), Some(factories.ni_skin_instance as usize), "NiSkinInstance");
            assert_eq!(reg.loaders.get("BSDismemberSkinInstance").map(|g| *g as usize), Some(factories.bs_dismember_skin_instance as usize), "BSDismemberSkinInstance");
            assert_eq!(reg.loaders.get("NiSkinPartition").map(|g| *g as usize), Some(factories.ni_skin_partition as usize), "NiSkinPartition");
            assert_eq!(reg.loaders.get("NiSortAdjustNode").map(|g| *g as usize), Some(factories.ni_sort_adjust_node as usize), "NiSortAdjustNode");
            assert_eq!(reg.loaders.get("NiSourceTexture").map(|g| *g as usize), Some(factories.ni_source_texture as usize), "NiSourceTexture");
            assert_eq!(reg.loaders.get("NiSourceCubeMap").map(|g| *g as usize), Some(factories.ni_source_cube_map as usize), "NiSourceCubeMap");
            assert_eq!(reg.loaders.get("NiSpecularProperty").map(|g| *g as usize), Some(factories.ni_specular_property as usize), "NiSpecularProperty");
            assert_eq!(reg.loaders.get("NiSpotLight").map(|g| *g as usize), Some(factories.ni_spot_light as usize), "NiSpotLight");
            assert_eq!(reg.loaders.get("NiStencilProperty").map(|g| *g as usize), Some(factories.ni_stencil_property as usize), "NiStencilProperty");
            assert_eq!(reg.loaders.get("NiStringExtraData").map(|g| *g as usize), Some(factories.ni_string_extra_data as usize), "NiStringExtraData");
            assert_eq!(reg.loaders.get("NiStringsExtraData").map(|g| *g as usize), Some(factories.ni_strings_extra_data as usize), "NiStringsExtraData");
            assert_eq!(reg.loaders.get("NiSwitchNode").map(|g| *g as usize), Some(factories.ni_switch_node as usize), "NiSwitchNode");
            assert_eq!(reg.loaders.get("NiSwitchStringExtraData").map(|g| *g as usize), Some(factories.ni_switch_string_extra_data as usize), "NiSwitchStringExtraData");
            assert_eq!(reg.loaders.get("NiTextureEffect").map(|g| *g as usize), Some(factories.ni_texture_effect as usize), "NiTextureEffect");
            assert_eq!(reg.loaders.get("NiTexturingProperty").map(|g| *g as usize), Some(factories.ni_texturing_property as usize), "NiTexturingProperty");
            assert_eq!(reg.loaders.get("NiTriShape").map(|g| *g as usize), Some(factories.ni_tri_shape as usize), "NiTriShape");
            assert_eq!(reg.loaders.get("BSSegmentedTriShape").map(|g| *g as usize), Some(factories.bs_segmented_tri_shape as usize), "BSSegmentedTriShape");
            assert_eq!(reg.loaders.get("NiTriShapeData").map(|g| *g as usize), Some(factories.ni_tri_shape_data as usize), "NiTriShapeData");
            assert_eq!(reg.loaders.get("NiTriShapeDynamicData").map(|g| *g as usize), Some(factories.ni_tri_shape_dynamic_data as usize), "NiTriShapeDynamicData");
            assert_eq!(reg.loaders.get("NiTriStrips").map(|g| *g as usize), Some(factories.ni_tri_strips as usize), "NiTriStrips");
            assert_eq!(reg.loaders.get("NiTriStripsData").map(|g| *g as usize), Some(factories.ni_tri_strips_data as usize), "NiTriStripsData");
            assert_eq!(reg.loaders.get("NiTriStripsDynamicData").map(|g| *g as usize), Some(factories.ni_tri_strips_dynamic_data as usize), "NiTriStripsDynamicData");
            assert_eq!(reg.loaders.get("NiVectorExtraData").map(|g| *g as usize), Some(factories.ni_vector_extra_data as usize), "NiVectorExtraData");
            assert_eq!(reg.loaders.get("NiVertexColorProperty").map(|g| *g as usize), Some(factories.ni_vertex_color_property as usize), "NiVertexColorProperty");
            assert_eq!(reg.loaders.get("NiVertWeightsExtraData").map(|g| *g as usize), Some(factories.ni_vert_weights_extra_data as usize), "NiVertWeightsExtraData");
            assert_eq!(reg.loaders.get("NiScreenSpaceCamera").map(|g| *g as usize), Some(factories.ni_screen_space_camera as usize), "NiScreenSpaceCamera");
            assert_eq!(reg.loaders.get("NiScreenGeometry").map(|g| *g as usize), Some(factories.ni_screen_geometry as usize), "NiScreenGeometry");
            assert_eq!(reg.loaders.get("NiScreenGeometryData").map(|g| *g as usize), Some(factories.ni_screen_geometry_data as usize), "NiScreenGeometryData");
            assert_eq!(reg.loaders.get("NiScreenPolygon").map(|g| *g as usize), Some(factories.ni_screen_polygon as usize), "NiScreenPolygon");
        }
        // 二度目の呼び出しはフックも登録も一切走らない。
        HOOK_CALLS.with(|c| c.borrow_mut().clear());
        initialize_game_systems(&hooks, &factories);
        HOOK_CALLS.with(|c| assert!(c.borrow().is_empty()));
    }
}
