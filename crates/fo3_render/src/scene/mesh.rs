//! # メッシュ描画ノードおよびマテリアル・テクスチャバインド
//!
//! Gamebryo 2.6 のジオメトリプロパティ（マテリアル、アルファ、テクスチャ）を
//! wgpu のパイプラインバインドグループへ変換する。
//! 参照元: `references/nifxml/nif.xml`, `knowledge/nif_blocks_geometry.md`

use glam::{Mat3, Vec3};
use std::collections::HashMap;
use wgpu::util::DeviceExt;

use fo3_gamebryo_core::{NiBound, NiTransform};
use fo3_nif::{NifBlock, NifFile};
use fo3_vfs::VfsManager;

use crate::mesh::GpuMesh;
use crate::pipeline::{ModelUniform, RenderContext};
use crate::texture::GpuTexture;

/// 単一のメッシュ描画単位。
pub struct RenderMesh {
    pub name: String,
    pub mesh: GpuMesh,
    pub model_bind_group: wgpu::BindGroup,
    /// モデル・マテリアル用 Uniform バッファ (動的ワールド変換更新用)
    pub model_uniform_buffer: wgpu::Buffer,
    pub texture_bind_group: wgpu::BindGroup,
    /// 半透明合成（Alpha Blending）を行うか
    pub is_transparent: bool,
    /// `NiStencilProperty` による両面描画（背面カリング無効）指定
    pub double_sided: bool,
    /// NiAlphaProperty のブレンド係数番号 (src, dst)。ブレンド有効時のみ
    /// Some で、描画側はこの組に対応するパイプラインバリアントを選ぶ。
    /// 参照元: 逆コンパイル `nialphaproperty.cpp`
    /// `GetAlphaBlendFuncName` (0x00a5cb90)、SEAMS S-RND-2
    pub blend_funcs: Option<(u8, u8)>,
    /// カメラ距離によるソートを行うか
    pub alpha_sort: bool,
    /// メッシュのワールド空間中心座標 (ソート用)
    pub world_center: Vec3,
    /// メッシュのワールド空間バウンディングスフィア
    /// 参照元: Gamebryo 2.6 `NiAVObject::UpdateWorldBound`
    pub world_bound: NiBound,
    /// GPU スキニング用ボーンパレット (Phase 6-D)
    /// None の場合は静的メッシュとして通常パイプラインで描画される。
    pub bone_palette: Option<crate::gpu_skin::GpuBonePalette>,
    /// メッシュの可視性フラグ (一人称/三人称カリング、Gamebryo 2.6 AppCulled 準拠)
    pub is_visible: bool,
    /// このメッシュが所属するセルの FormID (Worldstreaming 用)
    pub cell_id: Option<u32>,
    /// ビルボード情報 (NiBillboardNode 配下のメッシュのみ, Phase 10c)
    pub billboard: Option<BillboardInfo>,
    /// LOD フェード距離 (near, far)。REFR の XLOD 由来 (Phase 10c)
    pub lod_fade: Option<(f32, f32)>,
    /// 構築時のワールド変換 (ビルボード再計算の基準)
    pub base_world: glam::Mat4,
    /// 現在のフェードアルファ (重複書き込み防止用キャッシュ)
    pub fade_alpha: f32,
}

/// NiBillboardNode のビルボード情報 (Phase 10c)。
#[derive(Clone, Copy, Debug)]
pub struct BillboardInfo {
    /// BillboardMode (nif.xml): 0=ALWAYS_FACE_CAMERA, 1=ROTATE_ABOUT_UP,
    /// 2=RIGID_FACE_CAMERA, 3=ALWAYS_FACE_CENTER, 4=RIGID_FACE_CENTER,
    /// 5=ROTATE_ABOUT_UP2, 6=SCREEN_ALIGNED
    pub mode: u16,
    /// ビルボードノードのワールド位置 (回転中心)
    pub pivot: Vec3,
}

/// NIF の `NiAVObject` からコアトランスフォームへの変換。
pub fn to_core_transform(av: &fo3_nif::NiAVObject) -> NiTransform {
    let rot = Mat3::from_cols_array_2d(&av.rotation.m).transpose();
    NiTransform {
        rotation: rot,
        translation: Vec3::new(av.translation.x, av.translation.y, av.translation.z),
        scale: av.scale,
    }
}

