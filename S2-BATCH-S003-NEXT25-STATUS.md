# S2-BATCH-S003-NEXT25 — PC BATCH (build/test + ledger flip)

- Lane started: 2026-12-05 ~10:28 JST
- Commit under test (ONLY this snapshot): 51215374e14500931aee7cd994dd82bb55431542
- PC worktree: A:\Project\openfo3-s2-w01 (branch port/s2-w01), crate fo3_esm
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S003.tsv
- Flip list (exactly 6): 00448af0, 004479f0, 00447a50, 0045be20, 0045a840, 00458a30
- DO NOT FLIP: 00448d10 (RA HELD — header-load failure path)

## Baseline (pre-edit, this lane measured)
- ledger-S003 合格 count BEFORE: 526 — matches coordinator baseline (526). Proceeding.
- Expected after flip: exactly 532 (delta +6, these rows only).

## Unproven-marker gate — PASS for all 6 flip rows
Grep over RA + CK + both implementation records (S2-W3-S003-NEXT25-STATUS.md,
S2-W3-S003-NEXT25-FIX-STATUS.md) for: unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed / residual risk /
could not be isolated / not isolated / risk named.
- All "modelled" hits touching flip rows are RA seam judgements explicitly judged
  NON-BLOCKING with reasons (intrusive-list Vec modelling 004479f0/00447a50,
  cast seam 0045be20, String byte-length 0045a840, CountedObject model 00458a30) —
  per brief, these do not block.
- The only "unproven-as-modelled" element in the RA record is the 00448d10
  load-failure path — that row is HELD and NOT in the flip list.
- No other marker (disclosed / residual risk / not isolated / etc.) appears anywhere.
- Gate result: 6/6 flip rows fully proven, none held.

## Stages
- [x] Early status created; RA/CK/impl records read
- [x] Ledger baseline verified: 526
- [x] Unproven-marker gate: PASS (6/6)
- [x] PC telemetry (before): RAM used 29.2% (≤85% OK), A: free 110.2 GB, C: free 34.4 GB (both ≥30 GB OK), GPU temp query returned 37.73; no cargo/rustc running in snapshot dir at start
- [x] Snapshot: git archive of named commit 5121537 -> A:\tmp\s2-batch-next25.tar, SHA-256 7836911020082371111E5A33F8A8382C9912C55E704E9E735CB7EC668A858CC8 (matches CK record exactly), size 10772480; extracted to A:\tmp\s2snap-w01 (407 files, matches CK); ALL extracted files' mtimes RESET TO NOW after extraction — confirmed
- [x] cargo check -p fo3_esm (snapshot): PASS, exit 0 (driver over SSH, log A:\tmp\s2-batch-next25-check.log, target A:\tmp\s2t-snap-w01, CARGO_BUILD_JOBS=3)
- [x] cargo test -p fo3_esm (snapshot): PASS, exit 0 (log A:\tmp\s2-batch-next25-test.log)
  - lib: **247 passed / 0 failed** — exact tripwire (NOT the stale 251 shape)
  - integration: **37 passed / 0 failed** (9+1+6+8+5+6+2)
  - doc: 0
  - **TOTAL: 284 / 0** — matches CK counts at this commit exactly
- [x] Telemetry (after): RAM used 29.3%, A: free 110.1 GB, C: free 34.4 GB — all within limits
- [x] Ledger flip (field 5 only, 6 rows) + post-flip recount

## Flip result
- Flipped to 合格 (field 5 only; all 8 fields and row order preserved):
  00448af0, 004479f0, 00447a50, 0045be20, 0045a840, 00458a30
- 00448d10 NOT flipped (still 関数がない未実装) — RA HELD, as instructed.
- ledger-S003 pre-flip: **526 合格** → post-flip (re-counted from disk): **532 合格**
  (delta +6, these rows only; total rows 687 unchanged)

## Final verdict
**S2-BATCH-S003-NEXT25: PASS** — snapshot build/test at 51215374e14500931aee7cd994dd82bb55431542
reproduces CK's 284/0; gate PASS 6/6; ledger-S003 flipped 526 → 532 for exactly the 6 RA-PASS rows.
No code edits, no pushes, no GitHub writes by this lane.
