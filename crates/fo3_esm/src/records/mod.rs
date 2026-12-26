//! # ESM レコード定義モジュール

pub mod load_body;

pub mod cell;
pub mod land;
pub mod light;
pub mod ltex;
pub mod refr;
pub mod stat;
pub mod tes4;
pub mod txst;
pub mod wrld;

pub mod armo;
pub mod aspc;
pub mod avif;
pub mod bptd;
pub mod clas;
pub mod climate;
pub mod crea;
pub mod csty;
pub mod destructible;
pub mod dial;
pub mod equipment;
pub mod eyes;
pub mod fact;
pub mod glob;
pub mod grass_tree;
pub mod hair;
pub mod hdpt;
pub mod idle;
pub mod image_space;
pub mod ipct;
pub mod items;
pub mod lvli;
pub mod lvlc;
pub mod lgtm;
pub mod mesg;
pub mod misc_items;
pub mod musc;
pub mod navm;
pub mod note;
pub mod npc;
pub mod otft;
pub mod pack;
pub mod pack_data;
pub mod pack_parse;
pub mod pack_schedule;
pub mod perk;

pub mod proj;
pub mod quest;
pub mod race;
pub mod region;
pub mod region_parse;
pub mod scpt;
pub mod soun;
pub mod tact;
pub mod term;
pub mod vtyp;
pub mod water;
pub mod weather;

pub mod effect_list;
pub mod efsh;
pub mod ench;
pub mod ingr;
pub mod mgef;
pub mod spel;

pub use armo::ArmorRecord;
pub use aspc::AspcRecord;
pub use avif::ActorValueRecord;
pub use bptd::{BodyPart, BodyPartDataRecord, BodyPartNodeData};
pub use clas::{ClassData, ClassRecord};
pub use climate::{ClmtRecord, WeatherChance};
pub use cell::{
    CellLighting, CellRecord, LNAM_INHERIT_ALL, LNAM_INHERIT_AMBIENT,
    LNAM_INHERIT_DIRECTIONAL, LNAM_INHERIT_DIRECTIONAL_FADE, LNAM_INHERIT_FOG_CLIP,
    LNAM_INHERIT_FOG_COLOR, LNAM_INHERIT_FOG_FAR, LNAM_INHERIT_FOG_NEAR,
    LNAM_INHERIT_FOG_POWER, LNAM_INHERIT_ROTATION,
};
pub use image_space::{ImadColorKey, ImadRecord, ImadScalarKey, ImgsRecord};
pub use crea::{
    CreatureAiData, CreatureBaseData, CreatureFaction, CreatureRecord, CreatureSound,
    CreatureStats, OwnershipExtra,
};
pub use csty::{CombatStyleData, CombatStyleRecord};
pub use destructible::{DestData, DestructibleData, DestructibleStage};
pub use dial::{
    info_flags, DialRecord, DialogueScript, InfoRecord, InfoResponse, ResponseData,
    TargetCondition,
};
pub use equipment::{AmmoRecord, WeapRecord};
pub use eyes::EyesRecord;
pub use fact::{FactionRank, FactionRecord, FactionRelation};
pub use glob::GlobRecord;
pub use grass_tree::{GrasRecord, TreeRecord};
pub use hair::HairRecord;
pub use hdpt::HeadPartRecord;
pub use idle::IdleRecord;
pub use ipct::{DecalData, ImpactData, ImpactDatasetRecord, ImpactRecord};
pub use items::{
    ActiRecord, ContRecord, DoorRecord, FurnRecord, GmstRecord, GmstValue, MiscRecord,
};
pub use land::{
    LandRecord, LandTextureLayer, LAND_HEIGHT_SCALE, LAND_NUM_VERTS, LAND_REAL_SIZE,
    LAND_VERTS_PER_SIDE,
};
pub use lgtm::LgtmRecord;
pub use light::LightRecord;
pub use ltex::LtexRecord;
pub use lvli::{LvliRecord, LvloEntry};
pub use lvlc::{LeveledCreatureRecord, RagdollCapsuleData, RagdollData, RagdollRecord};
pub use mesg::MesgRecord;
pub use musc::{MuscRecord, MuscTarget};
pub use note::{NoteContent, NoteKind, NoteRecord};
pub use tact::TactRecord;
pub use misc_items::{AlchRecord, BookRecord, KeymRecord};
pub use navm::{
    NavMeshDoor, NavMeshExternalConnection, NavMeshGrid, NavMeshRecord, NavMeshTriangle,
};
pub use npc::{InventoryItem, NpcFaction, NpcRecord, NpcSkills, NpcStats};
pub use otft::OtftRecord;
pub use pack::{
    PackIdleCollection, PackRecord, PackType, FLAG_LOCK_DOORS_AT_END, FLAG_LOCK_DOORS_AT_START,
    FLAG_MUST_COMPLETE, FLAG_MUST_REACH_LOCATION, FLAG_OFFERS_SERVICES, FLAG_UNLOCK_DOORS_AT_END,
    FLAG_UNLOCK_DOORS_AT_START,
};
pub use pack_data::{
    EmbeddedScript, PackDialogueData, PackEscortData, PackFollowData, PackLocation,
    PackPatrolData, PackSection, PackSections, PackTarget, PackUseWeaponData,
};
pub use pack_schedule::{PackSchedule, ScheduleInstant};
pub use perk::{PerkData, PerkEntry, PerkRecord, PerkScriptBlock};