/// ジオメトリブロックとプロパティ群から `RenderMesh` を構築する。
pub fn create_render_mesh(
    device: &wgpu::Device,
    context: &RenderContext,
    name: &str,
    mesh: GpuMesh,
    world_transform: &NiTransform,
    properties: &[i32],
    parent_alpha: Option<&fo3_nif::NiAlphaProperty>,
    parent_material: Option<&fo3_nif::NiMaterialProperty>,
    nif: &NifFile,
    vfs: &mut VfsManager,
    queue: &wgpu::Queue,
    texture_cache: &mut HashMap<String, GpuTexture>,
    default_texture: &GpuTexture,
    default_normal_texture: &GpuTexture,
    default_glow_texture: &GpuTexture,
    tint_color: Option<[f32; 4]>,
) -> RenderMesh {
    create_render_mesh_with_override(
        device,
        context,
        name,
        mesh,
        world_transform,
        properties,
        parent_alpha,
        parent_material,
        nif,
        vfs,
        queue,
        texture_cache,
        default_texture,
        default_normal_texture,
        default_glow_texture,
        tint_color,
        None,
    )
}

/// 任意のディフューズテクスチャを強制オーバーライド可能な `RenderMesh` 構築関数。
/// FaceGen による動的頭部合成テクスチャのバインドに使用する。
pub fn create_render_mesh_with_override(
    device: &wgpu::Device,
    context: &RenderContext,
    name: &str,
    mesh: GpuMesh,
    world_transform: &NiTransform,
    properties: &[i32],
    parent_alpha: Option<&fo3_nif::NiAlphaProperty>,
    parent_material: Option<&fo3_nif::NiMaterialProperty>,
    nif: &NifFile,
    vfs: &mut VfsManager,
    queue: &wgpu::Queue,
    texture_cache: &mut HashMap<String, GpuTexture>,
    default_texture: &GpuTexture,
    default_normal_texture: &GpuTexture,
    default_glow_texture: &GpuTexture,
    tint_color: Option<[f32; 4]>,
    diffuse_override: Option<&GpuTexture>,
) -> RenderMesh {
    // アルファプロパティの解決 (自身のプロパティ優先、無ければ親から継承)
    // 参照元: Gamebryo 2.6 NiAVObject::AttachProperty, Property Cascading
    let effective_alpha = find_alpha_property(properties, nif).or(parent_alpha);
    let is_transparent = effective_alpha.map_or(false, |a| a.is_blend_enabled());
    let alpha_sort = effective_alpha.map_or(false, |a| !a.is_no_sorter());
    // 鏡映変換 (det < 0: 負スケールや反転回転行列を持つ Vault 建築パーツ等) は
    // 三角形巻き順が CCW→CW へ反転するため、背面カリングすると表面が透明になり
    // 裏面だけ見える。両面描画へフォールバックして表面欠損を防ぐ。
    let mirrored = world_transform.to_mat4().determinant() < 0.0;
    // NiStencilProperty::is_double_sided() に加え、Fallout 3 固有の
    // BSShaderFlags2::SF2_Double_Sided (0x10) と薄い眉毛カード (eyebrow) も
    // 両面描画として扱い、頭回転時の背面カリング欠損を防ぐ。
    let is_eyebrow = name.to_ascii_lowercase().contains("eyebrow");
    let double_sided = mirrored
        || is_eyebrow
        || properties.iter().any(|&p_idx| {
            if p_idx >= 0 && (p_idx as usize) < nif.blocks.len() {
                match &nif.blocks[p_idx as usize] {
                    NifBlock::NiStencilProperty(st) => return st.is_double_sided(),
                    NifBlock::BSShaderPPLightingProperty(pp) => {
                        return (pp.shader_flags2 & 0x0000_0010) != 0;
                    }
                    _ => {}
                }
            }
            false
        });
    // ブレンド係数 (S-RND-2): 有効な場合は静的/スキニング両方の
    // パイプラインバリアントを事前に生成しておく (描画パスは
    // デバイスを持たないため、生成は構築時に行う)。
    let blend_funcs = effective_alpha
        .filter(|a| a.is_blend_enabled())
        .map(|a| (a.src_blend_mode(), a.dst_blend_mode()));
    if let Some((src_func, dst_func)) = blend_funcs {
        for skinned in [false, true] {
            context.blend_variant_pipeline(
                device,
                crate::blend::BlendVariantKey {
                    skinned,
                    depth_write: false,
                    src_func,
                    dst_func,
                    cull_back: !double_sided,
                },
            );
        }
    }

    // マテリアルプロパティの解決 (スペキュラ、エミッシブ、光沢度: 自身のプロパティ優先、無ければ親から継承)
    // 参照元: Gamebryo 2.6 NiMaterialProperty, Property Cascading, references/nifxml/nif.xml:L4363
    let material_prop = find_material_property(properties, nif).or(parent_material);

    // テクスチャ探索 (Slot 0: Diffuse, Slot 1: Normal Map, Slot 2: Glow Map)
    // 参照元: references/openmw/components/nifosg/nifloader.cpp:L2401-2426, references/nifxml/nif.xml:L6307
    let (diffuse_path, normal_path, glow_path) = find_texture_paths(properties, nif);
    ensure_texture_cached(&diffuse_path, vfs, device, queue, texture_cache);
    ensure_texture_cached(&normal_path, vfs, device, queue, texture_cache);
    ensure_texture_cached(&glow_path, vfs, device, queue, texture_cache);

    let has_slot2 = glow_path.is_some()
        && glow_path
            .as_ref()
            .map_or(false, |p| texture_cache.contains_key(p));
    let is_skin_slot2 = is_skin_subsurface_slot2(properties, nif);
    // 原典 HairWavy.NIF / EyebrowM.NIF 実測:
    // 髪・眉 NIF は Slot 2 にハイライトマスク (`*_hl.dds`) を格納し、自己発光グローマップではない。
    // これを has_glow_map = 1 (emissive glow) として扱うと暗褐色の髪 (Dad) が真っ白に発光し、
    // 眉 (EyebrowM.NIF) も不自然な白発光/黒帯化を起こすため除外する。
    let is_hair_hl_slot2 = glow_path
        .as_ref()
        .map_or(false, |p| p.to_ascii_lowercase().ends_with("_hl.dds"));
    let is_sky_shader = properties.iter().any(|&prop_idx| {
        prop_idx >= 0
            && (prop_idx as usize) < nif.blocks.len()
            && matches!(nif.blocks[prop_idx as usize], NifBlock::SkyShaderProperty(_))
    });
    let is_water_shader = properties.iter().any(|&prop_idx| {
        prop_idx >= 0
            && (prop_idx as usize) < nif.blocks.len()
            && matches!(nif.blocks[prop_idx as usize], NifBlock::WaterShaderProperty(_))
    });
    let is_no_lighting = properties.iter().any(|&prop_idx| {
        prop_idx >= 0
            && (prop_idx as usize) < nif.blocks.len()
            && matches!(
                nif.blocks[prop_idx as usize],
                NifBlock::BSShaderNoLightingProperty(_) | NifBlock::TileShaderProperty(_)
            )
    });
    // 原典 BSShaderPPLightingProperty (`SF_Fire_Refraction` = 0x0001_0000):
    // 炎・噴射口の陽炎屈折専用メッシュ (実測: MrHandy `##RefractCloudMesh:0`,
    // `sf1=0x82018000`, `FXWHITE.dds`) は原典では屈折パス専用で不透明拡散パスでは
    // 描画されない (`OpenFallout3-source/src/bsshader/bsshaderdata.cpp:70-75`,
    // `bsshaderaccumulator.cpp:4050`)。拡散パスへ流すと白い塊として露出するため抑止する。
    let is_fire_refraction = properties.iter().any(|&prop_idx| {
        prop_idx >= 0
            && (prop_idx as usize) < nif.blocks.len()
            && matches!(
                &nif.blocks[prop_idx as usize],
                NifBlock::BSShaderPPLightingProperty(pp) if (pp.shader_flags & 0x0001_0000) != 0
            )
    });

    // Model Uniform バッファ作成 (動的書き換え対応のため COPY_DST を付与)
    let world_mat = world_transform.to_mat4();
    let tint = tint_color.unwrap_or([1.0, 1.0, 1.0, 1.0]);
    let mut model_uniform = ModelUniform::new_with_tint(
        world_mat,
        effective_alpha,
        material_prop,
        has_slot2 && !is_skin_slot2 && !is_hair_hl_slot2,
        tint,
    );
    if is_sky_shader {
        // 5 = SkyShaderProperty (無照明・フォグ非減衰)
        model_uniform.has_glow_map = 5;
    } else if is_water_shader {
        // 4 = WaterShaderProperty (フレネル反射＋鏡面水面シェーダ)
        model_uniform.has_glow_map = 4;
    } else if is_no_lighting {
        // 3 = BSShaderNoLightingProperty / TileShaderProperty (無照明描画; 07節 U4 是正)
        model_uniform.has_glow_map = 3;
    } else if has_slot2 && is_skin_slot2 {
        // 2 = Fallout 3 肌サブサーフェス散乱マップ (_sk.dds / SHADER_TYPE_SKIN)
        model_uniform.has_glow_map = 2;
    }
    let model_uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(&format!("Model Uniform Buffer: {}", name)),
        contents: bytemuck::bytes_of(&model_uniform),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });

    let model_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(&format!("Model Bind Group: {}", name)),
        layout: &context.model_bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: model_uniform_buffer.as_entire_binding(),
        }],
    });

    if std::env::var_os("FO3_DEBUG_TEX").is_some() {
        eprintln!(
            "TEXRESOLVE {name}: diffuse={diffuse_path:?} normal={normal_path:?} override={}",
            diffuse_override.is_some()
        );
    }
    let diffuse_tex = if let Some(over) = diffuse_override {
        over
    } else {
        diffuse_path
            .as_ref()
            .and_then(|p| texture_cache.get(p))
            .unwrap_or(default_texture)
    };
    let normal_tex = normal_path
        .as_ref()
        .and_then(|p| texture_cache.get(p))
        .unwrap_or(default_normal_texture);
    let glow_tex = glow_path
        .as_ref()
        .and_then(|p| texture_cache.get(p))
        .unwrap_or(default_glow_texture);

    let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(&format!("Texture Bind Group: {}", name)),
        layout: &context.texture_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&diffuse_tex.view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&diffuse_tex.sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&normal_tex.view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&glow_tex.view),
            },
        ],
    });

    // ワールドバウンディングスフィアの計算 (メッシュ固有のモデルバウンドにワールド変換を合成)
    // 参照元: Gamebryo 2.6 `NiAVObject::UpdateWorldBound`, `NiBound::Update`
    let world_bound = mesh.bound.transform(world_transform);

    RenderMesh {
        name: name.to_string(),
        mesh,
        model_bind_group,
        model_uniform_buffer,
        texture_bind_group,
        is_transparent,
        double_sided,
        blend_funcs,
        alpha_sort,
        world_center: world_bound.center,
        world_bound,
        bone_palette: None,
        is_visible: !is_fire_refraction,
        cell_id: None,
        billboard: None,
        lod_fade: None,
        base_world: world_transform.to_mat4(),
        fade_alpha: 1.0,
    }
}

