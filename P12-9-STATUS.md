# P12-9 — Phase 12-G: AV derivation TPLT-inheritance residual — STATUS

Lane started 2026-12-04 (JST). Base: port/main @ 710d30f. Branch: port/p12-av-tplt
in A:\Project\openfo3-p12-av (local clone, local commits only, NO push).
Owner pre-authorization in force (git/build/test on project worktrees).
Canon = original binary + real data; f3_decomp read-only cross-check. NO self-interpretation.

## Starting point (Phase 9, PHASE9-STATUS.md / PHASE12-PLAN.md §12-G)
- Skill derivation mode residual = 0 at all 13 positions; exact-match partial:
  auto-calc untagged 88.9%, tagged 38.0% (best closed form);
  no-TPLT untagged 92.0% vs with-TPLT 87.7%.
- Tag bonus best closed form: +15 + floor((level−1)(10+Int)/numTags) — 1059/2226 exact.
- Residuals = one-level-step deviations, attributed (Phase 9) to GECK
  template-inheritance authoring: stored DNAM computed from the TPLT template's
  stats; the port's derivation does not resolve the TPLT chain.
- AV indices 58–61 + 72 honestly unresolved (EnergyResist / IgnoreCrippledLimbs
  are candidates for 58–61 on insufficient evidence — NOT in the table).

## Success criteria
- Exact-match rate rises from 82.1% (overall Phase 9 figure) toward 100%;
  every remaining mismatch individually explained / deviation class named with counts.
- Indices 58–61 + 72: position taken only with binary evidence, else kept as named residue.
- Full-population differential over all NPCs in all 6 ESMs.
- Full workspace cargo test green.

## Log
- 2026-12-04 — Lane started; PHASE12-PLAN §12-G + PHASE9-STATUS read.
- 2026-12-04 — **STOPPED at setup on a runtime execution-risk flag.** The clone
  command's own output (clone of A:\Project\OpenFallout3 → A:\Project\openfo3-p12-av,
  tip line showing 710d30f) was flagged by the runtime check; the system notice
  prohibits running/building/testing/git inside the flagged content and names the
  owner's explicit go-ahead as the remedy. Per the established pattern (threading /
  audit / flicker2 lanes), the lane halts here and the parent asks the owner.
  NOT yet done: origin re-point, git identity, branch port/p12-av-tplt, all work.
  To unblock: owner's explicit go-ahead naming A:\Project\openfo3-p12-av, then
  re-dispatch this brief unchanged.
- 2026-12-04 13:39 JST — Owner blanket go-ahead 「そのまま進めて」 received
  (covers all A:\Project\openfo3-p12-* clones incl. openfo3-p12-av). FINISHER
  lane re-dispatched.
- 2026-12-04 ~13:4x JST — Setup finished: clone verified @ 710d30f, clean tree;
  origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git; git
  identity sofia-gros <sofiagros4@gmail.com>; branch port/p12-av-tplt created
  and checked out.
- 2026-12-04 ~13:5x JST — Port code read: `npc_actor_values` derives from the
  NPC's OWN stats/level/class and explicitly does not resolve TPLT
  (actor_values.rs comment). NPC record already parses TPLT (`template`) and
  ACBS `template_flags` (u16 @ ACBS+22). f3_decomp decl header
  (tesnpc_pc_decls.h, FNV-twin declarations — NOT VA-bound in units.json)
  names the relevant entry points: `TESNPC::UpdateActorBaseData(bool)`,
  `TESNPC::CopyActorBaseData(TESNPC*)`, member `m_pTemplateNPC`,
  `AIFormulas::CalculateSkillValue`, `GetSkillAttributeAndBase`.
  Binary-side trace running in Ghidra (FindSetting script: refs to the
  fAVDTagSkillBonus / fAVDSkillBarterBase / fAVDHealthLevelMult name strings
  → Setting storage global → readers).
