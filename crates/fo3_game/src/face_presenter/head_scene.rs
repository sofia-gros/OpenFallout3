//! # RaceSexMenu 頭部シーン構築
//!
//! メニューの完全な状態 (性別・種族・髪型・顔の髪・NPC 自身の
//! 頭部パーツ・目の色・髪色・FaceGen 作業値) から、世界の NPC
//! 構築と同じ部品解決で頭部シーンを組み立てる。
//! `face_presenter` のサブモジュール (400 行制限による分割)。

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

use fo3_engine::chargen_menu::race_sex_state::RaceSexState;
use fo3_esm::EsmMasterContext;
use fo3_nif::NifFile;
use fo3_render::{GpuTexture, RenderContext, RenderScene};
use fo3_vfs::VfsManager;
use glam::Vec3;

/// 描画済みメッシュのワールドバウンド球合算の AABB
/// (中心と半寸法)。有効なメッシュが無い場合はシーン全体
/// バウンドへ寄せる。
pub(super) fn mesh_bounds(scene: &RenderScene) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    let mut found = false;
    for m in &scene.meshes {
        let b = &m.world_bound;
        if !b.radius.is_finite() || b.radius <= 0.0 || !b.center.is_finite() {
            continue;
        }
        lo = lo.min(b.center - Vec3::splat(b.radius));
        hi = hi.max(b.center + Vec3::splat(b.radius));
        found = true;
    }
    if !found {
        let r = Vec3::splat(scene.bounds_radius);
        return (scene.bounds_center, r);
    }
    ((lo + hi) * 0.5, (hi - lo) * 0.5)
}

/// 空のシーン (アクター追加の土台)。
fn empty_scene() -> RenderScene {
    RenderScene {
        meshes: Vec::new(),
        collision_meshes: Vec::new(),
        bounds_center: Vec3::ZERO,
        bounds_radius: 0.0,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        actors: Vec::new(),
        refr_mesh_ranges: Vec::new(),
        particle_systems: Vec::new(),
        nif_lights: Vec::new(),
        decals: Vec::new(),
        nif_ambient: Vec::new(),
    }
}

