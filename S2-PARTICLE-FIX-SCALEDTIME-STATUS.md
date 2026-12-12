# S2-PARTICLE-FIX-SCALEDTIME — stateful ComputeScaledTime fix (PC lane)

Lane: S2-PARTICLE-FIX-SCALEDTIME. Target row: ledger-G069 line 165,
VA 00837940 (canon NiTimeController::ComputeScaledTime, nitimecontroller.cpp).
Port counterpart: `EmitterController::compute_scaled_time` in
crates/fo3_render/src/particle_system.rs (w27 lineage).
Prior record: S2-RA-PARTICLE-PEND-STATUS.md — MISMATCH, element-level
analysis complete (stateful accumulator vs port's pure function).

## Scope
- Fix ONLY row 00837940: implement the stateful trace element-exactly:
  (1) start-time sentinel init (start == -FLT_MAX → start := time);
  (2) last-time sentinel (last == -FLT_MAX → weight-adjusted := 0,
      elapsed := (flags & 1) ? 0 : time; else elapsed := time - last);
  (3) weight-adjusted += frequency × elapsed; scaled := weight-adjusted
      + phase; last := time;
  (4) thread-local cache: return cached scaled value when hi/lo/input/
      cycle-type all match; cache stored on compute path;
  (5) cycle transform only when hi != -FLT_MAX and lo != +FLT_MAX:
      case 0 wrap via Remainder(scaled - lo, span) + lo (span == 0 → lo);
      case 1 ping-pong on Remainder(scaled, 2·span) then + lo;
      other cycle types: no transform;
  (6) unconditional clamp into [lo, hi] for ALL cycle types;
  (7) reverse bit (flags >> 4) & 1: scaled := hi - (scaled - lo);
  (8) cache store; return.
- Constants/thresholds not named in the RA record to be re-derived
  from the binary itself (exe bytes arbitrate).
- NO ledger edits. Local commit only, no push.

## Stages
- [x] Verify w27 HEAD + blob-compare particle_system.rs vs a0b3c97
- [x] SAFETY CHECK: enumerate already-flipped rows in the same port
      file reading/writing the shared controller state (esp. 00abc2f0's
      gate); stop+report if the fix would change any flipped trace
- [x] Baseline crate tests BEFORE editing; state expected delta
- [x] Re-derive unnamed constants from the binary
- [x] Implement stateful trace
- [x] Tests pinning stateful behaviour across call sequences
      (expectations computed from canon, never from code output)
- [x] Re-run tests; process-list check; commit; record hash here

## Result — DONE 2026-12-05
- **Commit `9cc1541`** on branch port/s2-w27 (stacked on b1db4de),
  "S2 PARTICLE-FIX: stateful ComputeScaledTime (VA 00837940,
  ledger-G069 line 165)" — 1 file changed
  (crates/fo3_render/src/particle_system.rs), +299/-18. Local only,
  no push. Row: ledger-G069 line 165, VA 00837940.
- Implementation: compute_scaled_time is now &mut self and follows
  the canon trace element-for-element: start-time sentinel init;
  last-time sentinel restart (weight := 0, elapsed = flags&1 ? 0 :
  time); weight-adjusted accumulation in f64 (single x87 chain
  model); scaled = weight + phase; last-time store; thread-local
  cache (new module-level SCALED_TIME_CACHE, keyed on hi/lo/
  pre-transform scaled/cycle, result stored after the transform);
  sentinel-gated cycle transform over the lo/hi key times (case 0
  CRT-fmod wrap of scaled - lo with the < lo span fixup; case 1
  ping-pong folding the scaled value itself; span == 0 → lo);
  unconditional if/elif clamp into [lo, hi]; reverse-bit reflection
  hi - (scaled - lo) in f64. New field weight_adjusted_time
  (canon +0x24, default 0.0). NaN branch behaviour matched to the
  fucom sequences.
- Baseline (before edit): fo3_render 41 lib + 1 integration tests,
  all passing, exit 0. Expected delta stated before editing: +9 new
  tests, no other change.
- After: **50 lib + 1 integration tests, all passing, exit 0** —
  exactly the stated delta. All 9 new scaled_time_tests pass:
  accumulation across calls with frequency change (incl. backwards
  time and direct state-field assertions), first-call elapsed = 0
  under flag bit 0, thread-local cache reuse (reverse bit not in
  the key) and cross-instance cache sharing, cycle-0 wrap with
  non-zero lo, cycle-1 ping-pong folding the scaled value (incl.
  negative), zero span → lo, unconditional clamp for cycle 3,
  unset key range still clamping to -FLT_MAX, reverse-bit
  reflection. All expectations hand-computed from the canon trace.
