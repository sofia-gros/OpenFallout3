//! ESM マスター定義キャッシュ
//!
//! 参照元: Gamebryo 2.6 `NiStream`, Bethesda ESM/BSA 構造, `knowledge/gamebryo_resource_management_and_caching.md`
//!
//! `Fallout3.esm` に含まれる静的マスターレコード（3Dモデル定義、アクター、防具、衣装、髪型、レベルドアイテム、光源）
//! をゲーム起動時に一度だけ走査・パースし、メモリ上に常駐させるための構造体を提供します。

use std::collections::HashMap;
use std::io::{self, Read, Seek};
use std::path::Path;

use crate::cell_index::{CellWorldIndex, RawCellScan};
use crate::load_order::LoadOrder;
use crate::reader::{BaseObjectInfo, EsmReader};
use crate::records::armo::ArmorRecord;
use crate::records::avif::ActorValueRecord;
use crate::records::bptd::BodyPartDataRecord;
use crate::records::clas::ClassRecord;
use crate::records::crea::CreatureRecord;
use crate::records::csty::CombatStyleRecord;
use crate::records::eyes::EyesRecord;
use crate::records::fact::FactionRecord;
use crate::records::glob::GlobRecord;
use crate::records::hdpt::HeadPartRecord;
use crate::records::ipct::{ImpactDatasetRecord, ImpactRecord};
use crate::records::lvlc::{LeveledCreatureRecord, RagdollRecord};
use crate::records::perk::PerkRecord;
use crate::records::proj::{ExplosionRecord, ProjectileRecord};
use crate::records::race::RaceRecord;
use crate::records::refr::RefrRecord;
use crate::records::climate::ClmtRecord;
use crate::records::grass_tree::{GrasRecord, TreeRecord};
use crate::records::lgtm::LgtmRecord;
use crate::records::region::RegnRecord;
use crate::records::tact::TactRecord;
use crate::records::vtyp::VoiceTypeRecord;
use crate::records::efsh::EffectShaderRecord;
use crate::records::ench::EnchantmentRecord;
use crate::records::ingr::IngredientRecord;
use crate::records::mgef::MagicEffectRecord;
use crate::records::misc_items::AlchRecord;
use crate::records::items::{ContRecord, FurnRecord, MiscRecord};
use crate::records::misc_items::{BookRecord, KeymRecord};
use crate::records::spel::SpellRecord;
use crate::records::water::{PwatRecord, WatrRecord};
use crate::records::weather::WthrRecord;
use crate::records::aspc::AspcRecord;
use crate::records::musc::MuscRecord;
use crate::records::note::NoteRecord;
use crate::ctda_params::ctda_formid_params;
use crate::records::dial::{DialRecord, InfoRecord, TargetCondition};
use crate::records::equipment::{AmmoRecord, WeapRecord};
use crate::records::items::GmstValue;
use crate::records::hair::HairRecord;
use crate::records::idle::IdleRecord;
use crate::records::image_space::{ImadRecord, ImgsRecord};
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
    /// FormID からグローバル変数レコードへのマップ (GLOB, Step 13)
    pub glob_map: HashMap<FormId, GlobRecord>,
    /// FormID からクエストレコードへのマップ (QUST)
    pub quest_map: HashMap<FormId, QuestRecord>,
    /// EditorID (大文字正規化) から Quest FormID へのインデックス
    pub quest_edid_map: HashMap<String, FormId>,
    /// 全ベースレコードの EditorID (ファイル内表記そのまま) から
    /// FormID への索引 (edid_scan.rs の全レコード走査で構築)。
    /// スクリプトの名前解決は原典コンパイラと同様に全レコード種が
    /// 対象であるため、種別ごとの部分索引とは別に保持する。
    pub edid_map: HashMap<String, FormId>,
    /// FormID から AI パッケージレコードへのマップ (PACK)
    pub pack_map: HashMap<FormId, PackRecord>,
    /// FormID から Idle アニメーションレコードへのマップ (IDLE)
    /// PACK の `IDLA` (Idle Collection) が参照し、`MODL` に KF ファイルパスを持つ
    pub idle_map: HashMap<FormId, IdleRecord>,
    /// ANIO (AnimObject) 辞書: `IDLE FormID (DATA) -> MODL パス一覧`
    pub anio_by_idle: HashMap<FormId, Vec<String>>,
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
    /// GMST (ゲーム設定) を EDID で引くマップ (Phase 7 で追加)
    pub gmst_map: HashMap<String, GmstValue>,
    /// WEAP (武器) マップ (Phase 7 で追加)
    pub weapon_map: HashMap<FormId, WeapRecord>,
    /// AMMO (弾薬) マップ (Phase 7 で追加)
    pub ammo_map: HashMap<FormId, AmmoRecord>,
    /// FormID から種族レコードへのマップ (RACE)
    pub race_map: HashMap<FormId, RaceRecord>,
    /// FormID からアクター値定義へのマップ (AVIF)
    pub actor_value_map: HashMap<FormId, ActorValueRecord>,
    /// FormID からパークレコードへのマップ (PERK)
    pub perk_map: HashMap<FormId, PerkRecord>,
    /// FormID からファクションレコードへのマップ (FACT)
    pub faction_map: HashMap<FormId, FactionRecord>,
    /// FormID からクラスレコードへのマップ (CLAS)
    pub class_map: HashMap<FormId, ClassRecord>,
    /// FormID から目レコードへのマップ (EYES)
    pub eyes_map: HashMap<FormId, EyesRecord>,
    /// FormID から頭部パーツレコードへのマップ (HDPT)
    pub head_part_map: HashMap<FormId, HeadPartRecord>,
    /// FormID からボイスタイプレコードへのマップ (VTYP)
    pub voice_type_map: HashMap<FormId, VoiceTypeRecord>,
    /// FormID から会話アクティベーターへのマップ (TACT) (Phase 11a)
    pub talking_activator_map: HashMap<FormId, TactRecord>,
    /// FormID からスペルレコードへのマップ (SPEL) (Phase 10a)
    pub spell_map: HashMap<FormId, SpellRecord>,
    /// FormID から魔法効果定義へのマップ (MGEF) (Phase 10a)
    pub magic_effect_map: HashMap<FormId, MagicEffectRecord>,
    /// FormID からエンチャントレコードへのマップ (ENCH) (Phase 10a)
    pub enchantment_map: HashMap<FormId, EnchantmentRecord>,
    /// FormID からエフェクトシェーダレコードへのマップ (EFSH) (Phase 10a)
    pub effect_shader_map: HashMap<FormId, EffectShaderRecord>,
    /// FormID から摂取アイテムレコードへのマップ (ALCH) (Phase 10a)
    pub alch_map: HashMap<FormId, AlchRecord>,
    /// FormID から素材レコードへのマップ (INGR) (Phase 10a)
    pub ingredient_map: HashMap<FormId, IngredientRecord>,
    /// FormID から天候レコードへのマップ (WTHR、Phase 10b)
    pub weather_map: HashMap<FormId, WthrRecord>,
    /// FormID から気候レコードへのマップ (CLMT、Phase 10b)
    pub climate_map: HashMap<FormId, ClmtRecord>,
    /// FormID から水タイプへのマップ (WATR、Phase 10b)
    pub water_map: HashMap<FormId, WatrRecord>,
    /// FormID から配置可能水面へのマップ (PWAT、Phase 10b)
    pub placeable_water_map: HashMap<FormId, PwatRecord>,
    /// FormID からリージョンへのマップ (REGN、Phase 10b)
    pub region_map: HashMap<FormId, RegnRecord>,
    /// FormID からライティングテンプレートへのマップ (LGTM、Phase 10b)
    pub lighting_template_map: HashMap<FormId, LgtmRecord>,
    /// FormID から草レコードへのマップ (GRAS、Phase 10b)
    pub grass_map: HashMap<FormId, GrasRecord>,
    /// FormID から木レコードへのマップ (TREE、Phase 10b)
    pub tree_map: HashMap<FormId, TreeRecord>,
    /// FormID からイメージスペースレコードへのマップ (IMGS, Phase 10c)
    pub imgs_map: HashMap<FormId, ImgsRecord>,
    /// FormID からイメージスペース修飾レコードへのマップ (IMAD, Phase 10c)
    pub imad_map: HashMap<FormId, ImadRecord>,
    /// IMAD を EDID (大文字) で引く索引 (スクリプト VM の名前指定用, Phase 10c)
    pub imad_edid_map: HashMap<String, FormId>,
    /// FormID から音楽レコードへのマップ (MUSC、Phase 11b)
    pub musc_map: HashMap<FormId, MuscRecord>,
    /// MUSC を EDID (大文字) で引く索引 (音楽状態ロジックの名前指定用, Phase 11b)
    pub musc_edid_map: HashMap<String, FormId>,
    /// FormID からノートレコードへのマップ (NOTE、Phase 11b)
    pub note_map: HashMap<FormId, NoteRecord>,
    /// FormID からトーキングアクティベーターへのマップ (TACT、Phase 11b)
    pub tact_map: HashMap<FormId, TactRecord>,
    /// FormID から音響空間へのマップ (ASPC、Phase 11b)
    pub aspc_map: HashMap<FormId, AspcRecord>,
    /// FormID からコンテナレコードへのマップ (CONT、S-GUI-22)。
    /// 配置コンテナの初期中身 (CNTO) と表示名の供給源。
    pub cont_map: HashMap<FormId, ContRecord>,
    /// FormID から家具レコードへのマップ (FURN、原典 `FUN_004add50` の `MNAM` 有効マーカーマスク供給源)。
    pub furn_map: HashMap<FormId, FurnRecord>,
    /// FormID からその他アイテムレコードへのマップ (MISC、S-GUI-22)。
    /// 重量/価値表示の供給源。
    pub misc_map: HashMap<FormId, MiscRecord>,
    /// FormID から本レコードへのマップ (BOOK、S-GUI-22)。
    pub book_map: HashMap<FormId, BookRecord>,
    /// FormID から鍵レコードへのマップ (KEYM、S-GUI-22)。
    pub keym_map: HashMap<FormId, KeymRecord>,
    /// FormID から FormList (`FLST`) の `LNAM` 要素列へのマップ (修理対象リスト `REPL` 等)。
    pub form_list_map: HashMap<FormId, Vec<FormId>>,
    /// 各レコードの「勝ちコピー」を定義したプラグイン位置。
    ///
    /// レコード内部参照の全体化 (S13-9 〜 S13-11) の所有者は、キー
    /// の出自プラグインではなく、そのレコードを実際に定義した
    /// プラグインである (DLC が本体レコードを上書きした場合、内部
    /// 参照は DLC 側ファイル空間で書かれている)。`merge_part` が
    /// マージのたびに記録する。`load_from_reader` 構築時は空
    /// (単一ファイルのため所有者は自明)。
    pub record_provenance: HashMap<FormId, usize>,
    /// セル／ワールドスペース索引 (Step 19)。
    /// `load_from_load_order` 構築時は全体空間 FormID で引け、
    /// `load_from_reader` 構築時は保持ファイルのローカル空間
    /// (プラグイン位置は 0) で引ける。
    pub cell_index: CellWorldIndex,
    /// 自ファイルのセル走査結果 (ローカル空間、出現順)。
    /// `load_from_load_order` のマージが全体化に使う。
    pub cell_scan: RawCellScan,
    /// 常駐配置 (レコードヘッダーフラグ 0x400 の REFR / ACHR /
    /// ACRE) の索引。原典ではセルロードに依らず常駐するため、
    /// 有効状態の初期値はセル単位ではなくここから種付けする
    /// (DLC 開始クエスト群が参照する RadioEnclaveREF 等)。
    /// `load_from_load_order` 構築時は全体空間 FormID で引け、
    /// `load_from_reader` 構築時は保持ファイルのローカル空間
    /// で引ける (セル索引と同じ扱い)。
    pub persistent_refr_map: HashMap<FormId, RefrRecord>,
}

