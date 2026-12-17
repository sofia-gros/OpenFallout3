//! Vault 101 脱出経路 (CG00〜CG04) の描画パイプライン棚卸しセンサス。
//!
//! 計測専用ハーネス (assert はデータ存在確認のみ、結果は全量 println)。
//! 対象: Vault101 系インテリアセル全 REFR のモデル NIF 群 + アクター
//! ジオメトリ (meshes\characters\**, meshes\hair\**) のブロック型・
//! シェーダ型・テクスチャスロット・アルファ・スキン・ライト埋め込み
//! 状況を実データで数える。VAULT-ESCAPE-RENDER-INVENTORY.md の証拠。
//!
//! 実データが無い環境ではスキップする。

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Cursor;
use std::path::Path;

use fo3_bsa::BsaArchive;
use fo3_esm::{EsmMasterContext, EsmReader, LoadOrder};
use fo3_nif::{NifBlock, NifFile};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const MESHES_BSA: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

fn normalize_mesh_path(path: &str) -> String {
    let lower = path.replace('/', "\\").to_ascii_lowercase();
    if lower.starts_with("meshes\\") {
        lower
    } else {
        format!("meshes\\{}", lower)
    }
}

#[derive(Default)]
struct NifCensus {
    nifs: usize,
    parse_failures: usize,
    /// ヘッダーブロック型名 -> ブロック総数
    header_types: BTreeMap<String, usize>,
    /// パースで Unknown に落ちた型名 -> 個数
    unknown_types: BTreeMap<String, usize>,
    /// 特徴を持つ NIF 数
    with: BTreeMap<String, usize>,
    /// BSShaderPPLightingProperty の shader_type -> プロパティ数
    shader_types: BTreeMap<u32, usize>,
    /// shader_flags / shader_flags2 のビット別プロパティ数
    flags1_bits: [usize; 32],
    flags2_bits: [usize; 32],
    /// BSShaderTextureSet のスロット別 非空数 (セット総数は with 側)
    tex_slots: [usize; 8],
    texture_sets: usize,
    /// アルファブレンド (src,dst) ペア -> 数
    blend_pairs: BTreeMap<(u8, u8), usize>,
    alpha_blend_props: usize,
    alpha_test_props: usize,
    /// ジオメトリデータ総数 / 接線なし / 頂点カラーあり
    geom_data: usize,
    geom_no_tangents: usize,
    geom_with_vcolors: usize,
    /// 法線マップ付き形状なのにデータに接線が無い形状数
    shapes_normalmap_no_tangents: usize,
    shapes_total: usize,
    /// スキンパーティション総数 / 最大ボーン数
    partitions: usize,
    max_partition_bones: usize,
    point_lights: usize,
    ambient_lights: usize,
    /// テクスチャクランプモード -> 数
    clamp_modes: BTreeMap<u32, usize>,
    env_map_scale_nonzero: usize,
    pp_props: usize,
}

impl NifCensus {
    fn bump(map: &mut BTreeMap<String, usize>, key: &str) {
        *map.entry(key.to_string()).or_default() += 1;
    }