/// スキンメッシュとボーンパレットから GPU スキニング用 `RenderMesh` を構築する (Phase 6-D)。
pub fn create_render_mesh_skinned(
    device: &wgpu::Device,
    context: &RenderContext,
    name: &str,
    mesh: GpuMesh,
    world_transform: &NiTransform,
    properties: &[i32],
    parent_alpha: Option<&fo3_nif::NiAlphaProperty>,
    parent_material: Option<&fo3_nif::NiMaterialProperty>,
    nif: &NifFile,
    vfs: &mut VfsManager,
    queue: &wgpu::Queue,
    texture_cache: &mut HashMap<String, GpuTexture>,
    default_texture: &GpuTexture,
    default_normal_texture: &GpuTexture,
    default_glow_texture: &GpuTexture,
    tint_color: Option<[f32; 4]>,
    bone_palette: crate::gpu_skin::GpuBonePalette,
) -> RenderMesh {
    let mut render_mesh = create_render_mesh(
        device,
        context,
        name,
        mesh,
        world_transform,
        properties,
        parent_alpha,
        parent_material,
        nif,
        vfs,
        queue,
        texture_cache,
        default_texture,
        default_normal_texture,
        default_glow_texture,
        tint_color,
    );
    render_mesh.bone_palette = Some(bone_palette);
    render_mesh
}

