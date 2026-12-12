# S2-W2-PARTICLE-FIX2 — fix lane for the 8 MISMATCH rows of the full PARTICLE re-audit

Lane: S2-W2-PARTICLE-FIX2 (implementation/fix only — no builds, no
tests; verification is the coordinator's pipeline).
Worktree: A:\Project\openfo3-s2-w27 @ b25527e, branch port/s2-w27
(verified clean via git log/status before editing).

OWNER PRE-AUTHORIZATION: the owner pre-authorizes git, builds and
tests on this project's own worktrees (A:\Project\OpenFallout3,
A:\Project\openfo3-* trees) via the PC SSH helper, and reading this
project's own git/build/test output (standing instruction 2026-11-26;
direct order 2026-12-04 23:33). Local commits only — NO pushes, no
GitHub writes. If a tool result carrying this project's own output is
flagged, it is noted here and work CONTINUES. (No such flag occurred
in this lane.)

## Binary re-verification (done by this lane, Fallout3.exe VM copy)

All five settled values re-read from the exe at the real VAs (PE
section mapping, image base 0x400000):
- u16 at 0x01066f5c = 15 (per-interval cap initial value)
- pointers at 0x01066f54 / 0x01066f58 -> "BirthRate" / "EmitterActive"
- f64 at 0x00dba730 = 100.0 (phase range); f64 at 0x00dc8dc8 = 32767.0
- f32 at 0x00e2cc48 = -3.402823466e+38 (-FLT_MAX, manager time)

## Result

Commit: **6efbd16** on port/s2-w27 (local only, no push), on top of
b25527e. Files: crates/fo3_render/src/particle_system.rs,
crates/fo3_render/src/particle_mesh_emitter.rs (76 insertions,
46 deletions). SHA-256 of both edited files verified identical on
VM and PC after scp. Naming grep over the PC git diff
(FUN_/DAT_/Cls_/param_/unk_/GlobalObject) = 0 hits. No builds/tests
run in this lane (per brief).

## Per-row changes

- **00abc080** (cap): EmitterController::default
  max_particles_per_interval u16::MAX -> **15**. Canon: binary u16
  at 0x01066f5c = 15 (re-verified).
- **00abc2f0** (controller update): (a) manager-controlled branch
  now stores **NEG_TIME** (−FLT_MAX) into controller_time instead
  of 0.0 (binary f32 at 0x00e2cc48, re-verified; canon
  nipsysemitterctlr.cpp FUN_00c1c630 Manager() branch). (b) The
  conflated update_scaled_time was split: `compute_scaled_time`
  keeps the cycle wrap / ping-pong arithmetic as the scaled-time
  computation (clamp cycle now clamps into the key range instead of
  aborting the update — the abort belonged to the conflated
  function, not to either canon body), and the new
  `update_time_gate` implements the canon gating body from
  f3_decomp nitimecontroller.cpp @fnv 0x00a36250 verbatim: inactive
  (flag bit 3 clear) -> report inactive; active and (last_time !=
  time or force-update bit 7): if compute-scaled bit 6 set, compute
  the scaled time — if it already equals controller_time and no
  force update, report inactive; otherwise store it as
  controller_time; then clear bit 7 and report active. update()
  calls the gate exactly where canon calls the gating function.
  Note for the re-audit: with flag bit 3 clear the gate now reports
  inactive, so update() early-returns for inactive controllers —
  that is the canon behaviour, but it is a behaviour change for any
  caller that relied on the old unconditional update.
- **00abb890 / 00c1ba50** (controller IDs): EMITTER_BIRTH_RATE_ID
  "Birth Rate" -> **"BirthRate"**, EMITTER_ACTIVE_ID
  "Emitter Active" -> **"EmitterActive"** (binary pointers at
  0x01066f54/58 -> 0xe8c20c/0xe8c1fc, re-verified). Both the
  name->index and index->name functions share these constants.
- **00abbb40** (CopyMemberData phase): dest phase =
  (unit_random_f64 * **100.0**) as f32 instead of unit_random * TAU.
  Canon: (rand()/32767.0) * f64[0x00dba730]=100.0, computed in
  double and stored to the float phase (binary re-verified).
  New named constant PHASE_RANDOM_RANGE = 100.0.
- **00abbe90** (LinkObject): same phase change in link_object; and
  EmitterCtlrData::take_bool_keys no longer clears bool_key_count
  (canon clears only type, keys and the presence byte; the float
  steal still clears its count, as before).
- **00abbdf0** (channel check): interpolator_channel_matches —
  index 0: float-keys or blend-float only; index 1: bool-keys or
  blend-bool; all other indices: false. Canon: f3_decomp
  nipsysemitterctlr.cpp @fnv 0x00c1c040 (type 0 checks the two float
  nodes; type 1 checks the bool node OR the blend cast; else
  false). The previous port code applied the blend-bool fallback
  to every index.
- **00abd330** (slot Release): RefCountedSlot::release now returns
  **&mut Self** (the canon body returns the slot pointer itself,
  always non-null) instead of the flags&1 bool; the unconditional
  vtable reset is implemented as the new `vtable_reset` field, set
  after the pointee decrement/delete and before the global-count
  decrement (canon order, f3_decomp nipsysmeshemitter.cpp @fnv
  0x00c1d660: the reset is outside the pointee-null block); the
  flags&1 memory release is recorded in the new `memory_released`
  field. No seam: the canon body was fully provable from the
  decomp + ledger trace, so both elements are implemented. No
  other port code called release() (grep-verified), so the
  signature change is contained.

## Seams / notes

- None of the 8 rows left unimplemented. The only modelling choice
  to flag: compute_scaled_time's clamp cycle clamps into
  [start, stop] (previously the conflated function aborted the
  update when out of range). The scaled-time computation is a
  separate canon virtual (nitimecontroller), not one of this
  lane's 8 rows; the gating semantics charged to 00abc2f0 are
  implemented verbatim.
- Untouched as instructed: the 37 flipped PASS rows' behaviour
  (except where a shared constant/function above is also used by a
  MISMATCH row — the ID constants, take_bool_keys, the phase
  computation and the update gate are the MISMATCH rows' own
  elements), the 18 modelled-only rows, and the 8 not-implemented
  rows.
