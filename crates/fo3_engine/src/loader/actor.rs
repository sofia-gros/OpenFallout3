//! セル内アクター (NPC_ / ACHR) の装備展開、髪型、FaceGen、アニメーション合成モジュール。
//!
//! 参照元: references/openmw/components/esm4/loadnpc.cpp:60, `knowledge/actor_and_skin_mesh.md`

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

use fo3_esm::{AcreBaseResolution, EsmMasterContext, FormId, RefrRecord};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::{GpuTexture, NifCache, RenderContext};
use fo3_script::conditions::ConditionContext;
use fo3_vfs::VfsManager;

use crate::renderer_backend::RendererBackend;
use crate::types::{
    facegen_morph_paths, fallback_head_model, get_actor_part_paths, is_ghoul_race, race_head_model,
    race_head_part_models, resolve_candidate_items,
};

/// 目のテクスチャが NPC に指定されていない場合の既定パス。
///
/// 原典の目テクスチャ差し替え処理 (exe 0x00559110 の転写
/// `fo3_gamebryo_core::g1h::eye_swap`) は、差し替えテクスチャが無い
/// 場合に `Textures\Characters\Eyes\EyeDefault.dds` を使う。
pub const DEFAULT_EYE_TEXTURE_PATH: &str = "textures\\characters\\eyes\\eyedefault.dds";

/// NPC の目テクスチャの VFS パスを解決する。
///
/// NPC_ の ENAM が指す EYES レコードの ICON (`textures\` 基準) を使い、
/// ENAM が無い・EYES が引けない・ICON が無い場合は原典既定の
/// EyeDefault.dds に落ちる。
/// 参照元: EYES レコード実測 (Fallout3.esm 12 件)、exe 0x00559110 転写
pub fn resolve_eye_texture_path(
    master_context: &EsmMasterContext,
    npc: &fo3_esm::NpcRecord,
) -> String {
    if let Some(eyes_id) = npc.eyes {
        if let Some(eyes) = master_context.eyes_map.get(&eyes_id) {
            if let Some(icon) = eyes.icon.as_deref() {
                if !icon.is_empty() {
                    return format!("textures\\{}", icon);
                }
            }
        }
    }
    DEFAULT_EYE_TEXTURE_PATH.to_string()
}

/// セル内で検出された NPC の出現定義。
pub struct CellNpcSpawn {
    /// この NPC が所属するセルの FormID (セルアンロード時の除去用)。
    pub cell_id: u32,
    pub form_id: u32,
    pub base_form_id: u32,
    pub name: String,
    pub transform: NiTransform,
    pub is_female: bool,
    pub race: FormId,
    pub outfit_model: Option<String>,
    pub head_gear_model: Option<String>,
    /// 眼鏡 (`FO3_EYE_GLASSES`) と帽子 (`FO3_HAT`) など重複しない追加頭部装備 NIF
    pub extra_head_gear_models: Vec<String>,
    /// 左手スロット装備のモデル (原典のバイペッドは左右独立スロット)
    pub left_hand_gear_model: Option<String>,
    /// 右手スロット装備のモデル
    pub right_hand_gear_model: Option<String>,
    pub weapon_model: Option<String>,
    pub hair_model: Option<String>,
    /// NPC 自身の頭部パーツ (PNAM) のモデル列 (眉・髭等、HDPT 解決済み)。
    /// 種族既定の部位一覧には含まれないため、落とすと眉・髭のない
    /// 顔になる (顔提示器 head_scene と同じ解決を世界側にも適用)。
    pub head_part_models: Vec<String>,
    pub hair_color: Option<[u8; 3]>,
    /// 目テクスチャの VFS パス (EYES レコード解決済み、既定は EyeDefault)
    pub eye_texture_path: String,
    pub has_hat: bool,
    pub hide_hair: bool,
    pub facegen_texture_symmetric: Option<Vec<f32>>,
    pub facegen_geometry_symmetric: Option<Vec<f32>>,
    pub facegen_geometry_asymmetric: Option<Vec<f32>>,
}