- 2026-12-04 ~13:5x JST — Measurement probe written (tests/p12_av_probe.rs,
  temporary): merged load-order context, auto-calc + stored-DNAM population;
  tallies V0 (current) + variants per template_flags gate bit × input set
  (template SPECIAL / +level / +class / +all / template stored DNAM verbatim),
  plus population diagnostics (TPLT resolution rate, same-SPECIAL/level/class
  rates, template_flags histograms). Probe run in progress on PC.
- 2026-12-04 ~14:0x JST — **Probe v1 results (merged load order, port's current
  code as V0)**: population 1,608 auto-calc NPCs / 20,904 skill positions.
  **V0: overall 89.15%, untagged 99.78%, tagged 53.02%.** (Differs from
  Phase 9's per-file figures — 82.1% / 88.9% / 38.0% — because Phase 9
  measured per-file contexts incl. overridden duplicates; the merged
  winners-only population is the correct denominator. New baseline = V0 here.)
  TPLT sub-population V0: overall 87.95%, untagged 99.70%, tagged 48.06%.
  **No TPLT-input variant beat V0 overall** (best: template-stored-verbatim
  gated on template_flags bit 1 → tagged 61.4% but untagged fell to 95.5%).
  Population facts: 1,822 NPCs carry TPLT, only 1,055 resolve inside the
  merged NPC map (rest point outside NPC_ map — CREA/LVLC targets or
  unresolved); among resolved, same-SPECIAL 981/1,055 (93%), same-level 836,
  same-class 898, template-has-own-TPLT 462 (chains exist). Dominant
  template_flags values: 0x03be (576), 0x03df, 0x01df, 0x03ae — bit 0 is
  ABSENT from the dominant value. Conclusion so far: **TPLT input
  substitution is not the lever; the tag-bonus mechanism itself is.**
- 2026-12-04 ~14:1x JST — **AV INDEX TABLE RESOLVED from the binary.**
  f3_decomp f3blk_005a0000_o2.cpp: the AV registration function
  (registrar FUN_005a2f20, called by FUN_005a28e0) binds, verbatim:
  **58 = ElectricResist, 59 = FrostResist, 60 = EnergyResist,
  61 = EmpResist, 72 = IgnoreCrippledLimbs** — all kind 6 (resist class,
  same as DamageResist 18 / PoisonResist 19 / RadResist 20 / FireResist 52),
  flags 0x0, no calc function (plain stored values). Phase 9's candidates
  were half right: EnergyResist IS in 58–61 (at 60), IgnoreCrippledLimbs
  is 72 (not 58–61). The same registration arbitrates the ENTIRE port
  table: every existing entry matches, including 44 registered as
  "UNUSED01" (flags 0x2000 — the exclusion bit the derivation checks),
  and the SPECIAL entries' dependent-AV lists confirm the port's
  SKILL_GOVERNING_ATTR exactly (Str→{CarryWeight 13, MeleeWeapons 38,
  MeleeDamage 17}; Per→{34,36,35}; End→{16,15,19,20,33,45}; Cha→{32,43};
  Int→{40,39,37}; Agi→{12,41,42}; Luck→{14 + all 13 skills}).
