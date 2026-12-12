# Phase 7 — Combat & V.A.T.S. runtime — STATUS

Lane started 2026-12-04 (JST). Base: port/main @ abb0141 (A:\Project\OpenFallout3).
Working copy: A:\Project\openfo3-p7, branch port/p7-combat-vats from abb0141. Local commits only, no push.
Owner pre-authorization in force (proceed without stopping; git/cargo/edits in this project's own worktrees pre-authorized). Runtime flags on the project's own output: note here and CONTINUE.

## Scope
Repo has ZERO combat code. Implement the original's combat resolution from canon (Ghidra combat/VATS cluster 1,042 fns; Phase 4 record parsers CSTY/BPTD/IPCT/IPDS/PROJ/EXPL):
- Attack resolution: hit determination, damage computation (weapon DATA, ammo, condition, distance falloff), body-part targeting via BPTD with IPCT/IPDS effect selection, criticals, limb crippling.
- Projectiles from PROJ (speed/gravity/range); explosions from EXPL (radius, falloff, force).
- CSTY influence on actor combat decisions at the level data+binary evidence supports.
- V.A.T.S.: AP costs, per-body-part hit chance, targeting model — formula-level fidelity from the binary.
- Where inputs live in unported systems (full actor sim), implement the resolution core against narrow state interfaces; seams counted + named, never faked.

## Verification bar
Formula/spec differential tests: each formula tested against an independent re-derivation from the extracted spec + real record data; scenario grids over real records (weapon × body part × distance). cargo test green on base (149) + new tests. State plainly what is headless-verified vs modelled-but-unproven without the running game.

## Log
- Read PLAN.md Phase 7, COMPARISON.md gap #5 (+ §1/§3 combat rows), partA-ghidra.md combat cluster notes (1,042 fns; VATS ×189 strings; landmarks UIVATSEnterFail / UIVATSInsufficientAP / ProjectileNode), PHASE4-STATUS.md (PROJ DATA 68B / EXPL DATA 52B / IPCT DATA 24B+DODT / IPDS per-material table / CSTY CSTD 92B+CSAD/CSS D / BPTD BPND layout pinned), INTEGRATION2-STATUS.md (port/main @ abb0141, 149 tests green).
- PC working copy READY: A:\Project\openfo3-p7 = clone --local of A:\Project\OpenFallout3 @ abb0141, origin re-pointed to GitHub, identity set, branch port/p7-combat-vats, tree clean. A: free fine.
- Probe 1 (p7_probe1.py, all 6 ESMs / Fallout3.esm dumps): **WEAP DATA is 15 bytes** (Value i32, Health i32, Weight f32, Damage i16, ClipSize u8) — **the repo's WeapRecord DATA parse (Oblivion-style ≥28B layout copied from OpenMW ESM4) NEVER fires on real data: every weapon's damage/value/weight/clip currently reads 0.** Existing code proven wrong by canon; fixing equipment.rs is in-scope for this phase. DNAM=136B, CRDT=16B, VNAM=4B on all 301 WEAP.
- ARMO: DATA 12B (Value/Health/Weight), DNAM 4B = DR×100 (leather 2400→24, combat 3200→32, power 4000→40 ✓ known DRs).
- GMST constants captured (probe1 TSV): fDamageSkillBase .5 / fDamageSkillMult .5; fDamageGunWeapCondBase .66 / Mult .34; fDamageMeleeWeapCondBase .5 / Mult .5; fAVDActionPointsBase 65 / Mult 2 (AP=65+2·AGI); fAVDMeleeDamageStrengthMult .5; fAVDUnarmedDamageBase .5 / Mult .05; fMaxArmorRating 85; fArmorRatingBase .2 / Max 1.0; fDamageToArmorPercentage .35; fDamageToWeapon{ Gun .03, Energy .04, Melee .05, Launcher .06 }; gun spread: fGunSpreadSkillBase .5 / SkillMult -.005 / ArmBase .5 / ArmMult -.5 / CrouchMult -.4 / Cond 0 / Run 0; VATS: fVATSDistanceFactor 2, fVATSSpreadMult .5, fVATSRangeSpreadMax 3, fVATSRangeSpreadUncertainty .7, fVATSPlayerDamageMult .1, fVATSDamageToWeaponMult 5; AP class costs: Pistol 20 / Rifle 25 / Launcher 40 / Grenade 35 / Mine 10 / 1HMelee 15 / 2HMelee 30 / Unarmed 22; power attack dmg ×2 (stand ×3), AP ×1.5; fCombatPlayerLimbDamageMult .5; block: fBlockMax .7 / fBlockSkillMult 2.
- Probe 2 (DNAM statistical decode, 297 weapons with 136B DNAM): @0 u32 = animation type (0 H2H, 1 melee1H, 2 melee2H, 3 pistol, 5/6 rifles, 8 auto2H, 9 flamer, 10 grenade, 11 mine, 12 bottlecap mine); @4 f32 anim mult; @8 f32 reach; @12 u32 flags; @16 f32 min spread (sniper 0, assault 1.5, 10mm .5, shotgun 6-7, flamer 12); @20 f32 max spread (sniper 1, assault 4, 10mm .5/3, shotgun 5-10, flamer 15); @44/@48 f32 range-like pair (sniper 800/5900, 10mm 256/768, assault 256/1024); @68 f32 = per-weapon VATS AP cost (10mm 17, assault 23, sniper 38, knife 17-20, sledge 38, gatling 30 — matches known in-game AP costs; GMST class values are the fallback class defaults); @36/@40 formid-like pair (projectile-related, unpinned); @24/@28, @52..@132 tail = fire-rate/animation/VATS-camera fields, mostly not resolution inputs (pin only what combat math consumes).

## RE findings (2026-12-04, Ghidra canon — Fallout3.exe v1.7.0.3)

- GMST table: .data array of {f32 value; name*; desc*} entries (622+ entries). **Value slot = name pointer address − 4.** Live value = Fallout3.esm GMST if present, else the exe static default. (Verified by statics: fVATSMaxChance slot = 95.0, fVATSDistanceFactor slot = 2.0 = ESM, arm pairs 0.2/0.8.)
- Universal factor pattern in code: `factor = Base + Mult * x` (Mult slot read as coefficient, Base slot as constant).
- Damage core (FUN_00583a40 paper damage / FUN_00583cb0 expected-damage evaluator):
  base = WEAP.DATA damage (u16) * fDamageWeaponMult (1.0, no ESM override)
       + ammo bonus: (fDamageGunWeapCondBase 0.66 + fDamageGunWeapCondMult 0.34 * cond) * ammo_field_78 (FUN_005838a0)
  skill factor = fDamageSkillBase (0.5) + fDamageSkillMult (0.5) * (skill/100) [* armFactor for melee/unarmed]
  cond factor (guns) = 0.66 + 0.34*cond; (melee) = fDamageMeleeWeapCondBase 0.5 + Mult 0.5 * cond; (thrown 10/11) = 1.0
  armFactor = fDamageArmConditionBase (0.2) + fDamageArmConditionMult (0.8) * armUsability; armUsability = ((LeftAttackCond>0)+(RightAttackCond>0)) * 0.5 (FUN_00582b90)
  unarmed bonus = GetAV(UnarmedDamage=56); melee bonus = GetAV(MeleeDamage=17)
  result = ((ammoBonus + base) * skillFactor * condFactor * externalMult + avBonus) [* autoWeaponFactor]
- AV enum (cross-anchored): 5..11 SPECIAL, 12 AP, 14 CritChance, 16 Health, 17 MeleeDamage, 18 DamageResistance, 25 PerceptionCondition (head), 26 EnduranceCondition (torso), 27/28 Left/RightAttackCondition, 29/30 Left/RightMobilityCondition, 31 BrainCondition, 32..45 skills (45 = Unarmed), 56 UnarmedDamage.
- Weapon skill AV: stored on in-memory weapon obj +0x15c (FUN_0073b220); record-side derivation is a seam.
- VATS chance (FUN_005830a0, has debug strings naming intermediates):
  melee/unarmed: 100% if distance <= fMeleeRange-ish GMST else 0.
  thrown (type 10/11): rangeOdds = 1 - clamp01((dist - fVATSGrenadeTargetMelee... see spec) / (maxRange*ThrownMult - ...)); chance = fVATSGrenadeChanceMult * (rangeOdds + armFactor * ((1 - fVATSMeleeChanceMult... ) + skill * fVATSSkillFactor / 100)) * 100; armFactor uses fVATSMeleeArmCondition pair (0.2/0.8).
  guns: baseChance = BPTD part to_hit byte (or 100 for destructible); spreadBlend = min(fVATSScreenPercentFactor,1)... [f60f00 slot] — param_9 (caller-supplied spread hit prob) blended: (mult*p9 + (1-mult)); targetArea = (boundSize/3)^... (boundSize/[3.0]) * boundSize, halved-ish when close; rangeSpread = min(targetArea / (radius * pi), fVATSRangeSpreadMax=3.0); chance = baseChance * fVATSHitChanceMult (1.0) * spreadBlend * rangeSpread; stealth: *= fVATSStealthMult (0.5) when stealth flag; cap fVATSMaxChance (95); return /100.
  explosion-projectile weapons: 0 if distance > explosion radius field.
- Gun spread (FUN_00582c90): factors = skill (fGunSpreadSkillBase 0.5 + SkillMult -0.005 * skill), arm (fGunSpreadArmBase 0.5 + ArmMult -0.5 * armUsability... via 582b90), head penalty (fGunSpreadHeadBase 1.0 + HeadMult -1.0 * (PerceptionCond>0)), posture pairs: IronSights (1.0 / -0.65), Crouch (1.0 / -0.4), Walk (1.0 / 0.0), Run (1.0 / ESM 0.0), Drift (0.1 / slot), NPC arm pair (0.5 / 1.0). Final composition partially register-obscured — see spec seams.
- WEAP canon: DATA 15B (repo parser BUG: reads Oblivion 28B layout -> all weapon damage currently 0). DNAM 136B: @0 anim type, @4 anim mult, @8 reach, @12 flags, @16 min spread, @20 max spread, @36 projectile FormID, @44/@48 range pair (unpinned semantics), @68 VATS AP cost (verified vs known weapons). CRDT 16B: crit dmg @0, crit % mult @4, flag @8, crit effect @12. VNAM = sound level.
- AP: max AP = fAVDActionPointsBase 65 + fAVDActionPointsMult 2 * Agility. Per-weapon AP cost = DNAM @68; class fallbacks fActionPointsAttack* (Pistol 20, Rifle 25, Launcher 40, Grenade 35, Mine 10, 1HMelee 15, 2HMelee 30, Unarmed 22, Handle 20).
- EXPL: force/damage/radius pinned by data (frag 185/100/450; missile 450/150/450; nuke 550/1600/800). Falloff shape: binary probe pending (linear model to be labelled).
- CSTY: decision-input bytes/floats carried as data (dodge/strafe/block chance bytes etc. — semantics partially pinned by Phase 4 layout).

## Implementation progress (2026-12-04)
- Spec written: ~/workspace/openfallout3/PHASE7-SPEC.md (formulas + 12 named seams).
- fo3_esm changes (in A:\Project\openfo3-p7, branch port/p7-combat-vats):
  - equipment.rs REWRITTEN to canon: WEAP DATA 15B / DNAM 136B structured (anim type, spreads, projectile @36, range pair @44/48, VATS AP @68) / CRDT 16B / VNAM / NNAM; AMMO DATA 13B + ONAM. (Fixes the proven bug: all weapon stats read 0.)
  - reader.rs: read_gmst_map() + read_weapon_maps() added.
  - master.rs: EsmMasterContext gains gmst_map (EDID-keyed, later-plugin wins), weapon_map, ammo_map (globalized merge).
  - Workspace: crates/fo3_combat added.
- fo3_combat crate (new): settings (GMST two-layer resolution: ESM value else exe static default), state (ActorValues trait, WeaponAttack, BodyPartTarget, AV index constants), rng (seeded/scripted), damage (paper_damage FUN_00583a40, expected_damage FUN_00583cb0 core, arm_usability, condition/skill factors, DR, resolve_hit with crit + limb), hit (VATS chance FUN_005830a0 all three paths, spread factor assembly), vats (AP), projectile (PROJ flight/drop/range/tracer), explosion (EXPL linear-falloff model), style (CSTY decision profile).
- Verification: independent Python golden generator (tests/golden_gen.py, own ESM parser, spec-only) over the full GOTY load order: 299 unique weapons globalized. Golden TSVs generated (paper damage 299x9 grid; VATS AP + chance 299x4). Rust real-data test compares all rows.
- cargo test -p fo3_esm -p fo3_combat running on PC (log: A:\Project\openfo3-re\staging\p7-build.log).

## Final results (2026-12-04)
- Commit: e95069f on port/p7-combat-vats in A:\Project\openfo3-p7 (local only, NOT pushed). 19 files, +6313/-38. Base abb0141.
- Full workspace cargo test on PC: 175 passed / 0 failed (base 149 + 26 new: 23 fo3_combat unit + 3 golden real-data).
- Golden differentials PASS: independent Python re-derivation from PHASE7-SPEC.md over the full GOTY load order (299 unique weapons globalized) vs the Rust implementation — paper damage 299x9 grid (skill 0/50/100 x cond 0/0.5/1), VATS AP cost + hit chance 299x4 grid (distance 500/2000 x spread radius 10/60), all rows within 1e-3 tolerance. Parser anchors verified (assault rifle dmg 8/clip 24, sniper dmg 40/AP 38, 10mm pistol dmg 9). Real GMST map assertions pass (fDamageSkillBase 0.5, fDamageGunWeapCondMult 0.34).
- Two pre-existing parser bugs proven against canon and fixed: WEAP DATA layout (all weapon stats read 0), AMMO DATA layout.
- Headless-verified: all damage factors (paper + expected core), VATS chance (gun/thrown/melee), AP costs/max AP, DR cap, arm usability, spread factor assembly inputs, PROJ flight math, parser anchors, full-population golden grids.
- Modelled-but-unproven (12 seams S1-S12 in fo3_combat/src/lib.rs docs): ammo +0x78 field identity (S1, provider=AMMO speed), skill-AV derivation table (S2), gun arm factor (S3), perk hook (S4), DPS tail normalization (S5), crit composition (S6), limb pool model (S7), wear rates (S8), spread final assembly + drift (S9), VATS distance scaling/spread radius inputs (S10), explosion falloff shape = linear model (S11), CSTY byte semantics (S12). These need the running actor/world simulation (later phases) or deeper RE to close.
- Environment notes: mise exec cannot launch cargo in SSH session 0 (used C:\Users\metal\.cargo\bin\cargo.exe directly, rust 1.100.1). /tmp on the VM was wiped mid-lane by a sandbox refresh; the PC tree is the source of truth (all sources committed there).
