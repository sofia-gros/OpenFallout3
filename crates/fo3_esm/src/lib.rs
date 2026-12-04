//! # fo3_esm
//!
//! Fallout 3 (Gamebryo 2.6) 向け ESM / ESP マスター・プラグインパーサー基盤。
//!
//! - `types`: 4文字シグネチャ (`FourCC`)、`FormId`、境界ボックス (`ObjectBounds`)
//! - `header`: 24 バイトレコードヘッダー (`RecordHeader`)、グループヘッダー (`GroupHeader`)
//! - `subrecord`: サブレコード (`Subrecord`)、`XXXX` 巨大サイズ対応パーサー
//! - `records`: 各種レコード実装 (`Tes4Header`, `StatRecord`, `CellRecord`, `RefrRecord`)
//! - `reader`: ESM ファイル走査・zlib 解凍リーダー (`EsmReader`)

pub mod actor_values;
pub mod faction;
pub mod header;
pub mod load_order;
pub mod master;
pub mod merged;
pub mod query;
pub mod reader;
pub mod records;
pub mod subrecord;
pub mod types;

pub use header::{GroupHeader, RecordHeader, SubrecordHeader};
pub use load_order::{LoadOrder, PluginInfo};
pub use master::{AcreBaseResolution, EsmMasterContext};
pub use merged::{MergedRecordIndex, WinningRecord};
pub use reader::{BaseObjectInfo, EsmEntry, EsmReader};
pub use records::{
    info_flags, ActiRecord, ActorValueRecord, AlchRecord, AmmoRecord, ArmorRecord, BodyPart,
    BodyPartDataRecord, BodyPartNodeData, BookRecord, CellLighting, CellRecord, ClassData,
    ClassRecord, CombatStyleData, CombatStyleRecord, ContRecord, CreatureAiData, CreatureBaseData,
    CreatureFaction, CreatureRecord, CreatureSound, CreatureStats, DecalData, DestData,
    DestructibleData, DestructibleStage, DialRecord, DoorRecord, EmbeddedScript, EnableParent,
    ExplosionData, ExplosionRecord, EyesRecord, FactionRank, FactionRecord, FactionRelation,
    FurnRecord, GlobRecord, GmstRecord, GmstValue, HairRecord, HeadPartRecord, IdleRecord,
    ImpactData, ImpactDatasetRecord, ImpactRecord, InfoRecord, InventoryItem, KeymRecord,
    LandRecord, LandTextureLayer, LeveledCreatureRecord, LightRecord, LockData, LtexRecord,
    LvliRecord, LvloEntry, MiscRecord, NpcFaction, NpcRecord, NpcSkills, NpcStats, OtftRecord,
    OwnershipExtra, PackDialogueData, PackEscortData, PackFollowData, PackIdleCollection,
    PackLocation, PackPatrolData, PackRecord, PackSchedule, PackSection, PackSections, PackTarget,
    PackType, PackUseWeaponData, PerkData, PerkEntry, PerkRecord, PerkScriptBlock, ProjectileData,
    ClmtRecord, GrasRecord, LgtmRecord, ProjectileRecord, PwatRecord, QuestObjective,
    QuestRecord, QuestStage, RaceData, RaceFaceGen,
    RacePartEntry, RaceParts, RaceRecord, RagdollCapsuleData, RagdollData, RagdollRecord,
    RefrRecord, RegnRecord, RegionArea, RegionDataEntry, RegionGrass, RegionObject, RegionSound,
    RegionWeather, ScptRecord, ScriptHeader, ScriptLocalVar, ScriptType, StatRecord,
    TargetCondition, TeleportDoor, TermMenuItem, TermRecord, Tes4Header, TextureSetRecord,
    TimeOfDay, TreeRecord, VoiceTypeRecord, WaterVisualData, WatrRecord, WeapRecord, WeatherChance,
    WeatherFog, WeatherParams, WeatherSound, WorldRecord, WthrRecord, FLAG_LOCK_DOORS_AT_END,
    FLAG_LOCK_DOORS_AT_START, FLAG_MUST_COMPLETE, FLAG_MUST_REACH_LOCATION, FLAG_OFFERS_SERVICES,
    FLAG_UNLOCK_DOORS_AT_END, FLAG_UNLOCK_DOORS_AT_START, LNAM_INHERIT_ALL, LNAM_INHERIT_AMBIENT,
    LNAM_INHERIT_DIRECTIONAL, LNAM_INHERIT_DIRECTIONAL_FADE, LNAM_INHERIT_FOG_CLIP,
    LNAM_INHERIT_FOG_COLOR, LNAM_INHERIT_FOG_FAR, LNAM_INHERIT_FOG_NEAR, LNAM_INHERIT_FOG_POWER,
    LNAM_INHERIT_ROTATION, ScheduleInstant, LAND_HEIGHT_SCALE, LAND_NUM_VERTS, LAND_REAL_SIZE,
    LAND_VERTS_PER_SIDE,
};
pub use subrecord::Subrecord;
pub use types::{
    FormId, FourCC, ObjectBounds, REC_ACHR, REC_ACRE, REC_AVIF, REC_BPTD, REC_CLAS, REC_CREA,
    REC_CSTY, REC_DIAL, REC_EXPL, REC_EYES, REC_FACT, REC_GLOB, REC_HDPT, REC_INFO, REC_IPCT,
    REC_CLMT, REC_GRAS, REC_IPDS, REC_LTEX, REC_LVLC, REC_LVLI, REC_PACK, REC_PERK, REC_PROJ,
    REC_PWAT, REC_RACE, REC_REFR, REC_REGN, REC_RGDL, REC_SCPT, REC_TERM, REC_TREE, REC_TXST,
    REC_VTYP, REC_WATR, REC_WTHR,
};

#[cfg(test)]
mod reader_tests;
