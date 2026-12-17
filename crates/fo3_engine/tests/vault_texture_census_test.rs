//! Vault 101 チュートリアル経路 (CG00〜CG04) のテクスチャセンサス。
//!
//! 棚卸し専用の測定ハーネス (修正は行わない)。早期リリース前提
//! 「Vault 101 脱出まで原典の見た目と同じ」に対するテクスチャ軸の
//! 実測であり、結果は VAULT-ESCAPE-TEXTURE-INVENTORY.md の根拠。
//!
//! 測定内容:
//! 1. Textures BSA 全 DDS のヘッダ形式センサス (FourCC / 非圧縮
//!    マスク / ミップ数 / キューブマップ) と、本番 `decode_dds` の
//!    通過可否 (全件 + 形式別)。
//! 2. チュートリアル内装セル (EDID が Vault101* の CELL) の全
//!    REFR/ACHR/ACRE が指すモデル集合を ESM から実測で列挙し、
//!    各 NIF の BSShaderTextureSet スロット (0..7) 参照・
//!    BSShaderNoLightingProperty・NiTexturingProperty の有無・
//!    シェーダ種別/フラグ/クランプモードを集計する。
//! 3. 参照テクスチャ全件を本番 `decode_dds` へ通し、失敗と
//!    VFS 欠落を列挙する。本番のスロット規則 (0/1 は常時、
//!    2 は flags2 bit6 のときのみ、それ以外は不採用) と照らし、
//!    出荷データ側で存在するのに本番が落とすスロットを数える。
//! 4. 配置ベースの MODS (代替テクスチャ) 保有率と、TXST
//!    レコードのサブレコード構成 (TX00/TX01 以外の有無)。
//!
//! 実データの無い環境ではスキップする (他レーンの実データ
//! テストと同じ規約)。

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Cursor, SeekFrom};
use std::path::Path;

use fo3_esm::header::GroupHeader;
use fo3_esm::reader::EsmReader;
use fo3_esm::types::FourCC;
use fo3_esm::{EsmMasterContext, FormId};
use fo3_nif::{NifBlock, NifFile};
use fo3_render::dds_decode::decode_dds;
use fo3_render::{normalize_mesh_path, normalize_texture_path};
use fo3_vfs::VfsManager;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const MESHES_BSA: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
const TEXTURES_BSA: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";

fn data_available() -> bool {
    Path::new(ESM_PATH).exists() && Path::new(TEXTURES_BSA).exists()
}

