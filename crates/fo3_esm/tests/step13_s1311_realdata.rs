//! S13-11 回帰テスト (実データ): 静的に FormID と定まるレコード内部
//! 参照が、マージ済みマスターでは全体空間へ変換されていること。
//!
//! 変換前は NPC / CREA の素データ参照、LVLI / LVLC エントリ、IDLE
//! リンク、MGEF / WEAP / ALCH 等の参照群がファイル空間のまま残り、
//! 消費側が全体空間のキーで引くと DLC レコードの参照が軒並み解決
//! できなかった (SEAMS.md S13-11、S13-10 棚卸し監査の実測)。
//!
//! 検証は 2 段:
//! 1. センサス固定: DLC 5 プラグインのパーツ (ファイル空間) から
//!    クラス別に (非ゼロ / 全体化で変化 / ユニオン解決 before→after)
//!    を数え、実測テーブルと一致すること。after が「測定済み床」。
//! 2. merged 実値: 全プラグインのパーツ値を全体化した期待値と、
//!    マージ済みコンテキストの実値がフィールド列として完全一致
//!    すること (変換が merged に実際に届いていることの証明)。
//!
//! 注意 (測定済みの「解決が減る」クラス): NAVM door_ref (22→0) と
//! NOTE content.topic (1→0) は、変換前の一致が別レコードとの数値
//! 衝突による誤ヒットであり、正規の全体化で消える。door_ref の
//! 対象はセル側 REFR、topic の対象は topic_map の DIAL で、いずれも
//! 本ユニオン (FormID キーのレコードマップ) の外にある。
//! CREA leveled_faction_list と WEAP projectile_override は対象
//! レコード種自体がどのマップにも無い (S13-12) が、静的 FormID
//! のため変換は実施し、解決数は 0→0 のままであることを固定する。
//!
//! 実 ESM が無い環境ではスキップする。
use std::collections::{HashMap, HashSet};
use std::path::Path;

use fo3_esm::records::{
    AlchRecord, AspcRecord, BodyPartDataRecord, ClmtRecord, CreatureRecord, EnchantmentRecord,
    ExplosionRecord, FactionRecord, HeadPartRecord, IdleRecord, ImpactDatasetRecord, ImpactRecord,
    IngredientRecord, LeveledCreatureRecord, LvliRecord, MagicEffectRecord, NavMeshRecord,
    NoteContent, NoteRecord, NpcRecord, OtftRecord, ProjectileRecord, PwatRecord, RaceRecord,
    RagdollRecord, RegnRecord, SpellRecord, TactRecord, WatrRecord, WeapRecord, WthrRecord,
};
use fo3_esm::{BaseObjectInfo, EsmMasterContext, EsmReader, FormId, LoadOrder};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";

