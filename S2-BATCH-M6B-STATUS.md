# S2-BATCH-M6B STATUS

Started: 2026-12-06 03:49 JST (lane start)
Task: flip 3 rows (Actor 0070c9b0 G018 / Creature 00729da0 S018 / Projectile 007cbe80 G021)
Chain: S2-F4-M6B-IMPL 58cd673 (w88) -> CK PASS -> RA PASS x3

## Progress
- [x] STATUS created
- [ ] Snapshot PC git archive 58cd673, SHA match PC/VM
- [ ] Extract, reset mtimes, verify blobs
- [ ] Tests: fo3_combat expect 128/0, fo3_gamebryo_core expect 486/0
- [ ] Backup ledgers, verify rows by VA, flip field5 to 合格
- [ ] Post-flip verification (counts, diff, global 5815)
- [ ] Cleanup snapshot target dir

## Notes
(none yet)
- Snapshot: PC SHA256 59e4077a7e02f6640f4acdc069da7a6427ddd224b058f78f4315793f3833d9a1 == VM same == CK measured. Size 16199680.
- Blobs verified (git blob SHA1 after LF-normalize): ai_process.rs 24994d19... MATCH, mobile_object.rs 5491bf79... MATCH. mtimes reset.
- Running tests...
- Tests: fo3_combat 128 passed / 0 failed (lib; +3 integration golden, 0 doc). fo3_gamebryo_core 486 passed / 0 failed.
- Flips done: G018 line123 0070c9b0, S018 line228 00729da0, G021 line140 007cbe80 — each verified field1==VA, field5 was 関数がない未実装 before flip.
- Post-flip: G018 9->10, S018 189->190, G021 3->4. Global recount 5815. Diff vs backups: exactly 1 line each, only field5 differs, other fields byte-identical.
- Backups: ledger-G018.tsv.bak-batch-m6b / ledger-S018.tsv.bak-batch-m6b / ledger-G021.tsv.bak-batch-m6b
- Cleanup: snapshot target dir deleted; archive + logs + STATUS kept.
- RESULT: PASS complete