/// 単一の REFR が NPC_ レコードの場合、装備・髪型・FaceGen を解決して `CellNpcSpawn` を生成する。
pub fn try_resolve_actor(
    refr: &RefrRecord,
    master_context: &EsmMasterContext,
    world_transform: NiTransform,
    cell_id: u32,
) -> Option<CellNpcSpawn> {
    let npc = master_context.npc_map.get(&refr.base_object)?;

    let outfit_map = &master_context.outfit_map;
    let lvli_map = &master_context.lvli_map;
    let armor_map = &master_context.armor_map;
    let model_map = &master_context.model_map;
    let hair_map = &master_context.hair_map;

    let mut raw_items = Vec::new();
    if let Some(doft_id) = npc.default_outfit {
        if let Some(otft) = outfit_map.get(&doft_id) {
            raw_items.extend(otft.inventory.iter().copied());
        } else {
            raw_items.push(doft_id);
        }
    }
    if let Some(wnam) = npc.default_armor {
        raw_items.push(wnam);
    }
    for inv in &npc.inventory {
        raw_items.push(inv.item);
    }
    let candidate_items = resolve_candidate_items(&raw_items, lvli_map);

    let mut outfit_model = None;
    let mut head_gear_model: Option<String> = None;
    let mut extra_head_gear_models: Vec<String> = Vec::new();
    let mut used_head_slots: u32 = 0;
    let mut left_hand_gear_model: Option<String> = None;
    let mut right_hand_gear_model: Option<String> = None;
    let mut weapon_model = None;
    let mut has_hat = false;
    let mut hide_hair = false;

    const HEAD_SLOT_MASK: u32 = fo3_esm::records::armo::armor_flags::FO3_HEAD
        | fo3_esm::records::armo::armor_flags::FO3_HAT
        | fo3_esm::records::armo::armor_flags::FO3_HEADBAND
        | fo3_esm::records::armo::armor_flags::FO3_EYE_GLASSES
        | fo3_esm::records::armo::armor_flags::FO3_MASK;

    for item_id in candidate_items {
        if let Some(armo) = armor_map.get(&item_id) {
            let model_path = armo.model_for_gender(npc.is_female);
            if armo.is_head() {
                let slot_bits = armo.armor_flags & HEAD_SLOT_MASK;
                let slot_free = if slot_bits != 0 {
                    (used_head_slots & slot_bits) == 0
                } else {
                    head_gear_model.is_none()
                };
                if slot_free {
                    if let Some(m) = model_path {
                        used_head_slots |= slot_bits;
                        if head_gear_model.is_none() {
                            head_gear_model = Some(m.to_string());
                        } else {
                            extra_head_gear_models.push(m.to_string());
                        }
                        if armo.shows_hat() {
                            has_hat = true;
                        }
                        // 帽子フラグ (FO3_HAT) を持つパーティーハット等は Hat 用髪メッシュへ
                        // 切り替える用途であり、髪自体を削除してはならない。
                        if armo.hides_hair() && !armo.shows_hat() {
                            hide_hair = true;
                        }
                    }
                }
            } else if armo.is_upper_body() && outfit_model.is_none() {
                if let Some(m) = model_path {
                    outfit_model = Some(m.to_string());
                }
            } else if armo.is_hands() {
                // バイペッドの手は左右独立スロット (ARMO の BMDT フラグ
                // FO3_LEFT_HAND / FO3_RIGHT_HAND)。片手分だけの装備
                // (例: PipBoyGlove は左手のみ) で両手の素手を落とさない
                // よう、側ごとに解決する。両手フラグの装備は両側を埋める。
                if let Some(m) = model_path {
                    if armo.is_left_hand() && left_hand_gear_model.is_none() {
                        left_hand_gear_model = Some(m.to_string());
                    }
                    if armo.is_right_hand() && right_hand_gear_model.is_none() {
                        right_hand_gear_model = Some(m.to_string());
                    }
                }
            }
        } else if weapon_model.is_none() {
            if let Some(base_info) = model_map.get(&item_id) {
                let m_lower = base_info.model.to_ascii_lowercase();
                if !base_info.model.is_empty()
                    && (base_info.record_type == fo3_esm::types::REC_WEAP
                        || m_lower.contains("weapons")
                        || m_lower.contains("weapon"))
                {
                    weapon_model = Some(base_info.model.clone());
                }
            }
        }
    }

    let outfit_model = outfit_model.or_else(|| {
        if npc.is_female {
            Some("Armor\\WastelandClothing01\\OutfitF.NIF".to_string())
        } else {
            Some("Armor\\WastelandClothing01\\OutfitM.NIF".to_string())
        }
    });

    let hair_model = if hide_hair {
        None
    } else {
        npc.hair
            .and_then(|hair_id| hair_map.get(&hair_id))
            .and_then(|hair| {
                if !hair.model.is_empty() {
                    Some(hair.model.clone())
                } else {
                    None
                }
            })
            .or_else(|| {
                if npc.is_female {
                    Some("Characters\\Hair\\HairBun.NIF".to_string())
                } else {
                    Some("Characters\\Hair\\HairMessy03.NIF".to_string())
                }
            })
    };

    // NPC 自身の頭部パーツ (PNAM): 眉・髭等の HDPT モデルを解決する。
    // 実測: CG01Dad 0x0002EA46 の PNAM = 0x0002F21F (HDPT "BeardThin",
    // `Characters\Hair\BeardThin.NIF`)。従来は未解決で世界側の顔から
    // 髭が欠落していた (FACE-RENDER 周辺監査で是正)。
    let head_part_models: Vec<String> = npc
        .head_parts
        .iter()
        .filter_map(|fid| master_context.head_part_map.get(fid))
        .filter_map(|hp| hp.model.clone())
        .filter(|m| !m.is_empty())
        .collect();

    let hair_color = npc.hair_color.or(Some([65, 45, 30]));
    let name = npc.full_name.clone().unwrap_or_else(|| npc.edid.clone());

    Some(CellNpcSpawn {
        cell_id,
        form_id: refr.form_id.0,
        base_form_id: refr.base_object.0,
        name,
        transform: world_transform,
        is_female: npc.is_female,
        race: npc.race,
        outfit_model,
        head_gear_model,
        extra_head_gear_models,
        left_hand_gear_model,
        right_hand_gear_model,
        weapon_model,
        hair_model,
        head_part_models,
        hair_color,
        eye_texture_path: resolve_eye_texture_path(master_context, npc),
        has_hat,
        hide_hair,
        facegen_texture_symmetric: npc.facegen_texture_symmetric.clone(),
        facegen_geometry_symmetric: npc.facegen_geometry_symmetric.clone(),
        facegen_geometry_asymmetric: npc.facegen_geometry_asymmetric.clone(),
    })
}

