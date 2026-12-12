# S2-REATK-B1-15A STATUS — B1-15a (f3blk_005a0000, body_lines ≤250 band)

Owner pre-approval on file (2026-11-26 standing, 2026-12-06 11:48). No approval waits.

## Extraction (measured 2026-12-07)
- Source: parent B1-15 named_holds.tsv, body_lines ≤250 → **29 VA**, total **5,156 lines**.
  Breakdown: 101–150 lines: 8 VA; 151–250 lines: 21 VA. Matches brief (8/21).
- Overlap with parent drafted.tsv (41 VA): **0** (mechanically checked in python).
- Capacity rule (Window 113): total 5,156 ≤ ~11,000 → **all 29 taken, 0 returned as named-hold**.
- bodies/ reused from parent scratch; no re-recovery.
- Scratch: step2-scratch-reatk-b1-5a0000a/ (standalone crate, fallback route).

## VA list (29)
005bb300(128) 005bd410(133) 005baff0(135) 005a6960(138) 005b4590(138)
005ad080(146) 005b9140(148) 005b01f0(149) 005ae9d0(156) 005aef00(156)
005ac810(162) 005ba8d0(164) 005a7860(167) 005a4390(170) 005ac0c0(174)
005a0330(175) 005bf8e0(175) 005be450(179) 005b5ea0(187) 005bf670(189)
005a85f0(194) 005abee0(206) 005b46b0(206) 005a6440(213) 005af870(216)
005bc9c0(224) 005a0740(242) 005a6a10(242) 005a0840(244)

## Progress
- [x] Extraction + overlap check
- [x] All 29 canon bodies read (main function + helpers)
- [x] MAPPING.md derivation table (before first test run)
- [x] Modules mod_a, mod_b drafted
- [x] Modules mod_a..mod_g + tests (all ≤400 lines; max mod_c 310)
- [x] Middle cargo check (Window 121): PASS first try (check_mid.log), flock wait ~0s
- [x] Final cargo test: **50 passed / 0 failed** (test.log, first run)
- [x] Forbidden-identifier grep over all drafted .rs: **0 matches**
- [x] PLACEMENT.md + drafted.tsv (29 VA) written; private target dir deleted

## Resume point
再開点: 完了。FIN レーンは PLACEMENT.md / MAPPING.md を参照。

## Notes
- テスト期待値起因の再取得: **なし**（再取得総数 0: 中間チェック・最終テストとも初回合格。型エラー再取得 0、テスト期待値起因 0）
- flock: 中間チェック待ち ~0s、最終テストは他レーンと競合し取得まで最大 ~146s（実行自体 2.78s）
- 005b9140 body embeds the cross-mesh lookup helper already drafted by parent
  B1-15 (005b8a30); this lane models it as a seam, does not re-draft it.