/// テクスチャをキャッシュまたは VFS からロードしてキャッシュに格納する。
pub fn ensure_texture_cached(
    path_opt: &Option<String>,
    vfs: &mut VfsManager,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture_cache: &mut HashMap<String, GpuTexture>,
) {
    if let Some(ref path) = path_opt {
        if !texture_cache.contains_key(path) {
            match vfs.read(path) {
                Ok(bytes) => match GpuTexture::from_dds_bytes(device, queue, &bytes, Some(path)) {
                    Ok(tex) => {
                        texture_cache.insert(path.clone(), tex);
                    }
                    Err(e) => {
                        eprintln!("警告: テクスチャ '{}' のパース失敗: {}", path, e);
                    }
                },
                Err(e) => {
                    eprintln!(
                        "警告: VFS からテクスチャ '{}' を読み込めません: {}",
                        path, e
                    );
                }
            }
        }
    }
}

/// BSShaderType: 肌シェーダ (nif.xml `BSShaderType` 14 = SHADER_SKIN)。
/// スロット 2 が skin sst を指すのはこの種別のみ。
const SHADER_TYPE_SKIN: u32 = 14;

/// マテリアルプロパティからディフューズ (スロット 0)、法線マップ (スロット 1)、およびグローマップ (スロット 2) を取得。
/// 参照元: `references/openmw/components/nifosg/nifloader.cpp:L2401-2426`, `references/nifxml/nif.xml` (`BSShaderTextureSet`)
/// スロット 2 の規則は FO3 正典に従う (本文コメント参照、S-TEX-1)。
pub fn find_texture_paths(
    properties: &[i32],
    nif: &NifFile,
) -> (Option<String>, Option<String>, Option<String>) {
    for &prop_idx in properties {
        if prop_idx >= 0 && (prop_idx as usize) < nif.blocks.len() {
            // BSShaderNoLightingProperty: テクスチャは file_name に直接入る。
            // これを解決しないと該当メッシュが全面白色のデフォルトテクスチャに
            // なる (Megaton の窓明かりプレーン FXMegatonWindowLight01 等 31 REFR)。
            if let NifBlock::BSShaderNoLightingProperty(ref shader_prop) =
                nif.blocks[prop_idx as usize]
            {
                if !shader_prop.file_name.is_empty() {
                    return (
                        Some(normalize_texture_path(&shader_prop.file_name)),
                        None,
                        None,
                    );
                }
            }
            if let NifBlock::TallGrassShaderProperty(ref shader_prop) =
                nif.blocks[prop_idx as usize]
            {
                if !shader_prop.file_name.is_empty() {
                    return (
                        Some(normalize_texture_path(&shader_prop.file_name)),
                        None,
                        None,
                    );
                }
            }
            if let NifBlock::SkyShaderProperty(ref shader_prop) = nif.blocks[prop_idx as usize] {
                if !shader_prop.file_name.is_empty() {
                    return (
                        Some(normalize_texture_path(&shader_prop.file_name)),
                        None,
                        None,
                    );
                }
            }
            if let NifBlock::TileShaderProperty(ref shader_prop) = nif.blocks[prop_idx as usize] {
                if !shader_prop.file_name.is_empty() {
                    return (
                        Some(normalize_texture_path(&shader_prop.file_name)),
                        None,
                        None,
                    );
                }
            }
            if let NifBlock::BSShaderPPLightingProperty(ref shader_prop)
            | NifBlock::Lighting30ShaderProperty(ref shader_prop) =
                nif.blocks[prop_idx as usize]
            {
                if shader_prop.texture_set >= 0
                    && (shader_prop.texture_set as usize) < nif.blocks.len()
                {
                    if let NifBlock::BSShaderTextureSet(ref tex_set) =
                        nif.blocks[shader_prop.texture_set as usize]
                    {
                        let diff =
                            if !tex_set.textures.is_empty() && !tex_set.textures[0].is_empty() {
                                Some(normalize_texture_path(&tex_set.textures[0]))
                            } else {
                                None
                            };
                        let norm = if tex_set.textures.len() > 1 && !tex_set.textures[1].is_empty()
                        {
                            Some(normalize_texture_path(&tex_set.textures[1]))
                        } else {
                            None
                        };
                        // スロット 2 は glow map / skin subsurface (_sk.dds) の両方を
                        // テクスチャとして束ね、シェーダ側の has_glow_map (1=glow, 2=skin)
                        // で消費経路を分離する。
                        let glow = if tex_set.textures.len() > 2 && !tex_set.textures[2].is_empty()
                        {
                            Some(normalize_texture_path(&tex_set.textures[2]))
                        } else {
                            None
                        };
                        return (diff, norm, glow);
                    }
                }
            }
        }
    }
    // 第 2 パス: Gamebryo 標準の NiTexturingProperty (S-RND-3)。
    // BSShader 系を持たない NIF ではこれだけがテクスチャ源になる
    // (遺伝子プロジェクターの光コーン、GOAT 映写スライド、脱出時の
    // 空プレーン等 32 NIF)。BSShader プロパティがテクスチャ源として
    // 優先される (Gamebryo のプロパティ解決順) ため、BSShader 系で
    // 解決できなかった場合にのみここへ来る。
    // 参照元: `references/nifxml/nif.xml` (`NiTexturingProperty`,
    // `TexDesc`, `NiSourceTexture`)
    for &prop_idx in properties {
        if prop_idx >= 0 && (prop_idx as usize) < nif.blocks.len() {
            if let NifBlock::NiTexturingProperty(ref tex_prop) = nif.blocks[prop_idx as usize] {
                let resolve = |desc: &Option<fo3_nif::TexDesc>| -> Option<String> {
                    desc.as_ref().and_then(|d| resolve_source_texture(d, nif))
                };
                return (
                    resolve(&tex_prop.base_texture),
                    resolve(&tex_prop.normal_texture),
                    resolve(&tex_prop.glow_texture),
                );
            }
        }
    }
    (None, None, None)
}