type Vals = Vec<(&'static str, FormId)>;

fn o(v: &Option<FormId>) -> FormId {
    v.unwrap_or(FormId(0))
}

fn npc_vals(n: &NpcRecord) -> Vals {
    let mut v = Vec::new();
    for it in &n.inventory {
        v.push(("NPC inventory.item", it.item));
    }
    for f in &n.factions {
        v.push(("NPC factions", f.faction));
    }
    v.push(("NPC template", o(&n.template)));
    v.push(("NPC script", o(&n.script)));
    v.push(("NPC race", n.race));
    v.push(("NPC voice_type", o(&n.voice_type)));
    v.push(("NPC death_item", o(&n.death_item)));
    for s in &n.spells {
        v.push(("NPC spells", *s));
    }
    v.push(("NPC class", o(&n.class)));
    v.push(("NPC eyes", o(&n.eyes)));
    v.push(("NPC hair", o(&n.hair)));
    for h in &n.head_parts {
        v.push(("NPC head_parts", *h));
    }
    v.push(("NPC combat_style", o(&n.combat_style)));
    v.push(("NPC default_armor", o(&n.default_armor)));
    v.push(("NPC default_outfit", o(&n.default_outfit)));
    v.push((
        "NPC ownership.owner",
        n.ownership.as_ref().map_or(FormId(0), |x| x.owner),
    ));
    v
}

fn crea_vals(c: &CreatureRecord) -> Vals {
    let mut v = Vec::new();
    for p in &c.packages {
        v.push(("CREA packages", *p));
    }
    v.push(("CREA template", o(&c.template)));
    for f in &c.factions {
        v.push(("CREA factions", f.faction));
    }
    v.push(("CREA death_item", o(&c.death_item)));
    v.push(("CREA script", o(&c.script)));
    v.push(("CREA body_part_data", o(&c.body_part_data)));
    v.push(("CREA combat_style", o(&c.combat_style)));
    v.push(("CREA voice_type", o(&c.voice_type)));
    for s in &c.spells {
        v.push(("CREA spells", *s));
    }
    for s in &c.sounds {
        v.push(("CREA sounds.sound", s.sound));
    }
    v.push(("CREA sound_inherit_from", o(&c.sound_inherit_from)));
    v.push(("CREA enchantment", o(&c.enchantment)));
    for it in &c.items {
        v.push(("CREA items.item", it.item));
    }
    v.push(("CREA impact_dataset", o(&c.impact_dataset)));
    v.push(("CREA leveled_faction_list", o(&c.leveled_faction_list)));
    v.push((
        "CREA ownership.owner",
        c.ownership.as_ref().map_or(FormId(0), |x| x.owner),
    ));
    if let Some(d) = &c.destructible {
        for st in &d.stages {
            v.push(("CREA destructible.explosion", st.explosion));
        }
    }
    v
}

fn race_vals(r: &RaceRecord) -> Vals {
    let mut v = Vec::new();
    for e in &r.eyes {
        v.push(("RACE eyes", *e));
    }
    for h in &r.hairs {
        v.push(("RACE hairs", *h));
    }
    v.push(("RACE older_race", o(&r.older_race)));
    v.push(("RACE younger_race", o(&r.younger_race)));
    for slot in 0..2 {
        v.push((
            "RACE voice_types",
            r.voice_types.as_ref().map_or(FormId(0), |a| a[slot]),
        ));
        v.push((
            "RACE default_hair",
            r.default_hair.as_ref().map_or(FormId(0), |a| a[slot]),
        ));
    }
    v
}

fn mgef_vals(m: &MagicEffectRecord) -> Vals {
    let mut v = Vec::new();
    let d = m.data.as_ref();
    v.push(("MGEF data.associated_item", d.map_or(FormId(0), |x| x.associated_item)));
    v.push(("MGEF data.light", d.map_or(FormId(0), |x| x.light)));
    v.push(("MGEF data.effect_shader", d.map_or(FormId(0), |x| x.effect_shader)));
    v.push(("MGEF data.object_shader", d.map_or(FormId(0), |x| x.object_shader)));
    v.push(("MGEF data.impact_data", d.map_or(FormId(0), |x| x.impact_data)));
    v.push(("MGEF data.casting_sound", d.map_or(FormId(0), |x| x.casting_sound)));
    v.push(("MGEF data.bolt_sound", d.map_or(FormId(0), |x| x.bolt_sound)));
    v.push(("MGEF data.hit_sound", d.map_or(FormId(0), |x| x.hit_sound)));
    v.push(("MGEF data.area_sound", d.map_or(FormId(0), |x| x.area_sound)));
    for id in &m.counter_effect_ids {
        v.push(("MGEF counter_effect_ids", *id));
    }
    v
}

fn weap_vals(w: &WeapRecord) -> Vals {
    let mut v = Vec::new();
    v.push(("WEAP script_id", o(&w.script_id)));
    v.push(("WEAP pickup_sound", o(&w.pickup_sound)));
    v.push(("WEAP drop_sound", o(&w.drop_sound)));
    v.push(("WEAP ammo_id", o(&w.ammo_id)));
    v.push(("WEAP projectile_override", o(&w.projectile_override)));
    v.push(("WEAP dnam.projectile", w.dnam.as_ref().map_or(FormId(0), |d| d.projectile)));
    v.push(("WEAP crdt.effect", w.crdt.as_ref().map_or(FormId(0), |c| c.effect)));
    v
}

fn tact_vals(t: &TactRecord) -> Vals {
    let mut v = Vec::new();
    v.push(("TACT script_id", o(&t.script_id)));
    v.push(("TACT script", o(&t.script)));
    v.push(("TACT voice_type", o(&t.voice_type)));
    v.push(("TACT loop_sound", o(&t.loop_sound)));
    v.push(("TACT sound", o(&t.sound)));
    for st in &t.destructible.stages {
        v.push(("TACT destructible.explosion", st.explosion));
    }
    v
}

fn regn_vals(r: &RegnRecord) -> Vals {
    let mut v = Vec::new();
    v.push(("REGN worldspace", o(&r.worldspace)));
    for e in &r.data_entries {
        for ob in &e.objects {
            v.push(("REGN objects.object", ob.object));
        }
        for w in &e.weathers {
            v.push(("REGN weathers.weather", w.weather));
            v.push(("REGN weathers.global", w.global));
        }
        for g in &e.grasses {
            v.push(("REGN grasses.grass", g.grass));
        }
        for s in &e.sounds {
            v.push(("REGN sounds.sound", s.sound));
        }
        v.push(("REGN music", o(&e.music)));
    }
    v
}

/// 対象マップの全レコードを (マップタグ, キー, S13-11 フィールド列)
/// で列挙する。フィールド列の並びはレコード種ごとに固定。
fn collect(ctx: &EsmMasterContext) -> Vec<(&'static str, FormId, Vals)> {
    let mut out: Vec<(&'static str, FormId, Vals)> = Vec::new();
    macro_rules! one {
        ($tag:literal, $map:expr, $f:expr) => {
            for (k, r) in $map {
                out.push(($tag, *k, ($f)(r)));
            }
        };
    }
    one!("model", &ctx.model_map, |m: &BaseObjectInfo| vec![("MODEL script", o(&m.script))]);
    one!("npc", &ctx.npc_map, npc_vals);
    one!("crea", &ctx.creature_map, crea_vals);
    one!("lvli", &ctx.lvli_map, |l: &LvliRecord| l
        .entries
        .iter()
        .map(|e| ("LVLI entries", e.item))
        .collect());
    one!("lvlc", &ctx.leveled_creature_map, |l: &LeveledCreatureRecord| l
        .entries
        .iter()
        .map(|e| ("LVLC entries", e.item))
        .collect());
    one!("otft", &ctx.outfit_map, |t: &OtftRecord| t
        .inventory
        .iter()
        .map(|id| ("OTFT inventory", *id))
        .collect());
    one!("idle", &ctx.idle_map, |i: &IdleRecord| vec![
        ("IDLE parent", o(&i.parent_form_id)),
        ("IDLE prev_sibling", o(&i.previous_sibling_form_id)),
    ]);
    one!("fact", &ctx.faction_map, |f: &FactionRecord| f
        .relations
        .iter()
        .map(|r| ("FACT relations.target", r.target))
        .collect());
    one!("note", &ctx.note_map, |n: &NoteRecord| vec![
        ("NOTE quest", o(&n.quest)),
        ("NOTE speaker", o(&n.speaker)),
        (
            "NOTE content.topic",
            match &n.content {
                Some(NoteContent::Topic(t)) => *t,
                _ => FormId(0),
            },
        ),
    ]);
    one!("race", &ctx.race_map, race_vals);
    one!("mgef", &ctx.magic_effect_map, mgef_vals);
    one!("weap", &ctx.weapon_map, weap_vals);
    one!("alch", &ctx.alch_map, |a: &AlchRecord| {
        let mut v = vec![
            ("ALCH script_id", o(&a.script_id)),
            ("ALCH pickup_sound", o(&a.pickup_sound)),
            ("ALCH drop_sound", o(&a.drop_sound)),
            ("ALCH addiction_spel", o(&a.addiction_spel)),
            ("ALCH consume_sound", o(&a.consume_sound)),
        ];
        for e in &a.effects {
            v.push(("EFFECT effect_id (ALCH)", e.effect_id));
        }
        v
    });
    one!("spel", &ctx.spell_map, |s: &SpellRecord| s
        .effects
        .iter()
        .map(|e| ("EFFECT effect_id (SPEL)", e.effect_id))
        .collect());
    one!("ench", &ctx.enchantment_map, |s: &EnchantmentRecord| s
        .effects
        .iter()
        .map(|e| ("EFFECT effect_id (ENCH)", e.effect_id))
        .collect());
    one!("ingr", &ctx.ingredient_map, |s: &IngredientRecord| s
        .effects
        .iter()
        .map(|e| ("EFFECT effect_id (INGR)", e.effect_id))
        .collect());
    one!("navm", &ctx.navm_map, |n: &NavMeshRecord| {
        let mut v = Vec::new();
        for d in &n.doors {
            v.push(("NAVM door_ref", d.door_ref));
        }
        for c in &n.external_connections {
            v.push(("NAVM target_navmesh", c.target_navmesh));
        }
        v.push(("NAVM cell_form_id", o(&n.cell_form_id)));
        v
    });
    one!("proj", &ctx.projectile_map, |p: &ProjectileRecord| {
        let mut v = Vec::new();
        let d = p.data.as_ref();
        v.push(("PROJ data.light", d.map_or(FormId(0), |x| x.light)));
        v.push(("PROJ data.muzzle_flash_light", d.map_or(FormId(0), |x| x.muzzle_flash_light)));
        v.push(("PROJ data.explosion", d.map_or(FormId(0), |x| x.explosion)));
        v.push(("PROJ data.sound", d.map_or(FormId(0), |x| x.sound)));
        if let Some(dd) = &p.destructible {
            for st in &dd.stages {
                v.push(("PROJ destructible.explosion", st.explosion));
            }
        }
        v
    });
    one!("expl", &ctx.explosion_map, |e: &ExplosionRecord| {
        let mut v = vec![
            ("EXPL image_space_modifier", o(&e.image_space_modifier)),
            ("EXPL placed_object", o(&e.placed_object)),
            ("EXPL enchantment", o(&e.enchantment)),
        ];
        let d = e.data.as_ref();
        v.push(("EXPL data.light", d.map_or(FormId(0), |x| x.light)));
        v.push(("EXPL data.sound1", d.map_or(FormId(0), |x| x.sound1)));
        v.push(("EXPL data.impact_dataset", d.map_or(FormId(0), |x| x.impact_dataset)));
        v.push(("EXPL data.sound2", d.map_or(FormId(0), |x| x.sound2)));
        v
    });
    one!("ipct", &ctx.impact_map, |i: &ImpactRecord| vec![
        ("IPCT sound", o(&i.sound)),
        ("IPCT decal_texture", o(&i.decal_texture)),
    ]);
    one!("ipds", &ctx.impact_dataset_map, |i: &ImpactDatasetRecord| i
        .impact_sounds
        .iter()
        .map(|s| ("IPDS impact_sounds", *s))
        .collect());
    one!("bptd", &ctx.body_part_map, |b: &BodyPartDataRecord| {
        let mut v = Vec::new();
        for part in &b.parts {
            let d = part.data.as_ref();
            v.push(("BPTD part.debris", d.map_or(FormId(0), |x| x.debris)));
            v.push(("BPTD part.explosion", d.map_or(FormId(0), |x| x.explosion)));
        }
        v.push(("BPTD ragdoll", o(&b.ragdoll)));
        v
    });
    one!("hdpt", &ctx.head_part_map, |h: &HeadPartRecord| h
        .extra_parts
        .iter()
        .map(|e| ("HDPT extra_parts", *e))
        .collect());
    one!("tact", &ctx.tact_map, tact_vals);
    one!("tact_talk", &ctx.talking_activator_map, tact_vals);
    one!("aspc", &ctx.aspc_map, |a: &AspcRecord| vec![("ASPC ambient_sound", o(&a.ambient_sound))]);
    one!("regn", &ctx.region_map, regn_vals);
    one!("wthr", &ctx.weather_map, |w: &WthrRecord| {
        let mut v: Vals = w
            .image_spaces
            .iter()
            .map(|s| ("WTHR image_spaces", o(s)))
            .collect();
        for s in &w.sounds {
            v.push(("WTHR sounds.sound", s.sound));
        }
        v
    });
    one!("clmt", &ctx.climate_map, |c: &ClmtRecord| {
        let mut v = Vec::new();
        for w in &c.weather_list {
            v.push(("CLMT weather", w.weather));
            v.push(("CLMT global", w.global));
        }
        v
    });
    one!("watr", &ctx.water_map, |w: &WatrRecord| {
        let mut v = vec![
            ("WATR sound", o(&w.sound)),
            ("WATR actor_effect", o(&w.actor_effect)),
        ];
        for r in &w.related {
            v.push(("WATR related", *r));
        }
        v
    });
    one!("pwat", &ctx.placeable_water_map, |p: &PwatRecord| vec![("PWAT water", p.water)]);
    one!("rgdl", &ctx.ragdoll_map, |r: &RagdollRecord| vec![
        ("RGDL xnam", o(&r.xnam)),
        ("RGDL body_part_data", o(&r.body_part_data)),
    ]);
    out
}

fn union_keys(ctx: &EsmMasterContext) -> HashSet<FormId> {
    let mut s = HashSet::new();
    macro_rules! keys {
        ($m:expr) => {
            for k in $m.keys() {
                s.insert(*k);
            }
        };
    }
    keys!(ctx.model_map);
    keys!(ctx.npc_map);
    keys!(ctx.armor_map);
    keys!(ctx.outfit_map);
    keys!(ctx.hair_map);
    keys!(ctx.lvli_map);
    keys!(ctx.light_map);
    keys!(ctx.script_map);
    keys!(ctx.glob_map);
    keys!(ctx.quest_map);
    keys!(ctx.pack_map);
    keys!(ctx.idle_map);
    keys!(ctx.mesg_map);
    keys!(ctx.soun_map);
    keys!(ctx.info_map);
    keys!(ctx.navm_map);
    keys!(ctx.creature_map);
    keys!(ctx.leveled_creature_map);
    keys!(ctx.ragdoll_map);
    keys!(ctx.projectile_map);
    keys!(ctx.explosion_map);
    keys!(ctx.impact_map);
    keys!(ctx.impact_dataset_map);
    keys!(ctx.combat_style_map);
    keys!(ctx.body_part_map);
    keys!(ctx.weapon_map);
    keys!(ctx.ammo_map);
    keys!(ctx.race_map);
    keys!(ctx.actor_value_map);
    keys!(ctx.perk_map);
    keys!(ctx.faction_map);
    keys!(ctx.class_map);
    keys!(ctx.eyes_map);
    keys!(ctx.head_part_map);
    keys!(ctx.voice_type_map);
    keys!(ctx.talking_activator_map);
    keys!(ctx.spell_map);
    keys!(ctx.magic_effect_map);
    keys!(ctx.enchantment_map);
    keys!(ctx.effect_shader_map);
    keys!(ctx.alch_map);
    keys!(ctx.ingredient_map);
    keys!(ctx.weather_map);
    keys!(ctx.climate_map);
    keys!(ctx.water_map);
    keys!(ctx.placeable_water_map);
    keys!(ctx.region_map);
    keys!(ctx.lighting_template_map);
    keys!(ctx.grass_map);
    keys!(ctx.tree_map);
    keys!(ctx.imgs_map);
    keys!(ctx.imad_map);
    keys!(ctx.musc_map);
    keys!(ctx.note_map);
    keys!(ctx.tact_map);
    keys!(ctx.aspc_map);
    s
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
struct Stat {
    nonzero: usize,
    changed: usize,
    res_before: usize,
    res_after: usize,
}

/// クラス別 (非ゼロ / 変化 / 解決 before / 解決 after) の実測固定値。
/// 出典: S13-11 センサス (DLC 5 プラグインのパーツ実測)。
const TABLE: &[(&str, Stat)] = &[
    ("ALCH addiction_spel", Stat { nonzero: 1, changed: 0, res_before: 1, res_after: 1 }),
    ("ALCH consume_sound", Stat { nonzero: 11, changed: 1, res_before: 10, res_after: 11 }),
    ("ALCH drop_sound", Stat { nonzero: 3, changed: 0, res_before: 3, res_after: 3 }),
    ("ALCH pickup_sound", Stat { nonzero: 3, changed: 2, res_before: 1, res_after: 3 }),
    ("ASPC ambient_sound", Stat { nonzero: 10, changed: 7, res_before: 3, res_after: 10 }),
    ("BPTD part.debris", Stat { nonzero: 68, changed: 12, res_before: 0, res_after: 0 }),
    ("BPTD part.explosion", Stat { nonzero: 68, changed: 0, res_before: 68, res_after: 68 }),
    ("BPTD ragdoll", Stat { nonzero: 9, changed: 9, res_before: 0, res_after: 9 }),
    ("CLMT weather", Stat { nonzero: 11, changed: 8, res_before: 3, res_after: 11 }),
    ("CREA body_part_data", Stat { nonzero: 373, changed: 119, res_before: 254, res_after: 373 }),
    ("CREA combat_style", Stat { nonzero: 362, changed: 86, res_before: 276, res_after: 362 }),
    ("CREA death_item", Stat { nonzero: 230, changed: 96, res_before: 134, res_after: 230 }),
    ("CREA destructible.explosion", Stat { nonzero: 30, changed: 0, res_before: 30, res_after: 30 }),
    ("CREA enchantment", Stat { nonzero: 8, changed: 7, res_before: 1, res_after: 8 }),
    ("CREA factions", Stat { nonzero: 458, changed: 169, res_before: 318, res_after: 458 }),
    ("CREA impact_dataset", Stat { nonzero: 101, changed: 0, res_before: 101, res_after: 101 }),
    ("CREA items.item", Stat { nonzero: 533, changed: 146, res_before: 388, res_after: 533 }),
    ("CREA leveled_faction_list", Stat { nonzero: 196, changed: 106, res_before: 0, res_after: 0 }),
    ("CREA packages", Stat { nonzero: 873, changed: 141, res_before: 747, res_after: 873 }),
    ("CREA script", Stat { nonzero: 163, changed: 131, res_before: 40, res_after: 163 }),
    ("CREA sound_inherit_from", Stat { nonzero: 196, changed: 20, res_before: 176, res_after: 196 }),
    ("CREA sounds.sound", Stat { nonzero: 31, changed: 7, res_before: 24, res_after: 31 }),
    ("CREA spells", Stat { nonzero: 285, changed: 23, res_before: 262, res_after: 285 }),
    ("CREA template", Stat { nonzero: 298, changed: 195, res_before: 105, res_after: 298 }),
    ("CREA voice_type", Stat { nonzero: 252, changed: 116, res_before: 136, res_after: 252 }),
    ("EFFECT effect_id (ALCH)", Stat { nonzero: 38, changed: 6, res_before: 32, res_after: 38 }),
    ("EFFECT effect_id (ENCH)", Stat { nonzero: 91, changed: 10, res_before: 81, res_after: 91 }),
    ("EFFECT effect_id (SPEL)", Stat { nonzero: 66, changed: 20, res_before: 46, res_after: 66 }),
    ("EXPL data.impact_dataset", Stat { nonzero: 31, changed: 0, res_before: 31, res_after: 31 }),
    ("EXPL data.light", Stat { nonzero: 60, changed: 1, res_before: 59, res_after: 60 }),
    ("EXPL data.sound1", Stat { nonzero: 72, changed: 3, res_before: 69, res_after: 72 }),
    ("EXPL data.sound2", Stat { nonzero: 54, changed: 0, res_before: 54, res_after: 54 }),
    ("EXPL enchantment", Stat { nonzero: 14, changed: 11, res_before: 3, res_after: 14 }),
    ("EXPL image_space_modifier", Stat { nonzero: 52, changed: 6, res_before: 46, res_after: 52 }),
    ("EXPL placed_object", Stat { nonzero: 8, changed: 8, res_before: 0, res_after: 8 }),
    ("FACT relations.target", Stat { nonzero: 181, changed: 100, res_before: 92, res_after: 181 }),
    ("IDLE parent", Stat { nonzero: 329, changed: 267, res_before: 80, res_after: 329 }),
    ("IDLE prev_sibling", Stat { nonzero: 239, changed: 211, res_before: 45, res_after: 239 }),
    ("IPCT decal_texture", Stat { nonzero: 6, changed: 0, res_before: 0, res_after: 0 }),
    ("IPCT sound", Stat { nonzero: 8, changed: 4, res_before: 4, res_after: 8 }),
    ("IPDS impact_sounds", Stat { nonzero: 54, changed: 30, res_before: 24, res_after: 54 }),
    ("LVLC entries", Stat { nonzero: 262, changed: 184, res_before: 79, res_after: 262 }),
    ("LVLI entries", Stat { nonzero: 755, changed: 336, res_before: 419, res_after: 755 }),
    ("MGEF data.associated_item", Stat { nonzero: 32, changed: 25, res_before: 8, res_after: 32 }),
    ("MGEF data.casting_sound", Stat { nonzero: 5, changed: 0, res_before: 5, res_after: 5 }),
    ("MGEF data.effect_shader", Stat { nonzero: 4, changed: 2, res_before: 2, res_after: 4 }),
    ("MODEL script", Stat { nonzero: 364, changed: 294, res_before: 80, res_after: 364 }),
    ("NAVM cell_form_id", Stat { nonzero: 1535, changed: 945, res_before: 845, res_after: 1535 }),
    ("NAVM door_ref", Stat { nonzero: 372, changed: 280, res_before: 22, res_after: 0 }),
    ("NAVM target_navmesh", Stat { nonzero: 17836, changed: 12374, res_before: 5782, res_after: 17803 }),
    ("NOTE content.topic", Stat { nonzero: 60, changed: 49, res_before: 1, res_after: 0 }),
    ("NOTE quest", Stat { nonzero: 58, changed: 46, res_before: 22, res_after: 58 }),
    ("NOTE speaker", Stat { nonzero: 60, changed: 49, res_before: 12, res_after: 60 }),
    ("NPC class", Stat { nonzero: 1089, changed: 2, res_before: 1087, res_after: 1089 }),
    ("NPC combat_style", Stat { nonzero: 356, changed: 0, res_before: 356, res_after: 356 }),
    ("NPC death_item", Stat { nonzero: 299, changed: 142, res_before: 159, res_after: 299 }),
    ("NPC eyes", Stat { nonzero: 427, changed: 30, res_before: 397, res_after: 427 }),
    ("NPC factions", Stat { nonzero: 2370, changed: 891, res_before: 1497, res_after: 2370 }),
    ("NPC hair", Stat { nonzero: 631, changed: 0, res_before: 631, res_after: 631 }),
    ("NPC head_parts", Stat { nonzero: 594, changed: 0, res_before: 594, res_after: 594 }),
    ("NPC inventory.item", Stat { nonzero: 2713, changed: 1012, res_before: 1704, res_after: 2713 }),
    ("NPC race", Stat { nonzero: 1089, changed: 208, res_before: 881, res_after: 1089 }),
    ("NPC script", Stat { nonzero: 432, changed: 240, res_before: 201, res_after: 432 }),
    ("NPC spells", Stat { nonzero: 22, changed: 9, res_before: 13, res_after: 22 }),
    ("NPC template", Stat { nonzero: 842, changed: 457, res_before: 276, res_after: 681 }),
    ("NPC voice_type", Stat { nonzero: 1089, changed: 436, res_before: 653, res_after: 1089 }),
    ("PROJ data.explosion", Stat { nonzero: 38, changed: 27, res_before: 13, res_after: 38 }),
    ("PROJ data.muzzle_flash_light", Stat { nonzero: 27, changed: 7, res_before: 20, res_after: 27 }),
    ("PROJ data.sound", Stat { nonzero: 12, changed: 8, res_before: 4, res_after: 12 }),
    ("PROJ destructible.explosion", Stat { nonzero: 12, changed: 2, res_before: 10, res_after: 12 }),
    ("PWAT water", Stat { nonzero: 9, changed: 5, res_before: 4, res_after: 9 }),
    ("RACE default_hair", Stat { nonzero: 16, changed: 0, res_before: 16, res_after: 16 }),
    ("RACE eyes", Stat { nonzero: 24, changed: 10, res_before: 14, res_after: 24 }),
    ("RACE hairs", Stat { nonzero: 329, changed: 0, res_before: 329, res_after: 329 }),
    ("RACE older_race", Stat { nonzero: 4, changed: 0, res_before: 4, res_after: 4 }),
    ("RACE voice_types", Stat { nonzero: 16, changed: 0, res_before: 16, res_after: 16 }),
    ("RACE younger_race", Stat { nonzero: 4, changed: 0, res_before: 4, res_after: 4 }),
    ("REGN objects.object", Stat { nonzero: 9, changed: 9, res_before: 0, res_after: 9 }),
    ("REGN sounds.sound", Stat { nonzero: 128, changed: 47, res_before: 81, res_after: 118 }),
    ("REGN weathers.global", Stat { nonzero: 4, changed: 4, res_before: 0, res_after: 4 }),
    ("REGN weathers.weather", Stat { nonzero: 10, changed: 8, res_before: 2, res_after: 10 }),
    ("REGN worldspace", Stat { nonzero: 25, changed: 18, res_before: 7, res_after: 25 }),
    ("RGDL body_part_data", Stat { nonzero: 10, changed: 9, res_before: 1, res_after: 10 }),
    ("RGDL xnam", Stat { nonzero: 10, changed: 9, res_before: 1, res_after: 10 }),
    ("TACT destructible.explosion", Stat { nonzero: 3, changed: 0, res_before: 3, res_after: 3 }),
    ("TACT loop_sound", Stat { nonzero: 2, changed: 0, res_before: 2, res_after: 2 }),
    ("TACT script", Stat { nonzero: 10, changed: 9, res_before: 1, res_after: 10 }),
    ("TACT script_id", Stat { nonzero: 10, changed: 9, res_before: 1, res_after: 10 }),
    ("TACT sound", Stat { nonzero: 2, changed: 0, res_before: 2, res_after: 2 }),
    ("TACT voice_type", Stat { nonzero: 28, changed: 23, res_before: 5, res_after: 28 }),
    ("WATR actor_effect", Stat { nonzero: 6, changed: 2, res_before: 4, res_after: 6 }),
    ("WATR sound", Stat { nonzero: 1, changed: 0, res_before: 1, res_after: 1 }),
    ("WEAP ammo_id", Stat { nonzero: 91, changed: 16, res_before: 75, res_after: 91 }),
    ("WEAP crdt.effect", Stat { nonzero: 43, changed: 0, res_before: 43, res_after: 43 }),
    ("WEAP dnam.projectile", Stat { nonzero: 104, changed: 46, res_before: 65, res_after: 104 }),
    ("WEAP drop_sound", Stat { nonzero: 75, changed: 0, res_before: 75, res_after: 75 }),
    ("WEAP pickup_sound", Stat { nonzero: 75, changed: 0, res_before: 75, res_after: 75 }),
    ("WEAP projectile_override", Stat { nonzero: 22, changed: 22, res_before: 0, res_after: 0 }),
    ("WEAP script_id", Stat { nonzero: 4, changed: 3, res_before: 1, res_after: 4 }),
    ("WTHR image_spaces", Stat { nonzero: 72, changed: 50, res_before: 22, res_after: 72 }),
    ("WTHR sounds.sound", Stat { nonzero: 18, changed: 7, res_before: 11, res_after: 18 }),
];

/// DLC パーツでは全値ゼロ (出現しても 0) のクラス。統計に現れたら
/// データ変化として失敗させる。
const ZERO_CLASSES: &[&str] = &[
    "NPC default_armor",
    "NPC default_outfit",
    "NPC ownership.owner",
    "CREA ownership.owner",
    "OTFT inventory",
    "MGEF data.light",
    "MGEF data.object_shader",
    "MGEF data.impact_data",
    "MGEF data.bolt_sound",
    "MGEF data.hit_sound",
    "MGEF data.area_sound",
    "MGEF counter_effect_ids",
    "HDPT extra_parts",
    "REGN grasses.grass",
    "REGN music",
    "CLMT global",
    "WATR related",
    "ALCH script_id",
    "EFFECT effect_id (INGR)",
];

fn load_part(order: &LoadOrder, idx: usize) -> EsmMasterContext {
    let plugin = &order.plugins()[idx];
    let mut reader = EsmReader::open(&plugin.path).unwrap();
    EsmMasterContext::load_from_reader(&mut reader).unwrap()
}

#[test]
fn s1311_census_resolution_counts() {
    if !Path::new(ESM_DIR).exists() {
        eprintln!("実データなし: スキップ");
        return;
    }
    let order = LoadOrder::discover(Path::new(ESM_DIR)).unwrap();
    let merged = EsmMasterContext::load_from_load_order(&order).unwrap();
    let union = union_keys(&merged);

    let mut stats: HashMap<&'static str, Stat> = HashMap::new();
    for idx in 1..order.plugins().len() {
        let part = load_part(&order, idx);
        for (tag, _key, vals) in collect(&part) {
            // TACT は 2 マップに同一レコードが入るため、センサスは
            // tact_map 側だけで数える (merged 実値テストは両方見る)。
            if tag == "tact_talk" {
                continue;
            }
            for (class, v) in vals {
                if v.0 == 0 {
                    continue;
                }
                let g = order.globalize(idx, v).unwrap_or(v);
                let st = stats.entry(class).or_default();
                st.nonzero += 1;
                st.changed += (g != v) as usize;
                let (rb, ra) = match class {
                    "NAVM cell_form_id" => (
                        merged.cell_index.cell(v).is_some(),
                        merged.cell_index.cell(g).is_some(),
                    ),
                    "REGN worldspace" => (
                        merged.cell_index.worldspace(v).is_some(),
                        merged.cell_index.worldspace(g).is_some(),
                    ),
                    _ => (union.contains(&v), union.contains(&g)),
                };
                st.res_before += rb as usize;
                st.res_after += ra as usize;
            }
        }
    }

    let (mut tn, mut tc, mut tb, mut ta) = (0usize, 0usize, 0usize, 0usize);
    let mut names: Vec<&&str> = stats.keys().collect();
    names.sort();
    for name in &names {
        let st = &stats[*name];
        eprintln!(
            "{name:34} nonzero={:6} changed={:6} res {:6} -> {:6}",
            st.nonzero, st.changed, st.res_before, st.res_after
        );
        tn += st.nonzero;
        tc += st.changed;
        tb += st.res_before;
        ta += st.res_after;
    }
    eprintln!("TOTAL nonzero={tn} changed={tc} res {tb} -> {ta}");

    for (class, expect) in TABLE {
        let got = stats.get(class).copied().unwrap_or_default();
        assert_eq!(
            &got, expect,
            "クラス {class} のセンサス実測が固定値と一致すること"
        );
    }
    for class in ZERO_CLASSES {
        let got = stats.get(class).copied().unwrap_or_default();
        assert_eq!(
            got,
            Stat::default(),
            "クラス {class} は DLC パーツで全値ゼロのはず"
        );
    }
    // テーブル外のクラスが現れたら棚卸しの前提が変わった合図。
    for class in stats.keys() {
        assert!(
            TABLE.iter().any(|(c, _)| c == class) || ZERO_CLASSES.contains(class),
            "未登録クラス {class} が統計に出現"
        );
    }
}

#[test]
fn s1311_merged_values_are_globalized_part_values() {
    if !Path::new(ESM_DIR).exists() {
        eprintln!("実データなし: スキップ");
        return;
    }
    let order = LoadOrder::discover(Path::new(ESM_DIR)).unwrap();
    let merged = EsmMasterContext::load_from_load_order(&order).unwrap();

    // 期待値: 全プラグインのパーツを順に全体化し、後勝ちで重ねる。
    let mut expected: HashMap<(&'static str, FormId), Vals> = HashMap::new();
    for idx in 0..order.plugins().len() {
        let part = load_part(&order, idx);
        for (tag, key, vals) in collect(&part) {
            let gkey = order
                .globalize(idx, key)
                .expect("パーツキーが全体化できること");
            let gvals: Vals = vals
                .iter()
                .map(|(c, v)| (*c, order.globalize(idx, *v).unwrap_or(*v)))
                .collect();
            expected.insert((tag, gkey), gvals);
        }
    }

    let mut seen = 0usize;
    for (tag, key, vals) in collect(&merged) {
        let exp = expected
            .get(&(tag, key))
            .unwrap_or_else(|| panic!("merged にのみ存在するレコード: {tag} {key:?}"));
        assert_eq!(
            &vals, exp,
            "{tag} {key:?} の S13-11 フィールド列が全体化済みパーツ値と一致すること"
        );
        seen += 1;
    }
    assert_eq!(
        seen,
        expected.len(),
        "パーツ側の対象レコードが全て merged に存在すること"
    );
}