pub use effect_list::{
    EffectItem, EffectListBuilder, EffectLoadReport, RANGE_SELF, RANGE_TARGET, RANGE_TOUCH,
};
pub use efsh::{EffectShaderRecord, EfshData, EfshMembraneBlock, EfshParticleBlock};
pub use ench::{EnchData, EnchantmentRecord, ENCH_TYPE_APPAREL, ENCH_TYPE_WEAPON};
pub use ingr::{IngredientRecord, IngrEnit};
pub use mgef::{
    archetype_overrides_actor_value, MagicEffectData, MagicEffectRecord, ARCHETYPE_RESTORE_HEALTH,
    ARCHETYPE_SCRIPT, ARCHETYPE_VALUE_MODIFIER, MGEF_FLAG_DETRIMENTAL, MGEF_FLAG_HOSTILE,
    MGEF_FLAG_RECOVER, SUB_ESCE,
};
pub use proj::{ExplosionData, ExplosionRecord, ProjectileData, ProjectileRecord};
pub use spel::{
    SpellRecord, SpitData, SPELL_TYPE_ABILITY, SPELL_TYPE_ADDICTION, SPELL_TYPE_DISEASE,
    SPELL_TYPE_LESSER_POWER, SPELL_TYPE_POISON, SPELL_TYPE_POWER, SPELL_TYPE_SPELL,
};
pub use quest::{QuestObjective, QuestRecord, QuestStage, QuestStageEntry};
pub use race::{RaceData, RaceFaceGen, RacePartEntry, RaceParts, RaceRecord};
pub use region::{
    RegnRecord, RegionArea, RegionDataEntry, RegionGrass, RegionObject, RegionSound,
    RegionWeather,
};
pub use refr::{EnableParent, LockData, RefrRecord, TeleportDoor};
pub use scpt::{ScptRecord, ScriptHeader, ScriptLocalVar, ScriptType};
pub use soun::SounRecord;
pub use stat::StatRecord;
pub use term::{TermMenuItem, TermRecord};
pub use tes4::Tes4Header;
pub use txst::TextureSetRecord;
pub use vtyp::VoiceTypeRecord;
pub use water::{PwatRecord, WaterVisualData, WatrRecord};
pub use weather::{TimeOfDay, WeatherFog, WeatherParams, WeatherSound, WthrRecord};
pub use wrld::WorldRecord;

