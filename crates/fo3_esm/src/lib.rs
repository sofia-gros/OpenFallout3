//! # fo3_esm
//!
//! Fallout 3 (Gamebryo 2.6) 向け ESM / ESP マスター・プラグインパーサー基盤。
//!
//! - `types`: 4文字シグネチャ (`FourCC`)、`FormId`、境界ボックス (`ObjectBounds`)
//! - `header`: 24 バイトレコードヘッダー (`RecordHeader`)、グループヘッダー (`GroupHeader`)
//! - `subrecord`: サブレコード (`Subrecord`)、`XXXX` 巨大サイズ対応パーサー
//! - `records`: 各種レコード実装 (`Tes4Header`, `StatRecord`, `CellRecord`, `RefrRecord`)
//! - `reader`: ESM ファイル走査・zlib 解凍リーダー (`EsmReader`)

pub mod animation_state;
pub mod animation_dispatch;
pub mod chunk_ids;
pub mod actor_base_data;
pub mod actor_base_accessors;
pub mod actor_flags;
pub mod entry_state;
pub mod entry_lists;
pub mod keyed_maps;
pub mod biped_model;
pub mod cast_components;
pub mod tagged_holders;
pub mod file_state;
pub mod chunk_scan;
pub mod slot_save;
pub mod spell_list;
pub mod scratch_text;
pub mod singletons;
pub mod component_forms;
pub mod component_state;
pub mod container;
pub mod destructible;
pub mod idle_collection;
pub mod enchantable;
pub mod form_flags;
pub mod form_core;
pub mod form_registry;
pub mod linked_list;
pub mod full_name;
pub mod value_components;
pub mod leveled_list;
pub mod model_component;
pub mod race_component;
pub mod reaction_component;
pub mod small_components;
pub mod texture_swap;
pub mod actor_values;
pub mod effects;
pub mod faction;
pub mod form_components;
pub mod form_runtime;
pub mod header;
pub mod cell_index;
pub mod cell_scan;
pub mod persistent_scan;
pub mod edid_scan;
pub mod ctda_params;
pub mod load_order;
pub mod master;
pub mod merged;
pub mod plugin_file;
pub mod query;
pub mod reader;
pub mod records;
pub mod subrecord;
pub mod types;