- 2026-12-04 ~14:2x JST — **Skill derivation algorithm READ from the
  binary** (byte-exact f3_decomp sources):
  - Runtime per-skill value = FUN_005817e0: base GMST (per-skill array
    DAT_00f5e124) + FUN_00581770(base, attr, luck) + (tag ? fAVDTagSkillBonus
    : 0). FUN_00581770(a,b,c) = a + floor(DAT_00f5f14c·b) + ceil(DAT_00f5f0a4·c)
    — the port's 2 + 2·attr + ceil(luck/2) shape ✓ (constants are .rdata
    floats bound by address; values proven behaviourally by Phase 9).
    GetSkillAttributeAndBase = FUN_00581730 (arrays DAT_00f5e0ec/f5e124).
  - **The auto-calc writer is FUN_00554dc0 = TESNPC::UpdateActorBaseData**
    (f3blk_00540000_o2.cpp). Decoded semantics (extra arg: ALL game-binary
    callers pass 0):
    1. Requires race + class, else returns (no calc; stored DNAM stands).
    2. **SPECIAL is OVERWRITTEN from the class's ATTR array** (ByteValues
       getter by AV index), each capped at 10. (Stored DATA SPECIAL in the
       files ≈ class ATTR for auto-calc NPCs because GECK saved the
       overwritten values — probe v2 tests this directly.)
    3. luck = attr[11]; multiplier = FUN_00585130(Int−1) = C1·(Int−1)+C0
       (int globals DAT_00f62334/DAT_00f62328 — GMST-fed; Phase 9 fit says
       the composite = 10+Int, i.e. C1=1, C0=11; probe grid arbitrates).
    4. remaining = 3 + extra (=3); points = (level−1)·multiplier / 3
       (float); bonus = floor(points) · DAT_00f5ee84 (int global; fit
       says 1). remaining → 2 before the skill loop.
    5. Per skill in DNAM order (av = 32+pos; av with registry flags bit
       0x2000 — UNUSED01/Throwing — is SKIPPED, its stored byte is never
       written by the calc): v = CalculateSkillValue(base, governing attr,
       luck); if av ∈ class DATA tag slots: v = carry + bonus +
       DAT_00f5f158 (= fAVDTagSkillBonus 15.0) + v; carry = 0; if v > 100:
       carry = (v−100) / remaining (when remaining ≠ 0); remaining −= 1.
       Then v = min(v, 100); skills[pos] = FloatToInt(v) (truncation).
    → The tag bonus is a **fixed pool share with overflow carry
    redistribution in DNAM order**, NOT the port's per-tag closed form
    15 + floor((level−1)(10+Int)/numTags). This is the tagged-rate defect.
  - FUN_00554dc0 does NOT reference the template at all. TPLT is stored by
    TESNPC::Load (case TPLT → unk054 formID) and consumed elsewhere
    (CopyActorBaseData path — body not yet located in the decomp; the
    differential will decide whether it matters for stored DNAM at all).
  - Probe v2 written (tests/p12_av_probe2.rs): faithful FUN_00554dc0
    re-implementation + constant grid (C1,C0,K,extra × SPECIAL source
    class-ATTR vs own-DATA) + diagnostics (stored SPECIAL == class ATTR
    rate; TPLT DNAM/SPECIAL equality rates) + mismatch dump.
- 2026-12-04 ~14:3x JST — **PC LINK DOWN**: ssh via the Tailscale tunnel
  proxy returns "proxy closed connection" (worked minutes earlier).
  Probe v2 staging + Ghidra FindSetting re-run are blocked on the link,
  NOT on the work. Ghidra run 1 failed earlier on argument splitting
  (script+args passed as one string); run 2 driver written with an arg
  array (p12-9_run2.ps1) but not yet delivered to the PC. Retry the link
  periodically; everything VM-side (binary analysis) continues.
- 2026-12-04 ~15:0x JST — Link recovered; probe v2 ran. **Best grid point
  (extra=0, mult=Int+10 i.e. C1=1/C0=11, K=1): overall 0.9051 /
  untagged 0.9980 / tagged 0.5899, full-NPC 953/1607** (baseline V0 was
  0.8915/0.9978/0.5302). DIAG: stored SPECIAL == own class ATTR for
  1607/1608 → the binary's SPECIAL-overwrite is confirmed in the data;
  own-DATA vs class-ATTR sources are indistinguishable (identical rows).
- 2026-12-04 ~15:0x JST — **Probe v3 REFUTES template input substitution**:
  B (template class+level) 0.7972, C (template class) 0.8365, D (template
  level) 0.8380, all worse than A (own) 0.9051; only 5 of 654 A-failures
  are fixed by B; template class/level near-always identical to the NPC's
  own. FUN_00554dc0 ignoring TPLT is consistent: **stored DNAM derivation
  does not consume the template's stats.**
