# S2-MG-37 STATUS — merge lane: shadowscenenode.cpp RE-COMPLETION (rows 00ae2490 + 00c47150)

Date: 2026-12-07 19:48– JST
Files: src/bsshader/shadowscenenode.cpp (G008:62, 00ae2490) + src/staging/blk_00c40000_od.cpp (G347:501, 00c47150)
Payload: VV-60 commit b499117, crates/fo3_render/src/shadow_scene.rs (+592/-38), blob 0daa99c9, SHA-256 bf3e20da2171c4a2a983abb0dd9b30b7207d9271f9c6f7084a35f838be9c4ede, 3337 lines
Proof: VV-60 implemented; RA-68 independent PASS both rows, own run lib 10/10 + integration 1/1.
History: 00ae2490 audit-era 合格 -> CORR-06 (ledger-reflect-75) reverted to 関数あるが中身が違う after CORR-05 proved no producer; VV-60 cured, RA-68 verified value-by-value. This flip RESTORES to 合格 on new evidence.
State after: (a) 部品として検証済み (main accumulation only) — NOT (b); shadowscenenode was formerly (b) before CORR-06 revert, do NOT restore (b) on that basis; no live int6 call path confirmed by this lane under CALL-01; (b) determination belongs to build lane.
Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop so far.

## Pre-state (verified by MG-37)
- Ledger live: G008 00ae2490 field5=関数あるが中身が違う; G347 00c47150 field5=関数がない未実装. ✓
- Census shadowscenenode.cpp: 55 rows 合格53/現代化層1/中身が違う1 (00ae2490 only). ✓
- Global PASS 7,714 / バグ修正済み 8. ✓ (raw recount)
- ledger-reflect-83 = MG-36's; 84 free -> this lane uses 84.
- Payload: no decompiler identifiers (grep FUN_/DAT_ = 0).

## Machine-diff (MG-31/32 lesson applied)
- PC current shadow_scene.rs: blob a33a66e9 (identical on integrate HEAD and main), working-tree SHA-256 e08ecb12..., 2783 lines CRLF.
- Normalized (CRLF->LF) PC file is BYTE-IDENTICAL to VV-60 base da77641's file (diff 0 lines). PC carries the audit-era form exactly as in BASE — no PC-only divergence.
- Payload-vs-PC normalized diff (655 lines) is IDENTICAL to base-vs-payload diff (VV-60's verified b499117 change). Every hunk is part of VV-60's verified change: EligibilityJudge trait + generic EligibilitySource/Inner/Object, dead fields test_accepts/check_passes deleted, EligibilityListItem replaced by RectangleClip (+ ClipPlane/ClipFrustum/EligibilityPayload, corners/build_frustum), check_proc_state_and_plane added, process_target_if_eligible rewired (+point arg, &mut [RectangleClip]), 7 new tests in-file. No other hunk, no preservation needed — other shadowscenenode rows share the file but are outside every hunk (their functions byte-identical).
- No external crate usages of the changed types in the clone (grep clean outside shadow_scene.rs).
- Transfer to integrate: scp (options inline/quoted, explicit path); PC certutil SHA-256 = bf3e20da... == payload exactly; only shadow_scene.rs modified.

## PC transfer + tests + commits
- Integrate test: cargo test --offline -p fo3_render shadow -> lib 10 passed / 0 failed + integration (shadow_stability) 1 passed / 0 failed, EXIT 0 (log A:\Project\mg37_test_int.log). Exactly RA-68's counts.
- Commit integrate: b219f17 "integrate shadowscenenode.cpp re-completion (rows 00ae2490 + 00c47150 verified)", 1 file +592/-38, blob 0daa99c9 == b499117 verbatim, clean.
- Main replay: same file scp'd (certutil bf3e20da... re-verified), test on main lib 10 + integration 1 passed / 0 failed, EXIT 0 (log A:\Project\mg37_test_main.log). Commit main: 9ad65e5, blob identical.
- PC left on integrate @ b219f17, clean. Push pending = 12 (11 + this one; NOT pushed). No exe rebuild.

## Ledger flip + recount (ledger-reflect-84/)
- Script reflect_mg37.py; change_log_mg37.tsv (cites VV-60 b499117 + RA-68 + CORR-05/CORR-06 history for 00ae2490); backups backup-before/ledger-G008.tsv.mg37-pre + ledger-G347.tsv.mg37-pre; payload copy payload/shadow_scene.rs.
- Live verdicts asserted before flip: 00ae2490=関数あるが中身が違う, 00c47150=関数がない未実装. Machine diff vs backup = exactly those 2 rows, field 5 only (1 per chunk).
- Raw recount: global PASS 7,714 -> 7,716 (+2 exactly); バグ修正済み 8 unchanged; total 81,851 unchanged.
- Census after: shadowscenenode.cpp 合格54/現代化層1 of 55 -> RE-COMPLETES; blk_00c40000_od.cpp 合格3 (partial flip, stays incomplete).
- Completed files 65 -> 66 (merge-record derivation).

## Bottom line
shadowscenenode.cpp RE-COMPLETED: VV-60 b499117 merged verbatim to PC integrate b219f17 + PC main 9ad65e5, PC tests 10+1 green on both trees, both ledger rows flipped, PASS 7,716. Completed files 66. State (a) only. Remaining: coordinator push (12 pending) + exe rebuild in build cycle.
