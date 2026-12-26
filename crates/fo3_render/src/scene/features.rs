//! # NIF フィーチャ収集 (Phase 10c)
//!
//! 型付きブロックからレンダリング意味論を持つフィーチャを解決する:
//! パーティクルシステム定義 (コントローラ列の解決込み)、NIF 内ライト、
//! デカール配置ベクトル、ビルボード数。ジオメトリ描画は traversal.rs の
//! 担当で、こちらは「描画以外の意味論」を担う。

use std::collections::HashMap;

use fo3_nif::blocks::particles::*;
use fo3_nif::blocks::{NiAVObject, NiGeometryDataCommon};
use fo3_nif::{NifBlock, NifFile};
use glam::{Mat4, Vec3};

use super::mesh::to_core_transform;
use crate::lighting::PlacedPointLight;
use crate::particles::{
    EmitterDef, EmitterShape, KeyTrack, MeshGeometryDef, ModifierDef, ParticleSystemDef,
    SpawnDef,
};

/// デカール配置ベクトルの収集結果 (衝突データ駆動の投影は Phase 7 側の
/// ランタイムシーム — ここでは配置データの解決と集計まで)。
#[derive(Clone, Debug)]
pub struct DecalDef {
    pub world: Mat4,
    /// ベクトルブロック数 (投影ポリゴン群)
    pub vector_blocks: usize,
    /// 総頂点数
    pub points: usize,
}

#[derive(Default)]
pub struct NifFeatures {
    pub particle_systems: Vec<ParticleSystemDef>,
    pub point_lights: Vec<PlacedPointLight>,
    /// 環境光ライト (色×dimmer)。シーン全体への統合は名前付きシーム。
    pub ambient_colors: Vec<[f32; 3]>,
    pub decals: Vec<DecalDef>,
    pub billboard_count: usize,
    pub master_system_count: usize,
}

fn av_of(block: &NifBlock) -> Option<&NiAVObject> {
    match block {
        NifBlock::NiNode(n) => Some(&n.av),
        NifBlock::BSFadeNode(n) => Some(&n.node.av),
        NifBlock::BSMultiBoundNode(n) => Some(&n.node.av),
        NifBlock::BSOrderedNode(n) => Some(&n.node.av),
        NifBlock::BSValueNode(n) => Some(&n.node.av),
        NifBlock::BSBlastNode(n) => Some(&n.node.av),
        NifBlock::BSDebrisNode(n) => Some(&n.node.av),
        NifBlock::BSMasterParticleSystem(n) => Some(&n.node.av),
        NifBlock::NiBillboardNode(n) => Some(&n.node.av),
        NifBlock::NiTriShape(g) => Some(&g.geom.av),
        NifBlock::NiTriStrips(g) => Some(&g.geom.av),
        NifBlock::BSSegmentedTriShape(g) => Some(&g.geom.av),
        NifBlock::BSStripParticleSystem(g) => Some(&g.system.geom.av),
        NifBlock::NiParticleSystem(g) => Some(&g.geom.av),
        NifBlock::NiPointLight(l) => Some(&l.effect.av),
        NifBlock::NiAmbientLight(l) => Some(&l.effect.av),
        _ => None,
    }
}

fn children_of(block: &NifBlock) -> &[i32] {
    match block {
        NifBlock::NiNode(n) => &n.children,
        NifBlock::BSFadeNode(n) => &n.node.children,
        NifBlock::BSMultiBoundNode(n) => &n.node.children,
        NifBlock::BSOrderedNode(n) => &n.node.children,
        NifBlock::BSValueNode(n) => &n.node.children,
        NifBlock::BSBlastNode(n) => &n.node.children,
        NifBlock::BSDebrisNode(n) => &n.node.children,
        NifBlock::BSMasterParticleSystem(n) => &n.node.children,
        NifBlock::NiBillboardNode(n) => &n.node.children,
        _ => &[],
    }
}

fn world_of(idx: i32, map: &HashMap<i32, Mat4>) -> Mat4 {
    map.get(&idx).copied().unwrap_or(Mat4::IDENTITY)
}

fn compute_worlds(idx: i32, parent: Mat4, nif: &NifFile, map: &mut HashMap<i32, Mat4>, depth: usize) {
    if idx < 0 || depth > 64 {
        return;
    }
    let Some(block) = nif.blocks.get(idx as usize) else {
        return;
    };
    let world = match av_of(block) {
        Some(av) => parent * to_core_transform(av).to_mat4(),
        None => parent,
    };
    map.insert(idx, world);
    for &child in children_of(block) {
        compute_worlds(child, world, nif, map, depth + 1);
    }
}