/// 抽出されたアクター定義から GPU シーンへのアクターインスタンス追加を行う。
pub fn build_scene_actors(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    scene: &mut dyn RendererBackend,
    cell_npcs: &[CellNpcSpawn],
    vfs: &mut VfsManager,
    master_context: &EsmMasterContext,
    nif_cache: &mut NifCache,
) {
    if cell_npcs.is_empty() {
        return;
    }

    let mut actor_texture_cache = HashMap::new();
    // 目テクスチャは NPC 間で共有されるため、パス単位でキャッシュする。
    let mut eye_texture_cache: HashMap<String, GpuTexture> = HashMap::new();
    // 顔モーフ用 TRI もパス単位でキャッシュする (Step 18 / S18-LIP-GEOM)。
    let mut tri_cache: HashMap<String, Option<Arc<fo3_render::TriModel>>> = HashMap::new();

    let mut load_nif = |p: &str| vfs.read(p).ok().and_then(|b| NifFile::read(&mut Cursor::new(b)).ok()).map(Arc::new);
    let skel_male = load_nif("meshes\\characters\\_male\\skeleton.nif");
    let skel_female = load_nif("meshes\\characters\\_female\\skeleton.nif");

    // 顔ジオメトリモーフ (EGM) は頭モデル単位でキャッシュする。
    let mut egm_cache: HashMap<String, Option<fo3_render::GeometryMorph>> = HashMap::new();

    let mut default_idle_arcs: HashMap<
        u32,
        (Option<Arc<NifFile>>, Option<Arc<fo3_render::AnimationClip>>),
    > = HashMap::new();

    for npc in cell_npcs {
        let skeleton = if npc.is_female {
            skel_female.clone().or_else(|| skel_male.clone())
        } else {
            skel_male.clone().or_else(|| skel_female.clone())
        };

        let Some(skel) = skeleton else {
            eprintln!(
                "警告: スケルトン NIF が読み込めないためアクター \"{}\" をスキップします",
                npc.name
            );
            continue;
        };

        let body_path = if let Some(ref model) = npc.outfit_model {
            model.clone()
        } else if npc.is_female {
            "meshes\\characters\\_female\\upperbody.nif".to_string()
        } else {
            "meshes\\characters\\_male\\upperbody.nif".to_string()
        };

        // 頭部部位は RACE レコードの部位リスト (実データ) から解決する。
        let race_rec = master_context.race_map.get(&npc.race);
        let head_models = race_rec.map(|race| race_head_part_models(race, npc.is_female));
        // FaceGen モーフ (EGM/EGT) は頭モデルと同名 (拡張子違い) で対に
        // なる。種族レコードが無い場合は部位フォールバックと同じ頭
        // モデルから導出する。
        let head_model = race_rec
            .and_then(|race| race_head_model(race, npc.is_female))
            .unwrap_or_else(|| fallback_head_model(npc.race).to_string());
        let (egm_path, egt_path) = facegen_morph_paths(&head_model);
        let mut part_paths = get_actor_part_paths(
            npc.is_female,
            npc.race,
            head_models.as_deref(),
            &body_path,
            npc.head_gear_model.as_deref(),
            npc.left_hand_gear_model.as_deref(),
            npc.right_hand_gear_model.as_deref(),
            npc.weapon_model.as_deref(),
            npc.hair_model.as_deref(),
            npc.hide_hair,
        );
        // 追加の重複しない頭部装備 (眼鏡 + 帽子等) を部位列へ追加する。
        part_paths.extend(npc.extra_head_gear_models.iter().map(|p| {
            let lower = p.to_ascii_lowercase();
            if lower.starts_with("meshes\\") || lower.starts_with("meshes/") {
                p.clone()
            } else {
                format!("meshes\\{}", p.replace('/', "\\"))
            }
        }));
        // NPC 自身の頭部パーツ (眉・髭) を部位列へ追加する
        // (顔提示器 head_scene の解決と同一。種族部位・髪の後段)。
        part_paths.extend(npc.head_part_models.iter().map(|p| {
            let lower = p.to_ascii_lowercase();
            if lower.starts_with("meshes\\") || lower.starts_with("meshes/") {
                p.clone()
            } else {
                format!("meshes\\{}", p.replace('/', "\\"))
            }
        }));
        let mut parts = Vec::new();
        let mut part_src: Vec<String> = Vec::new();
        // 顔モーフ用 TRI はパーツ NIF と同名 (.nif → .tri) で解決する。
        // `parts` と添字を揃えるため、NIF が読めたパーツについてのみ
        // 対応する TRI (無ければ None) を並行して積む。
        let mut part_tris: Vec<Option<Arc<fo3_render::TriModel>>> = Vec::new();
        for path in &part_paths {
            let nif = nif_cache.get_or_load(path, vfs).ok();
            if let Some(p) = nif {
                parts.push(p);
                part_src.push(path.clone());
                let tri = if path.to_ascii_lowercase().ends_with(".nif") {
                    let tri_path = format!("{}tri", &path[..path.len() - 3]);
                    tri_cache
                        .entry(tri_path.clone())
                        .or_insert_with(|| {
                            vfs.read(&tri_path)
                                .ok()
                                .and_then(|b| fo3_render::parse_tri_model(&b).ok())
                                .map(Arc::new)
                        })
                        .clone()
                } else {
                    None
                };
                part_tris.push(tri);
            }
        }

        // FaceGen 係数は種族基礎 + NPC 差分の絶対値で適用する
        // (原典 TESNPC::FUN_00554d10 = FUN_0058e230(種族基礎, 差分))。
        // NPC レコードの値は差分形式なので、基礎を合成せずに渡すと
        // 全 NPC の顔が基礎分ずれる。合成方法は chargen 側
        // RaceSexState::working_facegen と同一。
        let race_facegen_base = master_context.race_map.get(&npc.race).map(|race| {
            if npc.is_female {
                &race.facegen_female
            } else {
                &race.facegen_male
            }
        });
        let compose_facegen = |base: Option<&Vec<f32>>,
                               delta: &Option<Vec<f32>>,
                               len: usize|
         -> Option<Vec<f32>> {
            if base.is_none() && delta.is_none() {
                return None;
            }
            let base: &[f32] = base.map(|v| v.as_slice()).unwrap_or(&[]);
            let delta: &[f32] = delta.as_deref().unwrap_or(&[]);
            Some(
                (0..len.max(base.len()).max(delta.len()))
                    .map(|i| {
                        base.get(i).copied().unwrap_or(0.0)
                            + delta.get(i).copied().unwrap_or(0.0)
                    })
                    .collect(),
            )
        };
        let composed_fg_sym = compose_facegen(
            race_facegen_base.and_then(|b| b.geometry_symmetric.as_ref()),
            &npc.facegen_geometry_symmetric,
            50,
        );
        let composed_fg_asym = compose_facegen(
            race_facegen_base.and_then(|b| b.geometry_asymmetric.as_ref()),
            &npc.facegen_geometry_asymmetric,
            30,
        );
        let composed_fg_tone = compose_facegen(
            race_facegen_base.and_then(|b| b.texture_symmetric.as_ref()),
            &npc.facegen_texture_symmetric,
            50,
        );

        let head_diffuse_override = if let Some(ref fgts) = composed_fg_tone {
            let default_head_dds = if is_ghoul_race(npc.race) {
                "textures\\characters\\head\\headghoul.dds"
            } else if npc.is_female {
                "textures\\characters\\head\\headhumanfemale.dds"
            } else {
                "textures\\characters\\head\\headhuman.dds"
            };
            let dds_path = if vfs.exists(default_head_dds) {
                default_head_dds
            } else {
                "textures\\characters\\head\\headhuman.dds"
            };

            let synthesized_tex = if let (Ok(egt_bytes), Ok(dds_bytes)) =
                (vfs.read(&egt_path), vfs.read(dds_path))
            {
                if let (Ok(morph), Ok((w, h, base_rgba))) = (
                    fo3_render::parse_texture_morph(&egt_bytes),
                    fo3_render::decode_dds_to_rgba8(&dds_bytes),
                ) {
                    let final_rgba =
                        fo3_render::synthesize_head_diffuse(base_rgba, w, h, &morph, fgts);
                    GpuTexture::from_rgba8(
                        device,
                        queue,
                        w,
                        h,
                        &final_rgba,
                        Some(&format!("FaceGen_{:08X}", npc.form_id)),
                    )
                    .ok()
                } else {
                    None
                }
            } else {
                None
            };

            synthesized_tex
        } else {
            None
        };

        // 目テクスチャ (EYES 解決済みパス) を GPU テクスチャとして用意する。
        // 読み込めない場合はオーバーライド無し (NIF 側テクスチャ) に落とす。
        if !eye_texture_cache.contains_key(&npc.eye_texture_path) {
            if let Ok(dds_bytes) = vfs.read(&npc.eye_texture_path) {
                if let Ok(tex) = GpuTexture::from_dds_bytes(
                    device,
                    queue,
                    &dds_bytes,
                    Some(&npc.eye_texture_path),
                ) {
                    eye_texture_cache.insert(npc.eye_texture_path.clone(), tex);
                }
            }
        }
        let eye_ref = eye_texture_cache.get(&npc.eye_texture_path);

        let override_ref = head_diffuse_override.as_ref();
        // 頭モデルの EGM を用意する。導出先が実在しない種族 (MOD 等) は
        // モーフ無しが正しい扱いで、他種族・他性別の EGM へは落とさない。
        if !egm_cache.contains_key(&egm_path) {
            let parsed = vfs
                .read(&egm_path)
                .ok()
                .and_then(|b| fo3_render::parse_geometry_morph(&b).ok());
            egm_cache.insert(egm_path.clone(), parsed);
        }
        let fg_sym_ref = composed_fg_sym.as_deref();
        let fg_asym_ref = composed_fg_asym.as_deref();

        // 頭部以外のパーツ (髪・眉・目・髭) へもそれぞれの EGM を適用する
        // (原典 FUN_005923f0 / FUN_0058ff50、head_scene.rs と同一規則)。
        // 頭部のみモーフすると Doctor Li 等の頭皮が髪メッシュを突き抜ける。
        if let (Some(sym), Some(asym)) = (fg_sym_ref, fg_asym_ref) {
            let head_file = head_model
                .rsplit('\\')
                .next()
                .unwrap_or(&head_model)
                .to_ascii_lowercase();
            let hair_file = npc.hair_model.as_deref().map(|h| {
                h.replace('/', "\\")
                    .rsplit('\\')
                    .next()
                    .unwrap_or(h)
                    .to_ascii_lowercase()
            });
            for (i, src) in part_src.iter().enumerate() {
                let file = src
                    .rsplit('\\')
                    .next()
                    .unwrap_or(src)
                    .to_ascii_lowercase();
                if file == head_file {
                    continue;
                }
                let hair_variants = hair_file.as_deref() == Some(file.as_str());
                if let Some(morphed) = morph_npc_part_nif(
                    &parts[i],
                    src,
                    hair_variants,
                    vfs,
                    &mut egm_cache,
                    sym,
                    asym,
                ) {
                    parts[i] = Arc::new(morphed);
                }
            }
        }
        let egm_ref = egm_cache.get(&egm_path).and_then(|o| o.as_ref());

        let (npc_kf, npc_clip) = {
            let base_id = npc.base_form_id;
            if let Some(cached) = default_idle_arcs.get(&base_id) {
                cached.clone()
            } else {
                let cond_ctx = ConditionContext::default();
                let dummy_vm = fo3_script::ScriptVm::default();
                let now = crate::ai::schedule_instant_from_vm(&dummy_vm);
                let resolved = crate::action::resolve_pack_for_actor(
                    master_context,
                    FormId(base_id),
                    &cond_ctx,
                    &dummy_vm,
                    &now,
                )
                .and_then(|pkg| {
                    let mut kf_paths =
                        crate::action::resolve_idle_kf_from_pack(master_context, pkg);
                    if kf_paths.is_empty() {
                        kf_paths
                            .push("meshes\\characters\\_male\\idleanims\\mtidle.kf".to_string());
                    }
                    for path in &kf_paths {
                        if let Ok(bytes) = vfs.read(path) {
                            let mut cursor = Cursor::new(bytes);
                            if let Ok(kf) = NifFile::read(&mut cursor) {
                                if let Some(clip) = fo3_render::AnimationClip::from_kf(&kf) {
                                    return Some((Arc::new(kf), Arc::new(clip)));
                                }
                            }
                        }
                    }
                    None
                });
                let result = match resolved {
                    Some(pair) => (Some(pair.0), Some(pair.1)),
                    None => {
                        if let Ok(bytes) =
                            vfs.read("meshes\\characters\\_male\\idleanims\\mtidle.kf")
                        {
                            let mut cursor = std::io::Cursor::new(bytes);
                            if let Ok(kf) = fo3_nif::NifFile::read(&mut cursor) {
                                if let Some(clip) =
                                    fo3_render::animation::AnimationClip::from_kf(&kf)
                                {
                                    (
                                        Some(std::sync::Arc::new(kf)),
                                        Some(std::sync::Arc::new(clip)),
                                    )
                                } else {
                                    (None, None)
                                }
                            } else {
                                (None, None)
                            }
                        } else {
                            (None, None)
                        }
                    }
                };
                default_idle_arcs.insert(base_id, result.clone());
                result
            }
        };

        scene.add_actor(
            device,
            queue,
            context,
            vfs,
            npc.form_id,
            npc.base_form_id,
            &npc.name,
            &npc.transform,
            skel,
            parts,
            npc_kf,
            npc_clip,
            &mut actor_texture_cache,
            npc.hair_color,
            npc.has_hat,
            override_ref,
            eye_ref,
            egm_ref,
            fg_sym_ref,
            fg_asym_ref,
            &part_tris,
            Some(npc.cell_id),
        );
    }
}

