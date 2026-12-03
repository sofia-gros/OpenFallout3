//! ESM マスター定義キャッシュ
//!
//! 参照元: Gamebryo 2.6 `NiStream`, Bethesda ESM/BSA 構造, `knowledge/gamebryo_resource_management_and_caching.md`
//!
//! `Fallout3.esm` に含まれる静的マスターレコード（3Dモデル定義、アクター、防具、衣装、髪型、レベルドアイテム、光源）
//! をゲーム起動時に一度だけ走査・パースし、メモリ上に常駐させるための構造体を提供します。

use std::collections::HashMap;
use std::io::{self, Read, Seek};
use std::path::Path;

use crate::reader::{BaseObjectInfo, EsmReader};
use crate::records::armo::ArmorRecord;
use crate::records::bptd::BodyPartDataRecord;
use crate::records::crea::CreatureRecord;
use crate::records::csty::CombatStyleRecord;
use crate::records::ipct::{ImpactDatasetRecord, ImpactRecord};
use crate::records::lvlc::{LeveledCreatureRecord, RagdollRecord};
use crate::records::proj::{ExplosionRecord, ProjectileRecord};
use crate::records::dial::{DialRecord, InfoRecord};
use crate::records::hair::HairRecord;
use crate::records::idle::IdleRecord;
use crate::records::light::LightRecord;
use crate::records::lvli::LvliRecord;
use crate::records::mesg::MesgRecord;
use crate::records::npc::NpcRecord;
use crate::records::otft::OtftRecord;
use crate::records::pack::PackRecord;
use crate::records::quest::QuestRecord;
use crate::records::scpt::ScptRecord;
use crate::records::soun::SounRecord;
use crate::types::FormId;

/// ESM ファイル全体の静的マスター定義をキャッシュする構造体。
///
/// セル間遷移（テレポート）のたびに 1GB 超の ESM 全体を再スキャンすることを防ぎ、
/// 数値 FormID からの高速な O(1) 逆引きを実現します。
#[derive(Clone, Debug, Default)]
pub struct EsmMasterContext {
    /// FormID から 3D モデル情報 (STAT, DOOR, CONT, ACTI, FURN, etc.) へのマップ
    pub model_map: HashMap<FormId, BaseObjectInfo>,
    /// FormID から NPC 定義レコードへのマップ
    pub npc_map: HashMap<FormId, NpcRecord>,
    /// FormID から防具レコードへのマップ
    pub armor_map: HashMap<FormId, ArmorRecord>,
    /// FormID から衣装レコードへのマップ
    pub outfit_map: HashMap<FormId, OtftRecord>,
    /// FormID から髪型レコードへのマップ
    pub hair_map: HashMap<FormId, HairRecord>,
    /// FormID からレベルドアイテムへのマップ
    pub lvli_map: HashMap<FormId, LvliRecord>,
    /// FormID から光源定義レコードへのマップ
    pub light_map: HashMap<FormId, LightRecord>,
    /// FormID からスクリプトレコードへのマップ (SCPT)
    pub script_map: HashMap<FormId, ScptRecord>,
    /// FormID からクエストレコードへのマップ (QUST)
    pub quest_map: HashMap<FormId, QuestRecord>,
    /// EditorID (大文字正規化) から Quest FormID へのインデックス
    pub quest_edid_map: HashMap<String, FormId>,
    /// FormID から AI パッケージレコードへのマップ (PACK)
    pub pack_map: HashMap<FormId, PackRecord>,
    /// FormID から Idle アニメーションレコードへのマップ (IDLE)
    /// PACK の `IDLA` (Idle Collection) が参照し、`MODL` に KF ファイルパスを持つ
    pub idle_map: HashMap<FormId, IdleRecord>,
    /// FormID からメッセージレコードへのマップ (MESG)
    pub mesg_map: HashMap<FormId, MesgRecord>,
    /// EditorID (大文字正規化) から Message FormID へのインデックス
    pub mesg_edid_map: HashMap<String, FormId>,
    /// FormID からサウンドレコードへのマップ (SOUN)
    pub soun_map: HashMap<FormId, SounRecord>,
    /// EditorID (大文字正規化) から Sound FormID へのインデックス
    pub soun_edid_map: HashMap<String, FormId>,
    /// トピック EDID (大文字正規化) から (DIAL, 所属 INFO リスト) へのマップ
    pub topic_map: HashMap<String, (DialRecord, Vec<InfoRecord>)>,
    /// FormID から INFO レコードへのマップ
    pub info_map: HashMap<FormId, InfoRecord>,
    /// FormID から NavMesh レコードへのマップ (NAVM)
    pub navm_map: HashMap<FormId, crate::records::navm::NavMeshRecord>,
    /// FormID からクリーチャー定義レコードへのマップ (CREA)
    pub creature_map: HashMap<FormId, CreatureRecord>,
    /// FormID からレベルドクリーチャーレコードへのマップ (LVLC)
    pub leveled_creature_map: HashMap<FormId, LeveledCreatureRecord>,
    /// FormID からラグドールレコードへのマップ (RGDL)
    pub ragdoll_map: HashMap<FormId, RagdollRecord>,
    /// FormID から飛翔体レコードへのマップ (PROJ)
    pub projectile_map: HashMap<FormId, ProjectileRecord>,
    /// FormID から爆発レコードへのマップ (EXPL)
    pub explosion_map: HashMap<FormId, ExplosionRecord>,
    /// FormID からインパクトレコードへのマップ (IPCT)
    pub impact_map: HashMap<FormId, ImpactRecord>,
    /// FormID からインパクトデータセットへのマップ (IPDS)
    pub impact_dataset_map: HashMap<FormId, ImpactDatasetRecord>,
    /// FormID から戦闘スタイルレコードへのマップ (CSTY)
    pub combat_style_map: HashMap<FormId, CombatStyleRecord>,
    /// FormID から体部位データレコードへのマップ (BPTD)
    pub body_part_map: HashMap<FormId, BodyPartDataRecord>,
}

