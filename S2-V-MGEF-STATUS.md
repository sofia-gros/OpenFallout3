# S2-V-MGEF verification status — VERIFIED-PASS (2026-12-04)

Target: commit f68839c on port/s2-w04 (A:\Project\openfo3-s2-w04),
crates/fo3_esm/src/effects.rs classify() rewrite (lane S2-W1-MGEF).
Verification semaphore slot 3 of 3. No code was changed by this lane.

## 1. Independent element re-audit — PASS (all elements)

Diff read in full (git show f68839c: 1 file, +75/-20) against the
AUDIT-STATUS MGEF arbitration record, ledger-S015.tsv (6 chain rows:
006bc930 ctor / 006bcc80 Start / 006bcda0 Update / 006bce80 Finish /
006bc590 Apply / 006bd020 routing core — all filed against
effects.rs classify) and ledger-S001.tsv (Hostile-bit row), plus a
direct spot-check of the decomp routing-core body
(f3blk_006a0000_o2.cpp, Owner::FUN_006bd020 segment):

- Canon body confirms the arbitration: the effect-data Enabled()
  accessor is (flags >> 1) & 1 (the Recover bit); Enabled -> actor
  vtable slot 230 (modifier channel, +0x398), not-Enabled falls
  through to slot 234 (damage channel, +0x3A8). The Hostile accessor
  (context->FUN_004023b0(), flags & 1) appears only in
  `if (!context->marker || !context->FUN_004023b0()) other = 0;` —
  it zeroes the attacker pointer (attribution) and touches neither
  channel nor amount. Amount is passed unchanged to both channel
  calls; no sign flip exists in the routing core.
- Port classify() after the commit: layer = Recover ? ModifierPool :
  DamagePool, computed before and independently of sign. The old
  Hostile-first branch is gone; MGEF_FLAG_HOSTILE is no longer even
  imported by effects.rs (remaining "Hostile" strings in the file are
  comments stating its non-involvement and the pre-existing test name
  hostile_damage_over_time). No Hostile influence on routing or sign
  remains. PASS.
- Sign/channel table for all 8 flag combos (H=bit0, R=bit1, D=bit2),
  derived from the committed code and checked against the arbitration
  (channel solely by R; ModifierPool: D ? -mag : +mag; DamagePool:
  D ? +mag : -mag; H irrelevant — combos differing only in H are
  identical in the table):
    0 (---): (-mag, DamagePool)    1 (H--): (-mag, DamagePool)
    2 (-R-): (+mag, ModifierPool)  3 (HR-): (+mag, ModifierPool)
    4 (--D): (+mag, DamagePool)    5 (H-D): (+mag, DamagePool)
    6 (-RD): (-mag, ModifierPool)  7 (HRD): (-mag, ModifierPool)
  Combo 7 (AttackHealth) = (-mag, ModifierPool) as arbitrated. PASS.
  Combos 3/4 change vs the old port output in channel only, as
  recorded (combo 3 keeps +mag; combo 4's in-channel sign follows the
  DamagePool Detrimental convention — the detrimental polarity is
  preserved, the channel is what changes; both combos are unobserved
  in shipped data). All 5 observed combos (0, 2, 5, 6, 7) reproduce
  the arbitrated outputs; combo 5's output is unchanged with the
  stated reason corrected. PASS.
- New tests present and correct: attack_health_uses_recover_channel_
  and_detrimental_sign (flags 0x77, mag 10 -> ModifierPool, -10) and
  channel_depends_on_recover_alone (0x03 -> ModifierPool, +4;
  0x04 -> DamagePool, +4). All pre-existing test expectations
  preserved — the diff touches no pre-existing test body. PASS.
- Provenance comments: module doc and classify() comments state the
  provenance split honestly (channel = binary-proven from the canon
  chain; sign = data-proven in-channel Detrimental convention) and
  contain NO decompiler identifiers (no FUN_/DAT_/VA spellings).
  PASS.

## 2. Scoped build + test (PC, windowless) — PASS

Pre-check: A: 129.63 GB free / C: 32.65 GB free (floor 30 GB each — OK).
CARGO_TARGET_DIR=A:\tmp\s2t-w04 (private), CARGO_BUILD_JOBS=6,
script A:\Project\openfo3-re\staging\s2v-mgef-run.ps1,
log A:\Project\openfo3-re\staging\s2v-mgef-build.log.

- cargo check -p fo3_esm: exit 0 (only pre-existing warnings:
  unused import in records/image_space.rs, unused mut in
  records/dial.rs, unused thiserror dependency).
- cargo test -p fo3_esm: exit 0. 112 passed / 0 failed / 0 ignored:
  lib unit tests 75/75 (incl. both new tests and all pre-existing
  effects tests: detrimental_subtracts_and_restore_heals,
  hostile_damage_over_time, fortify_then_expire,
  script_archetype_is_a_seam), environment_fixtures 9/9,
  navm_walk 1/1, real_character 6/6, real_effects 8/8 (incl.
  classification_exemplars), real_environment 5/5, real_esm 6/6,
  real_navm 2/2, doc-tests 0.

## Outcome

Both halves PASS. The classify() seam of the 6 S015 chain rows is
flipped to verified-PASS in STEP2-STATUS.md. Scope limit: this covers
ONLY the classify() seam; the missing ActiveEffect runtime rows stay
unimplemented for Wave 2 (not flipped).
