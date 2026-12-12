# S2-RA-PARTICLE-FIX-SCALEDTIME-2 — Status

Lane: S2-RA-PARTICLE-FIX-SCALEDTIME-2 (scoped independent re-audit, VM-side, read-only)
Target: commit 55852b7afc7cced33184e3ac95888d23bbd3ff3c on branch port/s2-w27 (worktree A:\Project\openfo3-s2-w27), on top of 9cc1541
File: crates/fo3_render/src/particle_system.rs (+43/−9)
Ledger item: G069 line 165
State: DONE — verdict PASS

## Identities verified (fresh, this lane)
- Commit 55852b7 on port/s2-w27, parent 9cc1541, 1 file +43/−9 ✓ (git show fetched fresh via PC SSH)
- Blobs: 000d4b8bdde019c46d18261fcec9f882a39f4b87 (9cc1541 — matches predecessor's verified blob) → 1015e2f5b55bb001bdd43f38a98bee1feb5a94dc (55852b7) ✓
- Exe MD5 cca1519163124089e768cfe336c416a5 ✓ (local copy playercam-work/Fallout3.exe)
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle-fix2/ (diff.txt, particle_system_new.rs, disas_cycle1.py/dis_cycle1.txt, disas_wrapper.py)

## Per-element verdicts
- **E1 — PASS.** Gate is now only `hi_key_time != NEG_TIME && lo_key_time != f32::MAX` (NEG_TIME = −f32::MAX, line 19). No is_nan anywhere in compute_scaled_time (grep: the only 5 is_nan in the file are the new tests' result asserts). Trace: NaN hi or lo → both sentinel compares true (Rust NaN != x) → switch runs, matching canon (fucomp vs sentinel qwords, unordered → PF=1 → jnp not taken → switch runs). Cycle 0: span NaN → dividend % NaN = NaN → +lo = NaN; folded<lo false; clamp compares on NaN false → NaN. Cycle 1: span NaN → two_span NaN → scaled % NaN = NaN → +lo = NaN. Result NaN in both cycles ✓.
- **E2 — PASS.** Both cycle 0 and cycle 1 conditions are now exactly `span != 0.0`; the `scaled := lo` else-path is taken only on span == 0.0 exactly. NaN span: NaN != 0.0 is true → remainder path → NaN. Matches canon: fucom span vs the persistent fldz 0, test ah,0x44 / jnp to the lo path (0x837af0) only on exact equality; unordered (NaN span) → PF=1 → fmod path. No other is_nan special-casing remains in the function ✓.
- **E3 — PASS.** Cycle 0 expression is `((scaled - self.lo_key_time) as f64 % span as f64) as f32 + lo`: scaled and lo are f32, so the subtraction is performed in f32 (rounds the dividend to single precision), then widened to f64 for the remainder. Canon (own disassembly): fsubp computes scaled−lo in x87, fstp dword [esp+0x18] @0x837b21 rounds it to f32, reloaded @0x837b25 for the CRT fmod call ✓ exact.
- **Cycle-1 dividend finding:** predecessor record is silent on an explicit f32 store for cycle 1's dividend, so this lane disassembled the site itself (0x837a81–0x837aa4, exe MD5 above). Canon: span = hi−lo stored f32 ([esp+0x10]); two_span = span+span computed from that f32 span and itself stored f32 ([esp+0xc] fstp dword @0x837a9c); the fmod dividend is the scaled value itself (an f32 local, loaded @0x8379d4) with NO arithmetic performed on it before the call — there is no computed dividend that could need an intermediate f32 rounding. Port: `(scaled as f64 % two_span as f64)` with `two_span = span + span` in f32 — widening of the exact f32 scaled and f32 two_span ✓ MATCH. No repair needed there; the repair lane correctly left it alone.

## Regression — PASS
- The full diff has exactly 3 hunks: (1) gate + cycle-0 condition/dividend (E1/E2/E3), (2) cycle-1 condition (E2), (3) the 3 appended tests. Diff outside the three repair sites + tests is empty; every other function/line in the file is byte-identical to the predecessor's verified 9cc1541 state.
- New tests hand-checked against canon trace:
  - nan_key_time_still_runs_the_transform: cycle 0 hi=NaN, scaled 1 → NaN ✓; cycle 1 (flags 2) lo=NaN, scaled 2 → NaN ✓.
  - infinite_equal_key_times_yield_nan_not_lo: hi=lo=+inf (cycle 0 and cycle 1) and hi=lo=−inf (cycle 0): gate passes (inf != ±FLT_MAX sentinels), span = inf−inf = NaN → remainder path → NaN, not lo ✓.
  - wrap_remainder_uses_single_precision_dividend: scaled 8388609, lo 0.5, hi 4.5, span 4 → f32 dividend 8388608.5 rounds-to-even to 8388608 → remainder 0 → result 0.5 ✓ (brief's hand-check expectation; old port would give 1.0).
- M1 modelling (x87 chains in f64, CRT fmod as f64 truncated remainder): unchanged — the diff does not touch the doc comment or the accumulation/reverse f64 chains; stands as previously recorded, not re-judged.

## Naming grep over the diff — PASS
- No FUN_/DAT_/Cls_/GlobalObjectO2 identifiers; no canon VAs or hex addresses in code/comments/tests (grep over diff.txt: no hits). The VA appears only in the parent commit message of 9cc1541, not in this diff.

## Verdict: PASS for ledger-G069 line 165
E1, E2 and E3 are all repaired element-exactly; cycle-1 dividend handling matches canon (no f32-store repair was needed — canon performs no arithmetic on that dividend); no regression outside the repair sites; naming clean.
