# S2-RA-PARTICLE-FIX-SCALEDTIME — Status

- Lane: S2-RA-PARTICLE-FIX-SCALEDTIME (VM-side independent element re-audit, RA pool)
- Scope: commit 9cc1541 on port/s2-w27 (worktree A:\Project\openfo3-s2-w27, stacked on b1db4de), 1 file: crates/fo3_render/src/particle_system.rs
- Row: ledger-G069 line 165, VA 00837940 (NiTimeController::ComputeScaledTime)
- Started: 2026-12-05 20:20 JST
- State: DONE — verdict FAIL (narrowed MISMATCH; see below)

## Identities verified
- Binary: playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 ✓ (matches brief)
- Commit: 9cc1541e7d4f1d2f6aa19e213d467881ae0e6733 on port/s2-w27, parent b1db4de, 1 file +299/−18 ✓
- Blobs: particle_system.rs cde540bf98d269a341ab1cff80f4fbcb3c2b4293 (b1db4de) → 000d4b8bdde019c46d18261fcec9f882a39f4b87 (9cc1541)
- Canon re-derived independently by this lane: full capstone disassembly 0x837940–0x837baf
  (ret 4 confirmed at 0x837baf), constants read from exe bytes, CRT wrapper 0xC0345A→0xC100B0
  traced (spills both operands as f64 qwords into the MSVC CRT fmod routine).
  Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle-fix/ (disas.py, dis_out.txt,
  diff.txt, particle_system_old.rs, particle_system_new.rs)

## Canon facts (this lane, from exe bytes)
- Sentinel qwords: 0xDB7268 = −FLT_MAX, 0xDC2D78 = +FLT_MAX (read directly).
- Offsets: flags +0x08 (word), frequency +0x0C, phase +0x10, lo +0x14, hi +0x18,
  start +0x1C, last +0x20, weight-adjusted +0x24. ✓ all as briefed.
- `test ah,0x44 / jp` = jump if NOT equal-or-unordered (parity trick: PF=1 for
  greater/less/unordered, PF=0 only for exact equality); `jnp` after the same test =
  jump on exact equality ONLY. This decides every sentinel/gate branch below.
- Cache (TLS via fs:[0x2c] + index [0x1179af4]): result +0x284, cycle +0x288,
  input +0x28C (= pre-transform scaled), lo +0x290, hi +0x294. Check order hi, lo,
  input, cycle; hit returns cached result; on miss the 4 key fields are stored
  BEFORE the transform, result stored after it (0x837ba3). Accumulation and the
  last:=time store happen BEFORE the cache check.

## Element table (port @9cc1541 vs canon)
| # | Element | Verdict |
|---|---------|---------|
| 1 | Start sentinel: start==−FLT_MAX → start:=time; NaN start → no store | MATCH |
| 2 | Last sentinel: last==−FLT_MAX → weight:=0, elapsed = flags&1 ? 0 : time; else elapsed = time−last; NaN last → else-branch (NaN elapsed) | MATCH |
| 3 | Accumulation order: weight := f32(freq×elapsed + weight); scaled := weight + phase (f32); last := time, all before cache | MATCH (width modelled, see M1) |
| 4 | Cache: key = hi/lo/pre-transform scaled/cycle (flags>>1)&3; hit returns cached result; keys stored pre-transform, result post-transform; zero-init; shared across instances on the thread | MATCH |
| 5 | Switch gate for finite values: runs ⟺ hi != −FLT_MAX && lo != +FLT_MAX | MATCH |
| 6 | Case 0 wrap: fmod(scaled−lo, span) + lo; if result < lo then += span; span==0 → lo | MATCH for finite inputs (precision caveat E3) |
| 7 | Case 1 ping-pong: fmod(scaled, 2·span) on the scaled value itself; <0 → += 2·span; > span → 2·span − result; + lo; span==0 → lo | MATCH |
| 8 | Other cycle types: no transform | MATCH |
| 9 | Unconditional clamp, if/elif form: scaled > hi → hi; elif scaled < lo → lo; NaN scaled passes unchanged; NaN hi/lo clamp compares behave as canon | MATCH |
| 10 | Reverse bit (flags>>4)&1 AFTER clamp: scaled := hi − (scaled − lo), single chain, one f32 store | MATCH (width modelled, see M1) |
| 11 | NaN scaled (finite hi/lo): propagates through fmod/clamp to NaN result, cycles 0/1/other | MATCH |
| E1 | **NaN hi or NaN lo, cycle 0/1** | **MISMATCH** — canon does NOT skip the switch on NaN (jnp = exact-equality only; unordered → PF=1 → switch runs, span NaN → fmod path → result NaN). Port adds `!hi.is_nan() && !lo.is_nan()` to the gate and skips the transform, returning the finite scaled/clamped value. The fix record's claim "NaN hi/lo skips the switch" is a misread of the fucom parity idiom. |
| E2 | **NaN span (hi=lo=+inf or hi=lo=−inf), cycle 0/1** | **MISMATCH** — canon takes the scaled:=lo path only on span == 0.0 exactly; NaN span proceeds to fmod → NaN. Port's `!span.is_nan() && span != 0.0` else-branch sets scaled := lo (+inf/−inf). Fix record's "NaN span takes the scaled:=lo path" is the same misread. |
| E3 | **Case-0 fmod dividend precision** | **MISMATCH (narrow)** — canon stores scaled−lo to an f32 local (fstp dword [esp+0x18] @0x837b21, reloaded @0x837b25) BEFORE the CRT fmod; port computes (scaled as f64 − lo as f64) % span in f64 with no intermediate f32 rounding. Identical when scaled−lo is f32-exact; otherwise remainders can differ (fmod is discontinuous at span multiples). Not disclosed in the fix record (its own model rule "each ledger assignment is an f32 store" would require the store). |
| M1 | Modelled/disclosed: x87 80-bit chains (accumulation; reverse reflection) modelled in f64 with single f32 store — disclosed in port doc comment + fix record; standard crate convention. CRT fmod modelled as f64 truncated remainder (Rust %): verified at wrapper level (f64 operand spill, MSVC CRT fmod dispatch); CRT internal routine not instruction-traced. | MODELLED |

