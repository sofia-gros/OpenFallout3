# S2-MG-38 STATUS — merge lane: row 004c7dd0 (src/f3staging/f3blk_004c0000_o2.cpp)

Date: 2026-12-07 19:53– JST
Row: S005 004c7dd0, canon src/f3staging/f3blk_004c0000_o2.cpp
Payload: VV-58 commit 87fe74f in ~/workspace/openfallout3/vv-58/repo, single file crates/fo3_render/src/image_space_manager.rs, +396 lines
Proof: VV-58 implemented (16 passed / 0 failed VM); RA-66 independent PASS (record in STEP2-STATUS.md).
Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop so far.
CORR-07 note: sibling 00b11240 pairing already corrected to raise_blur_radius (image_space_manager.rs:1133); do not touch it.

## Pre-state (verified by MG-38)
- Ledger live: S005 004c7dd0 field5 = 関数がない未実装 ✓ (non-合格, as briefed). Chunk = ledger-S005.tsv line 108.
- Raw recount (glob audit/chunks/ledger-*.tsv, verdict field index 4, same method as MG-37 script): PASS 7,716 / バグ修正済み 8 / total 81,851 ✓.
- Census src/f3staging/f3blk_004c0000_o2.cpp: 423 rows = 合格16 / 現代化層22 / 関数がない未実装384 / SPLIT-FOLDED1. File will NOT complete with this flip (384-1=383 unimplemented remain etc.); state after flip will be 合格17.
- ledger-reflect-84 = MG-37's (verified on disk); 85 free → this lane uses 85 ✓.
- Payload: 87fe74f touches ONLY crates/fo3_render/src/image_space_manager.rs (+396/-0); no lib.rs change. No decompiler identifiers (grep FUN_/DAT_ = 0 in payload file).
- PC pre-state: A:\Project\openfo3-integrate branch integrate @ b219f17, working tree clean; local main @ 9ad65e5; push pending origin/main..main = 12 ✓ all as briefed. PC ism blob identical on integrate HEAD and main: 38c5dfb192c7ad77cbe3cecc541bebf5f026e3c0; lib.rs blob identical on both: 4f1f7466.
- Note: A:\Project\openfo3-int6 is a different (viewer) tree, not the integrate tree; not touched.

## Machine-diff (MG-31/32/33 lesson applied)
- PC current ism (SHA-256 0f707cd4..., CRLF, 1839 lines) normalized (CRLF->LF) is BYTE-IDENTICAL to VV-58 base da77641's file (diff 0 lines, normalized SHA c7ab6625... both). No PC-only divergence.
- Payload-vs-PC normalized diff (399 diff lines) is IDENTICAL to base-vs-payload diff. Every hunk is a pure addition, 0 deletions: 3 hunks — blend_effect_data at 1398-1595 (+198), seam types/helpers at 1877-1976 (+100), new tests at 2136-2233 (+98); total +396 == 87fe74f exactly. All other rows sharing image_space_manager.rs are outside every hunk, byte-identical. No merged payload needed; payload transfers verbatim.
- Payload file: SHA-256 101555414c71e3e567aa56e120f04fa3c4be7bc588daecc1ad481bb6e3330546, 2235 lines, LF.

## PC transfer + tests + commits
- Transfer to integrate: scp (options inline/quoted, explicit path only); PC certutil/Get-FileHash SHA-256 = 101555414c... == payload exactly; git diff = only image_space_manager.rs, +396/-0.
- Integrate test: `cargo test --offline -p fo3_render image_space_manager` → lib 16 passed / 0 failed (77 filtered out) + integration shadow_stability 0 passed (1 filtered), EXIT 0 (log A:\Project\mg38_test_int.log). Exactly VV-58's VM counts (16/16).
- Commit integrate: 80d2d52 "integrate row 004c7dd0 blend_effect_data (f3blk_004c0000_o2.cpp verified)", 1 file +396, blob 881dd57309a997bf1336f27cbe2b2f1e1bdf7e06 == 87fe74f blob verbatim, clean.
- Main replay: same file scp'd (SHA 101555414c... re-verified), test on main 16 passed / 0 failed, EXIT 0 (log A:\Project\mg38_test_main.log). Commit main: 8049cc5, blob identical 881dd573.
- PC left on integrate @ 80d2d52, clean. Push pending = 13 (12 + this one; NOT pushed). No exe rebuild.

## Ledger flip + recount (ledger-reflect-85/)
- Script reflect_mg38.py; change_log_mg38.tsv (cites VV-58 87fe74f + RA-66 PASS); backup backup-before/ledger-S005.tsv.mg38-pre; payload copy payload/image_space_manager.rs.
- Live verdict asserted before flip: 004c7dd0 = 関数がない未実装. Machine diff vs backup = exactly that 1 row, field 5 only.
- Raw recount: global PASS 7,716 -> 7,717 (+1 exactly); バグ修正済み 8 unchanged; total 81,851 unchanged.
- Census after: f3blk_004c0000_o2.cpp 合格17 / 現代化層22 / 関数がない未実装383 / SPLIT-FOLDED1 of 423 -> file does NOT complete (hundreds of unimplemented rows remain, incl. caller 004c2170). Completed files unchanged 66.
- Sibling 00b11240 untouched (CORR-07 already corrected its pairing).

## Bottom line
Row 004c7dd0 flipped: VV-58 87fe74f merged verbatim to PC integrate 80d2d52 + PC main 8049cc5, PC tests 16/16 green on both trees, PASS 7,717. Completed files 66 (unchanged). State (a) 部品として検証済み only — NOT (b): no live int6 call path confirmed by this lane (production caller row 004c2170 is itself unimplemented; (b) determination belongs to build lane). Remaining: coordinator push (13 pending) + exe rebuild in build cycle.
