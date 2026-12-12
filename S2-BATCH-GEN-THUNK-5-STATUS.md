# S2-BATCH-GEN-THUNK-5 STATUS — batch flip for GEN-THUNK-5 slice 5

Lane: S2-BATCH-GEN-THUNK-5 (PC batch: snapshot check+test, then ledger flip)
Scope: 100 generated G-A "Register" rows, G-A rows 401-500, ledger-S025 lines 552-793 non-contiguous (full row list in S2-GEN-THUNK-5-STATUS.md).
Baseline commit: 0ceb322ea4d43f617cd21bf4de15f7d4395e386f on PC worktree A:\Project\openfo3-s2-w30 (parent f46313e slice 4).
Evidence chain (on record, not re-run): Implementation S2-GEN-THUNK-5 @ 0ceb322; RA S2-RA-GEN-THUNK-5 PASS 100/100 checks 1-5; CK S2-CK-GEN-THUNK-5 PASS (VM cargo check exit 0 at this commit); PC test record 56/0 -> 61 passed / 0 failed.
Stage: BUILD RUNNING — snapshot cargo check+test launched 2026-12-05 ~14:07 JST via WMI detached PID 2732, script A:\Project\openfo3-re\staging\batch-gen-thunk-5.ps1, logs A:\tmp\batch-gen-thunk-5-*.log.
UNPROVEN-MARKER GATE: PASS — grep of S2-RA-GEN-THUNK-5-STATUS.md for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named returned zero hits (exit 1). No blocking marker.
Telemetry before build: RAM 48.7% in use, GPU temp ~44 C (nvidia-smi), A: free 108.2 GB, C: free 31.1 GB — both >=30 GB floor OK.
Lock: A:\tmp\s2snap-w30.batch-gen-thunk-5.lock written by this lane (no prior lock present).
Tripwire: fo3_ui 61 passed / 0 failed EXACTLY. 56/0 = stale binary, do not flip.
Baseline ledger-S025 (coordinator-measured): 400 合格. Pre-edit verify must read exactly 400; post-edit must read exactly 500.
Snapshot: A:\tmp\s2snap-w30, target A:\tmp\s2t-snap-w30, lock A:\tmp\s2snap-w30.batch-gen-thunk-5.lock.

## Result — DONE, flipped
- Snapshot build: git archive of 0ceb322 extracted to A:\tmp\s2snap-w30, all extracted mtimes reset to now, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w30, CARGO_BUILD_JOBS=3. Logs: A:\tmp\batch-gen-thunk-5-main.log / -check.log / -test.log (ARCHIVE_EXIT=0, TAR_EXIT=0, CHECK_EXIT=0, TEST_EXIT=0).
- cargo check -p fo3_ui: exit 0 (warnings only pre-existing fo3_esm).
- TRIPWIRE: cargo test -p fo3_ui = 58 + 1 + 2 + 0 = 61 passed / 0 failed — EXACT match, PASS.
- Lock removed: verified LOCK_EXISTS=False after removal.

## Flip (ledger-S025.tsv, field 5 only, exactly the 100 slice-5 rows)
Pre-edit count (own awk field-5 count, verified before editing): 400.
Post-edit count: 500 (+100).
Independent recount: awk field-5 count = 500; python VA-set check: post-pass set = previous 400 (disjoint, verified pre-edit) + slice-5 100 exactly; slice-5 subset of post-pass = True; post minus slice-5 = 400; all rows still 8 fields.
Flip list (100 VAs):
0x00c94480, 0x00c944e0, 0x00c94540, 0x00c945a0, 0x00c94600, 0x00c94660, 0x00c946c0, 0x00c94720, 0x00c94780, 0x00c947e0, 0x00c94840, 0x00c948a0, 0x00c94900, 0x00c94960, 0x00c949c0, 0x00c94a20, 0x00c94a80, 0x00c94ae0, 0x00c94d70, 0x00c94f80, 0x00c95030, 0x00c95940, 0x00c959a0, 0x00c95a00, 0x00c95a60, 0x00c95ac0, 0x00c95b20, 0x00c95b80, 0x00c95be0, 0x00c96150, 0x00c961b0, 0x00c96210, 0x00c96720, 0x00c973c0, 0x00c97420, 0x00c97480, 0x00c977a0, 0x00c97800, 0x00c98290, 0x00c982f0, 0x00c98350, 0x00c98450, 0x00c991a0, 0x00c99200, 0x00c99260, 0x00c9a460, 0x00c9a4c0, 0x00c9a520, 0x00c9a580, 0x00c9aba0, 0x00c9ac00, 0x00c9ac60, 0x00c9acc0, 0x00c9b420, 0x00c9b6d0, 0x00c9b780, 0x00c9b7e0, 0x00c9b840, 0x00c9b8a0, 0x00c9bc80, 0x00c9bce0, 0x00c9bd40, 0x00c9bda0, 0x00c9be00, 0x00c9c640, 0x00c9c6a0, 0x00c9de70, 0x00c9e3e0, 0x00c9e440, 0x00c9e4a0, 0x00c9e500, 0x00c9e560, 0x00c9e5c0, 0x00c9e620, 0x00c9e680, 0x00c9e6e0, 0x00c9e740, 0x00c9e7a0, 0x00c9e800, 0x00c9e860, 0x00c9e8c0, 0x00c9e920, 0x00c9e980, 0x00c9e9e0, 0x00c9ea40, 0x00c9eaa0, 0x00c9eb00, 0x00c9eb60, 0x00c9efb0, 0x00c9f010, 0x00c9f070, 0x00c9f0d0, 0x00c9f2e0, 0x00c9f340, 0x00c9f3a0, 0x00c9f400, 0x00c9f460, 0x00c9f4c0, 0x00c9f730, 0x00c9f790