/// セル内で検出されたクリーチャーの出現定義。
/// NPC 版 (`CellNpcSpawn`) に対応する CREA 版の組み立て結果で、
/// ファクション、AI データ、戦闘スタイルリンク、能力値を保持する。
pub struct CellCreatureSpawn {
    /// 配置参照 (ACRE) の FormID
    pub form_id: u32,
    /// ベース CREA の FormID
    pub base_form_id: u32,
    /// 表示名 (FULL。無ければ EDID)
    pub name: String,
    /// ベース CREA の EDID
    pub edid: String,
    /// ワールド変換
    pub transform: NiTransform,
    /// 3D モデルパス (MODL。テンプレートチェーンで補完されることがある)
    pub model_path: Option<String>,
    /// クリーチャー種別 (DATA)
    pub creature_type: u8,
    /// レベル (ACBS)
    pub level: i16,
    /// 体力 (DATA)
    pub health: u32,
    /// 攻撃ダメージ (DATA)
    pub attack_damage: u16,
    /// 所属ファクションとランク (SNAM)
    pub factions: Vec<(FormId, i8)>,
    /// 戦闘スタイル (ZNAM -> CSTY)
    pub combat_style: Option<FormId>,
    /// 体部位データ (PNAM -> BPTD)
    pub body_part_data: Option<FormId>,
    /// インパクトデータセット (CNAM -> IPDS)
    pub impact_dataset: Option<FormId>,
    /// AI 攻撃性 (AIDT)
    pub ai_aggression: u8,
    /// AI 自信 (AIDT)
    pub ai_confidence: u8,
    /// AI パッケージ列 (PKID)
    pub packages: Vec<FormId>,
    /// テンプレート元 CREA (TPLT チェーンで辿った場合)
    pub template_source: Option<FormId>,
    /// LVLC 経由で解決された場合の、その LVLC の FormID
    pub via_leveled_list: Option<FormId>,
}

