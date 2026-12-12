# Phase 10a — Effects Stack (SPEL/MGEF/ENCH/EFSH) — STATUS

Lane started 2026-12-04 ~08:12 JST. Base: port/main @ 84cf378. Branch: port/p10a-effects in A:\Project\openfo3-p10a. Local commits only, NO push.

## Before numbers (from Phase 0 census, phase0_subrecords.json)
- SPEL 207 records — ✕ absent. Subrecords: EDID 207, FULL 187, SPIT 207, EFID 335 occ, EFIT 335 occ, CTDA 80 occ (31 records)
- MGEF 202 records — ✕ absent. EDID 202, FULL 201, DESC 202, DATA 202, MODL 2
- ENCH 139 records — ✕ absent. EDID 139, FULL 127, ENIT 139, EFID 239 occ, EFIT 239 occ, CTDA 22 occ (14 records)
- EFSH 68 records — ✕ absent. EDID 68, ICON 68, ICO2 68, NAM7 61, DATA 68
- ALCH 83 records — typed but DROPS its effect list: EFID 231 occ + EFIT 231 occ dropped, plus OBND 83, ETYP 83, CTDA 77, MODT 70 dropped (audit-subrecords.md)
- INGR 1 record — ✕ absent. EDID, ETYP, DATA, ENIT, EFID 1, EFIT 1

## Progress log
- 08:12 lane start; read PLAN.md Phase 10, COMPARISON.md, audit. Effects family confirmed as above.
- Clone A:\Project\openfo3-p10a @ 84cf378, branch port/p10a-effects created, tree clean.
- RE probes 1–5 (PC staging p10a-probe*.py): layouts pinned from real data —
  - EFIT = 20B {magnitude i32, range u32, area u32, duration u32, actor_value i32}; effect list framing EFID→EFIT→CTDA* per item; EFID==EFIT counts reconcile with Phase 0 census (SPEL 335, ENCH 239, ALCH 231, INGR 1).
  - SPIT = 16B {type u32 (0=Spell,4=Ability,5=Poison,10=Addiction...), cost u32 = 0 in all 207, level u32 = 0 in all 207, flags u8 @12 + 3 junk bytes}.
  - MGEF DATA = 72B: flags u32 @0, base_cost f32 @4 (=0.0 in all 202), associated_item FormID @8 (SCPT for script effects), school i32 @12 (=-1 always), resist_av i32 @16, counter_count u16 @20 (+u16 filler), light FormID @24, projectile_speed f32 @28 (=1.0 always), effect_shader EFSH @32, object_shader EFSH @36, impact slot @40 (0), f32 @44 (0), cast_sound SOUN @48, bolt @52 / hit @56 / area @60 sound slots (0), archetype i32 @64 (0=ValueModifier, 1=Script, 24/31/34 = Paralysis/CureAddiction/StimpakRestore exemplars), actor_value i32 @68 (the AV the archetype modifies; -1 none).
  - ENCH ENIT = 16B {type u32 (2=Weapon, 3=Apparel — perfect EDID correlation), charge u32 = 0, cost u32 = 0, flags u8 @12 + 3 junk}.
  - ALCH ENIT = 20B {value i32, flags u8 @4 (1=addictive chem, 3=food, 5=med in samples) + CDCDCD, addiction_spel FormID @8 (resolves SPEL), addiction_chance f32 @12 (0/0.05/0.1/0.2), consume_sound FormID @16 (resolves SOUN 81/83)}.
  - INGR ENIT = 8B {value i32, flags u8 + CDCDCD}.
  - EFSH DATA = variable 224–308B (308 canonical, 56/68): flags u8 @0 + filler, membrane block @4..92 (blend 5/1/3 + RGBA @16 + 18 f32), particle block @92.. (header dwords 2|6,5,1,4,2|6 + params); shorter forms are truncated tails of the same layout.
  - MGEF flags bits (correlation): 0x1 Hostile, 0x4 Detrimental flip value-modifier sign; ChemInc (0x72) vs AddictRed (0x76) share archetype 0 — sign comes from Detrimental.
