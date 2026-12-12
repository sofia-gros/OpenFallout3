# Phase 7 — Combat & V.A.T.S. specification (canon-derived)

Source of truth: Fallout3.exe v1.7.0.3 (Ghidra project `fallout3`) + Fallout3.esm real data.
Key functions: FUN_00583a40 (paper damage), FUN_00583cb0 (expected-damage evaluator),
FUN_005838a0 (ammo bonus), FUN_00582b90 (arm usability), FUN_00582c90 (gun spread),
FUN_005830a0 (VATS chance; contains debug format strings naming its intermediates),
FUN_005843d0 (display-damage wrapper), FUN_0073b220 (weapon skill AV = *(weapon+0x15c)).

## GMST addressing (critical)
The exe holds settings in a .data table of 12-byte entries {f32 value; const char* name; void* desc}.
**The value slot for the name pointer at address N is at N-4** (entries are laid out
value-first). Live value = Fallout3.esm GMST record when present, else the exe static default.
Code pattern throughout: `factor = Base + Mult * x` where the Mult slot is read as the
coefficient and the Base slot as the additive constant.

Live values used below are the Fallout3.esm values; exe statics are listed in
`crates/fo3_combat/src/settings.rs` as fallbacks.

## Actor values (indices cross-anchored: BPTD part AVs, code call sites)
5..11 SPECIAL (5=Strength, 6=Perception, 7=Endurance, 8=Charisma, 9=Intelligence,
10=Agility, 11=Luck), 12=ActionPoints, 14=CritChance, 16=Health, 17=MeleeDamage,
18=DamageResistance, 25=PerceptionCondition (head), 26=EnduranceCondition (torso),
27=LeftAttackCondition, 28=RightAttackCondition, 29=LeftMobilityCondition,
30=RightMobilityCondition, 31=BrainCondition, 32..45 skills (32=Barter, 33=BigGuns,
34=EnergyWeapons, 35=Explosives, 36=Lockpick, 37=Medicine, 38=MeleeWeapons, 39=Repair,
40=Science, 41=SmallGuns, 42=Sneak, 43=Speech, 44=Throwing, 45=Unarmed), 56=UnarmedDamage.

## Weapon record canon (Fallout3.esm measured, 301 WEAP / 33 AMMO)
- WEAP DATA = 15 bytes: Value i32, Health i32, Weight f32, Damage i16, ClipSize u8.
  (The repo previously parsed the Oblivion 28-byte layout -> all weapon stats read 0. BUG, fixed.)
- WEAP DNAM = 136 bytes (4 records have 120/124-byte variants):
  @0 u32 animation type (0 unarmed, 1 melee 1H, 2 melee 2H, 3 pistol, 5/6 rifle,
  8 automatic 2H, 9 flamer, 10 grenade, 11 mine, 12 bottlecap mine),
  @4 f32 animation multiplier, @8 f32 reach, @12 u32 flags,
  @16 f32 min spread, @20 f32 max spread, @24 f32 (unpinned), @28 u32, @32 u32,
  @36 FormID projectile (PROJ), @40 u32 (unpinned), @44 f32 range_min, @48 f32 range_max,
  @68 f32 VATS AP cost (verified: 10mm pistol 17, assault rifle 23, sniper 38,
  missile launcher 55, flamer 50).
- WEAP CRDT = 16 bytes: crit damage u16 @0, crit chance % mult f32 @4, byte @8, crit effect FormID @12.
- WEAP VNAM = sound level u32. NNAM = projectile override FormID.
- AMMO DATA = 13 bytes: Speed f32, Flags u32, Value i32, tail byte @12 (semantics unpinned).
  AMMO ONAM = short name string.

## Damage — paper damage (FUN_00583a40)
```
base        = WEAP.damage * fDamageWeaponMult                       (1.0)
ammo_bonus  = (fDamageGunWeapCondBase + fDamageGunWeapCondMult*cond) * ammo_field
              = (0.66 + 0.34*cond) * ammo_field                     [FUN_005838a0; guns pair always]
cond_factor = type 1|2 (melee):  fDamageMeleeWeapCondBase + Mult*cond = 0.5 + 0.5*cond
              type 10|11 (thrown): 1.0
              type 0 (unarmed weapon): fists form -> 1.0; else rng2 + rng1*cond
              else (guns):       0.66 + 0.34*cond
av_bonus    = type 1|2: AV[17] (MeleeDamage); type 0 / no weapon: AV[56] (UnarmedDamage); else 0
arm_factor  = fDamageArmConditionBase + fDamageArmConditionMult * arm_usability
              = 0.2 + 0.8*u
skill_factor= type == 0 or no weapon: arm_factor
              else: fDamageSkillBase + fDamageSkillMult * 0.01 * skill * arm'
              = 0.5 + 0.5 * (skill/100) * arm'   (arm' = arm_factor for melee,
              1.0 for guns — seam S-gun-arm-factor)
damage      = ((ammo_bonus + base) * skill_factor * cond_factor * external_mult + av_bonus)
              [* automatic-weapon perk factor — seam S-perk-hook]
```
No-weapon case: base = 1.0 * fDamageWeaponMult, cond_factor = 1.0, skill_factor = arm_factor.

