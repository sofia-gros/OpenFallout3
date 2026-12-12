# S2-BATCH-N1 Status — snapshot-test N1 commit 6ffe979, flip 7 rows

Chain: IMPL 6ffe979 (w91) -> RA-N1 PASS x7 (04:41) -> CK-N1 PASS (04:44)
Governing: git/build/test pre-authorized (owner 2026-11-26, 2026-12-04). If flagged, note and continue/report.

## Stages
- [x] Stage 0: status/scratch, marker gate (only "modelled exactly" for shared teardown 0x8f7ef0, verified vs own disasm - not an unproven marker on the 7 rows; ExtendedMesh dead-step note judged valid by RA), ledger pre-counts G027=1 G349=9 census=5822 match expected
- [x] Stage 1: PC git archive HEAD=6ffe979 clean, PC SHA A0AFDAFF..., VM SHA a0afdaffe0596a724ae582319f02f7bc17608932d9c93f3bdae5986c51f659ce MATCH, size 16353280
- [x] Stage 2: extracted, mtimes reset to now, blob cf325110fbaef7a543171ec929c7ade8cf87cb1e MATCH
- [x] Stage 3: cargo test -p fo3_nif under flock CARGO_BUILD_JOBS=2 private target: 195 passed / 0 failed, exit 0 (test.log kept)
- [x] Stage 4: flipped 7 rows, each pre-verified f1==VA and f5==関数がない未実装, only field5 -> 合格; backups ledger-G027.tsv.bak-batch-n1, ledger-G349.tsv.bak-batch-n1; G027 1->7, G349 9->10 (own pre-count matched expected)
- [x] Stage 5: census recount over 435 ledgers = 5,829 exactly; diff audit: G027 exactly 6 lines changed, G349 exactly 1, each only field index 4 differs, all other fields byte-identical; snapshot target dir removed (archive+test.log kept)
Started: 2026-12-06 JST
- Stage2 blob cf325110 MATCH; Stage3 test 195 passed / 0 failed (log in scratch)

Finished: 2026-12-06 JST — PASS, 7 flips landed.