    fn add_nif(&mut self, nif: &NifFile) {
        self.nifs += 1;
        for idx in &nif.header.block_type_indices {
            let name = nif.header.block_types[*idx as usize].clone();
            *self.header_types.entry(name).or_default() += 1;
        }
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for block in &nif.blocks {
            match block {
                NifBlock::Unknown { type_name, .. } => {
                    *self.unknown_types.entry(type_name.clone()).or_default() += 1;
                    seen.insert("has_unknown");
                }
                NifBlock::BSShaderPPLightingProperty(p) => {
                    seen.insert("BSShaderPPLightingProperty");
                    self.pp_props += 1;
                    *self.shader_types.entry(p.shader_type).or_default() += 1;
                    for b in 0..32 {
                        if p.shader_flags & (1u32 << b) != 0 {
                            self.flags1_bits[b] += 1;
                        }
                        if p.shader_flags2 & (1u32 << b) != 0 {
                            self.flags2_bits[b] += 1;
                        }
                    }
                    *self.clamp_modes.entry(p.texture_clamp_mode).or_default() += 1;
                    if p.env_map_scale != 0.0 {
                        self.env_map_scale_nonzero += 1;
                    }
                    if p.texture_set >= 0 {
                        if let Some(NifBlock::BSShaderTextureSet(ts)) =
                            nif.blocks.get(p.texture_set as usize)
                        {
                            self.texture_sets += 1;
                            for (i, t) in ts.textures.iter().enumerate().take(8) {
                                if !t.is_empty() {
                                    self.tex_slots[i] += 1;
                                }
                            }
                        }
                    }
                }
                NifBlock::BSShaderNoLightingProperty(_) => {
                    seen.insert("BSShaderNoLightingProperty");
                }
                NifBlock::NiMaterialProperty(_) => {
                    seen.insert("NiMaterialProperty");
                }
                NifBlock::NiAlphaProperty(a) => {
                    seen.insert("NiAlphaProperty");
                    if a.is_blend_enabled() {
                        self.alpha_blend_props += 1;
                        *self
                            .blend_pairs
                            .entry((a.src_blend_mode(), a.dst_blend_mode()))
                            .or_default() += 1;
                    }
                    if a.is_test_enabled() {
                        self.alpha_test_props += 1;
                    }
                }
                NifBlock::NiStencilProperty(_) => { seen.insert("NiStencilProperty"); }
                NifBlock::NiFogProperty(_) => { seen.insert("NiFogProperty"); }
                NifBlock::NiPointLight(_) => {
                    seen.insert("NiPointLight");
                    self.point_lights += 1;
                }
                NifBlock::NiAmbientLight(_) => {
                    seen.insert("NiAmbientLight");
                    self.ambient_lights += 1;
                }
                NifBlock::NiParticleSystem(_) => { seen.insert("NiParticleSystem"); }
                NifBlock::BSStripParticleSystem(_) => { seen.insert("BSStripParticleSystem"); }
                NifBlock::BSDecalPlacementVectorExtraData(_) => {
                    seen.insert("BSDecalPlacementVectorExtraData");
                }
                NifBlock::BSSegmentedTriShape(_) => { seen.insert("BSSegmentedTriShape"); }
                NifBlock::BSDismemberSkinInstance(_) => { seen.insert("BSDismemberSkinInstance"); }
                NifBlock::NiSkinInstance(_) => { seen.insert("NiSkinInstance"); }
                NifBlock::BSFadeNode(_) => { seen.insert("BSFadeNode"); }
                NifBlock::NiBillboardNode(_) => { seen.insert("NiBillboardNode"); }
                NifBlock::NiTriShapeData(d) => {
                    self.geom_data += 1;
                    if d.common.tangents.is_empty() {
                        self.geom_no_tangents += 1;
                    }
                    if !d.common.vertex_colors.is_empty() {
                        self.geom_with_vcolors += 1;
                    }
                }
                NifBlock::NiTriStripsData(d) => {
                    self.geom_data += 1;
                    if d.common.tangents.is_empty() {
                        self.geom_no_tangents += 1;
                    }
                    if !d.common.vertex_colors.is_empty() {
                        self.geom_with_vcolors += 1;
                    }
                }
                NifBlock::NiSkinPartition(sp) => {
                    for part in &sp.partitions {
                        self.partitions += 1;
                        self.max_partition_bones =
                            self.max_partition_bones.max(part.bones.len());
                    }
                }
                _ => {}
            };
        }
        // 法線マップ付き形状 vs 接線の対応 (形状単位)
        for block in &nif.blocks {
            let (data_idx, props): (i32, &[i32]) = match block {
                NifBlock::NiTriShape(s) => (s.geom.data, &s.geom.av.properties),
                NifBlock::NiTriStrips(s) => (s.geom.data, &s.geom.av.properties),
                _ => continue,
            };
            self.shapes_total += 1;
            let has_normal = fo3_render::scene::mesh::find_texture_paths(props, nif).1.is_some();
            if has_normal {
                let no_tan = match nif.blocks.get(data_idx as usize) {
                    Some(NifBlock::NiTriShapeData(d)) => d.common.tangents.is_empty(),
                    Some(NifBlock::NiTriStripsData(d)) => d.common.tangents.is_empty(),
                    _ => false,
                };
                if no_tan {
                    self.shapes_normalmap_no_tangents += 1;
                }
            }
        }
        for key in seen {
            Self::bump(&mut self.with, key);
        }
    }