/// TexDesc の Source 参照を NiSourceTexture のファイル名へ解決し、
/// テクスチャパスとして正規化する。
fn resolve_source_texture(desc: &fo3_nif::TexDesc, nif: &NifFile) -> Option<String> {
    if desc.source < 0 || (desc.source as usize) >= nif.blocks.len() {
        return None;
    }
    if let NifBlock::NiSourceTexture(ref src_tex) = nif.blocks[desc.source as usize] {
        // File Name は文字列テーブルインデックス (20.1.0.0 以降)
        if let Some(name) = nif.get_string(src_tex.file_name_index) {
            if !name.is_empty() {
                return Some(normalize_texture_path(name));
            }
        }
    }
    None
}

/// プロパティリストから BSShaderPPLightingProperty を検索し、スロット 2 が
/// 肌サブサーフェス散乱マップ (`SHADER_TYPE_SKIN` または `*_sk.dds`) か判定する。
pub fn is_skin_subsurface_slot2(properties: &[i32], nif: &NifFile) -> bool {
    for &prop_idx in properties {
        if prop_idx >= 0 && (prop_idx as usize) < nif.blocks.len() {
            if let NifBlock::BSShaderPPLightingProperty(ref shader_prop)
            | NifBlock::Lighting30ShaderProperty(ref shader_prop) =
                nif.blocks[prop_idx as usize]
            {
                if shader_prop.shader_type == SHADER_TYPE_SKIN {
                    return true;
                }
                if shader_prop.texture_set >= 0
                    && (shader_prop.texture_set as usize) < nif.blocks.len()
                {
                    if let NifBlock::BSShaderTextureSet(ref tex_set) =
                        nif.blocks[shader_prop.texture_set as usize]
                    {
                        if tex_set.textures.len() > 2
                            && tex_set.textures[2]
                                .to_ascii_lowercase()
                                .ends_with("_sk.dds")
                        {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

/// プロパティリストから BSShaderPPLightingProperty を検索し、頂点カラー有効フラグ (SLSF2_Vertex_Colors = bit 5) を取得する。
/// 参照元: `references/nifxml/nif.xml:L6414` (`SLSF2_Vertex_Colors`), Fallout 3 髪の毛メッシュ
pub fn has_vertex_colors_enabled(properties: &[i32], nif: &NifFile) -> bool {
    for &prop_idx in properties {
        if prop_idx >= 0 && (prop_idx as usize) < nif.blocks.len() {
            if let NifBlock::BSShaderPPLightingProperty(ref shader_prop)
            | NifBlock::Lighting30ShaderProperty(ref shader_prop) =
                nif.blocks[prop_idx as usize]
            {
                return (shader_prop.shader_flags2 & (1 << 5)) != 0;
            }
        }
    }
    true
}

/// プロパティリストから NiMaterialProperty を検索する。
/// 参照元: `references/nifxml/nif.xml:L4363`, Gamebryo 2.6 `NiMaterialProperty`
pub fn find_material_property<'a>(
    properties: &[i32],
    nif: &'a NifFile,
) -> Option<&'a fo3_nif::NiMaterialProperty> {
    for &prop_idx in properties {
        if prop_idx >= 0 && (prop_idx as usize) < nif.blocks.len() {
            if let NifBlock::NiMaterialProperty(ref mat) = nif.blocks[prop_idx as usize] {
                return Some(mat);
            }
        }
    }
    None
}

/// プロパティリストから NiAlphaProperty を検索する。
/// 参照元: `references/nifskope/src/gl/glnode.cpp:295`, `references/nifxml/nif.xml:L3972`
pub fn find_alpha_property<'a>(
    properties: &[i32],
    nif: &'a NifFile,
) -> Option<&'a fo3_nif::NiAlphaProperty> {
    for &prop_idx in properties {
        if prop_idx >= 0 && (prop_idx as usize) < nif.blocks.len() {
            if let NifBlock::NiAlphaProperty(ref alpha) = nif.blocks[prop_idx as usize] {
                return Some(alpha);
            }
        }
    }
    None
}

/// テクスチャパスを正規化（区切り文字をバックスラッシュに統一し、先頭に 'textures\' を補完）する。
/// BSA 内では 'textures/landscape/...' のように格納されているため。
pub fn normalize_texture_path(path: &str) -> String {
    let p = path.replace('/', "\\");
    if p.to_ascii_lowercase().starts_with("textures\\") {
        p
    } else {
        format!("textures\\{}", p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Mat3, Vec3};

    #[test]
    fn test_render_mesh_world_bound_and_center() {
        // モデル空間でのバウンディングスフィア (中心: [10, 0, 0], 半径: 5)
        let model_bound = NiBound {
            center: Vec3::new(10.0, 0.0, 0.0),
            radius: 5.0,
        };

        // ワールド変換: Z軸90度回転、スケール 2.0、並進 [0, 50, 0]
        // [10, 0, 0] * 2 = [20, 0, 0] -> Z90度回転で [0, 20, 0] -> 並進加えて [0, 70, 0]
        let rot_z_90 = Mat3::from_cols(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let world_transform = NiTransform {
            rotation: rot_z_90,
            translation: Vec3::new(0.0, 50.0, 0.0),
            scale: 2.0,
        };

        let world_bound = model_bound.transform(&world_transform);

        assert!((world_bound.center.x - 0.0).abs() < 1e-5);
        assert!((world_bound.center.y - 70.0).abs() < 1e-5);
        assert!((world_bound.center.z - 0.0).abs() < 1e-5);
        assert!((world_bound.radius - 10.0).abs() < 1e-5);
    }

    #[test]
    fn test_transparent_mesh_back_to_front_sort() {
        // カメラ座標が原点 (0, 0, 0)
        let cam_pos = Vec3::ZERO;

        // 3つの半透明中心座標: 近 (0, 10, 0), 遠 (0, 100, 0), 中 (0, 50, 0)
        let mut distances = vec![
            (1, Vec3::new(0.0, 10.0, 0.0)),
            (2, Vec3::new(0.0, 100.0, 0.0)),
            (3, Vec3::new(0.0, 50.0, 0.0)),
        ];

        // Back-to-Front (カメラから遠い順 = 降順) にソート
        // 参照元: Gamebryo 2.6 NiAlphaProperty, references/nifskope/src/gl/glproperty.cpp:L230
        distances.sort_by(|a, b| {
            let dist_a = a.1.distance_squared(cam_pos);
            let dist_b = b.1.distance_squared(cam_pos);
            dist_b
                .partial_cmp(&dist_a)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 期待順序: ID 2 (遠: 100) -> ID 3 (中: 50) -> ID 1 (近: 10)
        let sorted_ids: Vec<i32> = distances.iter().map(|(id, _)| *id).collect();
        assert_eq!(sorted_ids, vec![2, 3, 1]);
    }
}