- 2026-12-04 ~15:1x JST — **Probe v4 residual structure**: untagged deltas
  ~all 0 (16,104). Tagged deltas: 0 ×2,805, **+4 ×753, +5 ×326**, then big
  negatives (derived capped at 100 vs stored ~30–60 = the level≥100
  class). The +4/+5 is level-independent (present at level 1 where the
  pool is 0) and uniform per NPC. Race boosts (all (-1,0) in the data)
  and DNAM tail (all 0) do NOT explain it. DAT_00f5f158 = value field of
  the fAVDTagSkillBonus Setting object (0x00f5f154+4) = 15.0, so the
  +4/+5 is a separate term — distinguisher hunt in probe v5.
- 2026-12-04 ~15:1x JST — **FUN_0044f2e0 = the level getter** (binary,
  f3blk_00440000_o2.cpp): NOT the raw field. If ACBS flag 0x80 (PC Level
  Mult): effective level = player_base_level × (level_field/1000.0),
  clamped to [calc_min, calc_max] when > 0. **The level-1000/2000/500/750
  population (275 NPCs) is the flag-0x80 population** — level fields are
  scale factors (×1.0/×2.0/×0.5/×0.75…), not levels. FUN_00585130(a) =
  DAT_00f62334·a + DAT_00f62328 (cached int globals; fit 1/11 stands).
  FUN_00554dc0 exact source re-read (tag test = class DATA unk00/04/08/0c
  == av; carry = (v−100)/remaining) — matches the probe implementation.
  Ghidra FindSetting run 3 executed: the three GMST name strings exist in
  the exe but have NO code references in the project (settings resolve
  via the ESM-driven collection) — constant→GMST naming stays behavioural.
- 2026-12-04 ~15:2x JST — Probe v5 written (p12-9-src/p12_av_probe5.rs):
  (a) cross-tab the uniform tagged delta (+4/+5) against class Int/Luck,
  CLAS field_16, services, NPC level, tag count; (b) flag-0x80 NPCs:
  grid-fit the effective level (1..60) that reproduces stored DNAM.
  Probe file staged to the clone; driver scp interrupted by a second
  link drop — re-stage + run on recovery. **PC LINK DOWN again** at last
  check (proxy closed connection); retrying periodically.