    fn print(&self, label: &str) {
        println!("\n########## NIF CENSUS: {} ##########", label);
        println!("nifs={} parse_failures={}", self.nifs, self.parse_failures);
        println!("-- with-feature NIF counts --");
        for (k, v) in &self.with {
            println!("  {}: {}", k, v);
        }
        println!("-- header block types (top 60) --");
        let mut types: Vec<_> = self.header_types.iter().collect();
        types.sort_by(|a, b| b.1.cmp(a.1));
        for (k, v) in types.iter().take(60) {
            println!("  {}: {}", k, v);
        }
        println!("-- unknown (unparsed) block types --");
        for (k, v) in &self.unknown_types {
            println!("  {}: {}", k, v);
        }
        println!("-- BSShaderPPLightingProperty: {} props --", self.pp_props);
        for (k, v) in &self.shader_types {
            println!("  shader_type {}: {}", k, v);
        }
        print!("  flags1 bits:");
        for b in 0..32 {
            if self.flags1_bits[b] > 0 {
                print!(" bit{}={}", b, self.flags1_bits[b]);
            }
        }
        println!();
        print!("  flags2 bits:");
        for b in 0..32 {
            if self.flags2_bits[b] > 0 {
                print!(" bit{}={}", b, self.flags2_bits[b]);
            }
        }
        println!();
        println!("  texture_sets={} slot fill: {:?}", self.texture_sets, self.tex_slots);
        println!("  clamp_modes: {:?}", self.clamp_modes);
        println!("  env_map_scale nonzero props: {}", self.env_map_scale_nonzero);
        println!(
            "  alpha: blend props={} test props={} blend pairs (src,dst): {:?}",
            self.alpha_blend_props, self.alpha_test_props, self.blend_pairs
        );
        println!(
            "  geometry data={} no_tangents={} with_vcolors={} shapes={} normalmap_no_tangents={}",
            self.geom_data,
            self.geom_no_tangents,
            self.geom_with_vcolors,
            self.shapes_total,
            self.shapes_normalmap_no_tangents
        );
        println!(
            "  skin partitions={} max_partition_bones={} nif point_lights={} ambient_lights={}",
            self.partitions, self.max_partition_bones, self.point_lights, self.ambient_lights
        );
    }
}

fn load_nif(bsa: &mut BsaArchive, path: &str) -> Option<NifFile> {
    let bytes = bsa.extract_file(path).ok()?;
    let mut cursor = Cursor::new(bytes);
    NifFile::read(&mut cursor).ok()
}