/// ACRE (配置クリーチャー参照) のベース FormID の解決結果。
///
/// 解決は呼び出し側の `EsmMasterContext` が保持するマップに対して行う。
/// コンテキストを [`EsmMasterContext::load_from_load_order`] で構築した
/// 場合は Phase 4 のクリーチャー/戦闘マップも全体空間 FormID でマージ
/// 済みであり、ファイル跨ぎのベース参照 (例: DLC の ACRE が
/// Fallout3.esm の CREA を指す) も解決できる (統合ラウンド2で
/// seam を閉じた)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcreBaseResolution {
    /// ベースは CREA レコード
    Creature(FormId),
    /// ベースは LVLC レコード (レベルドクリーチャー)
    LeveledCreature(FormId),
    /// インデックス内に存在しない
    Missing,
}

/// レコード内部参照の全体化に使う所有プラグインを返す。
///
/// 所有者はキーの出自 (`LoadOrder::origin_of`) ではなく、その
/// レコードの勝ちコピーを定義したプラグイン (`record_provenance`、
/// merge_part が記録) である。本体レコードを DLC が上書きした
/// 場合、内部参照は DLC 側ファイル空間で書かれており、出自で
/// 変換すると本体空間へ誤って倒れてしまう (S13-11 の merged
/// 実値テストで実測: 本体 NPC 0x000BFE4A の勝ちコピーは
/// BrokenSteel 定義で、faction / script の自己参照が本体空間へ
/// 化けていた)。provenance が無いキー (手組みコンテキスト等)
/// は出自へフォールバックする。メソッドではなく自由関数なのは、
/// マップの `iter_mut` 中に別フィールドとして借用するため。
fn record_owner(
    prov: &HashMap<FormId, usize>,
    order: &LoadOrder,
    key: FormId,
) -> Option<usize> {
    prov.get(&key).copied().or_else(|| order.origin_of(key))
}

/// ファイル空間の参照 FormID を全体空間へ変換する (失敗時は原値)。
fn gz_ref(order: &LoadOrder, owner: usize, id: FormId) -> FormId {
    order.globalize(owner, id).unwrap_or(id)
}

/// `Option` 版の [`gz_ref`]。
fn gz_ref_opt(order: &LoadOrder, owner: usize, id: &mut Option<FormId>) {
    if let Some(v) = id {
        *v = gz_ref(order, owner, *v);
    }
}

/// CTDA 1 件の参照群を全体空間へ変換する (S13-9 / S13-10)。
///
/// `reference` は FormID 型として常時変換する。`param1` / `param2`
/// は u32 スロットで意味が関数依存のため、ScriptFunction テーブル
/// の宣言型が FormID のスロットだけを変換する
/// ([`ctda_formid_params`]、S13-10)。整数スロット (AV インデックス
/// やステージ番号など) は原値のまま保持する。
fn globalize_ctda(order: &LoadOrder, owner: usize, cond: &mut TargetCondition) {
    cond.reference = gz_ref(order, owner, cond.reference);
    let (p1, p2) = ctda_formid_params(cond.function_index);
    if p1 {
        cond.param1 = gz_ref(order, owner, FormId(cond.param1)).0;
    }
    if p2 {
        cond.param2 = gz_ref(order, owner, FormId(cond.param2)).0;
    }
}

/// INFO レコード内部の FormID 参照群を全体空間へ変換する (S13-9)。
///
/// CTDA は [`globalize_ctda`] で reference と FormID 型 param
/// スロットを変換する (S13-10)。
fn globalize_info_refs(order: &LoadOrder, owner: usize, info: &mut InfoRecord) {
    gz_ref_opt(order, owner, &mut info.topic_id);
    gz_ref_opt(order, owner, &mut info.quest_id);
    gz_ref_opt(order, owner, &mut info.speaker_npc);
    gz_ref_opt(order, owner, &mut info.check_ref);
    for id in &mut info.choices {
        *id = gz_ref(order, owner, *id);
    }
    for id in &mut info.forced_choices {
        *id = gz_ref(order, owner, *id);
    }
    gz_ref_opt(order, owner, &mut info.added_topic);
    gz_ref_opt(order, owner, &mut info.speaker_idle);
    gz_ref_opt(order, owner, &mut info.listener_idle);
    gz_ref_opt(order, owner, &mut info.sound_override);
    // 応答ごとの話者アイドル (TRDT +16) も FormID 型 (S13-10 周辺
    // 監査で発見した S13-9 の取りこぼし)。
    for resp in &mut info.responses {
        gz_ref_opt(order, owner, &mut resp.data.idle_anim);
    }
    if let Some(rd) = &mut info.response_data {
        gz_ref_opt(order, owner, &mut rd.idle_anim);
    }
    for script in [&mut info.begin_script, &mut info.end_script] {
        if let Some(script) = script {
            // SCRV 要素は変数インデックスであり FormID では
            // ないため変換しない (F-24)。
            for (id, var) in script
                .ref_objects
                .iter_mut()
                .zip(script.ref_vars.iter())
            {
                if var.is_none() {
                    *id = gz_ref(order, owner, *id);
                }
            }
        }
    }
    for cond in &mut info.conditions {
        globalize_ctda(order, owner, cond);
    }
}