## Damage — expected-damage evaluator (FUN_00583cb0, core)
```
base = WEAP.damage * fDamageWeaponMult + ammo_field (raw, if ammo present)
melee (1|2): base *= rng2 + rng1 * cond
guns:        base *= 0.66 + 0.34*cond
thrown(10|11): base = rng * ammo_field; local10 = 1.0
base *= fDamageSkillBase + fDamageSkillMult * (skill/100)        (no arm factor)
crit_expectation = AV[14] * 0.01 * local10 * CRDT.crit_damage    (local10 = cond; thrown: 1.0)
result_core = (base + crit_expectation) * projectiles_per_shot
```
The function's own return further divides by a per-difficulty fire-rate/reload
normalization (FUN_005837c0 / FUN_005836d0 table lookups) — DPS-display purpose;
seam S-dps-tail, not part of per-shot resolution.
Unarmed branch: (AV[56] * fUnarmedDamageMult + AV[45]/100 * fDamageSkillMult) / dps_mult,
dps_mult = fUnarmedNPCDPSMult (NPC) or fUnarmedCreatureDPSMult (creature) — same tail seam.

## Arm usability (FUN_00582b90)
Weapon types {0,2,5,6,7,8,9}: u = ((AV[27]>0) + (AV[28]>0)) * 0.5  (both arms)
Other types: u = (AV[28]>0) ? 1 : 0  (right arm only)

## Criticals (per-hit model on top of paper damage)
crit_chance% = AV[14] * CRDT.crit_chance_mult; on crit: damage += CRDT.crit_damage
(then part multiplier / DR apply). Composition seam S-crit-comp (expectation term in
FUN_00583cb0 pins chance*crit_damage as the expected contribution).

## Damage resistance
damage_after = damage * (1 - min(DR, fMaxArmorRating=85)/100). DR comes from armor
ARMO DNAM (DR x100 stored; e.g. leather 2400 -> 24). Armor wear / weapon wear rates:
fDamageToArmorPercentage 0.35; fDamageToWeapon{ Gun 0.03, Energy 0.04, Melee 0.05,
Launcher 0.06 } per hit, x fVATSDamageToWeaponMult (5.0) in VATS — rate seam S-wear.

## Limb / body part (BPTD)
part_damage = damage * part.damage_multiplier
limb pool   = max_health * part.health_percent / 100; crippled when accumulated >= pool
(seam S-limb-pool: pool semantics from BPTD field gloss).
Player limb damage x fCombatPlayerLimbDamageMult (0.5).
On kill by a hit on an explodable part: dismember roll vs iCombatDismemberPartChance (5%),
explode roll vs iCombatExplodePartChance (75%) — integer GMSTs (ESM values).

## Gun spread (FUN_00582c90) — factors pinned, assembly modelled (seam S-spread-assembly)
skill_f  = fGunSpreadSkillBase + fGunSpreadSkillMult * skill = 0.5 - 0.005*skill
arm_f    = fGunSpreadArmBase + fGunSpreadArmMult * u = 0.5 - 0.5*u
           (NPC attackers: fGunSpreadNPCArmBase 0.5 + fGunSpreadNPCArmMult 1.0 * x —
           branch condition in binary is state-dependent; exposed as a variant)
head_pen = fGunSpreadHeadBase + fGunSpreadHeadMult * (AV[25]>0) = 1.0 - 1.0*(AV[25]>0)
           -> 0 when head healthy, 1 when PerceptionCondition == 0 (crippled)
posture pairs (Base + Mult*flag): IronSights 1.0/-0.65, Crouch 1.0/-0.4 (ESM),
           Walk 1.0/0.0, Run 1.0/0.0 (ESM), Drift base 0.0/mult 0.1 (static)