- Probes 6–8 (arbitration): EFIT field order CORRECTED to {magnitude i32 @0, area u32 @4, duration u32 @8, range u32 @12 (0=Self/1=Touch), actor_value i32 @16} — durations at @8 (chems 240 s, addiction timer 108000 s), @4 nonzero only twice (30 = Glowing One burst area), @12 only 0/1. SPEL type counts {0:54, 1:5, 4:131, 5:7, 10:10}. EFSH: ICO2 always present (68), NAM7 61.
- Probe 9: FireDamage EFIT AV and base-game MGEF AV both 16 (an earlier -1 reading was a DLC override row). DamageHealth/RestoreHealth AV 16 everywhere.
- Code complete locally (~/workspace/openfallout3/p10a-code/, p10a-src/): records/effect_list.rs (EFID→EFIT→CTDA builder), mgef.rs, spel.rs, ench.rs, efsh.rs, ingr.rs; misc_items.rs ALCH extended (ENIT 20B full: value/flags/addiction_spel/addiction_chance/consume_sound + effect list + OBND/ETYP/MODT; old alch_flags u32 read flags byte + CDCDCD filler as one u32 — bug, removed); effects.rs semantics module (resolve_effects, classify, AppliedEffects apply/tick/remove_all, apply_ingestible with addiction roll, apply_apparel_enchantment, is_script_effect; CTDA gating injected as a closure because fo3_esm cannot depend on fo3_script); types.rs +REC_SPEL/MGEF/ENCH/EFSH/INGR; records/mod.rs, reader.rs read_effect_maps, master.rs 6 maps + merge, lib.rs exports; tests/real_effects_test.rs (8 tests: totals, 806-item resolution census + 179 conditions, MGEF invariants + shader refs, EFSH shapes, classification exemplars, Stimpak shape, Buffout ingestion scenario, ALCH addiction/sound census).
- classify() layer rule (data-derived, documented as a model not an exe proof): archetype!=0 → seam; AV = EFIT.av else MGEF.av; AV 62..=71 (script variables) → seam; Hostile → DamagePool +mag; Detrimental → ModifierPool −mag; no Recover bit → DamagePool −mag (restore); else ModifierPool +mag.
- Next: ship to PC as CRLF, cargo test, harness-p10a esm 0/0, commit.
- KEY FINDING (probes 10–12): 8 of 806 effect items do NOT resolve — all are EFID 0x0000014F in 8 vanilla Fallout3.esm ALCH (Buffout, Jet, Mentats, Psycho, Morphine, AntNectar, MS09Ultrajet, MS05NukaColaQtm), magnitude 30 / duration 108000 / AV -1. FormID 0x14F exists NOWHERE in the 6 shipped ESMs (neighbours: 0x14E RestoreHealth MGEF, 0x14B FireDamage). It is a dangling reference in the original data itself; the port preserves the item and counts it unresolved (never silently dropped). Addiction is driven by ENIT addiction_spel + chance (verified: Buffout → WithdrawalBuffout SPEL, ST-1/EN-1/AddictionEFFECT items).
- CORRECTION to an earlier assumption: the "AV 71 addiction timer MGEF" does not exist. AV 71 targets are real but different: AddictionEFFECT MGEF (av68=71, archetype 0) and 10 EFIT items with AV 71. The AV62..=71 special-case seam was REMOVED from classify() — no evidence the engine special-cases Variable AVs; they pool-apply like any AV.
- Probe artifacts corrected by the Rust globalize path: ALCH consume sounds = 82 present, 82 resolve (Python low-24-bit matching had said 81).
- cargo test -p fo3_esm: lib 66 passed (base fo3_esm lib was 57 → +9 new unit tests... measured below at workspace level), real_effects_test 8/8 passed.
- Harness diff-harness-p10a (path deps → openfo3-p10a; typed_parse arms + consumed sets added for SPEL/MGEF/ENCH/EFSH/INGR, ALCH set extended): esm mode over all 6 ESMs (932,168 records walked per type): SPEL 207 ok / 0 err / 0 dropped; MGEF 202 / 0 / 0; ENCH 139 / 0 / 0; EFSH 68 / 0 / 0; ALCH 83 / 0 / 0 (was dropping 775 occurrences); INGR 1 / 0 / 0.
- FULL WORKSPACE: cargo test 247 passed / 0 failed / 1 ignored (pre-existing fo3_render doctest) = base 229 + 18 new (10 unit + 8 real-data).
- COMMITTED: bc90189 on port/p10a-effects (14 files, +2238/-37), local only, NO push. Tree clean.
- Phase 10a COMPLETE. Unproven (stated plainly): classify() layer/sign rule is a data-correlated model, not reverse-engineered from the exe's ActiveEffect code; script archetype (1) and special archetypes (24 Paralysis / 31 CureAddiction / 34 RestoreHealthStimpak) are counted seams, not implemented; EFSH membrane/particle inner field naming is structural (pixel semantics = 10c); effect sounds/shaders resolve as data only (playback/render = Phase 11/10c); no running-game verification of any effect behaviour.