/// DIAL レコード内部の FormID 参照群と自 FormID を全体空間へ変換する
/// (S13-9)。
///
/// 自 FormID は topic_map の値側にしか無く、消費側 (master_topics の
/// キー構築や、全体化済み PACK セクション topic との照合) が全体
/// 空間で引くため、ここで揃える。
fn globalize_dial_refs(order: &LoadOrder, owner: usize, dial: &mut DialRecord) {
    dial.form_id = gz_ref(order, owner, dial.form_id);
    for id in &mut dial.quests {
        *id = gz_ref(order, owner, *id);
    }
    for id in &mut dial.info_ids {
        *id = gz_ref(order, owner, *id);
    }
    gz_ref_opt(order, owner, &mut dial.script_id);
}

/// TACT レコード内部の FormID 参照群を全体空間へ変換する (S13-11)。
///
/// TACT は tact_map と talking_activator_map の両方に別パースの
/// コピーが入るため、呼び出し側でマップごとに 1 回ずつ適用する
/// (同一コピーへの二重適用はしない)。
fn globalize_tact_refs(order: &LoadOrder, owner: usize, tact: &mut TactRecord) {
    gz_ref_opt(order, owner, &mut tact.script_id);
    gz_ref_opt(order, owner, &mut tact.script);
    gz_ref_opt(order, owner, &mut tact.voice_type);
    gz_ref_opt(order, owner, &mut tact.loop_sound);
    gz_ref_opt(order, owner, &mut tact.sound);
    for stage in &mut tact.destructible.stages {
        stage.explosion = gz_ref(order, owner, stage.explosion);
    }
}