/// メニューの完全な状態で頭部シーンを構築する。部品解決と
/// FaceGen 適用は世界の NPC 構築 (fo3_engine::loader::actor の
/// build_scene_actors) と同じ経路・同じ関数を使う:
/// 種族の頭部部位 + 選択中の髪 (HNAM) + 顔の髪を部品とし、
/// EGM モーフへ作業 FGGS/FGGA を、頭部テクスチャへ作業
/// FGTS の合成を、目へ選択中 EYES の ICON を渡す。
pub(super) fn build_head_scene(
    state: &RaceSexState,
    master_context: &EsmMasterContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    vfs: &mut VfsManager,
) -> Option<RenderScene> {
    let race_choice = state.current_race()?;
    let race = master_context.race_map.get(&race_choice.form_id)?;
    let is_female = state.is_female;
    let mut part_paths = fo3_engine::types::race_head_part_models(race, is_female);
    // NPC 自身の頭部パーツ (PNAM) を追加する。プレイヤー NPC の
    // 実測は 0x000B5BEA = HDPT "EyebrowM"
    // (`Characters\Hair\EyebrowM.NIF`、眉毛)。種族既定の部位
    // 一覧に眉毛は含まれず、本パーツを落とすと眉なしの顔になる
    // (世界側ローダも同じ欠落を持つ — 周辺監査として報告済み)。
    for fid in &state.head_parts {
        if let Some(hp) = master_context.head_part_map.get(fid) {
            if let Some(model) = &hp.model {
                part_paths.push(format!("meshes\\{model}"));
            }
        }
    }
    let mut hair_part_path: Option<String> = None;
    if let Some(hair) = state.hair_choice() {
        hair_part_path = Some(format!("meshes\\{}", hair.model));
        part_paths.push(hair_part_path.clone().unwrap());
    }
    let mut facial_part_path: Option<String> = None;
    if let Some(fid) = state.facial_hair {
        if let Some(hair) = state.catalog.hairs.iter().find(|h| h.form_id == fid) {
            facial_part_path = Some(format!("meshes\\{}", hair.model));
            part_paths.push(facial_part_path.clone().unwrap());
        }
    }
    let head_model = fo3_engine::types::race_head_model(race, is_female)
        .unwrap_or_else(|| {
            fo3_engine::types::fallback_head_model(race_choice.form_id).to_string()
        });
    let (egm_path, egt_path) = fo3_engine::types::facegen_morph_paths(&head_model);

    let load_nif = |vfs: &mut VfsManager, path: &str| -> Option<Arc<NifFile>> {
        let bytes = vfs.read(path).ok()?;
        NifFile::read(&mut Cursor::new(&bytes[..])).ok().map(Arc::new)
    };
    // スケルトンは男女共用が原典の出荷データ (Meshes BSA に
    // _male のみ存在、実測)。世界経路と同じ。
    let skeleton = load_nif(vfs, "meshes\\characters\\_male\\skeleton.nif")?;
    let mut parts: Vec<Arc<NifFile>> = Vec::new();
    let mut part_tris: Vec<Option<Arc<fo3_render::TriModel>>> = Vec::new();
    let mut part_src: Vec<String> = Vec::new();
    for path in &part_paths {
        if let Some(nif) = load_nif(vfs, path) {
            parts.push(nif);
            part_src.push(path.clone());
            let tri = if path.to_ascii_lowercase().ends_with(".nif") {
                let tri_path = format!("{}tri", &path[..path.len() - 3]);
                vfs.read(&tri_path)
                    .ok()
                    .and_then(|b| fo3_render::parse_tri_model(&b).ok())
                    .map(Arc::new)
            } else {
                None
            };
            part_tris.push(tri);
        }
    }
    if parts.is_empty() {
        return None;
    }

    let (fg_sym, fg_asym, fg_tone) = state.working_facegen();
    // 頭部以外のパーツへの EGM 適合 (原典 FUN_005923f0 /
    // FUN_0058ff50): 原典は全パーツを自前の EGM でモーフする
    // (頭部スロットと PNAM は素名、髪は NoHat/Hat バリアント)。
    // 当方は従来、頭部ジオメトリしかモーフしておらず、目・眉・
    // 口・髪が作業係数に追従していなかった。頭部は既存の
    // traversal 経路 (def.egm) が担うため、ここでは頭部以外を
    // NIF 頂点へ直接適用する。
    let head_file = head_model
        .rsplit('\\')
        .next()
        .unwrap_or(&head_model)
        .to_ascii_lowercase();
    for (i, src) in part_src.iter().enumerate() {
        let file = src
            .rsplit('\\')
            .next()
            .unwrap_or(src)
            .to_ascii_lowercase();
        if file == head_file {
            continue;
        }
        let variants = Some(src.as_str()) == hair_part_path.as_deref()
            || Some(src.as_str()) == facial_part_path.as_deref();
        if let Some(morphed) =
            morph_part_nif(&parts[i], src, variants, vfs, &fg_sym, &fg_asym)
        {
            parts[i] = Arc::new(morphed);
        }
    }
    // 頭部テクスチャ: 既定頭部 DDS へ EGT モーフで作業 FGTS を
    // 合成する (世界経路の head_diffuse_override と同じ手順)。
    let default_head_dds = if fo3_engine::types::is_ghoul_race(race_choice.form_id) {
        "textures\\characters\\head\\headghoul.dds"
    } else if is_female {
        "textures\\characters\\head\\headhumanfemale.dds"
    } else {
        "textures\\characters\\head\\headhuman.dds"
    };
    let dds_path = if vfs.exists(default_head_dds) {
        default_head_dds
    } else {
        "textures\\characters\\head\\headhuman.dds"
    };
    let head_texture = (|| {
        let egt_bytes = vfs.read(&egt_path).ok()?;
        let dds_bytes = vfs.read(dds_path).ok()?;
        let morph = fo3_render::parse_texture_morph(&egt_bytes).ok()?;
        let (w, h, base_rgba) = fo3_render::decode_dds_to_rgba8(&dds_bytes).ok()?;
        let rgba = fo3_render::synthesize_head_diffuse(base_rgba, w, h, &morph, &fg_tone);
        GpuTexture::from_rgba8(device, queue, w, h, &rgba, Some("RaceSexFaceGen")).ok()
    })();
    // 目テクスチャ: 選択中 EYES の ICON (無ければ既定)。
    let eye_path = state
        .eye_choice()
        .and_then(|e| e.icon.as_deref())
        .filter(|i| !i.is_empty())
        .map(|i| format!("textures\\{}", i))
        .unwrap_or_else(|| fo3_engine::loader::DEFAULT_EYE_TEXTURE_PATH.to_string());
    let eye_texture = vfs
        .read(&eye_path)
        .ok()
        .and_then(|b| GpuTexture::from_dds_bytes(device, queue, &b, Some(&eye_path)).ok());
    let egm = vfs
        .read(&egm_path)
        .ok()
        .and_then(|b| fo3_render::parse_geometry_morph(&b).ok());

    let mut scene = empty_scene();
    let mut texture_cache: HashMap<String, GpuTexture> = HashMap::new();
    scene.add_actor(
        device,
        queue,
        context,
        vfs,
        0x00000007,
        0x00000007,
        "PlayerFace",
        &fo3_gamebryo_core::NiTransform::default(),
        skeleton,
        parts,
        None,
        None,
        &mut texture_cache,
        Some(state.hair_color),
        false,
        head_texture.as_ref(),
        eye_texture.as_ref(),
        egm.as_ref(),
        Some(&fg_sym),
        Some(&fg_asym),
        &part_tris,
        None,
    );
    // 顔プレビュー用のキーライト・フィルライトを追加する。
    // 空シーンのままだと点光源 0 件で平坦な環境光のみになり、
    // 原典の Gene Projector 内の陰影と乖離する。
    let (center, half) = mesh_bounds(&scene);
    let r = half.length().max(10.0);
    scene.nif_lights.push(fo3_render::PlacedPointLight {
        position: center + Vec3::new(r * 1.4, r * 2.2, r * 1.2),
        color: [1.0, 0.92, 0.82],
        radius: r * 8.0,
        falloff: 1.0,
        cell_id: None,
        flags: 0,
    });
    scene.nif_lights.push(fo3_render::PlacedPointLight {
        position: center + Vec3::new(-r * 1.8, r * 1.5, r * 0.4),
        color: [0.65, 0.78, 0.95],
        radius: r * 8.0,
        falloff: 1.0,
        cell_id: None,
        flags: 0,
    });
    Some(scene)
}