#[test]
fn vault_render_census() {
    if !Path::new(ESM_PATH).exists() || !Path::new(MESHES_BSA).exists() {
        eprintln!("skip: real data not present");
        return;
    }
    let order = LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load master");

    // ---- Vault101 系インテリアセルの列挙 ----
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let scan = reader.scan_cell_index().expect("scan cells");
    let mut vault_cells: Vec<_> = scan
        .cells
        .iter()
        .filter(|c| c.edid.to_ascii_lowercase().contains("vault101"))
        .collect();
    vault_cells.sort_by(|a, b| a.edid.cmp(&b.edid));
    println!("\n########## VAULT CELLS: {} ##########", vault_cells.len());
    for c in &vault_cells {
        println!("  cell {} {:08X} interior={}", c.edid, c.form_id.0, c.interior);
    }

    let mut bsa = BsaArchive::open(MESHES_BSA).expect("open meshes bsa");
    let mut unique_models: BTreeSet<String> = BTreeSet::new();
    let mut total_refrs = 0usize;
    let mut total_with_model = 0usize;
    let mut total_excluded = 0usize;
    let mut total_lights = 0usize;
    let mut light_flag_hist: BTreeMap<i32, usize> = BTreeMap::new();
    let mut light_radius_max = 0u32;

    for c in &vault_cells {
        let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
        let Some((cell, refrs, _land)) = reader
            .find_cell_by_edid(&c.edid)
            .expect("find cell")
        else {
            println!("cell {} not found by reader", c.edid);
            continue;
        };
        let mut cell_models: BTreeSet<String> = BTreeSet::new();
        let mut n_model = 0usize;
        let mut n_excluded = 0usize;
        let mut n_lights = 0usize;
        let mut n_actors = 0usize;
        let mut excluded_list: Vec<String> = Vec::new();
        for refr in &refrs {
            let rt = refr.record_type.as_str();
            if rt == "ACHR" || rt == "ACRE" {
                n_actors += 1;
                continue;
            }
            if let Some(lr) = master.light_map.get(&refr.base_object) {
                n_lights += 1;
                *light_flag_hist.entry(lr.flags).or_default() += 1;
                light_radius_max = light_radius_max.max(lr.radius);
            }
            if let Some(info) = master.model_map.get(&refr.base_object) {
                if !info.model.is_empty() {
                    n_model += 1;
                    let norm = normalize_mesh_path(&info.model);
                    cell_models.insert(norm.clone());
                    unique_models.insert(norm);
                    if fo3_engine::types::is_editor_marker_or_effect(&info.edid, &info.model) {
                        n_excluded += 1;
                        excluded_list.push(format!("{} -> {}", info.edid, info.model));
                    }
                }
            }
        }
        total_refrs += refrs.len();
        total_with_model += n_model;
        total_excluded += n_excluded;
        total_lights += n_lights;
        println!(
            "CELL {} ({:08X}): refrs={} with_model={} unique_models={} lights={} actors={} render_excluded={}",
            cell.edid, cell.form_id.0, refrs.len(), n_model, cell_models.len(), n_lights, n_actors, n_excluded
        );
        for e in &excluded_list {
            println!("    excluded: {}", e);
        }
    }
    println!(
        "\nVAULT TOTALS: refrs={} with_model={} unique_models={} lights={} render_excluded={} light_radius_max={}",
        total_refrs, total_with_model, unique_models.len(), total_lights, total_excluded, light_radius_max
    );
    println!("LGTM flags histogram (raw flags value -> count): {:?}", light_flag_hist);
    let flag_count = |bit: i32| -> usize {
        light_flag_hist
            .iter()
            .filter(|(f, _)| **f & bit != 0)
            .map(|(_, n)| *n)
            .sum()
    };
    println!(
        "LGTM flag bits: dynamic(0x1)={} flicker(0x8)={} flicker_slow(0x10)={} pulse(0x20)={} pulse_slow(0x40)={} spot(0x200)={} spot_shadow?(0x400)={}",
        flag_count(0x1),
        flag_count(0x8),
        flag_count(0x10),
        flag_count(0x20),
        flag_count(0x40),
        flag_count(0x200),
        flag_count(0x400)
    );

    // ---- REFR モデル NIF センサス ----
    let mut census = NifCensus::default();
    let mut missing: Vec<String> = Vec::new();
    for path in &unique_models {
        match load_nif(&mut bsa, path) {
            Some(nif) => census.add_nif(&nif),
            None => {
                census.parse_failures += 1;
                missing.push(path.clone());
            }
        }
    }
    census.print("vault cell REFR models");
    for m in &missing {
        println!("  MISSING/PARSE-FAIL: {}", m);
    }

    // ---- アクタージオメトリ (characters / hair) センサス ----
    let all_files: Vec<String> = bsa.list_files().to_vec();
    let mut actor_census = NifCensus::default();
    let mut actor_paths: Vec<&String> = all_files
        .iter()
        .filter(|f| {
            let l = f.to_ascii_lowercase();
            l.ends_with(".nif")
                && (l.starts_with("meshes\\characters\\") || l.starts_with("meshes\\hair\\"))
        })
        .collect();
    actor_paths.sort();
    println!("\nactor geometry files: {}", actor_paths.len());
    for path in &actor_paths {
        match load_nif(&mut bsa, path) {
            Some(nif) => actor_census.add_nif(&nif),
            None => actor_census.parse_failures += 1,
        }
    }
    actor_census.print("actor geometry (characters + hair)");
}

