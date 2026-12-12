# S2-RA-PARTICLE-FIX2 — scoped independent element re-audit of the 8 fixed PARTICLE rows (w27 @ 6efbd16)

Lane: S2-RA-PARTICLE-FIX2 (VM, read-only audit; no builds, no tests,
no flips, no code changes). Port read from the PC worktree
A:\Project\openfo3-s2-w27 @ 6efbd16 (on b25527e) via the SSH helper
(git show / git grep, read-only); full fix diff saved in scratch.
Canon: f3_decomp C++ (nipsysemitterctlr.cpp, nipsysmeshemitter.cpp,
nitimecontroller.cpp); ledger-G072 traces as check; Fallout3.exe
(VM copy, playercam-work) as arbiter — all settled values re-read
by THIS lane at the real VAs (PE section mapping, image base
0x400000; Ghidra DAT_ in this unit = real VA + 0x148000).

## Binary re-verification (this lane, independent)

- u16 @0x01066f5c = **15** (per-interval cap initial value)
- ptr @0x01066f54 -> 0xe8c20c = **"BirthRate"**; ptr @0x01066f58 ->
  0xe8c1fc = **"EmitterActive"**
- f64 @0x00dba730 = **100.0** (phase range); f64 @0x00dc8dc8 =
  **32767.0** (divisor)
- f32 @0x00e2cc48 = **-3.402823466e+38** (-FLT_MAX, manager time)

All five agree with the fix lane's re-verification and with
S2-RA-PARTICLE-FULL's arbitration.

## Verdict summary

- **PASS: 8** — 00abc080, 00abc2f0, 00abb890, 00c1ba50, 00abbb40,
  00abbe90, 00abbdf0, 00abd330
- **MISMATCH: 0**
- **UNPROVEN: 0**

## Per-row verdicts

| VA | Verdict | Evidence |
|---|---|---|
| 00abc080 | PASS | EmitterController::default now sets max_particles_per_interval = **15** (particle_system.rs:1615); binary u16 @0x01066f5c = 15 re-read by this lane. The field's only consumer is the interval-emission cap (PS:1750-1751), the row's own function. Every other element of EmitParticlesInInterval was already PASS in S2-RA-PARTICLE-FULL and is untouched by the diff. |
| 00abc2f0 | PASS | (a) Manager branch: update() now stores **NEG_TIME** (-FLT_MAX) into controller_time when manager_controlled() (PS:1871-1873); binary f32 @0x00e2cc48 re-read = -FLT_MAX; canon FUN_00c1c630 Manager() branch. The surrounding update() element order (scaled-last reset on time regression, target/target-modifier early-outs, manager store, last-time span check, gate call, interpolator null checks) matches the canon body order exactly. (b) Gate: new update_time_gate (PS:1688) reproduces canon FUN_00a36250 (nitimecontroller.cpp @fnv 0x00a36250) element-for-element: inactive (bit 3 clear) -> true; active and (last_time != time or force bit 7): if compute-scaled bit 6 set, compute scaled time — if it equals controller_time and no force, return true, else store it; clear bit 7 (canon's SetControllerActive(false) body is `flags & ~0x80`, exactly the port's `flags &= !0x80`); return false. update() early-returns when the gate returns true, exactly where canon FUN_00c1c630 does `if (FUN_00a36250(*time)) return;`. See Flag (1). |
| 00abb890 | PASS | EMITTER_BIRTH_RATE_ID = "BirthRate", EMITTER_ACTIVE_ID = "EmitterActive" (PS:1402-1403); binary pointers @0x01066f54/58 dereference to exactly those strings (re-read by this lane). get_interp_controller_index structure (case-insensitive -> 0 / 1 / 0xFFFF) was already PASS and is unchanged apart from the shared constants. |
| 00c1ba50 | PASS | interp_controller_id (PS:1420-1421) returns the same two corrected constants for indices 0 / 1 and None otherwise — the same pointers canon FUN_00c1ba50 returns (index 0 -> ptr @0x01066f54, index 1 -> ptr @0x01066f58, other -> null). |
| 00abbb40 | PASS | copy_member_data dest phase = `(unit_random_f64(rng) * PHASE_RANDOM_RANGE) as f32` (PS:2186), PHASE_RANDOM_RANGE = 100.0 (PS:22); unit_random_f64 = next_int as f64 / 32767.0 (PS:39-41). Canon CopyMemberData @fnv 0x00c1bd30: `phase = GetRandomNumber() / DAT_01029790 * DAT_01017a40` under the same (dest flags & 6) == 0 && dest phase == 0.0 gate the port keeps; binary settles divisor 32767.0 and multiplier f64 @0x00dba730 = 100.0, computed in double and stored to the float phase — exactly the port's shape. The old TAU multiplication is gone. |
| 00abbe90 | PASS | link_object carries the identical phase fix (PS:2162, same gate (flags & 0x6) == 0 && phase == 0.0, canon @fnv 0x00c1c0e0 current-version branch). Extra element verified: EmitterCtlrData::take_bool_keys (PS:1536) no longer clears bool_key_count — it clears only bool_key_type and bool_present. Canon bool steal: SetAnimationKeys(fields[7], fields[8], fields[6]), then clears fields[6] (type), fields[7] (keys) and byte 0x24 (presence); fields[8] (count) is NOT cleared. The float steal is untouched and still clears its count, matching canon (float steal clears fields[2]/[3]/[4] + byte 0x14). |
| 00abbdf0 | PASS | interpolator_channel_matches (PS:1471-1478): index 0 -> FloatKeys \|\| BlendFloat only; index 1 -> BoolKeys \|\| BlendBool; all other indices -> false. Canon FUN_00c1c040 (nipsysemitterctlr.cpp @fnv 0x00c1c040): type 0 checks the two float nodes; type 1 checks the bool node OR the blend cast; else false. The previous every-index blend-bool fallback is removed. |
| 00abd330 | PASS | RefCountedSlot::release (particle_mesh_emitter.rs:216) now returns **&mut Self** and implements the vtable reset. Canon FUN_00c1d660 (nipsysmeshemitter.cpp @fnv 0x00c1d660; ledger-G072 SIG returns the cls pointer): pointee decrement, delete virtual at zero; **then** `self->m_00 = &DAT_0101dce4` (unconditional, outside the pointee-null block); **then** global-count decrement; flags & 1 -> memory release (FUN_00aa1460, size 0xC); return self. Port order is identical: pointee decrement/delete block, `vtable_reset = true`, `*global_count -= 1`, flags & 1 sets `memory_released`, return self. See the dedicated judgement below. |