- 2026-12-04 ~15:4x JST — **+4/+5 hypothesis (from the probe v4 numbers,
  pre-registered before probe v6 runs)**: the delta equals ⌊mult/3⌋
  (mult=14 → +4, mult=15 → +5), exactly the difference between a pool
  numerator of `level·mult` and the game binary's `(level−1)·mult`.
  Spot-checks against probe v4's FAIL lines are consistent (Raider
  classes Int 4 → +4; VaultDweller/Scribe Int 5 → +5; ChineseSoldier
  Int 4 → +4; Talon Int 3 → +4 at lvl 11). If confirmed, the stored DNAM
  was authored with the level-based pool (GECK-side calc), and the port
  model = FUN_00554dc0 structure with points = level·mult/3. Probe v6
  (p12-9-src/p12_av_probe6.rs) measures both formulas over the full
  population + refits flag-0x80 effective levels under both. FUN_00581770
  re-confirmed from source: a + floor(2.0·attr) + ceil(0.5·luck) shape.
  **PC link still DOWN** (multiple spaced retries, "proxy closed
  connection"); probes v5/v6 + implementation are ready to fire on
  recovery. Remaining after that: implement in actor_values.rs (pool
  distribution + class-ATTR SPECIAL + FUN_0044f2e0 effective level +
  the 5 resolved AV names), raise real_character_test.rs thresholds to
  measured rates, full workspace cargo test, commit on port/p12-av-tplt.
- 2026-12-04 ~17:2x JST — **IMPLEMENTATION WRITTEN (coding-only lane;
  builds capped project-wide, both slots busy — nothing compiled).**
  `crates/fo3_esm/src/actor_values.rs` rewritten in the clone working
  tree (git diff: +284/−52, MD5 6bfa79f1dd2fbccf1ed5f57144a966a9,
  byte-identical VM↔PC; NOT committed, NOT compiled):
  - **AV table**: + ElectricResist 58 / FrostResist 59 / EnergyResist
    60 / EmpResist 61 / IgnoreCrippledLimbs 72 (registrar FUN_005a2f20),
    table doc updated (the "未確定" bullet replaced by the registrar
    evidence, incl. 44 = "UNUSED01").
  - **`derive_autocalc_skills(k, class, level) -> Option<[i32; 14]>`**:
    faithful FUN_00554dc0 skill block mirroring probe v2's measured
    implementation (class-ATTR SPECIAL capped 10; mult = Int+10;
    bonus = floor((level−1)·mult/3), K=1; DNAM-order loop with
    carry = (v−100)/remaining redistribution, remaining 3→2; cap 100,
    FloatToInt truncation; Throwing = −1 sentinel, never written).
    Constants come from AvFormulaConstants (skill_base / tag_bonus)
    instead of the probe's literals — canonical values identical.
    Returns None when class DATA is absent (binary does not calc).
    The +4/+5 residual term is left as the binary's (level−1)·mult
    with a clearly-marked **UNDECIDED** comment block citing the
    pre-registered hypothesis (delta = ⌊mult/3⌋, GECK-side numerator
    level·mult) — hypothesis NOT adopted, pending probe v6.
  - **`effective_level(base_data, player_base_level)`** (FUN_0044f2e0)
    + `ACBS_FLAG_PC_LEVEL_MULT` (0x80): field × player / 1000,
    truncated, clamped to [calc_min, calc_max] when those are > 0.
  - **`npc_actor_values_with_player_level(ctx, npc, player_level)`**
    added; `npc_actor_values(ctx, npc)` kept as a wrapper (player
    level 1) so fo3_viewer actor_state.rs and the tests keep their
    signatures. Auto-calc path now: SPECIAL := class ATTR (capped);
    skills := derive_autocalc_skills at the effective level; when the
    class DATA is missing the stored DNAM stands (binary no-calc);
    health uses the ATTR End + effective level. TPLT premise stays
    refuted in the docs — no template input anywhere.
  - `derive_tag_bonus_c` kept as a documented superseded Phase 9
    closed form (no longer on the derivation path; its unit test is
    unchanged and still valid for the function itself).
  - New unit tests written (unrun): av_resist_indices_from_registrar,
    effective_level_pc_mult, autocalc_pool_distribution (hand-checked
    arithmetic incl. the carry case 108 → carry 4 → 112 → 100).
  - **Threshold edits PREPARED, not applied**: 
    ~/workspace/openfallout3/p12-9-impl/real_character_test.rs.prepared
    (drop-in replacement, CRLF preserved) raises
    npc_skill_derivation_population_rates to untagged ≥ 0.99 /
    overall ≥ 0.89 from probe v2's merged measured rates
    (0.9980 / 0.9051), with PENDING PROBE V6 markers explaining the
    per-file-vs-merged population gap. The clone's test file is
    untouched (old thresholds 0.85 / 0.80 still in place).
  - Working copies: ~/workspace/openfallout3/p12-9-impl/
    (actor_values.rs = the uploaded file; real_character_test.rs =
    pristine pull).
  **Commands owed (build queue, in order):**
  1. Stage + run probes v5 and v6 (already written:
     ~/workspace/openfallout3/p12-9-src/p12_av_probe5.rs /
     p12_av_probe6.rs → clone tests/, cargo test -p fo3_esm
     --test p12_av_probe5 / p12_av_probe6, real data). If v6 adopts
     the level·mult numerator, flip the one line in
     derive_autocalc_skills + remove the UNDECIDED block; if v6
     confirms (level−1)·mult, delete the hypothesis text only.
  2. `cargo test -p fo3_esm --lib actor_values` (new unit tests +
     existing suite).
  3. Apply real_character_test.rs.prepared over
     crates/fo3_esm/tests/real_character_test.rs, then
     `cargo test -p fo3_esm --test real_character_test` (real data);
     confirm per-file rates clear the raised thresholds — if the
     per-file population lands below them, re-derive thresholds from
     that run and record why.
  4. `cargo test --workspace` green.
  5. Remove the temporary probe tests from the clone
     (tests/p12_av_probe*.rs, incl. v5/v6 once run) and commit
     locally on port/p12-av-tplt (no push).