/// ドリルダウン: 集計で見つかった要注意ブロックを含む NIF の実名列挙。
#[test]
fn vault_render_drilldown() {
    if !Path::new(ESM_PATH).exists() || !Path::new(MESHES_BSA).exists() {
        eprintln!("skip: real data not present");
        return;
    }
    let order = LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load master");
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let scan = reader.scan_cell_index().expect("scan cells");
    let mut vault_cells: Vec<_> = scan
        .cells
        .iter()
        .filter(|c| c.edid.to_ascii_lowercase().contains("vault101"))
        .collect();
    vault_cells.sort_by(|a, b| a.edid.cmp(&b.edid));
    let mut unique_models: BTreeSet<String> = BTreeSet::new();
    for c in &vault_cells {
        let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
        let Some((_cell, refrs, _land)) = reader.find_cell_by_edid(&c.edid).expect("find cell")
        else {
            continue;
        };
        for refr in &refrs {
            if let Some(info) = master.model_map.get(&refr.base_object) {
                if !info.model.is_empty() {
                    unique_models.insert(normalize_mesh_path(&info.model));
                }
            }
        }
    }
    let mut bsa = BsaArchive::open(MESHES_BSA).expect("open meshes bsa");
    let mut report = |label: &str, pred: &dyn Fn(&NifFile) -> bool, bsa: &mut BsaArchive, paths: &BTreeSet<String>| {
        let mut hits: Vec<&String> = Vec::new();
        for p in paths {
            if let Some(nif) = load_nif(bsa, p) {
                if pred(&nif) {
                    hits.push(p);
                }
            }
        }
        println!("\n## {} ({} NIFs)", label, hits.len());
        for h in &hits {
            println!("    {}", h);
        }
    };
    report(
        "NiTexturingProperty を含む (ヘッダー実測)",
        &|nif: &NifFile| {
            nif.header
                .block_types
                .iter()
                .any(|t| t == "NiTexturingProperty")
        },
        &mut bsa,
        &unique_models,
    );
    report(
        "NiTexturingProperty を含み BSShaderPPLightingProperty を含まない",
        &|nif: &NifFile| {
            nif.header
                .block_types
                .iter()
                .any(|t| t == "NiTexturingProperty")
                && !nif
                    .header
                    .block_types
                    .iter()
                    .any(|t| t == "BSShaderPPLightingProperty")
        },
        &mut bsa,
        &unique_models,
    );
    report(
        "未パースの NiTriStrips / NiTriShape / NiNode / BSFadeNode を含む",
        &|nif: &NifFile| {
            nif.blocks.iter().any(|b| match b {
                NifBlock::Unknown { type_name, .. } => matches!(
                    type_name.as_str(),
                    "NiTriStrips" | "NiTriShape" | "NiNode" | "BSFadeNode" | "BSShaderNoLightingProperty"
                ),
                _ => false,
            })
        },
        &mut bsa,
        &unique_models,
    );
    report(
        "テクスチャセット slot4 (環境マップ) が非空の PP プロパティを含む",
        &|nif: &NifFile| {
            nif.blocks.iter().any(|b| match b {
                NifBlock::BSShaderPPLightingProperty(p) => {
                    p.texture_set >= 0
                        && matches!(
                            nif.blocks.get(p.texture_set as usize),
                            Some(NifBlock::BSShaderTextureSet(ts))
                                if ts.textures.len() > 4 && !ts.textures[4].is_empty()
                        )
                }
                _ => false,
            })
        },
        &mut bsa,
        &unique_models,
    );
    report(
        "NiMaterialColorController を含む (マテリアル色アニメーション)",
        &|nif: &NifFile| {
            nif.header
                .block_types
                .iter()
                .any(|t| t == "NiMaterialColorController")
        },
        &mut bsa,
        &unique_models,
    );
    report(
        "NiParticleSystem を含む",
        &|nif: &NifFile| {
            nif.blocks
                .iter()
                .any(|b| matches!(b, NifBlock::NiParticleSystem(_)))
        },
        &mut bsa,
        &unique_models,
    );
    // アクター側: shader_type 14 の所在
    let all_files: Vec<String> = bsa.list_files().to_vec();
    let actor_paths: Vec<String> = all_files
        .iter()
        .filter(|f| {
            let l = f.to_ascii_lowercase();
            l.ends_with(".nif")
                && (l.starts_with("meshes\\characters\\") || l.starts_with("meshes\\hair\\"))
        })
        .cloned()
        .collect();
    let actor_set: BTreeSet<String> = actor_paths.into_iter().collect();
    report(
        "shader_type 14 の PP プロパティを含む (アクター)",
        &|nif: &NifFile| {
            nif.blocks.iter().any(|b| match b {
                NifBlock::BSShaderPPLightingProperty(p) => p.shader_type == 14,
                _ => false,
            })
        },
        &mut bsa,
        &actor_set,
    );
    report(
        "テクスチャセット slot2 が非空の PP プロパティを含む (アクター)",
        &|nif: &NifFile| {
            nif.blocks.iter().any(|b| match b {
                NifBlock::BSShaderPPLightingProperty(p) => {
                    p.texture_set >= 0
                        && matches!(
                            nif.blocks.get(p.texture_set as usize),
                            Some(NifBlock::BSShaderTextureSet(ts))
                                if ts.textures.len() > 2 && !ts.textures[2].is_empty()
                        )
                }
                _ => false,
            })
        },
        &mut bsa,
        &actor_set,
    );
}

#[test]
fn vault_render_decal_drill() {
    if !Path::new(MESHES_BSA).exists() {
        return;
    }
    let mut bsa = BsaArchive::open(MESHES_BSA).expect("open bsa");
    let order = LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load master");
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let scan = reader.scan_cell_index().expect("scan cells");
    let mut models: BTreeSet<String> = BTreeSet::new();
    for c in scan
        .cells
        .iter()
        .filter(|c| c.edid.to_ascii_lowercase().contains("vault101"))
    {
        let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
        if let Some((_cell, refrs, _)) = reader.find_cell_by_edid(&c.edid).expect("find") {
            for refr in &refrs {
                if let Some(info) = master.model_map.get(&refr.base_object) {
                    if !info.model.is_empty() {
                        models.insert(normalize_mesh_path(&info.model));
                    }
                }
            }
        }
    }
    for p in &models {
        if let Some(nif) = load_nif(&mut bsa, p) {
            if nif.blocks.iter().any(|b| {
                matches!(b, NifBlock::BSDecalPlacementVectorExtraData(_))
            }) {
                println!("DECAL NIF: {}", p);
            }
        }
    }
}
