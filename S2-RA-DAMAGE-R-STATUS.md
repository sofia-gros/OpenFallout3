# S2-RA-DAMAGE-R status — scoped re-audit of the DAMAGE GOLDENFIX (golden/test regeneration only)

- Lane: S2-RA-DAMAGE-R (VM re-audit only, NO builds/tests run).
  Worktree A:\Project\openfo3-s2-w06 @ **8803869** (GOLDENFIX) on
  65ecef9, branch port/s2-w06, tree CLEAN (verified via read-only PC
  git; an import-probe `__pycache__` by-product was removed, status
  clean again). Diff = exactly the 3 claimed files, all under
  crates/fo3_combat/tests/: golden_gen.py, golden_real_data.rs,
  golden_vats.tsv (+815/−787).
- Prior records read: S2-V-DAMAGE-STATUS.md (code re-audit PASS;
  Phase-7 golden stale) and the goldenfix lane status — on disk it is
  named **S2-W1-DAMAGE-GOLDENFIX-STATUS.md** (the brief's
  "S2-W2-DAMAGE-GOLDENFIX-STATUS.md" does not exist).
- Committed-file SHA-256 on PC match the lane's claimed hashes
  exactly: golden_gen.py 085d7aac…, golden_vats.tsv afe86088…,
  golden_real_data.rs 2f21fe06….

## Verdict: PASS (scoped to the GOLDENFIX changes)

The S011 row flip itself still rests on the coordinator's batch
build/test (full `cargo test -p fo3_combat` on w06 @ 8803869), per
the new protocol — this lane ran no build.

### 1. Ported golden test compiles against the current API — by construction (static check)

Checked the test literal-by-literal against the current production
definitions (hit.rs / state.rs / lib.rs at 8803869):

- Import: `VatsWeapon` added; lib.rs re-exports it
  (`pub use hit::{gun_spread_deg, vats_hit_chance, Posture,
  VatsChanceInput, VatsTarget, VatsWeapon}`) ✓.
- Call: `vats_hit_chance(&input, &settings)` — 2 arguments, matching
  `pub fn vats_hit_chance(input: &VatsChanceInput, s:
  &CombatSettings) -> f32` (hit.rs:200). The old 3-arg RNG call is
  gone ✓.
- `VatsChanceInput` literal supplies exactly the struct's 10 fields
  (attacker, target, weapon, spread_bonus, ammo_count,
  mod_ammo_count, weapon_condition, distance, target_bound_size,
  chance_log) — none missing, none extra ✓.
- `VatsWeapon` literal supplies exactly the struct's 6 fields
  (weapon_type, explosion_proximity, range, spread, limited_range,
  skill_av) ✓.
- Types resolve: `w.weapon_type as i8` (WeaponAttack.weapon_type is
  u8 → VatsWeapon i8), `range: w.range_base` (f32→f32),
  `skill_av: w.skill_av` (u32→u32), `spread` f32 from the TSV parse,
  `target: None`, `ammo_count/mod_ammo_count: None` (Option<u8>),
  `chance_log: None` ✓.
- Zero residual references to any removed pre-fix field
  (part_to_hit / spread_hit_prob / spread_radius / attacker_skill /
  arm_usability / stealth_flag / grenade_target / explosion_radius /
  thrown_range_base) in the file at 8803869 (PC git grep) ✓.
  ScriptedRng remains only in the untouched paper-damage test, which
  still needs the import ✓.

### 2. Regenerated VATS golden (1,196 rows) — independent recomputation

Method: my own implementation of the canon 005830a0 composition as
recorded in S2-V-DAMAGE-STATUS.md §3 (written fresh in this lane's
scratch, NOT copied from golden_gen.py, NOT derived from port
output), fed with real ESM inputs extracted on the PC from the GOTY
load order (parser used for input extraction only):

- ESM GMST layer (final load-order values, probed directly):
  fVATSSpreadMult **0.5**, fVATSRangeSpreadUncertainty
  **0.699999988079071**, fVATSRangeSpreadMax **3.0**,
  fVATSDistanceFactor 2.0, fVATSScreenPercentFactor 1.0 — exactly
  the ESM values the lane claimed (distinct from the exe static
  defaults 1.0/0.2/2.0). Remaining VATS constants (max chance 95,
  melee max distance 300, thrown/grenade mults 2.0/2.0, grenade min
  128, grenade skill factor 0.4, skill factor 1.0, melee arm
  0.2/0.8, hit chance mult 1.0) have no ESM GMST and use the exe
  defaults the verifier recorded in S2-V-DAMAGE §4.