/// 文字列プール解決 (名前インデックス -> 文字列)。
fn name_of(nif: &NifFile, name_index: u32) -> String {
    nif.header
        .strings
        .get(name_index as usize)
        .cloned()
        .unwrap_or_default()
}

/// 補間子ブロックを (キー列, 定数) に解決する。ブレンド補間子は最も重みの
/// 大きい子へ再帰する (マネージャ管理で子が無い場合は保持値が定数になる)。
fn resolve_interp(
    nif: &NifFile,
    interpolator: i32,
    want_bool: bool,
    depth: u32,
) -> Option<(Vec<(f32, f32)>, f32)> {
    if depth > 4 {
        return None;
    }
    match nif.blocks.get(interpolator as usize)? {
        NifBlock::NiFloatInterpolator(f) => {
            let mut keys = Vec::new();
            if let Some(NifBlock::NiFloatData(d)) = nif.blocks.get(f.data as usize) {
                keys = d.data.keys.iter().map(|k| (k.time, k.value)).collect();
            }
            Some((keys, f.value))
        }
        NifBlock::NiBoolInterpolator(b) if want_bool => {
            let mut keys = Vec::new();
            if let Some(NifBlock::NiBoolData(d)) = nif.blocks.get(b.data as usize) {
                keys = d
                    .data
                    .keys
                    .iter()
                    .map(|k| (k.time, if k.value { 1.0 } else { 0.0 }))
                    .collect();
            }
            Some((keys, if b.value { 1.0 } else { 0.0 }))
        }
        NifBlock::NiBlendFloatInterpolator(b) if !want_bool => {
            match b
                .blend
                .items
                .iter()
                .max_by(|a, c| a.weight.total_cmp(&c.weight))
            {
                Some(item) => {
                    resolve_interp(nif, item.interpolator, want_bool, depth + 1)
                }
                None => Some((Vec::new(), b.value)),
            }
        }
        NifBlock::NiBlendBoolInterpolator(b) if want_bool => {
            match b
                .blend
                .items
                .iter()
                .max_by(|a, c| a.weight.total_cmp(&c.weight))
            {
                Some(item) => {
                    resolve_interp(nif, item.interpolator, want_bool, depth + 1)
                }
                None => Some((Vec::new(), if b.value { 1.0 } else { 0.0 })),
            }
        }
        _ => None,
    }
}

/// NiTimeController + 補間子から KeyTrack を構築する。
fn ctlr_track(
    nif: &NifFile,
    base: &NiTimeController,
    interpolator: i32,
    want_bool: bool,
) -> Option<KeyTrack> {
    let (keys, constant) = resolve_interp(nif, interpolator, want_bool, 0)?;
    Some(KeyTrack {
        keys,
        constant,
        cycle: (base.flags >> 1) & 0x3,
        frequency: base.frequency,
        phase: base.phase,
        start: base.start_time,
        stop: base.stop_time,
    })
}

