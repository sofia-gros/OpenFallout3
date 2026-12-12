# S2-VV-68 STATUS — fix lane VV-68

- Scope: row 007d02e0 ONLY — restore double-precision form of the SECOND distance comparison in `queue_state_advance` (crates/fo3_combat/src/wv_b13/ae.rs), reversing VV-66's erroneous f32 change (group-2 commit 76fa914). Canon: src/f3staging/f3blk_007c0000_o2.cpp. No other row touched; 007d6300 / 007de400 untouched. No ledger flip, no push.
- Tree: ~/workspace/openfallout3/vv-68/clone, `git clone --local` from vv-67/clone (tip 9a6c093), origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity sofia-gros <sofiagros4@gmail.com> set.
- Started: 2026-12-07 20:07 JST.

## Evidence read first-hand
- RA-74 status: 007d02e0 settled DOUBLE by binary; VV-66 f32 form = MISMATCH.
- Disassembly ra-74/dis-7d02e0.txt:
  - First comparison (float): 0x7d049c `flds 0x4(%eax)`, 0x7d049f `fiaddl` (int const), 0x7d04a9 `fcompp` — no double store.
  - Second comparison (double): 0x7d0522 `flds 0x4(%eax)` (bound m4), 0x7d052a `fstpl 0xc(%esp)` (stored as 64-bit double local), 0x7d053e `fildl (%esi)` (int setting), 0x7d0540 `faddl 0xc(%esp)` (double add), 0x7d0544 `fcompp` vs length from FUN_00432bd0 call at 0x7d0539.
- VV-66's change for this row (in 76fa914, ae.rs only, 2 lines):
  - `bound2: f64` → `bound2: f32`
  - `if (len2d as f64) < bound2 + global_int as f64` → `if len2d < bound2 + global_int as f32`
- Diff 1a5a0c4 (pre-VV-66) ↔ HEAD for ae.rs = exactly those 2 lines; no other later changes in the file/function. Callers are only the in-file tests passing 0.0 literals (type-inferred, unaffected).

## Fix
- Reversed exactly those 2 lines (see commit). First comparison `if dist1 < bound1 + global_const` (all f32) untouched.

## Canon read first-hand (vv-66/canon/007d02e0.cpp)
- First: `float dist = sqrtf(d.SqrLength()); if (dist < it->mc->V1dc(&bound)->m4 + DAT_00f5fdcc)` — float. Port's first comparison untouched.
- Second: `double r = it->mc->V1dc(&bound2)->m4; const int& n = *DAT_00f5fdc8.FUN_004241e0(); if (d.FUN_00432bd0() < r + n)` — double. Matches restored port form.

## Result
- Commit fbecfcb on branch wv-b13 (on 9a6c093). 1 file changed, 2 insertions, 2 deletions.
- Proof: `git diff 1a5a0c4 -- crates/fo3_combat/src/wv_b13/ae.rs` is EMPTY after the fix — ae.rs is byte-identical to the pre-VV-66 form; the function carries no other rows' fixes, so nothing else was disturbed.
- No test pinned the float form (in-file test callers pass 0.0 literals).

## Tests
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock cargo test -p fo3_combat wv_b13` (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/vv-68/target, deleted after).
- Result read from ~/workspace/openfallout3/vv-68/test.log: **149 passed / 0 failed** — matches VV-67's verified count (149/0).
- COMPLETE 2026-12-07 ~20:13 JST. No ledger flip, no push.