/// 単一の配置参照 (ACRE) がクリーチャーを指す場合、CREA を解決して
/// `CellCreatureSpawn` を生成する。NPC 版 `try_resolve_actor` に対応する。
///
/// ベース解決は `EsmMasterContext::resolve_acre_base` を経由する。
/// ビューアのコンテキストは `load_from_load_order` で構築されるため、
/// 解決は Phase 1 のマージ済みインデックスに対して行われ、ファイル
/// 跨ぎのベース参照も解決できる (統合ラウンド2で seam を閉じた)。
pub fn try_resolve_creature(
    refr: &RefrRecord,
    master_context: &EsmMasterContext,
    world_transform: NiTransform,
) -> Option<CellCreatureSpawn> {
    let (creature, via_leveled_list) = match master_context.resolve_acre_base(refr.base_object) {
        AcreBaseResolution::Creature(id) => (master_context.creature_map.get(&id)?, None),
        AcreBaseResolution::LeveledCreature(id) => {
            // 決定的に先頭候補を採る (原典の出現抽選は乱数を含むため、
            // 組み立て経路では代表個体として先頭候補を採用する)
            let candidates = master_context.leveled_creature_candidates(id, 1);
            let first = candidates.first()?;
            (master_context.creature_map.get(first)?, Some(id))
        }
        AcreBaseResolution::Missing => return None,
    };

    // TPLT テンプレートチェーン: モデル/表示名が欠ける個体はテンプレート元で補完する
    let mut model = creature.model.clone();
    let mut name = creature.name.clone();
    let mut template_source = None;
    let mut current = creature;
    for _ in 0..8 {
        if !model.is_empty() && !name.is_empty() {
            break;
        }
        let Some(template_id) = current.template else {
            break;
        };
        template_source = Some(template_id);
        match master_context.creature_map.get(&template_id) {
            Some(template) => {
                if model.is_empty() {
                    model = template.model.clone();
                }
                if name.is_empty() {
                    name = template.name.clone();
                }
                current = template;
            }
            None => break,
        }
    }
    if name.is_empty() {
        name = creature.edid.clone();
    }

    let stats = creature.stats;
    Some(CellCreatureSpawn {
        form_id: refr.form_id.0,
        base_form_id: creature.form_id.0,
        name,
        edid: creature.edid.clone(),
        transform: world_transform,
        model_path: if model.is_empty() { None } else { Some(model) },
        creature_type: stats.map(|s| s.creature_type).unwrap_or(0),
        level: creature.base_data.map(|b| b.level).unwrap_or(0),
        health: stats.map(|s| s.health).unwrap_or(0),
        attack_damage: stats.map(|s| s.attack_damage).unwrap_or(0),
        factions: creature
            .factions
            .iter()
            .map(|f| (f.faction, f.rank))
            .collect(),
        combat_style: creature.combat_style,
        body_part_data: creature.body_part_data,
        impact_dataset: creature.impact_dataset,
        ai_aggression: creature.ai_data.map(|a| a.aggression).unwrap_or(0),
        ai_confidence: creature.ai_data.map(|a| a.confidence).unwrap_or(0),
        packages: creature.packages.clone(),
        template_source,
        via_leveled_list,
    })
}

/// ワールド NPC の頭部以外パーツ (髪・眉・目・髭) にそのパーツ自身の EGM を
/// FaceGen 係数で適用した複製を返す。EGM が無いパーツは None。
///
/// 原典の割当 (f3_decomp `FUN_005923f0` / `FUN_0058ff50` / `FUN_0058c320`):
/// - 頭部スロット・PNAM 追加パーツ: `<素名>.egm`
/// - 髪: `<素名>nohat.egm` / `<素名>hat.egm` (無ければ `<素名>.egm`)
fn morph_npc_part_nif(
    nif: &NifFile,
    model_path: &str,
    hair_variants: bool,
    vfs: &mut VfsManager,
    egm_cache: &mut HashMap<String, Option<fo3_render::GeometryMorph>>,
    fg_sym: &[f32],
    fg_asym: &[f32],
) -> Option<NifFile> {
    use fo3_nif::NifBlock;
    let base = model_path.to_ascii_lowercase();
    let base = base.strip_suffix(".nif")?;
    let mut out = nif.clone();
    let mut applied = false;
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
