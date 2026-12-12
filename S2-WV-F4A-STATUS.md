# S2-WV-F4A STATUS — wave-B-05 / f3blk_004a0000_o2.cpp — WAVE COMPLETE

Lane: WV-F4A (drafting only). Clone: vm-drafts/wv-f4a (base HEAD da77641, branch wv-f4a).
Scratch: step2-scratch-wv-f4a/ (targets.tsv, bodies/, crate/, drafted.tsv, named_holds.tsv, MAPPING.md, PLACEMENT.md, fin-test logs).

## Landed check (step 1, done 2026-12-06 22:40 JST)
- Candidates (wave-B-05.tsv): **473**
- Already landed (excluded): **115** — the B136 bundle's implemented rows for this same canon file, landed at commit bca043f into fo3_esm (nw_b136_* modules, clone vm-drafts/b136) and already counted (+115) in the project draft cumulative per STEP2-STATUS. Verified three ways: B136 ROWS.md "Implemented" ∩ candidates = 115/115; the bca043f commit and nw_b136_* files located in vm-drafts/b136; no candidate VA appears in any step2-scratch-*/drafted.tsv (grep -F, 0 hits).
- B1-25's 13 landed rows for this file are category-B holds, not in the candidate set.
- **Targets: 358** (targets.tsv). Of these, 312 were B136 named-holds and 46 were not in the B136 bundle.

## Result (2026-12-06 22:54 JST)
- **Drafted and landed: 137 / 358** (drafted.tsv; modules wv_f4a_g1/g2/g2b/g3–g11 in fo3_esm).
- **Named holds: 221** (named_holds.tsv) — every one carries the per-row reason from the B136 per-row audit (step2-scratch-nextwave-b136/ROWS.md): unidentified callees/globals, file chunk IO surfaces, heap allocation with partner ctor/dtor, vtable dispatch, etc. All 24 targets that had no B136 reason were read individually in this wave and all 24 were drafted (compare/pair families), so no hold lacks a grounded per-row reason.
- Method notes: MAPPING.md (trace method, boundary checks — the float→byte two-step conversion in the blend tail was caught by a scratch test and fixed; wrapping u16/u32 semantics; f32/f64 promotions). UB recorded, not reproduced: 004b26a0's null-reference factor read.

## FIN placement (clone vm-drafts/wv-f4a, branch wv-f4a)
- `534c552` placement: 12 modules byte-identical copies of the scratch crate modules into crates/fo3_esm/src/wv_f4a_*.rs + lib.rs mod lines (13 files, +2,374).
- `07e80ad` adjustment: path rewrites (crate::g2 → crate::wv_f4a_g2 in g6/g7/g8 use lines) + expectations tests placed at crates/fo3_esm/tests/wv_f4a_expectations.rs.
- `83da170` test-build fix: per-section modules in the expectations file (duplicate-import error from the first scope-test run, fixed in one batch).
- `fb560e2` cleanup: the fix commit's `git add -A` had swept the private target dir (756 build-artifact files) into 83da170; this commit removes all of them. Final tree: clean, 0 tracked target files. Placement/adjustment commits contain no target files (verified).

## Scope test (one flock run + one re-run after the batch fix)
- Command: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in the clone, `cargo test -p fo3_esm`.
- Run 1: compile error in the expectations test file only (duplicate ListNode import across concatenated sections); lib itself compiled.
- Run 2 (final): **all fo3_esm suites pass — 456 passed / 0 failed total** (lib 358, integration suites 9+1+6+8+5+6+2, this lane's expectations **61 passed / 0 failed**, doc 0). Logs: step2-scratch-wv-f4a/fin-test.log, fin-test2.log.
- Private target dir deleted after the test (and untracked, see fb560e2). Scratch crate target also deleted.
- Forbidden-identifier grep over all drafted .rs (src + tests): **0 hits**.
- FULLTEST not run (owner stop order). No flip performed (flip frozen).

## For the coordinator rollup
- New drafted rows landed by this wave: **+137** (commits above, HEAD fb560e2).
- Holds remaining from this wave's target set: 221 (named_holds.tsv with per-row reasons).
