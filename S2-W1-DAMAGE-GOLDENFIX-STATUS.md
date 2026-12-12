# S2-W1-DAMAGE-GOLDENFIX status — port VATS golden test + regenerate golden_vats.tsv from canon

- Lane: S2-W1-DAMAGE-GOLDENFIX (test-data fix only, NO production code
  changes, NO builds/tests run). Worktree A:\Project\openfo3-s2-w06,
  branch port/s2-w06, base 65ecef9.
- Commit (local only, tree clean after): **8803869** — "test data -
  port VATS golden test to current API and regenerate golden_vats.tsv
  from canon composition (S011 VATS row)". 3 files, all under
  crates/fo3_combat/tests/: golden_real_data.rs, golden_vats.tsv,
  golden_gen.py. Added lines carrying decompiler identifiers: 0.

## 1. Test port (golden_real_data.rs, vats_matches_independent_golden)

Ported to the current production API exactly as hit.rs exposes it:
`vats_hit_chance(&VatsChanceInput, &CombatSettings) -> f32` with
`VatsChanceInput { attacker, target, weapon, spread_bonus,
ammo_count, mod_ammo_count, weapon_condition, distance,
target_bound_size, chance_log }` and `VatsWeapon { weapon_type,
explosion_proximity, range, spread, limited_range, skill_av }`.
Scenario mapping (the golden scenario, now stated in the test):
attacker = golden_attacker(governing skill AV, 50.0) (arm conditions
100, so arm usability is 1.0 for every kind); target = None (not
destructible, not a thrown object, no stealth values — the old
scenario's part-to-hit / stealth-off / grenade-off settings);
weapon = VatsWeapon { weapon_type: record anim type as i8,
explosion_proximity: None, range: record range_base, spread: the
TSV grid value, limited_range: false, skill_av: record skill AV };
spread_bonus 0.0; ammo_count / mod_ammo_count None (ammo chance
1.0); weapon_condition 1.0; bound 120.0; chance_log None. The old
3-arg call with ScriptedRng is gone from this test (ScriptedRng
remains in use by the paper-damage test in the same file, untouched).

## 2. TSV regeneration (golden_vats.tsv) — derivation method

Expected values were computed by the in-tree generator
(golden_gen.py, fixed in this same commit), run on the PC against
the real GOTY load order — NOT by running the port code. The
generator's vats_chance now encodes the verifier-confirmed canon
composition (S2-V-DAMAGE-STATUS.md section 3):

- kind < 3: 100 if distance <= fVATSMeleeMaxDistance else 0, then
  min(odds, fVATSMaxChance) / 100.
- thrown kinds 10/11/12 (IsRanged && !IsGun): 0 if distance >
  range * fVATSThrownWeaponRangeMult; else falloff =
  1 - max(distance - fVATSGrenadeRangeMin, 0) / (range *
  fVATSGrenadeRangeMult - fVATSGrenadeRangeMin) (no clamp), arm =
  usability 1.0 * fVATSMeleeArmConditionMult +
  fVATSMeleeArmConditionBase, skill = (50 * fVATSGrenadeSkillFactor
  / 100 + (1 - fVATSSkillFactor)) * arm, odds =
  fVATSGrenadeChanceMult * (falloff + skill) * 100, capped as above.
  (Kind 12 now takes this branch, per the canon predicates; the old
  generator treated it as a gun.)
- gun kinds 3..9: condition blend = min(fVATSScreenPercentFactor, 1)
  * weapon_condition 1.0 + (1 - that); angle = (spread *
  fVATSSpreadMult + fVATSRangeSpreadUncertainty) * 0.01745329238474369;
  radius = tan(angle) * distance; area = pow(radius,
  fVATSDistanceFactor) * pi; target_area = bound/3 * bound, shrunk
  by (radius*2)/bound when radius*2 < bound; ratio = min(target_area
  / area, fVATSRangeSpreadMax); odds = fVATSHitChanceMult *
  condition * ratio * ammo_chance 1.0; result = min(odds,
  fVATSMaxChance) / 100. Arithmetic in f32 with the angle / tangent /
  power evaluated in f64 and rounded at the same points as the canon
  composition (f32 helper added, same pattern as the BARTER
  generator fix).

GMST layer: the generator reads GMST records from the ESMs, which is
the same layer the test's CombatSettings::from_gmst_map uses. The
ESM values therefore govern (fVATSSpreadMult 0.5,
fVATSRangeSpreadUncertainty 0.7, fVATSRangeSpreadMax 3.0 — distinct
from the exe static defaults 1.0 / 0.2 / 2.0, which apply only when
no ESM value exists; the generator's static fallback table gained
fVATSSpreadMult 1.0 and fVATSRangeSpreadUncertainty 0.2 so the
fallback layer also matches the measured exe values). Spot check
(spread 10, distance 500): angle 0.09948 rad, radius 49.9, area
7824, shrunk target area 3992, ratio 0.5102 -> chance 0.005102,
matches the regenerated rows.

## 3. Row counts / integrity

- 299 weapons, 1196 data rows (4 per weapon). Input columns
  (formid, edid, ap_cost, distance, spread grid value) byte-identical
  to the old TSV on every row — 0 input mismatches. The grid column
  is now the weapon spread input (header comment updated from
  spread_radius to spread; scenario comment updated to match).
- Chance column: 744 rows changed, 452 unchanged (melee zeros,
  thrown rows already at canon values, capped rows). No non-finite
  or underivable rows — the stop condition was not triggered.
  Gun rows now vary with distance and spread (e.g. Weap32CaliberPistol:
  0.005102 / 0.000173 / 0.000383 / 0.000011 across the grid, vs the
  old constant 0.950000).
- Regenerating golden_paper_damage.tsv with the fixed generator
  reproduces the in-tree file byte-identically (135621 bytes) — the
  paper-damage golden is untouched and the generator is
  self-consistent.
- SHA-256 on PC after upload, matching the staged files:
  golden_gen.py 085d7aac46f5dba9b97b577b096bf72e4399e4ac326e83ea4dd847930472b2bb,
  golden_vats.tsv afe86088b61f68724f3d9d8955083fb76c5e51ee37133900f3857f09b90bc096,
  golden_real_data.rs 2f21fe0600f902507acc269636fb2c92f1a36b2575dccfb51ef235327f461fc6.

## 4. Disclosed scenario seams (not derivations from port output)

- explosion_proximity = None for all rows: WeaponAttack exposes no
  explosion component, so the canon early-out (proximity != 0 ->
  chance 0) cannot be exercised by this golden; no row's value was
  filled from port output to compensate.
- limited_range = false for all rows: the record layer exposes no
  limited-range flag, so the gun range gate is not exercised.
- Target = None: destructible and grenade-target multipliers are
  not exercised (they are covered by the hit.rs unit rows the
  verifier already spot-recomputed).

## Outcome

- Ready for the S2-V-DAMAGE re-run (full cargo test -p fo3_combat on
  w06, commit 8803869). No builds/tests run in this lane, per mandate.
- Scratch: ~/workspace/openfallout3/step2-scratch-damage-goldenfix/
  (patch scripts, before/after copies, generator output, probe and
  commit scripts).