/// 常駐配置レコードの内部参照 (ベースオブジェクト / 連動親 /
/// 所有者 / テレポート先ドア) を全体空間へ変換する。
/// 有効状態の種付けが参照するのはベースと連動親だが、索引に
/// 載せる以上は保持する参照すべてを揃える (TACT と同じ扱い)。
fn globalize_refr_refs(order: &LoadOrder, owner: usize, refr: &mut RefrRecord) {
    refr.base_object = gz_ref(order, owner, refr.base_object);
    if let Some(xesp) = &mut refr.enable_parent {
        xesp.parent = gz_ref(order, owner, xesp.parent);
    }
    gz_ref_opt(order, owner, &mut refr.owner);
    if let Some(teleport) = &mut refr.teleport {
        teleport.dest_door = gz_ref(order, owner, teleport.dest_door);
    }
    gz_ref_opt(order, owner, &mut refr.script);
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
        let glob_map = reader.read_glob_map().unwrap_or_default();
        let quest_map = reader.read_all_quests_map().unwrap_or_default();
        let edid_map = reader.read_all_edid_map().unwrap_or_default();
        let pack_map = reader.read_all_packages_map().unwrap_or_default();
        let idle_map = reader.read_all_idles_map().unwrap_or_default();
        let anio_by_idle = reader.read_all_anios_map().unwrap_or_default();
        let mesg_map = reader.read_all_messages_map().unwrap_or_default();
        let soun_map = reader.read_all_sounds_map().unwrap_or_default();
        let (topic_map, info_map) = reader.read_all_dialogues_map().unwrap_or_default();
        let talking_activator_map = reader.read_talking_activator_map().unwrap_or_default();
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
        let gmst_map = reader.read_gmst_map().unwrap_or_default();
        let (weapon_map, ammo_map) = reader.read_weapon_maps().unwrap_or_default();
        let (imgs_map, imad_map) = reader.read_image_space_maps().unwrap_or_default();
        let (
            race_map,
            actor_value_map,
            perk_map,
            faction_map,
            class_map,
            eyes_map,
            head_part_map,
            voice_type_map,
        ) = reader.read_character_maps().unwrap_or_default();
        let (
            spell_map,
            magic_effect_map,
            enchantment_map,
            effect_shader_map,
            alch_map,
            ingredient_map,
        ) = reader.read_effect_maps().unwrap_or_default();
        let (
            weather_map,
            climate_map,
            water_map,
            placeable_water_map,
            region_map,
            lighting_template_map,
            grass_map,
            tree_map,
        ) = reader.read_environment_maps().unwrap_or_default();
        // メディア系レコード (Phase 11b で追加): MUSC / NOTE / TACT / ASPC
        let (musc_map, note_map, tact_map, aspc_map) =
            reader.read_media_maps().unwrap_or_default();
        // コンテナとアイテム詳細 (S-GUI-22): CONT の CNTO と
        // MISC / BOOK / KEYM の重量・価値。
        let cont_map = reader.read_container_map().unwrap_or_default();
        let furn_map = reader.read_furniture_map().unwrap_or_default();
        let (misc_map, book_map, keym_map) =
            reader.read_item_detail_maps().unwrap_or_default();
        let form_list_map = reader.read_form_list_map().unwrap_or_default();
        // セル／ワールドスペース索引 (Step 19): CELL / WRLD 階層の
        // ヘッダー走査。失敗しても既存マップ群の構築は妨げない。
        let cell_scan = reader.scan_cell_index().unwrap_or_default();
        let cell_index = CellWorldIndex::from_local_scan(&cell_scan);
        // 常駐配置索引: ヘッダーフラグ 0x400 の配置だけを本体まで
        // 読む。失敗しても既存マップ群の構築は妨げない。
        let persistent_refr_map: HashMap<FormId, RefrRecord> = reader
            .scan_persistent_refrs()
            .unwrap_or_default()
            .into_iter()
            .map(|refr| (refr.form_id, refr))
            .collect();


        let mut ctx = Self {
            model_map,
            npc_map,
            armor_map,
            outfit_map,
            hair_map,
            lvli_map,
            light_map,
            script_map,
            glob_map,
            quest_map,
            quest_edid_map: HashMap::new(),
            edid_map,
            pack_map,
            idle_map,
            anio_by_idle,
            mesg_map,
            mesg_edid_map: HashMap::new(),
            soun_map,
            soun_edid_map: HashMap::new(),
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
            gmst_map,
            weapon_map,
            ammo_map,
            race_map,
            actor_value_map,
            perk_map,
            faction_map,
            class_map,
            eyes_map,
            head_part_map,
            voice_type_map,
            talking_activator_map,
            spell_map,
            magic_effect_map,
            enchantment_map,
            effect_shader_map,
            alch_map,
            ingredient_map,
            weather_map,
            climate_map,
            water_map,
            placeable_water_map,
            region_map,
            lighting_template_map,
            grass_map,
            tree_map,

            imgs_map,
            imad_map,
            imad_edid_map: HashMap::new(),
            musc_map,
            musc_edid_map: HashMap::new(),
            note_map,
            tact_map,
            aspc_map,
            cont_map,
            furn_map,
            misc_map,
            book_map,
            keym_map,
            form_list_map,
            record_provenance: HashMap::new(),
            cell_index,
            cell_scan,
            persistent_refr_map,
        };
        ctx.rebuild_indexes();
        Ok(ctx)
    }

    /// EDID 引きの各索引を現在のマップ内容から再構築する。
    fn rebuild_indexes(&mut self) {
        self.quest_edid_map.clear();
        for (form_id, q) in &self.quest_map {
            if !q.editor_id.is_empty() {
                self.quest_edid_map
                    .insert(q.editor_id.to_ascii_uppercase(), *form_id);
            }
        }
        self.mesg_edid_map.clear();
        for (form_id, m) in &self.mesg_map {
            if !m.editor_id.is_empty() {
                self.mesg_edid_map
                    .insert(m.editor_id.to_ascii_uppercase(), *form_id);
            }
        }
        self.imad_edid_map.clear();
        for (form_id, m) in &self.imad_map {
            if !m.edid.is_empty() {
                self.imad_edid_map
                    .insert(m.edid.to_ascii_uppercase(), *form_id);
            }
        }
        self.musc_edid_map.clear();
        for (form_id, m) in &self.musc_map {
            if !m.edid.is_empty() {
                self.musc_edid_map
                    .insert(m.edid.to_ascii_uppercase(), *form_id);
            }
        }
        self.soun_edid_map.clear();
        for (form_id, s) in &self.soun_map {
            if !s.edid.is_empty() {
                self.soun_edid_map
                    .insert(s.edid.to_ascii_uppercase(), *form_id);
            }
        }
    }

    /// ロードオーダー全体を読み込み、全体空間 FormID でマージした
    /// マスターコンテキストを構築する。
    ///
    /// 各プラグインを順に読み、その FormID キーを [`LoadOrder::globalize`]
    /// で全体空間へ変換しながら取り込む。後続プラグインの同 FormID
    /// レコードが先行分を上書きする (本体の override 意味論)。
    ///
    /// 注意: レコード内部に格納された参照 FormID のうち、FormID 型と
    /// 静的に定まるものは [`Self::globalize_package_refs`] /
    /// [`Self::globalize_record_refs`] (および topic_map の merge_part
    /// 内変換) で全体空間へ揃える。CTDA の param1 / param2 は
    /// ScriptFunction テーブルの宣言型が FormID のスロットだけを
    /// 同じパスで変換し (S13-10)、整数スロットは原値のまま保持
    /// する。それ以外の意味が文脈依存のスロットは元のプラグインの
    /// ローカル空間のまま保持されるため、参照解決は参照元
    /// プラグインを引数に [`LoadOrder::globalize`] を通すこと。
    pub fn load_from_load_order(order: &LoadOrder) -> io::Result<Self> {
        // 各プラグインのパースは自ファイルだけを入力とし互いに独立な
        // ため、プラグイン単位で並行化する (Step 15)。マージは従来
        // どおりロードオーダー順に逐次適用するため、後勝ちの上書き
        // 意味論と INFO 列の連結順は単独実行時と一致する。パース中の
        // パニックは従来 (呼び出し側へ伝播) と同じく再送出する。
        let parts: Vec<io::Result<Self>> = std::thread::scope(|scope| {
            let handles: Vec<_> = order
                .plugins()
                .iter()
                .map(|plugin| {
                    scope.spawn(move || {
                        let mut reader = EsmReader::open(&plugin.path)?;
                        Self::load_from_reader(&mut reader)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| match h.join() {
                    Ok(result) => result,
                    Err(payload) => std::panic::resume_unwind(payload),
                })
                .collect()
        });
        let mut ctx = Self::new();
        for (idx, part) in parts.into_iter().enumerate() {
            ctx.merge_part(part?, order, idx);
        }
        ctx.globalize_package_refs(order);
        ctx.globalize_record_refs(order);
        ctx.rebuild_indexes();
        Ok(ctx)
    }

    /// パッケージグラフの参照を全体空間へ変換する (Phase 8)。
    ///
    /// マップのキーは全体空間だが、レコード内部の参照 FormID は保持
    /// プラグインのローカル空間のまま残る (load_from_load_order の注意)。
    /// パッケージ選択は NPC の PKID リストと PACK のロケーション /
    /// ターゲット参照を pack_map のキーと同じ空間で引くため、ここで
    /// パッケージグラフに属するフィールドだけを全体空間へ揃える。
    /// 実測根拠: 変換なしでは NPC->PACK リンク 9,746 件中 1,125 件
    /// (DLC の NPC) が pack_map で引けなかった (diff-harness pack-eval)。
    /// CTDA は reference と、ScriptFunction テーブルの宣言型が
    /// FormID の param スロットだけを変換する (S13-10)。
    fn globalize_package_refs(&mut self, order: &LoadOrder) {
        fn gz(order: &LoadOrder, owner: usize, id: FormId) -> FormId {
            order.globalize(owner, id).unwrap_or(id)
        }
        fn gz_opt(order: &LoadOrder, owner: usize, id: &mut Option<FormId>) {
            if let Some(v) = id {
                *v = gz(order, owner, *v);
            }
        }
        for (key, pack) in self.pack_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            if let Some(l) = &mut pack.location {
                gz_opt(order, owner, &mut l.form_id);
            }
            for l in &mut pack.locations2 {
                gz_opt(order, owner, &mut l.form_id);
            }
            if let Some(t) = &mut pack.target {
                gz_opt(order, owner, &mut t.form_id);
            }
            if let Some(t) = &mut pack.target2 {
                gz_opt(order, owner, &mut t.form_id);
            }
            gz_opt(order, owner, &mut pack.combat_style_form_id);
            gz_opt(order, owner, &mut pack.quest_form_id);
            gz_opt(order, owner, &mut pack.topic_id);
            if let Some(ic) = &mut pack.idle_collection {
                for id in &mut ic.animation_form_ids {
                    *id = gz(order, owner, *id);
                }
            }
            if let Some(sections) = &mut pack.sections {
                for s in [&mut sections.begin, &mut sections.end, &mut sections.change] {
                    gz_opt(order, owner, &mut s.topic);
                    gz_opt(order, owner, &mut s.idle_marker);
                    if let Some(script) = &mut s.script {
                        // SCRV 要素は変換しない (F-24)。
                        for (id, var) in script
                            .ref_objects
                            .iter_mut()
                            .zip(script.ref_vars.iter())
                        {
                            if var.is_none() {
                                *id = gz(order, owner, *id);
                            }
                        }
                    }
                }
            }
            for cond in &mut pack.conditions {
                globalize_ctda(order, owner, cond);
            }
        }
        for (key, npc) in self.npc_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for id in &mut npc.ai_packages {
                *id = gz(order, owner, *id);
            }
        }
    }

    /// レコード内部参照 (FormID 型フィールド) を全体空間へ変換する
    /// (S13-9)。
    ///
    /// マップのキーは全体空間だが、レコード内部の参照は保持プラグイン
    /// のファイル空間のまま残っていた。消費側は全体空間のキーで引く
    /// ため、DLC レコードの内部参照は軒並み解決できなかった (実害:
    /// DLC01Quest01SCRIPT の ShowMessage が MESG 0x020009A8 を引けず、
    /// 不可視のモーダルが MenuMode ゲートを保持し続けて CG00 の会話
    /// ポーリングが starvation した。STEP13-CONV-HANDOFF-REPORT 参照)。
    /// ここでは型として FormID と静的に定まるフィールドだけを一括
    /// 変換する。対象は実データで解決率の改善を実測したクラス:
    /// SCPT の ref_objects、QUST の script_form_id、INFO のリンク
    /// フィールド群と埋め込みスクリプト (DialogueScript) の
    /// ref_objects、CTDA の reference フィールド。
    ///
    /// CTDA の param1 / param2 は関数ごとに FormID とは限らない (AV
    /// インデックス等の整数も入る) ため、ScriptFunction テーブルの
    /// 宣言型が FormID のスロットだけを [`globalize_ctda`] で変換
    /// する (S13-10)。対象ホルダーは INFO (本関数と merge_part)、
    /// PACK (globalize_package_refs)、IDLE と効果リスト (SPEL /
    /// ENCH / ALCH / INGR) の CTDA で、reference は全ホルダーで
    /// 変換する。
    ///
    /// topic_map は EDID キーで、所有プラグインがマージ後のキーから
    /// 復元できないため、DIAL / INFO の変換は merge_part 側
    /// (プラグイン位置が判明している場所) で行う。
    ///
    /// S13-11 で、レコード構造体上で静的に FormID と定まる残りの
    /// フィールドも全て変換対象に加えた: NPC / CREA の素データ参照群、
    /// LVLI / LVLC / OTFT のエントリ、IDLE の親・兄弟リンク、
    /// BaseObjectInfo.script、FACT / NOTE / RACE / MGEF / WEAP /
    /// ALCH の参照群、効果リストの `effect_id` (EFID)、および
    /// NAVM / PROJ / EXPL / IPCT / IPDS / BPTD / HDPT / TACT /
    /// ASPC / REGN / WTHR / CLMT / WATR / PWAT / RGDL の参照群。
    /// 実測 (DLC 5 プラグイン分、全 6 マスターのマップユニオン解決):
    /// 公表済みクラス別の解決数が変換後の値へ移動することは
    /// `tests/step13_s1311_realdata.rs` が固定する。
    ///
    /// 対象外 (S13-13): COED の `global_or_rank` は所有者が FACT の
    /// ときはランク値、GLOB のときだけ FormID という文脈依存スロット
    /// のため変換しない。PERK の CTDA / SCRO も生バイト保持のため
    /// 対象外。MGEF の `data.raw` はパース時の生コピーで読み手が
    /// 存在しないため、パース済みフィールドのみ変換する。
    /// NPC の `ai_packages` は [`Self::globalize_package_refs`] で
    /// 変換済みのため、ここでは二重変換しない。
    fn globalize_record_refs(&mut self, order: &LoadOrder) {
        for (key, script) in self.script_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            // SCRV 要素は変数インデックスであり変換しない (F-24)。
            for (id, var) in script
                .ref_objects
                .iter_mut()
                .zip(script.ref_vars.iter())
            {
                if var.is_none() {
                    *id = gz_ref(order, owner, *id);
                }
            }
        }
        for (key, quest) in self.quest_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut quest.script_form_id);
        }
        for (key, info) in self.info_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            globalize_info_refs(order, owner, info);
        }
        // IDLE と効果リストの CTDA (S13-10)。これらは reference の
        // 一括変換 (S13-9) の対象外だったため、reference と FormID 型
        // param スロットをここでまとめて変換する。
        for (key, idle) in self.idle_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for cond in &mut idle.conditions {
                globalize_ctda(order, owner, cond);
            }
        }
        for (key, spell) in self.spell_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for effect in &mut spell.effects {
                // 効果自体の MGEF 参照 (EFID) も静的 FormID (S13-11)。
                effect.effect_id = gz_ref(order, owner, effect.effect_id);
                for cond in &mut effect.conditions {
                    globalize_ctda(order, owner, cond);
                }
            }
        }
        for (key, ench) in self.enchantment_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for effect in &mut ench.effects {
                effect.effect_id = gz_ref(order, owner, effect.effect_id);
                for cond in &mut effect.conditions {
                    globalize_ctda(order, owner, cond);
                }
            }
        }
        for (key, alch) in self.alch_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for effect in &mut alch.effects {
                effect.effect_id = gz_ref(order, owner, effect.effect_id);
                for cond in &mut effect.conditions {
                    globalize_ctda(order, owner, cond);
                }
            }
        }
        for (key, ingr) in self.ingredient_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for effect in &mut ingr.effects {
                effect.effect_id = gz_ref(order, owner, effect.effect_id);
                for cond in &mut effect.conditions {
                    globalize_ctda(order, owner, cond);
                }
            }
        }
        // S13-11: 静的に FormID と定まる残りのレコード内部参照。
        // ai_packages (NPC) は globalize_package_refs で変換済み、
        // ownership.global_or_rank は文脈依存 (S13-13) のため除く。
        for (key, model) in self.model_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut model.script);
        }
        for (key, npc) in self.npc_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            npc.race = gz_ref(order, owner, npc.race);
            gz_ref_opt(order, owner, &mut npc.class);
            for f in &mut npc.factions {
                f.faction = gz_ref(order, owner, f.faction);
            }
            gz_ref_opt(order, owner, &mut npc.default_armor);
            gz_ref_opt(order, owner, &mut npc.default_outfit);
            gz_ref_opt(order, owner, &mut npc.hair);
            gz_ref_opt(order, owner, &mut npc.eyes);
            for id in &mut npc.head_parts {
                *id = gz_ref(order, owner, *id);
            }
            gz_ref_opt(order, owner, &mut npc.death_item);
            gz_ref_opt(order, owner, &mut npc.template);
            gz_ref_opt(order, owner, &mut npc.combat_style);
            if let Some(ownership) = &mut npc.ownership {
                ownership.owner = gz_ref(order, owner, ownership.owner);
            }
            for id in &mut npc.spells {
                *id = gz_ref(order, owner, *id);
            }
            for item in &mut npc.inventory {
                item.item = gz_ref(order, owner, item.item);
            }
            gz_ref_opt(order, owner, &mut npc.script);
            gz_ref_opt(order, owner, &mut npc.voice_type);
        }
        for (key, crea) in self.creature_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for f in &mut crea.factions {
                f.faction = gz_ref(order, owner, f.faction);
            }
            gz_ref_opt(order, owner, &mut crea.death_item);
            gz_ref_opt(order, owner, &mut crea.voice_type);
            gz_ref_opt(order, owner, &mut crea.template);
            gz_ref_opt(order, owner, &mut crea.leveled_faction_list);
            gz_ref_opt(order, owner, &mut crea.script);
            for id in &mut crea.packages {
                *id = gz_ref(order, owner, *id);
            }
            for item in &mut crea.items {
                item.item = gz_ref(order, owner, item.item);
            }
            if let Some(ownership) = &mut crea.ownership {
                ownership.owner = gz_ref(order, owner, ownership.owner);
            }
            for id in &mut crea.spells {
                *id = gz_ref(order, owner, *id);
            }
            gz_ref_opt(order, owner, &mut crea.sound_inherit_from);
            for s in &mut crea.sounds {
                s.sound = gz_ref(order, owner, s.sound);
            }
            gz_ref_opt(order, owner, &mut crea.combat_style);
            gz_ref_opt(order, owner, &mut crea.impact_dataset);
            gz_ref_opt(order, owner, &mut crea.body_part_data);
            gz_ref_opt(order, owner, &mut crea.enchantment);
            if let Some(d) = &mut crea.destructible {
                for stage in &mut d.stages {
                    stage.explosion = gz_ref(order, owner, stage.explosion);
                }
            }
        }
        for (key, lvli) in self.lvli_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for e in &mut lvli.entries {
                e.item = gz_ref(order, owner, e.item);
            }
        }
        // CONT の CNTO アイテムと SCRI / SNAM / QNAM は FormID 型
        // (S-GUI-22 で cont_map を新設した際の周辺監査)。
        for (key, cont) in self.cont_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for (item, _) in &mut cont.items {
                *item = gz_ref(order, owner, *item);
            }
            gz_ref_opt(order, owner, &mut cont.script);
            gz_ref_opt(order, owner, &mut cont.open_sound);
            gz_ref_opt(order, owner, &mut cont.close_sound);
        }
        for (key, book) in self.book_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut book.script_id);
        }
        for (key, keym) in self.keym_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut keym.script_id);
        }
        for (key, entries) in self.form_list_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for id in entries.iter_mut() {
                *id = gz_ref(order, owner, *id);
            }
        }
        for (key, lvlc) in self.leveled_creature_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for e in &mut lvlc.entries {
                e.item = gz_ref(order, owner, e.item);
            }
        }
        for (key, otft) in self.outfit_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for id in &mut otft.inventory {
                *id = gz_ref(order, owner, *id);
            }
        }
        for (key, idle) in self.idle_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut idle.parent_form_id);
            gz_ref_opt(order, owner, &mut idle.previous_sibling_form_id);
        }
        for (key, fact) in self.faction_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for rel in &mut fact.relations {
                rel.target = gz_ref(order, owner, rel.target);
            }
        }
        for (key, note) in self.note_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut note.quest);
            gz_ref_opt(order, owner, &mut note.speaker);
            if let Some(crate::records::note::NoteContent::Topic(topic)) = &mut note.content {
                *topic = gz_ref(order, owner, *topic);
            }
        }
        for (key, race) in self.race_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut race.older_race);
            gz_ref_opt(order, owner, &mut race.younger_race);
            if let Some(types) = &mut race.voice_types {
                for id in types.iter_mut() {
                    *id = gz_ref(order, owner, *id);
                }
            }
            if let Some(hairs) = &mut race.default_hair {
                for id in hairs.iter_mut() {
                    *id = gz_ref(order, owner, *id);
                }
            }
            for id in &mut race.hairs {
                *id = gz_ref(order, owner, *id);
            }
            for id in &mut race.eyes {
                *id = gz_ref(order, owner, *id);
            }
        }
        for (key, mgef) in self.magic_effect_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            // data.raw はパース時の生コピー (読み手なし) のため、
            // パース済みフィールドのみ変換する。
            if let Some(d) = &mut mgef.data {
                d.associated_item = gz_ref(order, owner, d.associated_item);
                d.light = gz_ref(order, owner, d.light);
                d.effect_shader = gz_ref(order, owner, d.effect_shader);
                d.object_shader = gz_ref(order, owner, d.object_shader);
                d.impact_data = gz_ref(order, owner, d.impact_data);
                d.casting_sound = gz_ref(order, owner, d.casting_sound);
                d.bolt_sound = gz_ref(order, owner, d.bolt_sound);
                d.hit_sound = gz_ref(order, owner, d.hit_sound);
                d.area_sound = gz_ref(order, owner, d.area_sound);
            }
            for id in &mut mgef.counter_effect_ids {
                *id = gz_ref(order, owner, *id);
            }
        }
        for (key, weap) in self.weapon_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut weap.script_id);
            gz_ref_opt(order, owner, &mut weap.pickup_sound);
            gz_ref_opt(order, owner, &mut weap.drop_sound);
            gz_ref_opt(order, owner, &mut weap.ammo_id);
            gz_ref_opt(order, owner, &mut weap.projectile_override);
            if let Some(d) = &mut weap.dnam {
                d.projectile = gz_ref(order, owner, d.projectile);
            }
            if let Some(c) = &mut weap.crdt {
                c.effect = gz_ref(order, owner, c.effect);
            }
        }
        for (key, alch) in self.alch_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut alch.script_id);
            gz_ref_opt(order, owner, &mut alch.pickup_sound);
            gz_ref_opt(order, owner, &mut alch.drop_sound);
            gz_ref_opt(order, owner, &mut alch.addiction_spel);
            gz_ref_opt(order, owner, &mut alch.consume_sound);
        }
        for (key, navm) in self.navm_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut navm.cell_form_id);
            for door in &mut navm.doors {
                door.door_ref = gz_ref(order, owner, door.door_ref);
            }
            for conn in &mut navm.external_connections {
                conn.target_navmesh = gz_ref(order, owner, conn.target_navmesh);
            }
        }
        for (key, proj) in self.projectile_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            if let Some(d) = &mut proj.data {
                d.light = gz_ref(order, owner, d.light);
                d.muzzle_flash_light = gz_ref(order, owner, d.muzzle_flash_light);
                d.explosion = gz_ref(order, owner, d.explosion);
                d.sound = gz_ref(order, owner, d.sound);
            }
            if let Some(d) = &mut proj.destructible {
                for stage in &mut d.stages {
                    stage.explosion = gz_ref(order, owner, stage.explosion);
                }
            }
        }
        for (key, expl) in self.explosion_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut expl.image_space_modifier);
            gz_ref_opt(order, owner, &mut expl.placed_object);
            gz_ref_opt(order, owner, &mut expl.enchantment);
            if let Some(d) = &mut expl.data {
                d.light = gz_ref(order, owner, d.light);
                d.sound1 = gz_ref(order, owner, d.sound1);
                d.impact_dataset = gz_ref(order, owner, d.impact_dataset);
                d.sound2 = gz_ref(order, owner, d.sound2);
            }
        }
        for (key, ipct) in self.impact_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut ipct.sound);
            gz_ref_opt(order, owner, &mut ipct.decal_texture);
        }
        for (key, ipds) in self.impact_dataset_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for id in &mut ipds.impact_sounds {
                *id = gz_ref(order, owner, *id);
            }
        }
        for (key, bptd) in self.body_part_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for part in &mut bptd.parts {
                if let Some(d) = &mut part.data {
                    d.debris = gz_ref(order, owner, d.debris);
                    d.explosion = gz_ref(order, owner, d.explosion);
                }
            }
            gz_ref_opt(order, owner, &mut bptd.ragdoll);
        }
        for (key, hdpt) in self.head_part_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for id in &mut hdpt.extra_parts {
                *id = gz_ref(order, owner, *id);
            }
        }
        // TACT は tact_map と talking_activator_map の両方に別コピーが
        // 入るため、マップごとに 1 回ずつ変換する。
        for (key, tact) in self.tact_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            globalize_tact_refs(order, owner, tact);
        }
        for (key, tact) in self.talking_activator_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            globalize_tact_refs(order, owner, tact);
        }
        for (key, aspc) in self.aspc_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut aspc.ambient_sound);
        }
        for (key, regn) in self.region_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut regn.worldspace);
            for entry in &mut regn.data_entries {
                for obj in &mut entry.objects {
                    obj.object = gz_ref(order, owner, obj.object);
                }
                for w in &mut entry.weathers {
                    w.weather = gz_ref(order, owner, w.weather);
                    w.global = gz_ref(order, owner, w.global);
                }
                for g in &mut entry.grasses {
                    g.grass = gz_ref(order, owner, g.grass);
                }
                for s in &mut entry.sounds {
                    s.sound = gz_ref(order, owner, s.sound);
                }
                gz_ref_opt(order, owner, &mut entry.music);
            }
        }
        for (key, wth) in self.weather_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for slot in &mut wth.image_spaces {
                gz_ref_opt(order, owner, slot);
            }
            for s in &mut wth.sounds {
                s.sound = gz_ref(order, owner, s.sound);
            }
        }
        for (key, clmt) in self.climate_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            for w in &mut clmt.weather_list {
                w.weather = gz_ref(order, owner, w.weather);
                w.global = gz_ref(order, owner, w.global);
            }
        }
        for (key, watr) in self.water_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut watr.sound);
            gz_ref_opt(order, owner, &mut watr.actor_effect);
            for id in &mut watr.related {
                *id = gz_ref(order, owner, *id);
            }
        }
        for (key, pwat) in self.placeable_water_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            pwat.water = gz_ref(order, owner, pwat.water);
        }
        for (key, rgdl) in self.ragdoll_map.iter_mut() {
            let Some(owner) = record_owner(&self.record_provenance, order, *key) else {
                continue;
            };
            gz_ref_opt(order, owner, &mut rgdl.xnam);
            gz_ref_opt(order, owner, &mut rgdl.body_part_data);
        }
    }

    /// 1 プラグイン分のコンテキストを、キーを全体空間へ変換しながら
    /// 自分へマージする (後勝ち)。
    fn merge_part(&mut self, part: Self, order: &LoadOrder, plugin: usize) {
        fn merge_map<T>(
            dst: &mut HashMap<FormId, T>,
            src: HashMap<FormId, T>,
            order: &LoadOrder,
            plugin: usize,
            prov: &mut HashMap<FormId, usize>,
        ) {
            for (local, value) in src {
                if let Some(global) = order.globalize(plugin, local) {
                    dst.insert(global, value);
                    // 勝ちコピーの定義プラグインを記録する。内部参照の
                    // 全体化はキーの出自ではなくこちらを所有者とする。
                    prov.insert(global, plugin);
                }
            }
        }
        merge_map(&mut self.model_map, part.model_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.npc_map, part.npc_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.armor_map, part.armor_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.outfit_map, part.outfit_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.hair_map, part.hair_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.lvli_map, part.lvli_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.light_map, part.light_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.script_map, part.script_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.glob_map, part.glob_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.quest_map, part.quest_map, order, plugin, &mut self.record_provenance);
        // 全レコード EDID 索引は FormID が値側にあるため、全体化して
        // 後勝ちでマージする (プラグイン順 = ロードオーダー順)。
        for (edid, local) in part.edid_map {
            if let Some(global) = order.globalize(plugin, local) {
                self.edid_map.insert(edid, global);
            }
        }
        merge_map(&mut self.pack_map, part.pack_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.idle_map, part.idle_map, order, plugin, &mut self.record_provenance);
        for (k, vs) in part.anio_by_idle {
            if let Some(global) = order.globalize(plugin, k) {
                let entry = self.anio_by_idle.entry(global).or_default();
                for v in vs {
                    if !entry.iter().any(|p| p.eq_ignore_ascii_case(&v)) {
                        entry.push(v);
                    }
                }
            }
        }
        merge_map(&mut self.mesg_map, part.mesg_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.soun_map, part.soun_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.info_map, part.info_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.navm_map, part.navm_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.creature_map, part.creature_map, order, plugin, &mut self.record_provenance);
        merge_map(
            &mut self.leveled_creature_map,
            part.leveled_creature_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(&mut self.ragdoll_map, part.ragdoll_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.projectile_map, part.projectile_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.explosion_map, part.explosion_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.impact_map, part.impact_map, order, plugin, &mut self.record_provenance);
        merge_map(
            &mut self.impact_dataset_map,
            part.impact_dataset_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(
            &mut self.combat_style_map,
            part.combat_style_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(&mut self.body_part_map, part.body_part_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.weapon_map, part.weapon_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.ammo_map, part.ammo_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.race_map, part.race_map, order, plugin, &mut self.record_provenance);
        merge_map(
            &mut self.actor_value_map,
            part.actor_value_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(&mut self.perk_map, part.perk_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.faction_map, part.faction_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.class_map, part.class_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.eyes_map, part.eyes_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.head_part_map, part.head_part_map, order, plugin, &mut self.record_provenance);
        merge_map(
            &mut self.voice_type_map,
            part.voice_type_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(
            &mut self.talking_activator_map,
            part.talking_activator_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(&mut self.spell_map, part.spell_map, order, plugin, &mut self.record_provenance);
        merge_map(
            &mut self.magic_effect_map,
            part.magic_effect_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(
            &mut self.enchantment_map,
            part.enchantment_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(
            &mut self.effect_shader_map,
            part.effect_shader_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(&mut self.alch_map, part.alch_map, order, plugin, &mut self.record_provenance);
        merge_map(
            &mut self.ingredient_map,
            part.ingredient_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(&mut self.weather_map, part.weather_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.climate_map, part.climate_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.water_map, part.water_map, order, plugin, &mut self.record_provenance);
        merge_map(
            &mut self.placeable_water_map,
            part.placeable_water_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(&mut self.region_map, part.region_map, order, plugin, &mut self.record_provenance);
        merge_map(
            &mut self.lighting_template_map,
            part.lighting_template_map,
            order,
            plugin,
            &mut self.record_provenance,
        );
        merge_map(&mut self.grass_map, part.grass_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.tree_map, part.tree_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.imgs_map, part.imgs_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.imad_map, part.imad_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.musc_map, part.musc_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.note_map, part.note_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.tact_map, part.tact_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.aspc_map, part.aspc_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.cont_map, part.cont_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.furn_map, part.furn_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.misc_map, part.misc_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.book_map, part.book_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.keym_map, part.keym_map, order, plugin, &mut self.record_provenance);
        merge_map(&mut self.form_list_map, part.form_list_map, order, plugin, &mut self.record_provenance);
        // GMST は EDID キー: 後続プラグインが先行を上書きする
        for (edid, value) in part.gmst_map {
            self.gmst_map.insert(edid, value);

        }
        // セル／ワールドスペース索引 (Step 19): 走査結果を全体空間へ
        // 変換しながら取り込む (後勝ち、グリッド枠も勝ちコピーで更新)。
        self.cell_index.absorb_local(&part.cell_scan, order, plugin);
        // 常駐配置索引: 内部参照を所有プラグイン空間で全体化して
        // からキー全体化マージする (後勝ち)。
        let mut part_persistent = part.persistent_refr_map;
        for refr in part_persistent.values_mut() {
            globalize_refr_refs(order, plugin, refr);
        }
        merge_map(
            &mut self.persistent_refr_map,
            part_persistent,
            order,
            plugin,
            &mut self.record_provenance,
        );
        // トピックは EDID キー: DIAL は後勝ち、INFO 列は読み込み順に連結する
        // (本体でも INFO の提示順はファイル順であるため)。
        // topic_map は所有プラグインがキーから復元できないため、DIAL /
        // INFO の内部参照はプラグイン位置が分かるここで全体化する
        // (S13-9、globalize_record_refs と対をなす)。
        for (edid, (mut dial, mut infos)) in part.topic_map {
            globalize_dial_refs(order, plugin, &mut dial);
            for info in &mut infos {
                globalize_info_refs(order, plugin, info);
            }
            match self.topic_map.entry(edid) {
                std::collections::hash_map::Entry::Occupied(mut e) => {
                    let cur = e.get_mut();
                    cur.0 = dial;
                    cur.1.extend(infos);
                }
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert((dial, infos));
                }
            }
        }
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
            + self.race_map.len()
            + self.actor_value_map.len()
            + self.perk_map.len()
            + self.faction_map.len()
            + self.class_map.len()
            + self.eyes_map.len()
            + self.head_part_map.len()
            + self.voice_type_map.len()
            + self.talking_activator_map.len()
    }

    /// ACRE のベース FormID をこのコンテキストのインデックスで解決する。
    /// `load_from_load_order` 構築時はマージ済みインデックスに対する解決になる。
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::load_order::PluginInfo;
    use std::path::PathBuf;

    /// サブレコード 1 個分 (sig + u16 size + data) を組み立てる。
    fn subrecord(sig: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(sig);
        v.extend_from_slice(&(data.len() as u16).to_le_bytes());
        v.extend_from_slice(data);
        v
    }

    /// TES4 ヘッダーのバイト列を組み立てる。
    fn tes4(masters: &[&str]) -> Vec<u8> {
        let mut body = Vec::new();
        let mut hedr = Vec::new();
        hedr.extend_from_slice(&0.94f32.to_le_bytes());
        hedr.extend_from_slice(&0i32.to_le_bytes());
        hedr.extend_from_slice(&0x800u32.to_le_bytes());
        body.extend_from_slice(&subrecord(b"HEDR", &hedr));
        for m in masters {
            let mut name = m.as_bytes().to_vec();
            name.push(0);
            body.extend_from_slice(&subrecord(b"MAST", &name));
        }
        let mut v = Vec::new();
        v.extend_from_slice(b"TES4");
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(&1u32.to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&15u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&body);
        v
    }

    /// LIGH レコード 1 件 (EDID + DATA 32 バイト、半径で版を区別) 。
    fn ligh(form_id: u32, edid: &str, radius: u32) -> Vec<u8> {
        let mut body = Vec::new();
        let mut name = edid.as_bytes().to_vec();
        name.push(0);
        body.extend_from_slice(&subrecord(b"EDID", &name));
        let mut data = Vec::with_capacity(32);
        data.extend_from_slice(&(-1i32).to_le_bytes());
        data.extend_from_slice(&radius.to_le_bytes());
        data.extend_from_slice(&[255, 255, 255, 255]);
        data.extend_from_slice(&0i32.to_le_bytes());
        data.extend_from_slice(&1.0f32.to_le_bytes());
        data.extend_from_slice(&90.0f32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0.0f32.to_le_bytes());
        body.extend_from_slice(&subrecord(b"DATA", &data));

        let mut v = Vec::new();
        v.extend_from_slice(b"LIGH");
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&form_id.to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&15u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&body);
        v
    }

    /// トップグループ 1 個分でレコード列を包む。
    fn top_group(sig: &[u8; 4], records: &[Vec<u8>]) -> Vec<u8> {
        let body: usize = records.iter().map(|r| r.len()).sum();
        let mut v = Vec::new();
        v.extend_from_slice(b"GRUP");
        v.extend_from_slice(&((24 + body) as u32).to_le_bytes());
        v.extend_from_slice(sig);
        v.extend_from_slice(&0i32.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        for r in records {
            v.extend_from_slice(r);
        }
        v
    }

    fn write_temp(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join("fo3_master_merge_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn info(name: &str, path: &Path, masters: &[&str]) -> PluginInfo {
        PluginInfo {
            file_name: name.to_string(),
            path: path.to_path_buf(),
            masters: masters.iter().map(|s| s.to_string()).collect(),
            is_master: true,
        }
    }

    #[test]
    fn test_load_order_merge_override_and_global_keys() {
        // ベース: LIGH 0x100 (半径 10)。DLC: 0x100 の上書き (半径 99) と
        // 自ファイルの 0x01000200 (半径 55)。
        let mut base = tes4(&[]);
        base.extend_from_slice(&top_group(b"LIGH", &[ligh(0x0000_0100, "Lamp", 10)]));
        let base_path = write_temp("Base.esm", &base);

        let mut dlc = tes4(&["Base.esm"]);
        dlc.extend_from_slice(&top_group(
            b"LIGH",
            &[
                ligh(0x0000_0100, "Lamp", 99),
                ligh(0x0100_0200, "DlcLamp", 55),
            ],
        ));
        let dlc_path = write_temp("Dlc.esm", &dlc);

        let order = LoadOrder::new(vec![
            info("Base.esm", &base_path, &[]),
            info("Dlc.esm", &dlc_path, &["Base.esm"]),
        ])
        .unwrap();
        let ctx = EsmMasterContext::load_from_load_order(&order).unwrap();

        assert_eq!(ctx.light_map.len(), 2);
        // 上書きは DLC 側 (半径 99) が勝つ。
        assert_eq!(ctx.light_map[&FormId(0x0000_0100)].radius, 99);
        // DLC 自身のレコードは全体キー 0x01000200 で引ける。
        assert_eq!(ctx.light_map[&FormId(0x0100_0200)].radius, 55);
    }

    /// SCPT レコード 1 件 (EDID + SCHR + SCRO 列) 。
    fn scpt(form_id: u32, edid: &str, refs: &[u32]) -> Vec<u8> {
        let mut body = Vec::new();
        let mut name = edid.as_bytes().to_vec();
        name.push(0);
        body.extend_from_slice(&subrecord(b"EDID", &name));
        let mut schr = Vec::with_capacity(20);
        schr.extend_from_slice(&0u32.to_le_bytes());
        schr.extend_from_slice(&(refs.len() as u32).to_le_bytes());
        schr.extend_from_slice(&0u32.to_le_bytes());
        schr.extend_from_slice(&0u32.to_le_bytes());
        schr.extend_from_slice(&0u16.to_le_bytes());
        schr.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(&subrecord(b"SCHR", &schr));
        for r in refs {
            body.extend_from_slice(&subrecord(b"SCRO", &r.to_le_bytes()));
        }

        let mut v = Vec::new();
        v.extend_from_slice(b"SCPT");
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&form_id.to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&15u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&body);
        v
    }

    #[test]
    fn test_load_order_globalizes_script_ref_objects() {
        // S13-9: 3 プラグイン構成で、末尾プラグイン (位置 2) の SCPT
        // ref_objects が全体空間へ変換されること。ファイル空間では
        // 自ファイル参照は最上位バイト 1 (MAST 件数 = 自分) で書かれる
        // ため、変換が無いと MESG 等を全体キーで引けない。
        // write_temp は固定名の共有ディレクトリを使うため、他テストと
        // 競合しない専用ファイル名にする。
        let base_path = write_temp("S139Base.esm", &tes4(&[]));
        let mid_path = write_temp("S139Mid.esm", &tes4(&["S139Base.esm"]));
        let mut dlc = tes4(&["S139Base.esm"]);
        dlc.extend_from_slice(&top_group(
            b"SCPT",
            &[scpt(0x0100_0800, "DlcScript", &[0x0100_09A8, 0x0000_0777])],
        ));
        let dlc_path = write_temp("S139Dlc.esm", &dlc);

        let order = LoadOrder::new(vec![
            info("S139Base.esm", &base_path, &[]),
            info("S139Mid.esm", &mid_path, &["S139Base.esm"]),
            info("S139Dlc.esm", &dlc_path, &["S139Base.esm"]),
        ])
        .unwrap();
        let ctx = EsmMasterContext::load_from_load_order(&order).unwrap();

        // スクリプト本体は全体キー 0x02000800 で引ける。
        let script = &ctx.script_map[&FormId(0x0200_0800)];
        // 自ファイル参照 0x010009A8 は全体空間の 0x020009A8 へ。
        // マスター (Base) 参照 0x00000777 はそのまま。
        assert_eq!(
            script.ref_objects,
            vec![FormId(0x0200_09A8), FormId(0x0000_0777)]
        );
    }

    /// CTDA サブレコード 1 件 (固定 28 バイト) を組み立てる。
    fn ctda(function_index: u16, param1: u32, param2: u32, reference: u32) -> Vec<u8> {
        let mut data = vec![0u8; 28];
        data[4..8].copy_from_slice(&1.0f32.to_le_bytes());
        data[8..10].copy_from_slice(&function_index.to_le_bytes());
        data[12..16].copy_from_slice(&param1.to_le_bytes());
        data[16..20].copy_from_slice(&param2.to_le_bytes());
        data[24..28].copy_from_slice(&reference.to_le_bytes());
        subrecord(b"CTDA", &data)
    }

    /// PACK レコード 1 件 (EDID + PKDT + CTDA 列) 。
    fn pack(form_id: u32, edid: &str, ctdas: &[Vec<u8>]) -> Vec<u8> {
        let mut body = Vec::new();
        let mut name = edid.as_bytes().to_vec();
        name.push(0);
        body.extend_from_slice(&subrecord(b"EDID", &name));
        body.extend_from_slice(&subrecord(b"PKDT", &[0u8; 12]));
        for c in ctdas {
            body.extend_from_slice(c);
        }

        let mut v = Vec::new();
        v.extend_from_slice(b"PACK");
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&form_id.to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&15u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&body);
        v
    }

    #[test]
    fn test_load_order_globalizes_ctda_params_by_function_table() {
        // S13-10: 位置 2 のプラグインの PACK が持つ CTDA について、
        // ScriptFunction テーブルで FormID 型と宣言されたスロットと
        // reference だけが全体空間へ変換され、整数スロットは原値の
        // まま保持されること。ファイル空間では自ファイル参照は
        // 最上位バイト 1 で書かれる。
        let base_path = write_temp("S1310Base.esm", &tes4(&[]));
        let mid_path = write_temp("S1310Mid.esm", &tes4(&["S1310Base.esm"]));
        let mut dlc = tes4(&["S1310Base.esm"]);
        dlc.extend_from_slice(&top_group(
            b"PACK",
            &[pack(
                0x0100_0300,
                "DlcPack",
                &[
                    // GetIsID (72): param1 = ObjectID (FormID)、
                    // reference も FormID。
                    ctda(72, 0x0100_0444, 0, 0x0100_0555),
                    // GetActorValue (14): param1 = AV インデックス。
                    ctda(14, 25, 0, 0),
                    // GetFactionRankDifference (60): 両スロット FormID。
                    // param2 は Base 参照なので不変のはず。
                    ctda(60, 0x0100_0666, 0x0000_0888, 0),
                    // GetStageDone (59): param1 = Quest (FormID)、
                    // param2 = ステージ番号 (整数)。
                    ctda(59, 0x0100_0777, 100, 0),
                ],
            )],
        ));
        let dlc_path = write_temp("S1310Dlc.esm", &dlc);

        let order = LoadOrder::new(vec![
            info("S1310Base.esm", &base_path, &[]),
            info("S1310Mid.esm", &mid_path, &["S1310Base.esm"]),
            info("S1310Dlc.esm", &dlc_path, &["S1310Base.esm"]),
        ])
        .unwrap();
        let ctx = EsmMasterContext::load_from_load_order(&order).unwrap();

        let pack = &ctx.pack_map[&FormId(0x0200_0300)];
        assert_eq!(pack.conditions.len(), 4);
        let isid = &pack.conditions[0];
        assert_eq!(isid.param1, 0x0200_0444, "GetIsID param1 は全体化されること");
        assert_eq!(isid.reference, FormId(0x0200_0555), "CTDA reference は全体化されること");
        let getav = &pack.conditions[1];
        assert_eq!(getav.param1, 25, "GetActorValue param1 (AV インデックス) は不変であること");
        let rank_diff = &pack.conditions[2];
        assert_eq!(rank_diff.param1, 0x0200_0666, "GetFactionRankDifference param1 は全体化されること");
        assert_eq!(rank_diff.param2, 0x0000_0888, "Base 参照の param2 は不変であること");
        let stage_done = &pack.conditions[3];
        assert_eq!(stage_done.param1, 0x0200_0777, "GetStageDone param1 (Quest) は全体化されること");
        assert_eq!(stage_done.param2, 100, "GetStageDone param2 (ステージ番号) は不変であること");
    }
}