fn build_vfs() -> VfsManager {
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(Path::new(MESHES_BSA)).expect("meshes bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(Path::new(TEXTURES_BSA)).expect("textures bsa"));
    vfs
}

/// DDS ヘッダ (先頭 128 バイト) の形式分類。
#[derive(Default, Clone)]
struct DdsClass {
    kind: String,
    width: u32,
    height: u32,
    mips: u32,
    cubemap: bool,
}

fn u32le(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn classify_dds(bytes: &[u8]) -> Option<DdsClass> {
    if bytes.len() < 128 || &bytes[0..4] != b"DDS " {
        return None;
    }
    let height = u32le(bytes, 12);
    let width = u32le(bytes, 16);
    let mips = u32le(bytes, 28).max(1);
    let caps2 = u32le(bytes, 112);
    let cubemap = caps2 & 0x200 != 0;
    let pf_flags = u32le(bytes, 80);
    let kind = if pf_flags & 0x4 != 0 {
        let fcc = &bytes[84..88];
        if fcc == b"DX10" {
            "DX10".to_string()
        } else {
            format!("FourCC {}", String::from_utf8_lossy(fcc))
        }
    } else if pf_flags & 0x40 != 0 {
        let bits = u32le(bytes, 88);
        format!(
            "uncompressed {}bit R{:08X} G{:08X} B{:08X} A{:08X}",
            bits,
            u32le(bytes, 92),
            u32le(bytes, 96),
            u32le(bytes, 100),
            u32le(bytes, 104)
        )
    } else if pf_flags & 0x20000 != 0 {
        "luminance".to_string()
    } else if pf_flags & 0x200 != 0 {
        "alpha-only".to_string()
    } else {
        format!("other pf_flags {pf_flags:08X}")
    };
    Some(DdsClass {
        kind,
        width,
        height,
        mips,
        cubemap,
    })
}

/// レコードヘッダ直前のストリーム位置とともに全エントリを走査し、
/// CELL レコードの (開始位置, FormID, データサイズ) を集める。
fn scan_cell_records(
    reader: &mut EsmReader<BufReader<File>>,
) -> Vec<(u64, FormId, u32)> {
    let mut out = Vec::new();
    loop {
        let pos = reader.stream_position().expect("pos");
        match reader.read_next_entry_header() {
            Ok(Some(fo3_esm::reader::EsmEntryHeader::Record(h))) => {
                if h.type_id == FourCC(*b"CELL") {
                    out.push((pos, h.form_id, h.data_size));
                }
                reader.skip_record_data(&h).expect("skip record");
            }
            Ok(Some(fo3_esm::reader::EsmEntryHeader::Group(_))) => {}
            Ok(None) => break,
            Err(e) => panic!("ESM 走査失敗: {e}"),
        }
    }
    out
}

/// CELL の子グループから REFR/ACHR/ACRE の NAME (ベース FormID) を集める。
/// `data_pos` は CELL レコード本体の開始位置 (ヘッダ直後)。
fn collect_cell_bases(
    reader: &mut EsmReader<BufReader<File>>,
    data_pos: u64,
    data_size: u32,
) -> Vec<FormId> {
    let mut bases = Vec::new();
    // 子グループヘッダはレコード本体の直後にある
    reader
        .seek(SeekFrom::Start(data_pos + data_size as u64))
        .expect("seek child group");
    let group: GroupHeader = match reader.read_next_entry_header() {
        Ok(Some(fo3_esm::reader::EsmEntryHeader::Group(g))) => g,
        _ => return bases,
    };
    let group_end = (data_pos + data_size as u64) + group.group_size as u64;
    loop {
        let pos = reader.stream_position().expect("pos");
        if pos >= group_end {
            break;
        }
        match reader.read_next_entry_header() {
            Ok(Some(fo3_esm::reader::EsmEntryHeader::Record(h))) => {
                let is_ref = h.type_id == FourCC(*b"REFR")
                    || h.type_id == FourCC(*b"ACHR")
                    || h.type_id == FourCC(*b"ACRE");
                if is_ref {
                    let subs = reader.read_record_data(&h).expect("read refr");
                    for sub in &subs {
                        if sub.type_id == FourCC(*b"NAME") && sub.data.len() >= 4 {
                            bases.push(FormId(u32le(&sub.data, 0)));
                        }
                    }
                } else {
                    reader.skip_record_data(&h).expect("skip");
                }
            }
            Ok(Some(fo3_esm::reader::EsmEntryHeader::Group(_))) => {}
            Ok(None) => break,
            Err(_) => break,
        }
    }
    bases
}

/// 指定レコード集合について MODS サブレコードを実測する。
/// 戻り値: FormID → (3D index, TXST FormID) 列。
fn scan_mods(
    reader: &mut EsmReader<BufReader<File>>,
    targets: &HashSet<u32>,
) -> HashMap<u32, Vec<(i32, u32)>> {
    let mut out: HashMap<u32, Vec<(i32, u32)>> = HashMap::new();
    loop {
        match reader.read_next_entry_header() {
            Ok(Some(fo3_esm::reader::EsmEntryHeader::Record(h))) => {
                if targets.contains(&h.form_id.0) {
                    let subs = reader.read_record_data(&h).expect("read base");
                    for sub in &subs {
                        if sub.type_id == FourCC(*b"MODS") && sub.data.len() >= 4 {
                            let count = u32le(&sub.data, 0) as usize;
                            let mut entries = Vec::new();
                            for i in 0..count {
                                let at = 4 + i * 8;
                                if at + 8 <= sub.data.len() {
                                    let idx = i32::from_le_bytes([
                                        sub.data[at],
                                        sub.data[at + 1],
                                        sub.data[at + 2],
                                        sub.data[at + 3],
                                    ]);
                                    entries.push((idx, u32le(&sub.data, at + 4)));
                                }
                            }
                            out.insert(h.form_id.0, entries);
                        }
                    }
                } else {
                    reader.skip_record_data(&h).expect("skip");
                }
            }
            Ok(Some(fo3_esm::reader::EsmEntryHeader::Group(_))) => {}
            Ok(None) => break,
            Err(e) => panic!("MODS 走査失敗: {e}"),
        }
    }
    out
}

#[test]
fn vault_texture_census() {
    if !data_available() {
        eprintln!("skip: game-data not present");
        return;
    }
    let mut report = String::new();
    macro_rules! log {
        ($s:expr) => {{
            let s: String = $s;
            println!("{s}");
            report.push_str(&s);
            report.push('\n');
        }};
    }

    // ---- Part A: Textures BSA 全 DDS の形式センサス ----
    let archive = fo3_bsa::BsaArchive::open(Path::new(TEXTURES_BSA)).expect("open textures");
    let all_files = archive.list_files();
    let dds_files: Vec<&String> = all_files
        .iter()
        .filter(|f| f.to_lowercase().ends_with(".dds"))
        .collect();
    let mut vfs = build_vfs();
    let mut kind_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut no_mip = 0usize;
    let mut cubemaps = 0usize;
    let mut decode_fail: Vec<(String, String)> = Vec::new();
    let mut decode_ok = 0usize;
    for (i, path) in dds_files.iter().enumerate() {
        let bytes = vfs.read(path).expect("read dds");
        let class = classify_dds(&bytes);
        match &class {
            Some(c) => {
                *kind_counts.entry(c.kind.clone()).or_default() += 1;
                if c.mips <= 1 {
                    no_mip += 1;
                }
                if c.cubemap {
                    cubemaps += 1;
                }
            }
            None => {
                decode_fail.push((path.to_string(), "DDS ヘッダ不正".into()));
                continue;
            }
        }
        // 本番デコード: 非 DXT 形式は全件、DXT は標本 (97 件ごと) + 後段で参照分全件
        let is_plain_dxt = class
            .as_ref()
            .map(|c| c.kind.starts_with("FourCC DXT"))
            .unwrap_or(false);
        if !is_plain_dxt || i % 97 == 0 {
            match decode_dds(&bytes) {
                Ok(_) => decode_ok += 1,
                Err(e) => decode_fail.push((path.to_string(), e.to_string())),
            }
        }
    }
    log!(format!("== Part A: Textures BSA DDS 総数 {}", dds_files.len()));
    for (k, v) in &kind_counts {
        log!(format!("  {k}: {v}"));
    }
    log!(format!(
        "  ミップなし: {no_mip} / キューブマップ: {cubemaps} / 本番デコード標本 OK {decode_ok} / 失敗 {}",
        decode_fail.len()
    ));
    for (p, e) in decode_fail.iter().take(30) {
        log!(format!("  DECODE-FAIL {p}: {e}"));
    }

    // ---- Part B: チュートリアルセルのモデル・テクスチャ参照 ----
    let master = EsmMasterContext::load_from_load_order(
        &fo3_esm::LoadOrder::discover(Path::new(ESM_DIR)).expect("load order"),
    )
    .expect("master");

    let mut reader = EsmReader::open(ESM_PATH).expect("open esm");
    let cells = scan_cell_records(&mut reader);
    let mut tutorial_cells: Vec<(String, FormId, u64, u32)> = Vec::new();
    for (pos, fid, size) in &cells {
        reader.seek(SeekFrom::Start(pos + 24)).expect("seek cell data");
        // ヘッダを読み直してから本体を読む (read_record_data は本体位置前提)
        let mut hdr_reader = EsmReader::open(ESM_PATH).expect("open esm hdr");
        hdr_reader.seek(SeekFrom::Start(*pos)).expect("seek hdr");
        let hdr = match hdr_reader.read_next_entry_header() {
            Ok(Some(fo3_esm::reader::EsmEntryHeader::Record(h))) => h,
            _ => continue,
        };
        let subs = reader.read_record_data(&hdr).expect("read cell");
        let mut edid = String::new();
        for sub in &subs {
            if sub.type_id == FourCC(*b"EDID") {
                edid = sub.as_string();
            }
        }
        if edid.to_lowercase().starts_with("vault101") {
            tutorial_cells.push((edid, *fid, *pos, *size));
        }
    }
    log!(format!(
        "== Part B: チュートリアル内装セル {} 件",
        tutorial_cells.len()
    ));
    for (edid, fid, _, _) in &tutorial_cells {
        log!(format!("  {edid} ({:08X})", fid.0));
    }

    // REFR ベース → モデルパス (配置 NPC は種族部位+髪も追加)
    let mut base_ids: HashSet<u32> = HashSet::new();
    let mut npc_ids: HashSet<u32> = HashSet::new();
    let mut total_refs = 0usize;
    for (_, _, pos, size) in &tutorial_cells {
        let bases = collect_cell_bases(&mut reader, pos + 24, *size);
        total_refs += bases.len();
        for b in bases {
            base_ids.insert(b.0);
        }
    }
    let mut model_paths: BTreeSet<String> = BTreeSet::new();
    let mut bases_without_model = 0usize;
    for id in &base_ids {
        if let Some(info) = master.model_map.get(&FormId(*id)) {
            if !info.model.is_empty() {
                model_paths.insert(info.model.clone());
            }
        } else if master.npc_map.contains_key(&FormId(*id)) {
            npc_ids.insert(*id);
        } else {
            bases_without_model += 1;
        }
    }
    for id in &npc_ids {
        let npc = &master.npc_map[&FormId(*id)];
        if let Some(race) = master.race_map.get(&npc.race) {
            for part in race
                .head_parts
                .male
                .iter()
                .chain(race.head_parts.female.iter())
                .chain(race.body_parts.male.iter())
                .chain(race.body_parts.female.iter())
            {
                if let Some(m) = &part.model {
                    model_paths.insert(m.clone());
                }
            }
        }
        if let Some(hair_id) = npc.hair {
            if let Some(hair) = master.hair_map.get(&hair_id) {
                model_paths.insert(hair.model.clone());
            }
        }
    }
    log!(format!(
        "  配置 {total_refs} 件 / ベース種 { } 種 / NPC {} 種 / モデル無しベース {bases_without_model} / モデル {} 本",
        base_ids.len(),
        npc_ids.len(),
        model_paths.len()
    ));

    // MODS 保有率 (配置ベース分)
    let mut reader2 = EsmReader::open(ESM_PATH).expect("open esm 2");
    let mods = scan_mods(&mut reader2, &base_ids);
    let mut txst_targets: BTreeSet<u32> = BTreeSet::new();
    for v in mods.values() {
        for (_, t) in v {
            txst_targets.insert(*t);
        }
    }
    log!(format!(
        "  MODS 保有ベース {} 種 / 参照 TXST {} 種",
        mods.len(),
        txst_targets.len()
    ));

    // TXST サブレコード構成 (全 TXST 実測)
    let mut reader3 = EsmReader::open(ESM_PATH).expect("open esm 3");
    let txst_map = reader3.read_txst_map().expect("txst map");
    let mut txst_sub_kinds: BTreeMap<String, usize> = BTreeMap::new();
    {
        let mut r = EsmReader::open(ESM_PATH).expect("open esm 4");
        loop {
            match r.read_next_entry_header() {
                Ok(Some(fo3_esm::reader::EsmEntryHeader::Record(h))) => {
                    if h.type_id == FourCC(*b"TXST") {
                        let subs = r.read_record_data(&h).expect("read txst");
                        for sub in &subs {
                            let name =
                                String::from_utf8_lossy(&sub.type_id.0).to_string();
                            *txst_sub_kinds.entry(name).or_default() += 1;
                        }
                    } else {
                        r.skip_record_data(&h).expect("skip");
                    }
                }
                Ok(Some(fo3_esm::reader::EsmEntryHeader::Group(_))) => {}
                Ok(None) => break,
                Err(e) => panic!("TXST 走査失敗: {e}"),
            }
        }
    }
    log!(format!("  TXST 総数 {} / サブレコード種別:", txst_map.len()));
    for (k, v) in &txst_sub_kinds {
        log!(format!("    {k}: {v}"));
    }

    // ---- NIF 走査: スロット参照と本番規則の照合 ----
    let mut slot_nonempty = [0usize; 8];
    let mut slot_dropped = [0usize; 8];
    let mut slot_paths: [BTreeSet<String>; 8] = Default::default();
    let mut nolighting_files: BTreeSet<String> = BTreeSet::new();
    let mut nif_missing = 0usize;
    let mut nif_parse_fail = 0usize;
    let mut nifs_with_texturing_property = 0usize;
    let mut nifs_with_effect_shader = 0usize;
    let mut clamp_counts: BTreeMap<u32, usize> = BTreeMap::new();
    let mut shader_type_counts: BTreeMap<u32, usize> = BTreeMap::new();
    let mut slot2_suffix: BTreeMap<String, (usize, usize)> = BTreeMap::new(); // suffix -> (bit6 on, off)
    let mut env_flag_sets = 0usize;
    let mut env_slot_nonempty = 0usize;
    let mut specular_off = 0usize; // flags1 bit0 (Specular) が落ちている PPLighting
    let mut spec_off_normal_paths: BTreeSet<String> = BTreeSet::new(); // その slot1 (gloss 源)
    let mut skip_normal_flag = 0usize; // flags2 bit20 (Skip_Normal_Maps)
    let mut nifs_with_tex_transform = 0usize;
    let mut tex_transform_names: Vec<String> = Vec::new();
    let mut parse_fail_names: Vec<String> = Vec::new();
    let mut texturing_victims = 0usize; // NiTexturingProperty のみで BSShader を持たないジオメトリ
    let mut glow_with_emissive = 0usize; // slot2 _g かつ同一ジオメトリの材質 emissive が非黒
    let mut glow_without_emissive = 0usize;
    for model in &model_paths {
        let key = normalize_mesh_path(model);
        let bytes = match vfs.read(&key) {
            Ok(b) => b,
            Err(_) => {
                nif_missing += 1;
                continue;
            }
        };
        let nif = match NifFile::read(&mut Cursor::new(&bytes)) {
            Ok(n) => n,
            Err(_) => {
                nif_parse_fail += 1;
                parse_fail_names.push(model.clone());
                continue;
            }
        };
        // ジオメトリ単位の照合: NiTexturingProperty しか持たない
        // ジオメトリ (本番は白フォールバック) と、slot2 _g と
        // 同一ジオメトリの材質 emissive の対応を数える。
        let geometries: Vec<&Vec<i32>> = nif
            .blocks
            .iter()
            .filter_map(|b| match b {
                NifBlock::NiTriShape(t) => Some(&t.geom.av.properties),
                NifBlock::NiTriStrips(t) => Some(&t.geom.av.properties),
                _ => None,
            })
            .collect();
        for props in &geometries {
            let mut has_shader = false;
            let mut has_texturing = false;
            let mut emissive_nonblack = false;
            let mut geom_glow = false;
            for &pi in props.iter() {
                let Some(blk) = nif.blocks.get(pi as usize) else {
                    continue;
                };
                match blk {
                    NifBlock::BSShaderPPLightingProperty(p) => {
                        has_shader = true;
                        if p.texture_set >= 0 {
                            if let Some(NifBlock::BSShaderTextureSet(set)) =
                                nif.blocks.get(p.texture_set as usize)
                            {
                                if set.textures.len() > 2
                                    && set.textures[2]
                                        .to_lowercase()
                                        .contains("_g.dds")
                                {
                                    geom_glow = true;
                                }
                            }
                        }
                    }
                    NifBlock::BSShaderNoLightingProperty(_) => {
                        has_shader = true;
                    }
                    NifBlock::NiMaterialProperty(m) => {
                        if m.emissive_color.r > 0.0
                            || m.emissive_color.g > 0.0
                            || m.emissive_color.b > 0.0
                        {
                            emissive_nonblack = true;
                        }
                    }
                    NifBlock::Unknown { type_name, .. }
                        if type_name == "NiTexturingProperty" =>
                    {
                        has_texturing = true;
                    }
                    _ => {}
                }
            }
            if has_texturing && !has_shader {
                texturing_victims += 1;
            }
            if geom_glow {
                if emissive_nonblack {
                    glow_with_emissive += 1;
                } else {
                    glow_without_emissive += 1;
                }
            }
        }
        if nif
            .header
            .block_types
            .iter()
            .any(|t| t == "NiTexturingProperty")
        {
            nifs_with_texturing_property += 1;
        }
        if nif
            .header
            .block_types
            .iter()
            .any(|t| t == "BSEffectShaderProperty")
        {
            nifs_with_effect_shader += 1;
        }
        if nif
            .header
            .block_types
            .iter()
            .any(|t| t == "NiTextureTransformController")
        {
            nifs_with_tex_transform += 1;
            tex_transform_names.push(model.clone());
        }
        for block in &nif.blocks {
            match block {
                NifBlock::BSShaderNoLightingProperty(p) => {
                    if !p.file_name.is_empty() {
                        nolighting_files.insert(normalize_texture_path(&p.file_name));
                    }
                }
                NifBlock::BSShaderPPLightingProperty(p) => {
                    *clamp_counts.entry(p.texture_clamp_mode).or_default() += 1;
                    *shader_type_counts.entry(p.shader_type).or_default() += 1;
                    if p.shader_flags & (1 << 7) != 0 {
                        env_flag_sets += 1;
                    }
                    if p.shader_flags & 1 == 0 {
                        specular_off += 1;
                        if p.texture_set >= 0 {
                            if let Some(NifBlock::BSShaderTextureSet(set)) =
                                nif.blocks.get(p.texture_set as usize)
                            {
                                if set.textures.len() > 1 && !set.textures[1].is_empty() {
                                    spec_off_normal_paths
                                        .insert(normalize_texture_path(&set.textures[1]));
                                }
                            }
                        }
                    }
                    if p.shader_flags2 & (1 << 20) != 0 {
                        skip_normal_flag += 1;
                    }
                    if p.texture_set < 0 {
                        continue;
                    }
                    let Some(NifBlock::BSShaderTextureSet(set)) =
                        nif.blocks.get(p.texture_set as usize)
                    else {
                        continue;
                    };
                    let bit6 = p.shader_flags2 & (1 << 6) != 0;
                    for (slot, path) in set.textures.iter().enumerate() {
                        if path.is_empty() || slot > 7 {
                            continue;
                        }
                        slot_nonempty[slot] += 1;
                        slot_paths[slot].insert(normalize_texture_path(path));
                        // 本番規則: 0/1 は採用、2 は bit6 のときのみ、3.. は不採用
                        let adopted = slot == 0 || slot == 1 || (slot == 2 && bit6);
                        if !adopted {
                            slot_dropped[slot] += 1;
                        }
                        if slot == 2 {
                            let lower = path.to_lowercase();
                            let suffix = if lower.contains("_g.dds") {
                                "_g"
                            } else if lower.contains("_sk.dds") {
                                "_sk"
                            } else if lower.contains("_hl.dds") {
                                "_hl"
                            } else {
                                "other"
                            };
                            let e = slot2_suffix.entry(suffix.to_string()).or_default();
                            if bit6 {
                                e.0 += 1;
                            } else {
                                e.1 += 1;
                            }
                        }
                        if slot == 4 {
                            env_slot_nonempty += 1;
                        }
                    }
                }
                _ => {}
            }
        }
    }
    log!(format!(
        "  NIF 欠落 {nif_missing} / パース失敗 {nif_parse_fail} / NiTexturingProperty 含み {} / BSEffectShaderProperty 含み {}",
        nifs_with_texturing_property, nifs_with_effect_shader
    ));
    for n in &parse_fail_names {
        log!(format!("  NIF-PARSE-FAIL {n}"));
    }
    log!(format!(
        "  NiTexturingProperty のみ (白フォールバック) ジオメトリ {texturing_victims} 件 / slot2 _g × emissive 非黒 {glow_with_emissive} / emissive 黒 {glow_without_emissive}"
    ));
    for slot in 0..8 {
        log!(format!(
            "  slot {slot}: 非空 { } 件 / 本番不採用 {} 件 / 相異なるパス {}",
            slot_nonempty[slot],
            slot_dropped[slot],
            slot_paths[slot].len()
        ));
    }
    log!(format!(
        "  NoLighting テクスチャ {} 本 / 環境フラグ (flags1 bit7) {} 件 / slot4 非空 {env_slot_nonempty} 件",
        nolighting_files.len(),
        env_flag_sets
    ));
    log!(format!(
        "  Specular 無効 (flags1 bit0 落ち) {specular_off} 件 / Skip_Normal_Maps (flags2 bit20) {skip_normal_flag} 件 / NiTextureTransformController 含み NIF {nifs_with_tex_transform} 本"
    ));
    for p in &slot_paths[4] {
        log!(format!("  slot4 パス {p}"));
    }
    log!(format!("  クランプモード分布: {clamp_counts:?}"));
    log!(format!("  シェーダ種別分布: {shader_type_counts:?}"));
    for (s, (on, off)) in &slot2_suffix {
        log!(format!("  slot2 接尾辞 {s}: bit6 有 {on} / 無 {off}"));
    }

    // ---- 参照テクスチャ全件の本番デコード ----
    let mut referenced: BTreeSet<String> = BTreeSet::new();
    for s in &slot_paths {
        referenced.extend(s.iter().cloned());
    }
    referenced.extend(nolighting_files.iter().cloned());
    // TXST (MODS 先) の TX00/TX01 も参照集合へ
    for t in &txst_targets {
        if let Some(rec) = txst_map.get(&FormId(*t)) {
            if !rec.diffuse.is_empty() {
                referenced.insert(normalize_texture_path(&rec.diffuse));
            }
            if !rec.normal_map.is_empty() {
                referenced.insert(normalize_texture_path(&rec.normal_map));
            }
        }
    }
    let mut ref_fail: Vec<(String, String)> = Vec::new();
    let mut ref_missing: Vec<String> = Vec::new();
    let mut ref_kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut ref_no_mip = 0usize;
    let mut mip_truncated = 0usize; // ファイルのミップ段数より本番デコードの段数が少ない
    for path in &referenced {
        let bytes = match vfs.read(path) {
            Ok(b) => b,
            Err(_) => {
                ref_missing.push(path.clone());
                continue;
            }
        };
        if let Some(c) = classify_dds(&bytes) {
            *ref_kinds.entry(c.kind.clone()).or_default() += 1;
            if c.mips <= 1 {
                ref_no_mip += 1;
            }
            if let Ok(dec) = decode_dds(&bytes) {
                if (dec.levels.len() as u32) < c.mips {
                    mip_truncated += 1;
                }
            }
        }
        if let Err(e) = decode_dds(&bytes) {
            ref_fail.push((path.clone(), e.to_string()));
        }
    }
    log!(format!(
        "== 参照テクスチャ {} 本 / VFS 欠落 {} / デコード失敗 {} / ミップなし {} / ミップ打ち切り {}",
        referenced.len(),
        ref_missing.len(),
        ref_fail.len(),
        ref_no_mip,
        mip_truncated
    ));
    for (k, v) in &ref_kinds {
        log!(format!("  {k}: {v}"));
    }
    for p in ref_missing.iter().take(30) {
        log!(format!("  MISSING {p}"));
    }
    for (p, e) in ref_fail.iter().take(30) {
        log!(format!("  DECODE-FAIL {p}: {e}"));
    }

    for n in &tex_transform_names {
        log!(format!("  TEXTRANSFORM-NIF {n}"));
    }
    // Specular 無効プロパティの法線マップ alpha (gloss) 実測:
    // alpha が 0 なら本番の無条件スペキュラも画素に出ない。
    let mut gloss_live = 0usize;
    for p in &spec_off_normal_paths {
        let Ok(bytes) = vfs.read(p) else { continue };
        if let Ok((w, h, rgba)) = fo3_render::decode_dds_to_rgba8(&bytes) {
            let n = (w * h) as usize;
            if n == 0 {
                continue;
            }
            let live = rgba
                .chunks_exact(4)
                .filter(|px| px[3] > 2)
                .count();
            if live > n / 100 {
                gloss_live += 1;
            }
        }
    }
    log!(format!(
        "  Specular 無効プロパティの法線マップ {} 本中、gloss alpha が画素の 1% 超に残るもの {gloss_live} 本",
        spec_off_normal_paths.len()
    ));

    // センサスが実データで回ったことの固定
    assert!(!tutorial_cells.is_empty(), "チュートリアルセルが見つかること");
    assert!(!model_paths.is_empty(), "モデル集合が空でないこと");
    assert!(!referenced.is_empty(), "参照テクスチャ集合が空でないこと");
    std::fs::write(
        "/home/hatch/workspace/openfallout3/vault-texture-census.txt",
        &report,
    )
    .expect("write census");
}
