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
    if let Some(hair) = state.hair_choice() {
        part_paths.push(format!("meshes\\{}", hair.model));
    }
    if let Some(fid) = state.facial_hair {
        if let Some(hair) = state.catalog.hairs.iter().find(|h| h.form_id == fid) {
            part_paths.push(format!("meshes\\{}", hair.model));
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
    for path in &part_paths {
        if let Some(nif) = load_nif(vfs, path) {
            parts.push(nif);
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
    Some(scene)
}