assembly (MODEL): spread_deg = lerp(max_spread, min_spread, 1 - skill_f/0.5 ... )
           implemented as: base = min + (max-min) * (skill_f / fGunSpreadSkillBase)
           spread = base * arm_f * posture_product + head_pen, clamped >= 0.
Caller FUN_00701c60 caches per-weapon spread variants; mode 3 adds rng * spread + base.

## V.A.T.S. chance (FUN_005830a0)
Common tail: if stealth flag: chance *= fVATSStealthMult (0.5);
chance = min(chance, fVATSMaxChance=95); return chance/100.
Melee/unarmed: distance > fVATSMeleeMaxDistance -> 0; else chance = 100.
Thrown (type 10|11):
  if range_base * fVATSThrownWeaponRangeMult (2.0) < distance -> 0
  mod_max = range_base * fVATSGrenadeRangeMult (2.0); gap = mod_max - fVATSGrenadeRangeMin (128)
  range_odds = 1 - clamp01((distance - 128) / gap)
  arm = fVATSMeleeArmConditionBase + Mult * u = 0.2 + 0.8*u
  skill_calc = arm * ((1 - fVATSSkillFactor=1.0) + skill * fVATSGrenadeSkillFactor (0.4)/100)
  chance% = fVATSGrenadeChanceMult (1.0) * (range_odds + skill_calc) * 100
Guns (type 3..9):
  if weapon projectile has explosion and distance > explosion radius -> 0
  base_chance = part.to_hit_chance (percent) or 1.0 for destructible targets
  blend_m = min(fVATSScreenPercentFactor=1.0, 1.0); blend = blend_m*spread_prob + (1-blend_m)
  scaled_distance = distance * fVATSDistanceFactor (2.0)   [seam S-vats-dist: FUN_00c046e0 unidentified]
  target_area = destructible ? fVATSGrenadeTargetArea (1640)
              : (bound/3.0)*bound, and if 2*scaled_distance < bound: *= (2*scaled_distance)/bound
                (grenade-target flag: *= rng)
  range_spread = min(target_area / (spread_radius * PI), fVATSRangeSpreadMax=3.0)
  chance% = base_chance * fVATSHitChanceMult (1.0) * blend * range_spread
  destructible: chance *= 100; if 0 < chance < 1 -> 1
spread_radius is supplied by the caller (cone radius at target distance) — seam S-vats-radius.

## V.A.T.S. action points
max AP = fAVDActionPointsBase (65) + fAVDActionPointsMult (2) * Agility.
Attack AP = WEAP DNAM @68 when > 0, else class fallback (fActionPointsAttack*):
Pistol 20, Rifle 25, Launcher 40, Grenade 35, Mine 10, OneHandMelee 15, TwoHandMelee 30,
Unarmed 22, Handle 20. Power attack AP x fActionPointsPowerAttackMult (1.5).
Incoming damage to the player during VATS x fVATSPlayerDamageMult (0.1).

## Projectiles (PROJ)
flight_time = distance / speed; drop = 0.5 * gravity * t^2 (gravity field read as
units/s^2 per the repo parser gloss); projectile expires beyond range;
tracer roll: rng < tracer_chance. Beam types (3/7 per repo gloss) are instantaneous.

## Explosions (EXPL)
damage_at(d) = damage * (1 - d/radius) for d <= radius else 0 — LINEAR MODEL,
seam S-expl-falloff (binary falloff shape not yet extracted). Force scales the same.
Radiation fields field_40/field_44 exposed raw (nuke family: 10..24 / 616..1232).

## Combat style (CSTY)
Decision inputs carried from CombatStyleData (Phase 4 layout): chance byte groups
a/b/c (percent), attack_mults = 4 (min,max) pairs, range groups. AI tick itself is
Phase 8; here: profile extraction + percent rolls + uniform mult rolls (model seam
S-csty-semantics for byte-to-action naming beyond the layout).

## Seams (named, counted: 10)
S-ammo-field (ammo bonus float identity; provider uses AMMO DATA speed),
S-skill-av (weapon->skill AV derivation table), S-gun-arm-factor,
S-perk-hook (FUN_00543420 perk/effect modifiers not modelled),
S-dps-tail (FUN_00583cb0 normalization tail), S-crit-comp,
S-limb-pool, S-wear, S-spread-assembly, S-vats-dist + S-vats-radius (counted as one
VATS-input seam group), S-expl-falloff, S-csty-semantics.