/// ACRE (配置クリーチャー参照) のベース FormID の解決結果。
///
/// Phase 1 の統合インデックス (load order 適用後のマージ済みインデックス) が
/// 別ブランチにあるため、ここではこのツリーの単一ファイルインデックス
/// (`EsmMasterContext`) に対して解決する。統合時はこのメソッドが
/// そのままマージ済みインデックスへの差し替え点 (seam) になる。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcreBaseResolution {
    /// ベースは CREA レコード
    Creature(FormId),
    /// ベースは LVLC レコード (レベルドクリーチャー)
    LeveledCreature(FormId),
    /// インデックス内に存在しない
    Missing,
}

impl EsmMasterContext {
    /// 新しい空のマスターコンテキストを生成する。
    pub fn new() -> Self {
        Self::default()
    }

    /// リーダーから全マスターレコードを一括走査・構築する。
    ///
    /// 参照元: `references/openmw/components/esm4/`
    pub fn load_from_reader<R: Read + Seek>(reader: &mut EsmReader<R>) -> io::Result<Self> {
        let model_map = reader.read_all_models_map()?;
        let (npc_map, armor_map, outfit_map, hair_map, lvli_map) =
            reader.read_npc_and_armor_map().unwrap_or_default();
        let light_map = reader.read_light_map().unwrap_or_default();
        let script_map = reader.read_all_scripts_map().unwrap_or_default();
        let quest_map = reader.read_all_quests_map().unwrap_or_default();
        let pack_map = reader.read_all_packages_map().unwrap_or_default();
        let idle_map = reader.read_all_idles_map().unwrap_or_default();
        let mesg_map = reader.read_all_messages_map().unwrap_or_default();
        let soun_map = reader.read_all_sounds_map().unwrap_or_default();
        let (topic_map, info_map) = reader.read_all_dialogues_map().unwrap_or_default();
        let navm_map = reader.read_all_navmeshes_map().unwrap_or_default();
        let (creature_map, leveled_creature_map, ragdoll_map) =
            reader.read_creature_maps().unwrap_or_default();
        let (
            projectile_map,
            explosion_map,
            impact_map,
            impact_dataset_map,
            combat_style_map,
            body_part_map,
        ) = reader.read_combat_maps().unwrap_or_default();

        let mut quest_edid_map = HashMap::new();
        for (form_id, q) in &quest_map {
            if !q.editor_id.is_empty() {
                quest_edid_map.insert(q.editor_id.to_ascii_uppercase(), *form_id);
            }
        }

        let mut mesg_edid_map = HashMap::new();
        for (form_id, m) in &mesg_map {
            if !m.editor_id.is_empty() {
                mesg_edid_map.insert(m.editor_id.to_ascii_uppercase(), *form_id);
            }
        }

        let mut soun_edid_map = HashMap::new();
        for (form_id, s) in &soun_map {
            if !s.edid.is_empty() {
                soun_edid_map.insert(s.edid.to_ascii_uppercase(), *form_id);
            }
        }

        Ok(Self {
            model_map,
            npc_map,
            armor_map,
            outfit_map,
            hair_map,
            lvli_map,
            light_map,
            script_map,
            quest_map,
            quest_edid_map,
            pack_map,
            idle_map,
            mesg_map,
            mesg_edid_map,
            soun_map,
            soun_edid_map,
            topic_map,
            info_map,
            navm_map,
            creature_map,
            leveled_creature_map,
            ragdoll_map,
            projectile_map,
            explosion_map,
            impact_map,
            impact_dataset_map,
            combat_style_map,
            body_part_map,
        })
    }

