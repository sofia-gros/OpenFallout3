# S2-BATCH-BESPOKE-8A — PC snapshot verification + ledger flip (L614)

- Lane: S2-BATCH-BESPOKE-8A
- Subject: commit deec2ff97a511f581bda70cf1228586e920ebec4 on port/s2-w67 (extra_data.rs +162/-0, L614 wrapper + 8 tests)
- RA: S2-RA-BESPOKE-8A PASS; CK: S2-CK-BESPOKE-8A PASS
- Expected snapshot result: 392 passed / 0 failed (fo3_gamebryo_core), baseline 384
- Flip target: ledger-S001.tsv row L614 (canon 0x004139e0), field 5 関数がない未実装 → 合格
- Gate: total 合格 5,751 → 5,752; S001 543 → 544

## Stages
- [x] Status file created (EARLY-STATUS)
- [x] Pre-flip ledger recount (verify gate: total 5,751 / S001 543) — CONFIRMED: total 5,751, S001 543. Target row = ledger-S001.tsv line 614, field1 0x004139e0, field5 currently 関数がない未実装.
- [x] PC snapshot: git archive deec2ff → A:\Project\openfo3-s2-snap-b8a, mtimes reset to now — done (16 top-level entries, extra_data.rs present)
- [x] PC snapshot cargo test -p fo3_gamebryo_core — PASS: exit 0; fresh compile evidence `Compiling fo3_gamebryo_core v0.1.0 (A:\Project\openfo3-s2-snap-b8a\crates\fo3_gamebryo_core)`; **392 passed / 0 failed** (exact expected match; second suite 0 tests). Log: A:\Project\snap-b8a-test.log (492 lines)
- [x] Ledger flip L614 field 5 → 合格 — done (byte-precise edit of line 614 only; field 1 = 0x004139e0, field 5 was 関数がない未実装, now 合格; other 7 fields untouched)
- [x] Post-flip recount (total 5,752 / S001 544) — CONFIRMED EXACT: total 合格 = 5,752; ledger-S001 合格 = 544 (recounted from audit/chunks/ledger-*.tsv, FNR>1, field 5 == 合格)
- [x] Snapshot dir + target dir deleted — A:\Project\openfo3-s2-snap-b8a removed (Test-Path = False); test log A:\Project\snap-b8a-test.log also removed
- [x] PC free space A:/C: recorded — A: 113.2 GB free, C: 32.5 GB free (both above the 30 GB floor; unchanged from pre-run)

## Results — ALL GATES PASS
- Snapshot proof: `git archive deec2ff97a511f581bda70cf1228586e920ebec4` from A:\Project\openfo3-s2-w67 into fresh A:\Project\openfo3-s2-snap-b8a; all file mtimes in the snapshot tree reset to now before building; private CARGO_TARGET_DIR inside the snapshot.
- Compile evidence: `Compiling fo3_gamebryo_core v0.1.0 (A:\Project\openfo3-s2-snap-b8a\crates\fo3_gamebryo_core)` — genuine fresh compile from the snapshot path.
- Test counts: cargo test -p fo3_gamebryo_core exit 0 — **392 passed / 0 failed** (exact expected; baseline 384 + 8 new). No deviation.
- Flip: ledger-S001.tsv row L614 (line 614, canon 0x004139e0) field 5 関数がない未実装 → 合格. Only that field changed.
- Recount: total 合格 5,751 → **5,752**; S001 543 → **544**. Exact match to the TO gate.
- Cleanup: snapshot dir and its target dir deleted; free space A: 113.2 GB / C: 32.5 GB.