pub use form_components::{
    AiForm, AttackDamageForm, ClipRoundsForm, ComponentPresence, Container, ContainerEntry,
    ContainerExtra, ContainerTransferHost, DestructionData, DestructionExtra, DestructionStage,
    DestructibleObjectForm, FullName, HealthForm, LeveledEntry, LeveledExtra, LeveledList, Model,
    ModelTextureSwap, ProduceForm, QualityForm, Reaction, ReactionForm, ReactionLoadStream,
    ReferenceOwner, SaveFormInfo, SeasonChance, TextureSwap, TransferExtraList, UsesForm, ValueForm,
    WeightForm, component_data_size,
};
pub use form_runtime::{
    DataHandlerCore, FormGlobals, TesAttributes, TesFile, TesFileHeaderFields, TesForm,
};
pub use header::{GroupHeader, RecordHeader, SubrecordHeader};
pub use cell_index::{
    CellIndexEntry, CellIndexKind, CellWorldIndex, RawCellScan, ScannedCell, ScannedWorld,
    WorldspaceIndexEntry,
};
pub use load_order::{LoadOrder, PluginInfo};
pub use master::{AcreBaseResolution, EsmMasterContext};
pub use merged::{MergedRecordIndex, WinningRecord};
pub use reader::{BaseObjectInfo, EsmEntry, EsmEntryHeader, EsmReader};
pub use records::{
    info_flags, ActiRecord, ActorValueRecord, AlchRecord, AmmoRecord, ArmorRecord, BodyPart,
    BodyPartDataRecord, BodyPartNodeData, BookRecord, CellLighting, CellRecord, ClassData,
    ClassRecord, CombatStyleData, CombatStyleRecord, ContRecord, CreatureAiData, CreatureBaseData,
    CreatureFaction, CreatureRecord, CreatureSound, CreatureStats, DecalData, DestData,
    DestructibleData, DestructibleStage, DialRecord, DialogueScript, DoorRecord, EffectItem,
    EffectListBuilder,
    EffectShaderRecord, EfshData, EfshMembraneBlock, EfshParticleBlock, EmbeddedScript,
    EnableParent, EnchData, EnchantmentRecord, ExplosionData, ExplosionRecord, EyesRecord,
    FactionRank, FactionRecord, FactionRelation, FurnRecord, GlobRecord, GmstRecord, GmstValue,
    HairRecord, HeadPartRecord, IdleRecord, ImpactData, ImpactDatasetRecord, ImpactRecord,
    InfoRecord, InfoResponse, IngredientRecord, IngrEnit, InventoryItem, KeymRecord, LandRecord,
    LandTextureLayer, LeveledCreatureRecord, LightRecord, LockData, LtexRecord, LvliRecord,
    LvloEntry, MagicEffectData, MagicEffectRecord, MiscRecord, NpcFaction, NpcRecord, NpcSkills,
    NpcStats, OtftRecord, OwnershipExtra, PackDialogueData, PackEscortData, PackFollowData,
    PackIdleCollection, PackLocation, PackPatrolData, PackRecord, PackSchedule, PackSection,
    PackSections, PackTarget, PackType, PackUseWeaponData, PerkData, PerkEntry, PerkRecord,
    PerkScriptBlock, ProjectileData, ProjectileRecord, QuestObjective, QuestRecord, QuestStage,
    RaceData, RaceFaceGen, RacePartEntry, RaceParts, RaceRecord, RagdollCapsuleData, RagdollData,
    RagdollRecord, RefrRecord, ScptRecord, ScriptHeader, ScriptLocalVar, ScriptType, SpellRecord,
    ResponseData, SpitData, StatRecord, TactRecord, TargetCondition, TeleportDoor, TermMenuItem,
    TermRecord, Tes4Header,
    TextureSetRecord, VoiceTypeRecord, WeapRecord, WorldRecord, ARCHETYPE_SCRIPT,
    ARCHETYPE_VALUE_MODIFIER, ENCH_TYPE_APPAREL, ENCH_TYPE_WEAPON, FLAG_LOCK_DOORS_AT_END,
    FLAG_LOCK_DOORS_AT_START, FLAG_MUST_COMPLETE, FLAG_MUST_REACH_LOCATION, FLAG_OFFERS_SERVICES,
    FLAG_UNLOCK_DOORS_AT_END, FLAG_UNLOCK_DOORS_AT_START, MGEF_FLAG_DETRIMENTAL, MGEF_FLAG_HOSTILE,
    MGEF_FLAG_RECOVER, RANGE_SELF, RANGE_TARGET, RANGE_TOUCH, SPELL_TYPE_ABILITY,
    SPELL_TYPE_ADDICTION, SPELL_TYPE_DISEASE, SPELL_TYPE_LESSER_POWER, SPELL_TYPE_POISON,
    SPELL_TYPE_POWER, SPELL_TYPE_SPELL, ScheduleInstant, LAND_HEIGHT_SCALE, LAND_NUM_VERTS,
    LAND_REAL_SIZE, LAND_VERTS_PER_SIDE, ClmtRecord, GrasRecord, LgtmRecord, PwatRecord,
    RegnRecord, RegionArea, RegionDataEntry, RegionGrass, RegionObject, RegionSound, RegionWeather,
    TimeOfDay, TreeRecord, WaterVisualData, WatrRecord, WeatherChance, WeatherFog, WeatherParams,
    WeatherSound, WthrRecord, LNAM_INHERIT_ALL, LNAM_INHERIT_AMBIENT, LNAM_INHERIT_DIRECTIONAL,
    LNAM_INHERIT_DIRECTIONAL_FADE, LNAM_INHERIT_FOG_CLIP, LNAM_INHERIT_FOG_COLOR,
    LNAM_INHERIT_FOG_FAR, LNAM_INHERIT_FOG_NEAR, LNAM_INHERIT_FOG_POWER, LNAM_INHERIT_ROTATION,
    ImadColorKey, ImadRecord, ImadScalarKey, ImgsRecord,
};
pub use subrecord::Subrecord;
pub use types::{
    FormId, FourCC, ObjectBounds, REC_ACHR, REC_ACRE, REC_AVIF, REC_BPTD, REC_CLAS, REC_CREA,
    REC_CSTY, REC_DIAL, REC_EFSH, REC_ENCH, REC_EXPL, REC_EYES, REC_FACT, REC_GLOB, REC_HDPT,
    REC_INFO, REC_INGR, REC_IPCT, REC_IPDS, REC_LTEX, REC_LVLC, REC_LVLI, REC_MGEF, REC_PACK,
    REC_PERK, REC_PROJ, REC_RACE, REC_REFR, REC_RGDL, REC_SCPT, REC_SPEL, REC_TERM, REC_TXST,
    REC_VTYP, REC_CLMT, REC_GRAS, REC_PWAT, REC_REGN, REC_TREE, REC_WATR, REC_WTHR,
};

#[cfg(test)]
mod reader_tests;

pub mod form_accessors; 
pub mod nw_b108_stats;
pub mod nw_b108_list;
pub mod nw_b108_listb;
pub mod nw_b108_inv;
pub mod nw_b108_mid1;
pub mod nw_b108_mid2;
pub mod nw_b108_mid3;
pub mod nw_b108_mid3b;
pub mod adep_chunk_loaders_a;
pub mod adep_chunk_loaders_b;
pub mod adep_predicate_users;
pub mod explicit_callees;
pub mod rest;
pub mod be_a;
pub mod nw_b136_geom;
pub mod nw_b136_init;
pub mod nw_b136_resets;
pub mod nw_b136_access;
pub mod nw_b136_setters;
pub mod nw_b136_lists;
pub mod nw_b136_compare;
pub mod nw_b136_random;
pub mod wv_f4a_g1;
pub mod wv_f4a_g2;
pub mod wv_f4a_g2b;
pub mod wv_f4a_g3;
pub mod wv_f4a_g4;
pub mod wv_f4a_g5;
pub mod wv_f4a_g6;
pub mod wv_f4a_g7;
pub mod wv_f4a_g8;
pub mod wv_f4a_g9;
pub mod wv_f4a_g10;
pub mod wv_f4a_g11;
pub mod common;
pub mod g1a;
pub mod g1b;
pub mod g1c;
pub mod g1d;
pub mod g1e;
pub mod g1f;
pub mod g1g;
#[cfg(test)]
mod reatk_b1_4a0000_tests;
#[cfg(test)]
mod reatk_b1_4a0000_tests2;
pub mod vv101_a0000;
pub mod vv119_480000;
