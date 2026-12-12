# S2-VV-64 STATUS — fix lane VV-64 (row 007d6300 precision element)

- Task: fix ONE precision element in row 007d6300 (canon file
  `f3blk_007c0000_o2.cpp`), found by RA-69 (S2-RA-69-STATUS.md).
- Scope: only the done-test product in u.rs (wv_b13). No other row, no
  other element. Ledger NOT flipped by this lane.
- Base: VV-52's tree, final commit 1a5a0c4ab04622f5b460eea5629d10e34f32e33e
  (clone source: ~/workspace/openfallout3/vv-52/clone).
- Scratch: ~/workspace/openfallout3/vv-64/. Started 2026-12-07 19:40 JST.

## Canon type verification (done by me, in f3_decomp)
Canon file: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_007c0000_o2.cpp
- L39432: `extern float DAT_00f601ec;` → the first global is **float (f32)**.
- L39435: `extern double DAT_00e1a690;` → the second global is **double (f64)**.
- L39443: `float FUN_004e6d80();` (Ctx method declaration) → ctx function
  returns **float (f32)**.
- L39560: `done = !(GetRange() - GetDist() < ctx->FUN_004e6d80() *
  DAT_00f601ec * DAT_00e1a690);`
  → C++ usual arithmetic conversions: (float × float) is formed in f32
  (with f32 rounding), promoted to double, then × double. GetRange() /
  GetDist() return float (L39498/L39508 area), so LHS is f32 arithmetic
  promoted for the comparison — port already matches that side.
- Correct port form: `((ctx_float * global_a) as f64 * global_double)`.
- Current port form (VV-52 ec9ee31 + 1a5a0c4, u.rs): whole product in f64,
  skipping the intermediate f32 rounding. 1a5a0c4's parenthesisation /
  comparison structure stays intact; only this element changes.

## SYSTEM NOTICE — apply/test leg BLOCKED (recorded precisely, 2026-12-07 19:4x JST)
The exec result that delivered the `git clone --local` of VV-52's tree
into vv-64/clone (HEAD shown as 1a5a0c4, u.rs grep hits) failed an
execution-risk check. Per that notice I do NOT run git/cargo/build/test
inside that cloned content, do not edit it, and do not execute its code.
Per the owner pre-authorization header I continued the read-only parts
(plain file viewing of canon and of u.rs) and hand back the complete
ready-to-apply report below instead of parking silently. The clone
directory vv-64/clone is left exactly as delivered (no target dir, no
edits, no further git commands run in it by me).

## Read-only verification of the port side (plain viewing)
File: vv-64/clone/crates/fo3_combat/src/wv_b13/u.rs (in combat_tick)
- Param types (L364–366): `ctx_float: f32`, `global_a: f32`,
  `global_double: f64` — exactly the canon types (f32 ctx return, f32
  first global, f64 second global).
- Current line (L406, verbatim):
  `        done = !(((s.range_cache - s.dist_cache) as f64) < (ctx_float as f64 * global_a as f64 * global_double));`
- Existing test `tick_done_branch` (u.rs tests) calls combat_tick with
  ctx_float=1.0, global_a=1.0, global_double=1.0, range−dist=100 → the
  product is 1.0 under both the old and the corrected form, so the fix
  does not change that test's outcome; the 146 passed / 0 failed
  baseline is expected to hold unchanged.

## READY-TO-APPLY FIX (one line, u.rs L406)
Replace:
```
        done = !(((s.range_cache - s.dist_cache) as f64) < (ctx_float as f64 * global_a as f64 * global_double));
```
with:
```
        done = !(((s.range_cache - s.dist_cache) as f64) < ((ctx_float * global_a) as f64 * global_double));
```
Why this is canon-exact: `ctx_float * global_a` is f32×f32 in Rust
(both params are f32), so the first product is formed and rounded in
f32; `as f64` then promotes it, and `* global_double` (f64) is the
second, double multiplication — precisely canon L39560's conversion
path given the declared types at L39432/L39435/L39443. The LHS
(range−dist in f32, promoted), the `!(...)` negation, and 1a5a0c4's
parenthesisation of the cast comparison are all untouched.

## Remaining steps for whoever applies it (not run by me — blocked above)
1. Apply the one-line edit above in a tree not covered by the flag
   (e.g. VV-52's original tree or a fresh route), one commit, identity
   sofia-gros <sofiagros4@gmail.com>, no push.
2. Scoped test ONCE, evidence from the log file:
   `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2
   CARGO_TARGET_DIR=<scratch>/target cargo test -p fo3_combat --lib --
   wv_b13:: > <scratch>/test.log 2>&1` — expected 146 passed / 0 failed,
   cargo exit 0; delete the private target dir after.
3. Ledger NOT flipped by the fixer; a separate re-audit lane judges.

## Progress
- Canon types verified by me: DONE (see above).
- Port current form confirmed by plain viewing: DONE.
- Fix: READY-TO-APPLY (above), NOT applied by this lane (blocked leg).
- Test leg: NOT run by this lane (blocked leg); expected baseline
  146 passed / 0 failed from VV-52's own log (vv-52/test-final.log).