/// パーツ NIF の全ジオメトリ頂点へ、そのパーツ自身の EGM を
/// 作業 FaceGen 係数で適用した複製を返す。EGM が無いパーツは
/// None (無変形のまま使う)。
///
/// 原典の割当 (f3_decomp FUN_005923f0 / FUN_0058ff50 /
/// FUN_0058c320、サフィックス表 DAT_00f65d3c = {"NoHat","Hat"}):
/// - 頭部スロット・PNAM 追加パーツ: index -1 = `<素名>.egm`
/// - 髪: ジオメトリ毎に index 0/1 = `<素名>nohat.egm` /
///   `<素名>hat.egm`。index 0 の EGM がアーカイブに無い場合は
///   素名へフォールバックする (FUN_0058ff50 の分岐どおり)。
fn morph_part_nif(
    nif: &NifFile,
    model_path: &str,
    hair_variants: bool,
    vfs: &mut VfsManager,
    fg_sym: &[f32],
    fg_asym: &[f32],
) -> Option<NifFile> {
    use fo3_nif::NifBlock;
    let base = model_path.to_ascii_lowercase();
    let base = base.strip_suffix(".nif")?;
    let mut out = nif.clone();
    let mut applied = false;
    let mut egm_cache: HashMap<String, Option<fo3_render::GeometryMorph>> =
        HashMap::new();
    for bi in 0..out.blocks.len() {
        let (name, data_idx) = match &out.blocks[bi] {
            NifBlock::NiTriShape(s) => (
                out.get_string(s.geom.av.net.name_index)
                    .unwrap_or("")
                    .to_string(),
                s.geom.data,
            ),
            NifBlock::NiTriStrips(s) => (
                out.get_string(s.geom.av.net.name_index)
                    .unwrap_or("")
                    .to_string(),
                s.geom.data,
            ),
            _ => continue,
        };
        let lname = name.to_ascii_lowercase();
        let egm_path = if hair_variants && lname.contains("nohat") {
            format!("{base}nohat.egm")
        } else if hair_variants && lname.contains("hat") {
            format!("{base}hat.egm")
        } else {
            format!("{base}.egm")
        };
        if !egm_cache.contains_key(&egm_path) {
            let loaded = vfs
                .read(&egm_path)
                .ok()
                .and_then(|b| fo3_render::parse_geometry_morph(&b).ok())
                .or_else(|| {
                    // 髪 index 0 (NoHat) の EGM が無い場合は素名へ
                    // フォールバック (FUN_0058ff50)。
                    if hair_variants && egm_path.ends_with("nohat.egm") {
                        let plain = format!("{base}.egm");
                        vfs.read(&plain)
                            .ok()
                            .and_then(|b| fo3_render::parse_geometry_morph(&b).ok())
                    } else {
                        None
                    }
                });
            egm_cache.insert(egm_path.clone(), loaded);
        }
        let Some(morph) = egm_cache.get(&egm_path).and_then(|o| o.as_ref()) else {
            continue;
        };
        if data_idx < 0 {
            continue;
        }
        let common = match &mut out.blocks[data_idx as usize] {
            NifBlock::NiTriShapeData(d) => &mut d.common,
            NifBlock::NiTriStripsData(d) => &mut d.common,
            _ => continue,
        };
        let mut positions: Vec<[f32; 3]> =
            common.vertices.iter().map(|v| [v.x, v.y, v.z]).collect();
        fo3_render::apply_geometry_morph(&mut positions, morph, fg_sym, fg_asym);
        for (v, p) in common.vertices.iter_mut().zip(positions.iter()) {
            v.x = p[0];
            v.y = p[1];
            v.z = p[2];
        }
        applied = true;
    }
    if applied {
        Some(out)
    } else {
        None
    }
}
