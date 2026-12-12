# S2-BATCH-GEN-THUNK-4 STATUS — batch verify + ledger flip, GEN-THUNK-4 slice 4

Lane: S2-BATCH-GEN-THUNK-4 (PC batch, snapshot build + ledger-S025 flip)
Scope: commit f46313e62b4d6271d7d1d4eaeb3e816dcca68361 on PC A:\Project\openfo3-s2-w30,
100 generated G-A Register rows, G-A rows 301-400, ledger-S025 lines 452-551.
Evidence: GEN f46313e, RA PASS 100/100 checks 1-5, CK PASS at same commit.
Count sequence (Improvement #18): slices 1+2 = 200 (landed) -> BATCH-GEN-THUNK-3-R
flips slice 3 (+100 -> 300) -> THIS lane flips slice 4 (+100 -> 400).
Expected PRE-EDIT count exactly 300. Observed pre-edit count: 300 (proceed).
Stage: status written, RA marker gate next, then snapshot lock/build.

## UNPROVEN-MARKER GATE
Grep of S2-RA-GEN-THUNK-4-STATUS.md for unproven/modelled/modeled/disclosed/
not element-proven/spot-check only/recorded-not-claimed/residual risk/
could not be isolated/not isolated/risk named: NO_MARKERS_FOUND. GATE PASS.

## Pre-edit count
ledger-S025 field-5 == 合格 count before flip: 300 (exact expected).

## Telemetry (before build)
RAM 48.6% in use, GPU temp ~44 C (nvidia-smi), A: free 108.3 GB, C: free 31.1 GB (both >= 30 GB floor, OK).
Snapshot lock: A:\tmp\s2snap-w30.batch-gen-thunk-4.lock written (no other lane lock present).
Snapshot build running since 2026-12-05 ~14:05 JST: git archive f46313e -> A:\tmp\s2snap-w30, mtimes reset, cargo check+test -p fo3_ui, target A:\tmp\s2t-snap-w30, logs A:\tmp\batch-gen-thunk-4-*.log, detached PID 1516.

## Build / test (snapshot)
Snapshot: git archive f46313e -> A:\tmp\s2snap-w30, all extracted mtimes reset to now, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w30, CARGO_BUILD_JOBS=3.
cargo check -p fo3_ui: exit 0. cargo test -p fo3_ui: 53+1+2+0 = 56 passed / 0 failed (TRIPWIRE EXACT PASS; fo3_ui recompiled in snapshot, not stale).
Lock removed after build/flip: A:\tmp\s2snap-w30.batch-gen-thunk-4.lock deleted.

## Flip (this lane only)
Pre-edit count: 300. Post-edit count: 400 (+100). Independent recount: awk field-5 count = 400; VA-set comparison vs pre-flip copy: exactly 100 changed rows, field 5 only, all other fields/rows byte-identical; new PASS VA set == ledger lines 452-551 set exactly.
Flipped VAs (100): 0x00c91f00, 0x00c91f60, 0x00c91fc0, 0x00c92020, 0x00c92080, 0x00c920e0, 0x00c92140, 0x00c921a0, 0x00c92200, 0x00c92260, 0x00c922c0, 0x00c92320, 0x00c92380, 0x00c923e0, 0x00c92440, 0x00c924a0, 0x00c92500, 0x00c92560, 0x00c925c0, 0x00c92620, 0x00c92680, 0x00c926e0, 0x00c92740, 0x00c927a0, 0x00c92800, 0x00c92860, 0x00c928c0, 0x00c92920, 0x00c92980, 0x00c929e0, 0x00c92a40, 0x00c92aa0, 0x00c92b00, 0x00c92b60, 0x00c92bc0, 0x00c92c20, 0x00c92c80, 0x00c92ce0, 0x00c92d40, 0x00c92da0, 0x00c92e00, 0x00c92e60, 0x00c92ec0, 0x00c92f20, 0x00c92f80, 0x00c92fe0, 0x00c93040, 0x00c930a0, 0x00c93100, 0x00c93160, 0x00c931c0, 0x00c93220, 0x00c93280, 0x00c932e0, 0x00c93340, 0x00c933a0, 0x00c93400, 0x00c93460, 0x00c934c0, 0x00c93520, 0x00c93580, 0x00c935e0, 0x00c93640, 0x00c936a0, 0x00c93700, 0x00c93760, 0x00c937c0, 0x00c93820, 0x00c93880, 0x00c938e0, 0x00c93940, 0x00c939a0, 0x00c93a00, 0x00c93a60, 0x00c93ac0, 0x00c93b20, 0x00c93b80, 0x00c93be0, 0x00c93c40, 0x00c93ca0, 0x00c93d00, 0x00c93d60, 0x00c93dc0, 0x00c93e20, 0x00c93e80, 0x00c93ee0, 0x00c93f40, 0x00c93fa0, 0x00c94000, 0x00c94060, 0x00c940c0, 0x00c94120, 0x00c94180, 0x00c941e0, 0x00c94240, 0x00c942a0, 0x00c94300, 0x00c94360, 0x00c943c0, 0x00c94420