/// コントローラチェーン (先頭 ref から next_controller を辿る)。
fn ctlr_chain(nif: &NifFile, head: i32) -> Vec<&NifBlock> {
    fn next_of(block: &NifBlock) -> i32 {
        match block {
            NifBlock::NiPSysEmitterCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiPSysUpdateCtlr(c) => c.ctlr.next_controller,
            NifBlock::NiPSysModifierActiveCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiPSysEmitterSpeedCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiPSysGravityStrengthCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiPSysEmitterLifeSpanCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiPSysEmitterInitialRadiusCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiPSysEmitterDeclinationVarCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiPSysEmitterPlanarAngleVarCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::BSPSysMultiTargetEmitterCtlr(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiLightColorController(c) => c.ctlr.ctlr.next_controller,
            NifBlock::NiLightDimmerController(c) => c.ctlr.ctlr.next_controller,
            _ => -1,
        }
    }
    let mut out = Vec::new();
    let mut cur = head;
    let mut guard = 0;
    while cur >= 0 && guard < 64 {
        guard += 1;
        let Some(block) = nif.blocks.get(cur as usize) else {
            break;
        };
        out.push(block);
        cur = next_of(block);
    }
    out
}

/// ModifierDef の active_track スロットへトラックを設定する。
fn set_active_track(def: &mut ModifierDef, track: KeyTrack) {
    match def {
        ModifierDef::AgeDeath { active_track, .. }
        | ModifierDef::Gravity { active_track, .. }
        | ModifierDef::Drag { active_track, .. }
        | ModifierDef::Bomb { active_track, .. }
        | ModifierDef::Wind { active_track, .. }
        | ModifierDef::GrowFade { active_track, .. }
        | ModifierDef::SimpleColor { active_track, .. }
        | ModifierDef::Rotation { active_track, .. } => {
            *active_track = Some(track);
        }
        _ => {}
    }
}

/// NiParticleSystem / BSStripParticleSystem から ParticleSystemDef を構築する。
fn build_system_def(
    nif: &NifFile,
    sys_idx: i32,
    worlds: &HashMap<i32, Mat4>,
    is_strip: bool,
) -> Option<ParticleSystemDef> {
    let block = nif.blocks.get(sys_idx as usize)?;
    let (geom, world_space, modifiers_list) = match block {
        NifBlock::NiParticleSystem(s) => (&s.geom, s.world_space, &s.modifiers),
        NifBlock::BSStripParticleSystem(s) => {
            (&s.system.geom, s.system.world_space, &s.system.modifiers)
        }
        _ => return None,
    };
    let world = world_of(sys_idx, worlds);

    // 容量 + サブテクスチャ (NiPSysData)
    let (mut capacity, mut offsets, mut has_tex_idx) = (0usize, Vec::new(), false);
    match nif.blocks.get(geom.data as usize) {
        Some(NifBlock::NiPSysData(d)) => {
            capacity = d.max_vertices as usize;
            offsets = d.subtexture_offsets.iter().map(|v| [v.x, v.y, v.z, v.w]).collect();
            has_tex_idx = d.has_texture_indices;
        }
        Some(NifBlock::BSStripPSysData(d)) => {
            capacity = d.data.max_vertices as usize;
            offsets = d
                .data
                .subtexture_offsets
                .iter()
                .map(|v| [v.x, v.y, v.z, v.w])
                .collect();
            has_tex_idx = d.data.has_texture_indices;
        }
        _ => {}
    }
    if capacity == 0 {
        capacity = 256;
    }

    // テクスチャ + ブレンド (プロパティ列)
    let mut texture_path: Option<String> = None;
    let mut additive = false;
    for &prop_idx in &geom.av.properties {
        match nif.blocks.get(prop_idx as usize) {
            Some(NifBlock::BSShaderPPLightingProperty(p)) if texture_path.is_none() => {
                texture_path = texture_of(nif, p.texture_set);
            }
            Some(NifBlock::BSShaderNoLightingProperty(p)) if texture_path.is_none() => {
                // NoLighting 系はテクスチャセットを持たず file_name が直接パス
                if !p.file_name.is_empty() {
                    texture_path = Some(p.file_name.clone());
                }
            }
            Some(NifBlock::NiAlphaProperty(a)) => {
                // AlphaFlags: bit0=blend, bits1-4=src, bits5-8=dst。
                // dst == ONE (0) なら加算系とみなす。
                if a.is_blend_enabled() && ((a.flags >> 5) & 0xF) == 0 {
                    additive = true;
                }
            }
            _ => {}
        }
    }

    // モディファイア列 (order, def, name_index, block_ref)
    let mut mods: Vec<(u32, ModifierDef, u32, i32)> = Vec::new();
    for &mref in modifiers_list {
        let Some(mblock) = nif.blocks.get(mref as usize) else {
            continue;
        };
        // コライダマネージャはチェーンを辿ってコライダを展開する
        if let NifBlock::NiPSysColliderManager(mgr) = mblock {
            let mut cur = mgr.collider;
            let mut guard = 0;
            while cur >= 0 && guard < 32 {
                guard += 1;
                let Some(cblock) = nif.blocks.get(cur as usize) else {
                    break;
                };
                let (def, next) = convert_collider(cblock, worlds);
                if let Some(def) = def {
                    mods.push((5000, def, u32::MAX, cur));
                }
                cur = next;
            }
            continue;
        }
        let (order, def, name_index) = convert_modifier(nif, mblock, worlds);
        mods.push((order, def, name_index, mref));
    }
    mods.sort_by_key(|(order, _, _, _)| *order);
    // Spawn 参照 (ブロック ref) をソート後の位置へ解決する
    let spawn_pos: HashMap<i32, usize> = mods
        .iter()
        .enumerate()
        .filter(|(_, (_, def, _, _))| matches!(def, ModifierDef::Spawn(_)))
        .map(|(i, (_, _, _, bref))| (*bref, i))
        .collect();
    for (_, def, _, _) in &mut mods {
        match def {
            ModifierDef::AgeDeath { spawn_modifier, .. } => {
                if let Some(raw) = spawn_modifier.take() {
                    *spawn_modifier = spawn_pos.get(&(raw as i32)).copied();
                }
            }
            ModifierDef::PlanarCollider { spawn_modifier, .. }
            | ModifierDef::SphericalCollider { spawn_modifier, .. } => {
                if let Some(raw) = spawn_modifier.take() {
                    *spawn_modifier = spawn_pos.get(&(raw as i32)).copied();
                }
            }
            _ => {}
        }
    }

    // エミッタ列
    let mut emitters: Vec<EmitterDef> = Vec::new();
    for &mref in modifiers_list {
        let Some(mblock) = nif.blocks.get(mref as usize) else {
            continue;
        };
        if let Some(e) = convert_emitter(nif, mblock, worlds, world) {
            emitters.push(e);
        }
    }

    // コントローラ列 (システムの controller チェーン)
    let chain = ctlr_chain(nif, geom.av.net.controller);
    for c in &chain {
        match c {
            NifBlock::NiPSysEmitterCtlr(ec) => {
                let target = name_of(nif, ec.modifier_name_index);
                if let Some(track) =
                    ctlr_track(nif, &ec.ctlr.ctlr, ec.ctlr.interpolator, false)
                {
                    let mut matched = false;
                    for e in emitters.iter_mut() {
                        if target.is_empty() || e.name == target {
                            e.birth_rate = Some(track.clone());
                            matched = true;
                        }
                    }
                    if !matched {
                        if let Some(e) =
                            emitters.iter_mut().find(|e| e.birth_rate.is_none())
                        {
                            e.birth_rate = Some(track);
                        }
                    }
                }
                if let Some(vtrack) =
                    ctlr_track(nif, &ec.ctlr.ctlr, ec.visibility_interpolator, true)
                {
                    for e in emitters.iter_mut() {
                        if target.is_empty() || e.name == target {
                            e.active = vtrack.sample_step(0.0) > 0.5;
                        }
                    }
                }
            }
            NifBlock::BSPSysMultiTargetEmitterCtlr(mc) => {
                // マスター系: このシステムが対象なら出生率を適用する
                if let Some(track) =
                    ctlr_track(nif, &mc.ctlr.ctlr, mc.ctlr.interpolator, false)
                {
                    for e in emitters.iter_mut() {
                        if e.birth_rate.is_none() {
                            e.birth_rate = Some(track.clone());
                        }
                    }
                }
            }
            NifBlock::NiPSysModifierActiveCtlr(tc) => {
                let target = name_of(nif, tc.modifier_name_index);
                if let Some(track) =
                    ctlr_track(nif, &tc.ctlr.ctlr, tc.ctlr.interpolator, true)
                {
                    let hits: Vec<usize> = mods
                        .iter()
                        .enumerate()
                        .filter(|(_, (_, _, name_index, _))| {
                            *name_index != u32::MAX && name_of(nif, *name_index) == target
                        })
                        .map(|(i, _)| i)
                        .collect();
                    for i in hits {
                        set_active_track(&mut mods[i].1, track.clone());
                    }
                }
            }
            NifBlock::NiPSysGravityStrengthCtlr(tc) => {
                let target = name_of(nif, tc.modifier_name_index);
                if let Some(track) =
                    ctlr_track(nif, &tc.ctlr.ctlr, tc.ctlr.interpolator, false)
                {
                    for (_, def, name_index, _) in &mut mods {
                        if let ModifierDef::Gravity { strength_track, .. } = def {
                            if name_of(nif, *name_index) == target {
                                *strength_track = Some(track.clone());
                            }
                        }
                    }
                }
            }
            NifBlock::NiPSysEmitterSpeedCtlr(tc) => {
                apply_emitter_track(nif, tc, &mut emitters, 0);
            }
            NifBlock::NiPSysEmitterLifeSpanCtlr(tc) => {
                apply_emitter_track(nif, tc, &mut emitters, 1);
            }
            NifBlock::NiPSysEmitterInitialRadiusCtlr(tc) => {
                apply_emitter_track(nif, tc, &mut emitters, 2);
            }
            // DeclinationVar / PlanarAngleVar (全 5 件) は変動量の時間変化。
            // sim はスポーン時変動で近似する (名前付きシーム)。
            _ => {}
        }
    }

    let modifiers: Vec<(u32, ModifierDef)> = mods.into_iter().map(|(o, d, _, _)| (o, d)).collect();
    Some(ParticleSystemDef {
        world,
        world_space,
        capacity,
        texture_path,
        additive,
        subtexture_offsets: offsets,
        has_texture_indices: has_tex_idx,
        emitters,
        modifiers,
        is_strip,
    })
}

/// Emitter*Ctlr (対象指定) のトラックをエミッタへ適用する。
/// kind: 0=speed, 1=life_span, 2=initial_radius
fn apply_emitter_track(
    nif: &NifFile,
    ctlr: &NiPSysTargetedInterpCtlr,
    emitters: &mut [EmitterDef],
    kind: u8,
) {
    let target = name_of(nif, ctlr.modifier_name_index);
    let Some(track) = ctlr_track(nif, &ctlr.ctlr.ctlr, ctlr.ctlr.interpolator, false) else {
        return;
    };
    for e in emitters.iter_mut() {
        if target.is_empty() || e.name == target {
            match kind {
                0 => e.speed_track = Some(track.clone()),
                1 => e.life_span_track = Some(track.clone()),
                _ => e.radius_track = Some(track.clone()),
            }
        }
    }
}

fn texture_of(nif: &NifFile, texture_set: i32) -> Option<String> {
    let ts = nif.blocks.get(texture_set as usize)?;
    if let NifBlock::BSShaderTextureSet(ts) = ts {
        ts.textures.first().filter(|t| !t.is_empty()).cloned()
    } else {
        None
    }
}

/// コライダブロックを ModifierDef へ変換する。戻り値: (def, next_collider)
fn convert_collider(block: &NifBlock, worlds: &HashMap<i32, Mat4>) -> (Option<ModifierDef>, i32) {
    match block {
        NifBlock::NiPSysPlanarCollider(m) => (
            Some(ModifierDef::PlanarCollider {
                object_world: world_of(m.collider.collider_object, worlds),
                width: m.width,
                height: m.height,
                bounce: m.collider.bounce,
                die_on_collide: m.collider.die_on_collide,
                spawn_on_collide: m.collider.spawn_on_collide,
                spawn_modifier: if m.collider.spawn_modifier >= 0 {
                    Some(m.collider.spawn_modifier as usize)
                } else {
                    None
                },
            }),
            m.collider.next_collider,
        ),
        NifBlock::NiPSysSphericalCollider(m) => (
            Some(ModifierDef::SphericalCollider {
                center: world_of(m.collider.collider_object, worlds)
                    .transform_point3(Vec3::ZERO),
                radius: m.radius,
                bounce: m.collider.bounce,
                die_on_collide: m.collider.die_on_collide,
                spawn_on_collide: m.collider.spawn_on_collide,
                spawn_modifier: if m.collider.spawn_modifier >= 0 {
                    Some(m.collider.spawn_modifier as usize)
                } else {
                    None
                },
            }),
            m.collider.next_collider,
        ),
        _ => (None, -1),
    }
}

/// モディファイア 1 件を ModifierDef へ変換する。
/// 戻り値: (order, def, name_index)。
/// spawn_modifier には一時的に生ブロック ref を格納する
/// (呼び出し側でソート後位置へ解決する)。
fn convert_modifier(
    nif: &NifFile,
    mblock: &NifBlock,
    worlds: &HashMap<i32, Mat4>,
) -> (u32, ModifierDef, u32) {
    match mblock {
        NifBlock::NiPSysAgeDeathModifier(m) => (
            m.modifier.order,
            ModifierDef::AgeDeath {
                name: name_of(nif, m.modifier.name_index),
                spawn_on_death: m.spawn_on_death,
                spawn_modifier: if m.spawn_modifier >= 0 {
                    Some(m.spawn_modifier as usize)
                } else {
                    None
                },
                active_track: None,
            },
            m.modifier.name_index,
        ),
        NifBlock::NiPSysSpawnModifier(m) => (
            m.modifier.order,
            ModifierDef::Spawn(Box::new(SpawnDef {
                num_spawn_generations: m.num_spawn_generations,
                percentage_spawned: m.percentage_spawned,
                min_num_to_spawn: m.min_num_to_spawn,
                max_num_to_spawn: m.max_num_to_spawn,
                spawn_speed_variation: m.spawn_speed_variation,
                spawn_dir_variation: m.spawn_dir_variation,
                life_span: m.life_span,
                life_span_variation: m.life_span_variation,
            })),
            m.modifier.name_index,
        ),
        NifBlock::NiPSysGravityModifier(m) => (
            m.modifier.order,
            ModifierDef::Gravity {
                name: name_of(nif, m.modifier.name_index),
                object_world: world_of(m.gravity_object, worlds),
                axis: Vec3::new(m.gravity_axis.x, m.gravity_axis.y, m.gravity_axis.z),
                decay: m.decay,
                strength: m.strength,
                force_type: m.force_type,
                strength_track: None,
                active_track: None,
            },
            m.modifier.name_index,
        ),
        NifBlock::NiPSysDragModifier(m) => (
            m.modifier.order,
            ModifierDef::Drag {
                name: name_of(nif, m.modifier.name_index),
                object_pos: world_of(m.drag_object, worlds).transform_point3(Vec3::ZERO),
                percentage: m.percentage,
                range: m.range,
                range_falloff: m.range_falloff,
                active_track: None,
            },
            m.modifier.name_index,
        ),
        NifBlock::NiPSysBombModifier(m) => (
            m.modifier.order,
            ModifierDef::Bomb {
                name: name_of(nif, m.modifier.name_index),
                object_pos: world_of(m.bomb_object, worlds).transform_point3(Vec3::ZERO),
                axis: Vec3::new(m.bomb_axis.x, m.bomb_axis.y, m.bomb_axis.z),
                decay: m.decay,
                delta_v: m.delta_v,
                active_track: None,
            },
            m.modifier.name_index,
        ),
        NifBlock::BSWindModifier(m) => (
            m.modifier.order,
            ModifierDef::Wind {
                name: name_of(nif, m.modifier.name_index),
                // 風向きは風オブジェクトの姿勢で決まるが、本データでは
                // 対象オブジェクト参照を持たないため +X を既定軸とする近似。
                axis: Vec3::X,
                strength: m.strength,
                active_track: None,
            },
            m.modifier.name_index,
        ),
        NifBlock::NiPSysGrowFadeModifier(m) => (
            m.modifier.order,
            ModifierDef::GrowFade {
                grow_time: m.grow_time,
                grow_generation: m.grow_generation,
                fade_time: m.fade_time,
                fade_generation: m.fade_generation,
                base_scale: m.base_scale,
                active_track: None,
            },
            m.modifier.name_index,
        ),
        NifBlock::BSPSysSimpleColorModifier(m) => (
            m.modifier.order,
            ModifierDef::SimpleColor {
                fade_in_percent: m.fade_in_percent,
                fade_out_percent: m.fade_out_percent,
                color1_start: m.color1_start_percent,
                color1_end: m.color1_end_percent,
                color2_start: m.color2_start_percent,
                color2_end: m.color2_end_percent,
                colors: [
                    [m.colors[0].r, m.colors[0].g, m.colors[0].b, m.colors[0].a],
                    [m.colors[1].r, m.colors[1].g, m.colors[1].b, m.colors[1].a],
                    [m.colors[2].r, m.colors[2].g, m.colors[2].b, m.colors[2].a],
                ],
                active_track: None,
            },
            m.modifier.name_index,
        ),
        NifBlock::NiPSysRotationModifier(m) => (
            m.modifier.order,
            ModifierDef::Rotation {
                rotation_speed: m.rotation_speed,
                rotation_speed_variation: m.rotation_speed_variation,
                rotation_angle: m.rotation_angle,
                rotation_angle_variation: m.rotation_angle_variation,
                random_rot_speed_sign: m.random_rot_speed_sign,
                active_track: None,
            },
            m.modifier.name_index,
        ),
        // マネージャ経由でない単独コライダ
        NifBlock::NiPSysPlanarCollider(_) | NifBlock::NiPSysSphericalCollider(_) => {
            let (def, _) = convert_collider(mblock, worlds);
            (5000, def.unwrap_or(ModifierDef::NoOp), u32::MAX)
        }
        // エミッタは別経路、位置/バウンド更新は sim 本体側で処理
        _ => (0, ModifierDef::NoOp, u32::MAX),
    }
}

/// エミッタモディファイアを EmitterDef へ変換する。
fn convert_emitter(
    nif: &NifFile,
    mblock: &NifBlock,
    worlds: &HashMap<i32, Mat4>,
    system_world: Mat4,
) -> Option<EmitterDef> {
    fn make(name: String, shape: EmitterShape, world: Mat4, e: &NiPSysEmitterCore) -> EmitterDef {
        EmitterDef {
            name,
            shape,
            world,
            speed: e.speed,
            speed_variation: e.speed_variation,
            declination: e.declination,
            declination_variation: e.declination_variation,
            planar_angle: e.planar_angle,
            planar_angle_variation: e.planar_angle_variation,
            initial_color: [
                e.initial_color.r,
                e.initial_color.g,
                e.initial_color.b,
                e.initial_color.a,
            ],
            initial_radius: e.initial_radius,
            radius_variation: e.radius_variation,
            life_span: e.life_span,
            life_span_variation: e.life_span_variation,
            active: e.modifier.active,
            birth_rate: None,
            speed_track: None,
            life_span_track: None,
            radius_track: None,
        }
    }
    fn emitter_world(obj: i32, worlds: &HashMap<i32, Mat4>, fallback: Mat4) -> Mat4 {
        if obj >= 0 {
            world_of(obj, worlds)
        } else {
            fallback
        }
    }
    match mblock {
        NifBlock::NiPSysBoxEmitter(m) => Some(make(
            name_of(nif, m.core.modifier.name_index),
            EmitterShape::Box {
                width: m.width,
                height: m.height,
                depth: m.depth,
            },
            emitter_world(m.emitter_object, worlds, system_world),
            &m.core,
        )),
        NifBlock::NiPSysCylinderEmitter(m) => Some(make(
            name_of(nif, m.core.modifier.name_index),
            EmitterShape::Cylinder {
                radius: m.radius,
                height: m.height,
            },
            emitter_world(m.emitter_object, worlds, system_world),
            &m.core,
        )),
        NifBlock::NiPSysSphereEmitter(m) => Some(make(
            name_of(nif, m.core.modifier.name_index),
            EmitterShape::Sphere { radius: m.radius },
            emitter_world(m.emitter_object, worlds, system_world),
            &m.core,
        )),
        NifBlock::NiPSysMeshEmitter(m) => {
            // 正典のメッシュエミッタはジオメトリごとにサンプリングする
            // ため、ジオメトリ単位で頂点/法線/三角形とワールド変換を保持する。
            let mut geometries: Vec<MeshGeometryDef> = Vec::new();
            for &mesh_ref in &m.emitter_meshes {
                let entry = match nif.blocks.get(mesh_ref as usize) {
                    Some(NifBlock::NiTriShape(g)) => match nif.blocks.get(g.geom.data as usize) {
                        Some(NifBlock::NiTriShapeData(d)) => Some((
                            &d.common,
                            d.triangles
                                .iter()
                                .map(|t| [t.v1, t.v2, t.v3])
                                .collect::<Vec<[u16; 3]>>(),
                        )),
                        _ => None,
                    },
                    Some(NifBlock::NiTriStrips(g)) => {
                        match nif.blocks.get(g.geom.data as usize) {
                            Some(NifBlock::NiTriStripsData(d)) => {
                                let mut triangles = Vec::new();
                                for strip in &d.strips {
                                    for w in strip.windows(3) {
                                        triangles.push([w[0], w[1], w[2]]);
                                    }
                                }
                                Some((&d.common, triangles))
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                };
                if let Some((common, triangles)) = entry {
                    let mut vertices = Vec::new();
                    collect_verts(common, &mut vertices);
                    let normals = common
                        .normals
                        .iter()
                        .map(|n| Vec3::new(n.x, n.y, n.z))
                        .collect();
                    geometries.push(MeshGeometryDef {
                        vertices,
                        normals,
                        triangles,
                        world: world_of(mesh_ref, worlds),
                        is_line_based: false,
                    });
                }
            }
            Some(make(
                name_of(nif, m.core.modifier.name_index),
                EmitterShape::Mesh {
                    geometries,
                    initial_velocity_type: m.initial_velocity_type,
                    emission_type: m.emission_type,
                    emission_axis: Vec3::new(
                        m.emission_axis.x,
                        m.emission_axis.y,
                        m.emission_axis.z,
                    ),
                },
                system_world,
                &m.core,
            ))
        }
        _ => None,
    }
}

fn collect_verts(data: &NiGeometryDataCommon, out: &mut Vec<Vec3>) {
    for v in &data.vertices {
        out.push(Vec3::new(v.x, v.y, v.z));
    }
}

/// NIF 全体からフィーチャを収集する。`root_transform` は配置変換。
pub fn collect_nif_features(nif: &NifFile, root_transform: Mat4) -> NifFeatures {
    let mut out = NifFeatures::default();
    if nif.blocks.is_empty() {
        return out;
    }
    let mut worlds: HashMap<i32, Mat4> = HashMap::new();
    compute_worlds(0, root_transform, nif, &mut worlds, 0);
    let mut def_index_by_block: HashMap<i32, usize> = HashMap::new();
    for (idx, block) in nif.blocks.iter().enumerate() {
        let world = worlds.get(&(idx as i32)).copied().unwrap_or(root_transform);
        match block {
            NifBlock::NiParticleSystem(_) => {
                if let Some(def) = build_system_def(nif, idx as i32, &worlds, false) {
                    def_index_by_block.insert(idx as i32, out.particle_systems.len());
                    out.particle_systems.push(def);
                }
            }
            NifBlock::BSStripParticleSystem(_) => {
                if let Some(def) = build_system_def(nif, idx as i32, &worlds, true) {
                    def_index_by_block.insert(idx as i32, out.particle_systems.len());
                    out.particle_systems.push(def);
                }
            }
            NifBlock::BSMasterParticleSystem(_) => {
                out.master_system_count += 1;
            }
            NifBlock::NiPointLight(l) => {
                let pos = world.transform_point3(Vec3::ZERO);
                // 減衰から実効半径を解く: 1/(c + l d + q d^2) = 1/64 となる d
                let (c, lin, q) = (
                    l.constant_attenuation.max(0.0),
                    l.linear_attenuation.max(0.0),
                    l.quadratic_attenuation.max(0.0),
                );
                let target = 64.0f32;
                let radius = if q > 1e-8 {
                    let disc = lin * lin - 4.0 * q * (c - target);
                    if disc > 0.0 {
                        ((-lin + disc.sqrt()) / (2.0 * q)).clamp(16.0, 4096.0)
                    } else {
                        512.0
                    }
                } else if lin > 1e-6 {
                    ((target - c) / lin).clamp(16.0, 4096.0)
                } else {
                    512.0
                };
                out.point_lights.push(PlacedPointLight {
                    position: pos,
                    radius,
                    color: [
                        l.light.diffuse_color.r * l.light.dimmer,
                        l.light.diffuse_color.g * l.light.dimmer,
                        l.light.diffuse_color.b * l.light.dimmer,
                    ],
                    falloff: 1.0,
                    cell_id: None,
                    flags: 0,
                });
            }
            NifBlock::NiAmbientLight(l) => {
                out.ambient_colors.push([
                    l.light.diffuse_color.r * l.light.dimmer,
                    l.light.diffuse_color.g * l.light.dimmer,
                    l.light.diffuse_color.b * l.light.dimmer,
                ]);
            }
            NifBlock::NiBillboardNode(_) => {
                out.billboard_count += 1;
            }
            _ => {}
        }
        // デカール: AV オブジェクトの extra data にぶら下がる配置ベクトル
        if let Some(av) = av_of(block) {
            for &extra_ref in &av.net.extra_data_list {
                if let Some(NifBlock::BSDecalPlacementVectorExtraData(d)) =
                    nif.blocks.get(extra_ref as usize)
                {
                    let points: usize = d.vector_blocks.iter().map(|b| b.points.len()).sum();
                    out.decals.push(DecalDef {
                        world,
                        vector_blocks: d.vector_blocks.len(),
                        points,
                    });
                }
            }
        }
    }
    // マスターシステムのコントローラ (MultiTarget) を配下システムへ伝播する
    for block in nif.blocks.iter() {
        if let NifBlock::BSMasterParticleSystem(master) = block {
            let chain = ctlr_chain(nif, master.node.av.net.controller);
            for c in &chain {
                if let NifBlock::BSPSysMultiTargetEmitterCtlr(mc) = c {
                    if let Some(track) =
                        ctlr_track(nif, &mc.ctlr.ctlr, mc.ctlr.interpolator, false)
                    {
                        for &sys_ref in &master.particle_systems {
                            if let Some(&di) = def_index_by_block.get(&sys_ref) {
                                for e in out.particle_systems[di].emitters.iter_mut() {
                                    if e.birth_rate.is_none() {
                                        e.birth_rate = Some(track.clone());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}