    /// 指定された ESM ファイルパスからマスターコンテキストを読み込む。
    pub fn open_and_load(path: &Path) -> io::Result<Self> {
        let mut reader = EsmReader::open(path)?;
        Self::load_from_reader(&mut reader)
    }

    /// 登録されているマスターレコードの総数を返す。
    pub fn total_records(&self) -> usize {
        self.model_map.len()
            + self.npc_map.len()
            + self.armor_map.len()
            + self.outfit_map.len()
            + self.hair_map.len()
            + self.lvli_map.len()
            + self.light_map.len()
            + self.creature_map.len()
            + self.leveled_creature_map.len()
            + self.projectile_map.len()
            + self.explosion_map.len()
            + self.combat_style_map.len()
            + self.body_part_map.len()
    }

    /// ACRE のベース FormID を単一ファイルインデックスで解決する。
    ///
    /// 実データでは ACRE の NAME は CREA を直接指す (Fallout3.esm 内
    /// 4,468 / 4,469 件)。LVLC を指すケースは実データには無いが、
    /// 原典の仕様上あり得るため解決対象に含める。
    pub fn resolve_acre_base(&self, base: FormId) -> AcreBaseResolution {
        if self.creature_map.contains_key(&base) {
            AcreBaseResolution::Creature(base)
        } else if self.leveled_creature_map.contains_key(&base) {
            AcreBaseResolution::LeveledCreature(base)
        } else {
            AcreBaseResolution::Missing
        }
    }

    /// LVLC リストから、指定レベル以下で出現し得る CREA の FormID を
    /// 決定的な順序 (エントリ出現順) で列挙する。入れ子の LVLC は再帰展開する。
    pub fn leveled_creature_candidates(&self, list: FormId, level: i16) -> Vec<FormId> {
        let mut out = Vec::new();
        self.expand_leveled_creature(list, level, 0, &mut out);
        out
    }

    fn expand_leveled_creature(
        &self,
        list: FormId,
        level: i16,
        depth: u32,
        out: &mut Vec<FormId>,
    ) {
        if depth > 8 {
            return;
        }
        if let Some(rec) = self.leveled_creature_map.get(&list) {
            for entry in &rec.entries {
                if entry.level <= level {
                    if self.creature_map.contains_key(&entry.item) {
                        out.push(entry.item);
                    } else if self.leveled_creature_map.contains_key(&entry.item) {
                        self.expand_leveled_creature(entry.item, level, depth + 1, out);
                    }
                }
            }
        }
    }
}
