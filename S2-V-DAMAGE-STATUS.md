# S2-V-DAMAGE verification status

Target: commit 65ecef9 on A:\Project\openfo3-s2-w06 (branch port/s2-w06)
— S2-W1-DAMAGE: fo3_combat expected_damage (S011 0x00583cb0), gun spread
(0x00582c90), VATS chance (0x005830a0), arm usability (0x00582b90).
Files: crates/fo3_combat/src/{damage.rs, hit.rs, settings.rs, lib.rs}.

## Verdict: NOT flipped — re-audit PASS / golden-blocked

Independent re-audit PASS on every element (below). Scoped build:
cargo check PASS, lib tests PASS (28/0), but the full `cargo test
-p fo3_combat` fails to compile the Phase-7 integration test
crates/fo3_combat/tests/golden_real_data.rs, which still encodes the
PRE-FIX VATS API/formula (stale-golden defect, itemized below). Rows
stay 関数あるが中身が違う pending a golden-fix lane + re-run.

## Re-audit (element level, vs ledger-S011 traces + f3_decomp bodies + binary)

### 1. expected_damage (decomp body f3blk_00580000_o2.cpp @30879 read in full)
Element-exact: input<=0 → 0; damage = base * fDamageWeaponMult value
slot (binary: the Setting entry for fDamageWeaponMult has its value
slot at 0x00f5fbb0 = 1.0, i.e. canon's DAT_00f5fbb0 IS that GMST slot)
+ extra damage; melee 1/2 = (fDamageMeleeWeapCondMult*cond +
fDamageMeleeWeapCondBase) * damage; thrown 10/11: damage =
fDamageWeaponMult * extra (only inside the extra-present arm) with
multiplier=1.0 and index=10 set OUTSIDE that arm — port matches the
decomp exactly here; default: count=projectiles, (1.0*cond+0.0) factor
(port's fDamageGunWeapCondMult/Base defaults 1.0/0.0); skill factor
(skill/100 * 1.8 + 0.2); perk hook FUN_00543420 call at the canon
position (after skill factor, before the attack-time tail), gated on
apply_perks; attack-time tail: rate * condition_rate_of_fire_factor
(helper 005837c0 verified in decomp: index<=9 → table[index], else
1.0; port's GMST numbering index+1 = table order), jam reload term
(helper 005836d0: index<=9 → table[index], else 0.0) * count * reload
skipped for kinds 10/11, input = projectiles/input, delay added iff
count <= 2 (binary DAT_00f60d68 int = 2 = iMinClipSizeToAddReloadDelay
default), non-player kinds 3..12 single-shot average-delay adjustment
(average>inverse gate, both statements inside) and automatic/Bit9
burst scale ((Cooldown+Fire)/Cooldown, both GMSTs = 1.0 in the binary
Setting objects); bonus = multiplier * AV14 chance * critDamage *
0.01, divided by rate iff (flags&2 && rate!=0); creature branch
(creature damage, divisor 1.0) vs unarmed-skill branch (AV56 * 0.5 +
skill45/100 * 1.8, divisor 1.57); final division (criticalMultiplier
* bonus + damage) * count / attack-time. Index rounding helper
0047ca30 verified in decomp (frac >= 0.5 rounds up) = port
round_to_step. No RNG anywhere. ✓

### 2. Spread (decomp body @10029 read in full)
Additive composition only: spread = skillTerm + conditionTerm +
headTerm + angleTerm, * ironSightsFactor, * crouchFactor, *
(useThird ? runFactor : walkFactor), clamp [0,1], + armTerm, then
NPC override tail (override && category<1: * fGunSpreadNPCArmMult +
fGunSpreadNPCArmBase). Port's walk/run selection mirrors canon's
third/useThird factor choice with the binary pairs (walk 1.0/+0.0,
run 1.0/+1.0). IgnoreCrippledLimbs AV72 integer test zeroes arm+head
terms; IgnoreSpreadOverride zeroes head term and disables the tail.
ALL 20 spread coefficients read by the verifier directly from
Fallout3.exe .data (not the lane's say-so): cond 1.0/-1.0 (the
corrected fGunSpreadCondBase 1.0 / fGunSpreadCondMult -1.0 CONFIRMED
— also via the fGunSpreadCondBase Setting entry, value slot
0x00f603c0 = 1.0), skill 1.0/-0.01, arm 1.0/-1.0, NPC 0.5/1.0, head
1.0/-1.0, drift 0.0/0.1, iron sights 1.0/-0.65, crouch 1.0/-0.4,
walk 1.0/0.0, run 1.0/1.0 — every one matches settings.rs. ✓

### 3. VATS geometry (decomp body @21088 read in full)
angle = (spread * fVATSSpreadMult + fVATSRangeSpreadUncertainty) *
0.01745329238474369; radius = tan(angle) * distance; area =
pow(radius, fVATSDistanceFactor=2.0) * pi — port's tan/pow form
matches (no distance scaling; the old port's scaled-distance bug is
gone). targetArea = bound/3*bound; thrown → fVATSGrenadeTargetArea
= 25.0 CONSTANT (binary DAT_00f60f48 = 25.0, and the Setting entry
confirms 25.0) instead of the old RNG draw; shrink test radius*2 <
bound and destructible mult inside the non-thrown else-arm only —
port nesting matches. IsGun = kind 3..=9 and IsRanged = (kind-3)<=9
(3..=12) verified against the decomp inline predicates @21085-86 —
port's predicates are exact. Thrown branch (range mult, grenade
range mult/min, max-helper falloff with NO clamp, arm via 00582b90,
skill composition, *100), condition blend min(fVATSScreenPercentFactor,1),
ammo chance priority + thrown override, explosion early-out verbatim
(proximity != 0 → 0 regardless of distance), destructible/thrown
*100 with (0,1)→1 floor, stealth gate (target Chameleon AV49 > 0 ||
attacker Invisibility AV48 > 0) * fVATSStealthMult, final
min(odds, fVATSMaxChance=95)/100, and all debug-log format strings
match. ✓

### 4. GMST spot-checks (verifier-extracted from Fallout3.exe)
Setting-object entries (value slot 4 bytes before the name pointer):
fDamageMeleeWeapCondMult 1.0, fDamageMeleeWeapCondBase 0.0,
fDamageWeaponMult 1.0, fAutomaticWeaponBurstCooldownTime 1.0,
fAutomaticWeaponBurstFireTime 1.0, fVATSDestructibleMult 1.25,
fWeaponConditionRateOfFire1 0.5, fWeaponConditionRateOfFire10 1.0,
fWeaponConditionJam1 0.4, fWeaponConditionJam4 0.05,
fGunSpreadCondBase 1.0, fVATSRangeSpreadUncertainty 0.2 — 12/12
match settings.rs. Plus .data plain values: damage skill 1.8/0.2,
unarmed mult 0.5, NPC DPS 1.57, creature DPS 1.0, clip-size int 2,
index scale double 10.0; VATS DATs: screen factor 1.0, thrown range
mult 2.0, grenade range mult 2.0 / min 128.0, melee arm 0.8/0.2,
grenade skill factor 0.4, skill factor 1.0, grenade chance mult 1.0,
spread mult 1.0, uncertainty 0.2, pow exponent 2.0, grenade area
25.0, range spread max 2.0, hit chance mult 1.0, stealth mult 0.5,
max chance 95.0, melee max distance 300.0 — all match. ✓

### 5. Arm usability (00582b90, decomp body @24456)
Left AV27 capped at 100 BEFORE binarization, right AV28 binarized
(>100 → 1, >0 → 1, else 0), both-arm kinds {0,2,5,6,7,8,9} average
* 0.5, other kinds right only — port element-exact (its expanded
right-arm branches are the same ternary). ✓

### 6. Naming
git grep for FUN_/DAT_/Cls_ over the 4 touched files at 65ecef9:
zero matches (code and comments). ✓

### Modelled notes (lane-flagged, accepted as disclosed seams, not divergences)
Perk hook models the call site only (perk-entry body = Wave 2
missing-runtime); skill reads go through the port's av() surface
where canon uses the modified-skill getters FUN_005a28e0/005a29a0
(formula elements — AV index, /100, constants — all match);
owner-null arms have no port counterpart (input always carries an
attacker); VATS log prints routed to an optional sink; explosion
early-out transcribed verbatim per both ledger and decomp.

## Scoped build+test (PC, windowless; disk A: 117.75 / C: 32.66 GB, floor OK)
CARGO_TARGET_DIR=A:\tmp\s2t-w06, CARGO_BUILD_JOBS=6.
- cargo check -p fo3_combat: PASS (CHECK_EXIT=0; 1 unused_assignments
  warning on the result initializer).
- cargo test -p fo3_combat --lib: PASS — 28 passed / 0 failed
  (incl. the lane's new canon-value tests: expected_damage gun 18.45,
  unarmed 2.9/1.57, spread additive 0.5 / iron-sights 0.175, NPC
  override tail 1.5, VATS canon geometry 0.02, grenade area constant
  0.6531 — the verifier spot-recomputed the geometry and grenade
  rows from the canon trace and they agree).
- cargo test -p fo3_combat (full): FAIL TO COMPILE (TEST_EXIT=101)
  — solely the stale-golden item below.

## Stale-golden item (TEST-DATA defect, for a golden-fix lane)
crates/fo3_combat/tests/golden_real_data.rs `vats_matches_independent_golden`
+ crates/fo3_combat/tests/golden_vats.tsv (Phase 7 golden):
- The test constructs the PRE-FIX VatsChanceInput (fields weapon_type,
  part_to_hit, spread_hit_prob, spread_radius, attacker_skill,
  arm_usability, stealth_flag, grenade_target, explosion_radius,
  thrown_range_base — 10 x E0560) and calls the old 3-argument
  vats_hit_chance(input, settings, rng) (E0061). That API encoded the
  divergent model the S011 row condemned: caller-supplied
  spread_radius, spread_hit_prob blend, RNG-multiplied grenade area.
- golden_vats.tsv expectations encode that pre-fix formula: every
  gun row's chance is a constant 0.950000 across distance 500/2000
  and spread_radius 10/60 (e.g. all 4 Weap32CaliberPistol rows) —
  under the canon geometry chance varies with distance and spread
  (cf. the verified unit row: bound 120, distance 1000, spread 0 →
  0.02, not 0.95).
- The same file's paper_damage golden test is collateral: paper_damage
  itself is untouched by 65ecef9, but the file cannot compile until
  the VATS test is ported to the new API and golden_vats.tsv is
  regenerated from the canon formula.
Fix lane scope: port vats_matches_independent_golden to
VatsChanceInput/VatsWeapon/VatsTarget, regenerate golden_vats.tsv
from the canon 005830a0 composition, then S2-V-DAMAGE test re-run
(full cargo test -p fo3_combat) to flip.