## Flag (1) — the time gate and the split: JUDGED CANON, no collateral change

- The gate is canon's own behaviour, not a port invention: canon
  FUN_00c1c630 (the 00abc2f0 body itself) calls FUN_00a36250 and
  returns immediately when it reports true; FUN_00a36250 returns
  true for any controller whose active bit (bit 3) is clear. So
  update() early-returning for inactive controllers is exactly
  what canon does; the old unconditional update was the defect.
- No other flipped row's behaviour was changed by the split of
  update_scaled_time into compute_scaled_time + update_time_gate:
  repo-wide git grep at b25527e shows the old update_scaled_time
  had exactly ONE caller — EmitterController::update (row
  00abc2f0 itself, PS:1863 old). At 6efbd16, compute_scaled_time
  is called only from update_time_gate, and update_time_gate only
  from update(). The other shared items the diff touches are each
  confined to their own MISMATCH rows: the ID constants are used
  only by the two ID functions (00abb890 / 00c1ba50),
  take_bool_keys only by link_object (00abbe90), the phase
  computation only by copy_member_data / link_object (00abbb40 /
  00abbe90), the cap default only by interval emission
  (00abc080), and RefCountedSlot::release has no other caller in
  the repo (git grep: definition only). The 37 flipped PARTICLE
  rows are behaviour-unchanged.

## Flag (2) — compute_scaled_time's clamp branch: does NOT touch any of the 8 rows' elements

- The scaled-time VALUE computation is canon's ComputeScaledTime
  virtual (nitimecontroller.cpp), a separate canon row — it is
  not one of the 8 rows audited here. Within row 00abc2f0, the
  elements charged by S2-RA-PARTICLE-FULL were (a) the manager
  time and (b) the FUN_00a36250 gating semantics; the gate's
  elements (when compute is invoked, the equality early-out, the
  store, the bit-7 clear) are implemented exactly, independent of
  how the callee computes the value — the same callee standard (†)
  the predecessor audit applied to other rows.
- The clamp choice is also canon-consistent for that separate
  row: canon ComputeScaledTime (@fnv 0x00a6cd60) ends with an
  unconditional clamp of the scaled time into [lo, hi] for ALL
  cycle types; it never aborts the update. The old conflated
  function's clamp-out-of-range abort belonged to neither canon
  body (not the gate, not ComputeScaledTime), so removing it
  cannot be a regression against either.
- Residual note (not charged to any of the 8): compute_scaled_time
  remains a simplified model of ComputeScaledTime (no
  weight-adjusted accumulation, thread-local cache, or reverse
  bit). That fidelity question belongs to the ComputeScaledTime
  row's own audit in its own chunk, and is unchanged in kind from
  the pre-fix code.

## 00abd330 dedicated judgement — the fix lane's "fully provable" claim is CORRECT

The canon body is fully present in f3_decomp @fnv 0x00c1d660 and
corroborated by the ledger-G072 trace (return type = the slot
pointer type). Every element is provable and is implemented:
return = this (port: &mut Self, always non-null); vtable reset
unconditional and ordered after the pointee decrement/delete
block and before the global-count decrement (port code order
matches line-for-line); flags & 1 memory release recorded in
memory_released instead of being conflated into the return value.
No seam was needed and none was left.

## Naming rule

PASS. Grep of the full fix diff (git show 6efbd16) for
FUN_ / DAT_ / Cls_ / param_ / unk_ / GlobalObject = **0 hits**
(independently re-run by this lane; also zero in the fix lane's
own check).

## Flip scope

Exactly these **8 rows** are flip-eligible on this audit (subject
to the coordinator's VM cargo check / PC batch at w27 @ 6efbd16):

00abc080, 00abc2f0, 00abb890, 00c1ba50, 00abbb40, 00abbe90,
00abbdf0, 00abd330

No other row is certified by this audit. The 18 modelled-only and
8 not-implemented PARTICLE rows from S2-RA-PARTICLE-FULL stay
pending.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle-fix2/
(fix.diff = the full git show of 6efbd16 used for this audit).