- Weapon inputs probed: Weap32CaliberPistol anim 3 range 256;
  WeapChineseAssaultRifle anim 6; WeapFatman anim 9;
  WeapGrenadeFrag anim 10 range 500; WeapMineBottlecap anim **12**
  range 500; TrapBaseball anim 10 range 1500; WeapBaseballBat
  anim 2; Fists anim 0. Weapon census 299 = TSV's 299 ✓.

Sample: **22 rows recomputed, 22/22 match the TSV to the printed
6 decimals** — all 4 grid cells of Weap32CaliberPistol
(0.005102/0.000173/0.000383/0.000011), 2 cells each of
WeapChineseAssaultRifle and WeapFatman (gun geometry), all 4 cells
of WeapGrenadeFrag (thrown falloff 0.773394 at 500, range-gated 0
at 2000), WeapMineBottlecap kind-12 rows (0.773394/0.000000 —
confirms kind 12 takes the thrown branch), all 4 TrapBaseball rows
(0.950000 capped at 500, 0.548189 at 2000), and melee rows
WeapBaseballBat + Fists (0 beyond fVATSMeleeMaxDistance 300).
No wrong golden row found — no TEST-DATA defect in the sample.
Full recomputation table: step2-scratch-ra-damage-r/recompute.py +
probe_out.txt.

Integrity re-verified independently (old TSV from
`git show 65ecef9:` vs regenerated): 1,196 data rows both sides,
299 weapons; input columns (formid, edid, ap_cost, distance, grid)
byte-identical on every row — 0 mismatches; chance column
**744 changed / 452 unchanged**, exactly the lane's counts.

Paper-damage TSV: the lane's regenerated output
(genout/golden_paper_damage.tsv, 135,621 bytes) is SHA-256
**b9641fa16335bc4e3cc2eb0e137f2000dcc56aac01fb75eb73dfa1d273fdc869**,
identical to the in-tree golden_paper_damage.tsv hash on PC at
8803869 — the fixed generator reproduces the paper-damage TSV
byte-identically, as claimed ✓.

### 3. fGunSpreadCondBase / fGunSpreadCondMult = 1.0 / −1.0

- In the stack's settings data (crates/fo3_combat/src/settings.rs at
  8803869, unchanged by GOLDENFIX): `("fGunSpreadCondBase", 1.0)` /
  `("fGunSpreadCondMult", -1.0)` — matches the canon pair the
  verifier recorded from Fallout3.exe (S2-V-DAMAGE §2: cond
  1.0/−1.0, fGunSpreadCondBase Setting entry value slot 0x00f603c0
  = 1.0) ✓.
- Disclosed note (not a GOLDENFIX mismatch): neither golden formula
  reads fGunSpreadCond* (VATS reads the fVATS* GMSTs; paper damage
  reads fDamageGunWeapCond*), so no regenerated row depends on this
  pair. My ESM probe also read the Fallout3.esm GMST records for
  these two names as 0.0/0.0 (the ESM layer, distinct from the exe
  static-default layer the verifier recorded) — that layering
  question belongs to the already-PASSed code/settings audit, not
  to this golden regeneration, and changes no verdict here.

### Naming check on the diff

Added lines of 65ecef9..8803869 (all 3 files): zero
FUN_/DAT_/Cls_/GlobalObject tokens. The TSV header line carrying
the canon address is a pre-existing unchanged line, not an added
line. ✓

## Outcome

PASS — GOLDENFIX changes verified as claimed on all three scoped
items. Remaining step (coordinator): batch build/test
`cargo test -p fo3_combat` on w06 @ 8803869 to flip the S011 rows.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-damage-r/
(probe_inputs.py, probe_out.txt, recompute.py, diff_gen_test.txt,
hit_api.txt, golden_vats_old.tsv, probe_gmst_perplugin.py).