- Process-list checks before building and before committing: the
  only cargo/rustc on the PC belonged to the w52 lane
  (A:\Project\openfo3-s2-w52, target A:\tmp\s2t-w52, crate fo3_esm);
  nothing ran against the live w27 tree. Builds used the private
  target dir A:\tmp\s2t-w27, CARGO_BUILD_JOBS=2, windowless.
- No ledger edits. No other rows touched: update_time_gate and
  EmitterController::update are unchanged code (the gate now calls
  the stateful callee, exactly as canon's gate calls canon
  ComputeScaledTime).

## Safety-check result — PROCEED (no flipped trace changes)
Verified 2026-12-05 (VM file read + PC git grep over the whole w27 tree):
- w27 HEAD = b1db4de (BESPOKE-5-FIX stack); working tree clean;
  particle_system.rs blob at HEAD == blob at a0b3c97
  (cde540bf98d269a341ab1cff80f4fbcb3c2b4293). File unchanged; fix
  stacks on b1db4de.
- `compute_scaled_time`, `update_time_gate`, `EmitterController` are
  referenced ONLY inside particle_system.rs in the entire tree
  (git grep). No test anywhere in the tree references any of them;
  the file itself contains no tests.
- Only in-tree caller chain: EmitterController::update →
  update_time_gate → compute_scaled_time. Canon's gate body
  (NiTimeController::Update) itself calls canon ComputeScaledTime,
  so making the callee stateful moves the composed gate/update
  behaviour TOWARD canon, not away from it.
- New state is additive only: one new field `weight_adjusted_time`
  (canon +0x24) and one new thread-local cache — both read/written
  ONLY by compute_scaled_time. No other function reads them.
- Fields the fix newly mutates are this row's own canon stores:
  start_time (+0x1C sentinel init) and last_time (+0x20 store).
  Other readers (update's last_time checks, init_timing's write)
  are unaffected as functions; canon's update reads the same
  m_fLastTime that canon ComputeScaledTime maintains.
- lo_key_time/hi_key_time (+0x14/+0x18) are only READ by the fix,
  never written; their only other reader is update's offset line
  (read-only there too). copy_member_data does not copy the new
  field — it already does not copy last_time either, so its trace
  is unchanged.

## Canon re-derivation (this lane, from exe bytes)
Binary: playercam-work/Fallout3.exe. Full body 0x837940–0x837baf
disassembled (scratch canon_837940.txt + dis2.py run).
- Field offsets: flags +0x08 (word), frequency +0x0C, phase +0x10,
  lo +0x14, hi +0x18, start +0x1C, last +0x20, weight-adjusted +0x24.
- Sentinel constants read from exe bytes: qword at 0xDB7268 =
  -3.4028234663852886e+38 (=-FLT_MAX), qword at 0xDC2D78 =
  +3.4028234663852886e+38 (=+FLT_MAX). Start/last compare against
  -FLT_MAX; switch gate: hi != -FLT_MAX && lo != +FLT_MAX.
- TLS cache block (edi from fs:[0x2c] TLS array): +0x284 cached
  result, +0x288 cached cycle (dword), +0x28C cached input
  (= PRE-transform scaled value), +0x290 cached lo, +0x294 cached
  hi. Check order hi, lo, input, cycle; hit returns cached result
  BEFORE the transform; on a miss the four key fields are stored
  BEFORE the transform and the result field after it.
- Remainder helper: call 0xC0345A → jmp 0xC100B0, the CRT fmod
  wrapper (operands stored as f64 qwords) = exact truncated fmod,
  modelled in f64. Case 0 passes (scaled - lo, span) then adds lo
  (AddLowKey) and adds span if result < lo. Case 1 passes
  (scaled, 2*span); negative result += 2*span; result > span →
  2*span - result; then + lo. span == 0 (or NaN) → scaled := lo.
- Clamp AFTER the switch, unconditional, if/elif form:
  scaled > hi → hi; elif scaled < lo → lo. Runs even when the
  switch was sentinel-skipped.
- Reverse: bit (flags >> 4) & 1 → scaled := hi - (scaled - lo),
  applied AFTER the clamp.
- x87 rounding model (crate convention): each ledger assignment is
  an f32 store; the weight accumulation (freq*elapsed + weight) is
  a single x87 chain stored once → computed in f64, cast to f32;
  the reverse reflection likewise in f64; all other ops are plain
  f32 ops (single correctly-rounded op each). Remainder via f64 %.
- NaN behaviour matched branch-for-branch against the fucom/test
  sequences (NaN hi/lo skips the switch; NaN span takes the
  scaled:=lo path; NaN scaled passes the clamp unchanged).

## Notes
- Worktree: A:\Project\openfo3-s2-w27 (verify HEAD first; stack fix on
  current HEAD). Private target dir A:\tmp\s2t-w27.
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=2.
