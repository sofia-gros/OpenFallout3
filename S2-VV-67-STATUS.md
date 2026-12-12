# S2-VV-67 STATUS — row 007de400: wire proven point-at-distance limit 256.0f

Started: 2026-12-07 20:05 JST. Lane VV-67 (fix lane, step 2 / 手順⑦の②).

## Task
VV-66 left row 007de400's point-at-distance limit as seam input `limit_global_value`
(value held unproven). INV-10 proved the value: **256.0f** (bits 0x43800000).
Apply the proven value as a named descriptive constant in the port; do NOT touch
any other row; do NOT touch row 007d6300. Commit on local clone, no push, no
ledger flip (RA-74 judges VV-66's set; a re-audit will judge this commit).

## Evidence read (INV-10, ~/workspace/openfallout3/inv-10/evidence.txt)
- Function at 0x007de400 loads the limit via `flds 0xdc2e08` at 0x007de792.
- f3_decomp/build/units.json maps the decompiler symbol to 0x00dc2e08
  (also aliased `__real@43800000` and `_g_maxDist` at that address).
- File bytes at 0x00dc2e08 (.rdata): 00 00 80 43 = 256.0f. No writes exist;
  it is a compile-time constant, not a BSS global. Second consumer at
  0x007f1040 confirms (128/256/512 progression decodes exactly).
- NOTE: the corpus DAT_ name is NOT a raw address — do not write the DAT_
  name or raw address in code/comments.

## Progress
- [x] Evidence read and confirmed.
- [x] Clone vv-67 from vv-66 (local clone, tip 08472ab; origin re-pointed to
  https://github.com/sofia-gros/OpenFallout3.git; git identity set).
- [x] Locate `limit_global_value` seam uses for row 007de400: ONLY the
  parameter + one use inside `path_validity_recheck` in
  crates/fo3_combat/src/wv_b13/am.rs. NO call sites exist anywhere in the
  tree (no production caller, no test caller) — verified by grep.
- [x] Wire named constant 256.0 (see Change below).
- [x] Boundary test: partial — see Test note below.
- [x] Scoped tests once at end: `cargo test -p fo3_combat wv_b13` under
  flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
  CARGO_TARGET_DIR ~/workspace/openfallout3/vv-67/target (deleted after).
  Result read from log ~/workspace/openfallout3/vv-67/test.log:
  **149 passed / 0 failed** (VV-66's 146 + the 3 new tests, all ok).
- [x] Commit (no push): **9a6c093** on branch wv-b13 of
  ~/workspace/openfallout3/vv-67/clone, parent 08472ab (VV-66 group 4).
  Ledger NOT flipped (per brief).

## DONE — 2026-12-07. Awaiting the short re-audit of commit 9a6c093.

## Change (crates/fo3_combat/src/wv_b13/am.rs only)
- Added `pub const POINT_AT_DISTANCE_LIMIT: f32 = 256.0;` directly above
  `path_validity_recheck`, with a plain comment stating it is a compile-time
  constant in the original (no decompiler name, no raw address anywhere).
- Removed the `limit_global_value: f32` seam parameter from
  `path_validity_recheck`; the fast-actor branch now assigns
  `limit = POINT_AT_DISTANCE_LIMIT;`. The stale "documented hold /
  runtime-initialized" comment is replaced. Header comment updated to name
  the constant. No other row touched; row 007d6300 untouched.
- Rationale for removing the parameter instead of supplying it at a call
  site: there are no call sites to supply it at, and in canon the value is
  a compile-time constant read inside the function, not an input. When a
  production caller is wired later it needs no limit argument.
  RE-AUDIT MUST CHECK: this signature change (seam param removed) and that
  no other tree code depended on the old 17-arg-plus-limit signature
  (grep says none did).

## Test note (boundary case)
The numeric boundary (cell = total - 256 vs the halving fallback that
f32::MAX always triggered) is NOT observable in the existing test
structure: the function's only output channel is the tag-only `Log`, and
the computed `cell` is discarded in the body (`let _ = cell;`) — both
limit values produce the identical log tag "point_at_distance(0,cell)".
Expressing the numeric difference would require restructuring the log
contract, so per the brief it is recorded here instead of forced.
What the new tests DO pin (in am.rs `mod tests`):
- `point_at_distance_limit_value`: POINT_AT_DISTANCE_LIMIT == 256.0 and
  its bits == 0x43800000.
- `recheck_fast_actor_uses_global_limit`: speed 300 (x0.5 = 150 > 100)
  takes the global-limit branch; exact log asserted.
- `recheck_slow_actor_keeps_default_limit`: speed 100 (x0.5 = 50) does
  not read the global limit; exact log asserted.