## Regression check — PASS (fix lane's safety claim independently confirmed)
- Tree-wide `git grep` at 9cc1541 for compute_scaled_time / update_time_gate /
  EmitterController: 44 hits, ALL inside crates/fo3_render/src/particle_system.rs;
  zero references anywhere else in the tree (no external callers, no external tests).
- Complete blob diff (cde540b → 000d4b8) has exactly 6 hunks: (1) `use std::cell::Cell`
  import; (2) additive ScaledTimeCache struct + thread_local; (3) additive field
  weight_adjusted_time on EmitterController; (4) its Default init line; (5)
  compute_scaled_time body (the fix; signature &self → &mut self — its only production
  caller, update_time_gate, already takes &mut self); (6) additive #[cfg(test)] module.
  Every other function body in the file is byte-identical before/after — including
  update_time_gate, EmitterController::update, init_timing and copy_member_data
  (which does not copy the new field, and already did not copy last_time).
- Flipped rows in this file (ledger-G069/G072): the ledgers record no port_location
  naming particle_system.rs; the flipped rows whose port functions live in this file
  (e.g. G072:574 VA 00abc2f0's gate = update_time_gate) have byte-identical function
  bodies. Their composed behaviour changes only through the callee becoming
  canon-correct — exactly as canon's gate calls canon ComputeScaledTime. No other
  flipped row's function changed trace. New state is additive only (one field +
  one thread-local), read/written only by compute_scaled_time.

## Naming grep on the diff — PASS with one note
- No FUN_/DAT_/Cls_/GlobalObjectO2 identifiers; no canon VAs (00837940 etc.) in
  code/comments/tests. (The VA appears only in the commit message, as in prior fixes.)
- Note: one new doc comment carries the field offset "(canon +0x24)" — an offset,
  not an address; consistent with this file's existing offset-derived naming
  (flag_c4, value_d4). Flagged for the parent, not scored against the row.

## Tests spot-check
The 9 new tests' expectations were hand-verified against my canon trace
(accumulation/frequency change, flag-bit-0 first call, cache reuse incl.
reverse-bit-not-in-key and cross-instance sharing, wrap with non-zero lo,
ping-pong incl. negative, zero span, cycle-3 clamp, unset-range clamp,
reverse reflection) — all consistent with canon for the finite inputs they use.
None of them exercises the E1/E2/E3 divergent inputs.

## Verdict: FAIL for G069:165 (narrowed MISMATCH)
The fix correctly converts the pure function into canon's stateful accumulator:
sentinels, accumulation order, cache semantics, wrap/ping-pong, unconditional
clamp, post-clamp reverse reflection and all finite-input traces are
element-exact. It does NOT reach 100%: elements E1 and E2 (NaN hi/lo gate and
NaN-span handling under cycle 0/1 — both from a misread of the fucom parity
idiom in the fix lane's re-derivation) and E3 (case-0 fmod dividend missing
canon's f32 pre-rounding) diverge on defined inputs. Suggested repair scope:
drop the is_nan gate checks, take the lo-path only on span == 0.0 exactly
(NaN span then flows through the fmod path to NaN naturally), and round the
case-0 dividend to f32 before the f64 remainder.
