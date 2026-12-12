# S2-BATCH-GEN-S001-SL3 — STATUS (PC snapshot batch verification + ledger flips)

Lane: S2-BATCH-GEN-S001-SL3 | Slice: S001 SL-3, 22 mutator rows, ledger-S001
Target commit: b90c0b173f8b5e0e8417b8589761aa87ab568b6e on port/s2-w27 (one file crates/fo3_gamebryo_core/src/extra_data.rs, +743)
Started: 2026-12-05 17:34 JST

## Scope / baselines (verified by this lane)
- IMPL record: S2-GEN-S001-SL3-STATUS.md (commit b90c0b1, 108/0 claimed, 8 new tests).
- RA record: S2-RA-GEN-S001-SL3-STATUS.md — PASS 22/22.
- CK: PASS (per brief; exit 0, blob b33ce4d2…).
- Ledger baseline: own pre-edit read of audit/chunks/ledger-S001.tsv 合格 count = **290** ✓ equals coordinator baseline (Improvement #18). Post-flip target: 312 (+22).
- All 22 ledger lines verified by VA grep (file line = ledger line): L470 0x0040ddf0, L472 0x0040ded0, L474 0x0040df30, L476 0x0040e010, L528 0x0040ff30, L529 0x0040fff0, L553 0x00411170, L556 0x00411340, L557 0x00411420, L558 0x00411500, L567 0x00411890, L568 0x00411950, L569 0x00411a50, L583 0x00412020, L585 0x00412110, L589 0x00412290, L617 0x00413c60, L618 0x00413d10, L619 0x00413dc0, L646 0x00417100, L647 0x00417150, L648 0x004171a0 — every one currently 関数がない未実装 ✓, VAs match IMPL/RA records exactly.

## Gate grep (standing rule) — result
Grep of S2-RA-GEN-S001-SL3-STATUS.md for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named.
Hits ONLY for "disclosed"/"modelled" — all inside the RA's six explicit NON-BLOCKING judgements (plus scope/method mentions of them). No hit for unproven, not element-proven, spot-check only, recorded-not-claimed, residual risk, could not be isolated, not isolated, or risk named.
Gate reading of the six disclosed models (each judged NON-BLOCKING WITH REASONS in RA, therefore not blocking flips per brief):
1. R23 refcount ops not modelled — NON-BLOCKING: refcount never read/branched on by the traces; entry-visible store exact.
2. R24/R25 child list as payload key-sequence — NON-BLOCKING: exact for every reachable state; links used only for traversal order/nullness, pointer value never a trace element.
3. R52 global notification + old-pointer free not modelled — NON-BLOCKING: helper never reads the entry; entry-visible trace exact.
4. R53 vcall helper on caller's output object not modelled — NON-BLOCKING: helpers mutate only the caller's output object, write nothing to list/entry; body elements unconditional on helper.
5. R54 created sub-object pointer modelled 0 — NON-BLOCKING: pointer never read back as a value in either trace.
6. Alloc-failure tails — owner's UB class (2026-12-05 ruling): every instance dereferences null / no defined result; not modelling is correct.
Two weak test items named in RA (structural table test set_or_remove_tables_cover_every_row; one canon-unreachable planted state in child_key_add_walks_and_prepends) — recorded, explicitly not blockers, neither masks a reachable-state divergence.
=> Flip list = exactly the 22 RA PASS rows, all fully proven row by row.

## Stage log
- [17:34] Status created; scope/baselines/gate recorded above. Next: PC snapshot build (A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, lock s2snap-w27.batch-gen-s001-sl3.lock).
- Telemetry before: RAM free 18.6/31.9 GB, A: free 94.4 GB, C: free 32.8 GB (floors 30 GB OK; nothing build-related written to C:), GPU 50.09 C. No lock present. PC process check: cargo PID 6980 = `cargo build --release -p fo3_viewer` (another lane, NOT against the snapshot dir) + its rustc — no conflicting cargo against A:\tmp\s2snap-w27 / A:\tmp\s2t-snap-w27.
- Prepared script: A:\Project\openfo3-re\staging\run-batch-gen-s001-sl3.ps1 (ASCII-only verified), SHA-256 717d0e19840deb2ab3a038151218da4432aadfa1c6b315d2f5aeda63c4d53c38. Logs: A:\tmp\s2-batch-gen-s001-sl3-{check,test}.log. CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w27.
- [now] Running snapshot extraction + cargo check + cargo test on PC via the prepared script (background, windowless SSH session).
- Snapshot build DONE: git archive of b90c0b1 extracted to A:\tmp\s2snap-w27 (lock written before extraction, removed on completion — verified LOCK-REMOVED), all extracted mtimes reset to now, mid-run telemetry RAM free 18.7 GB, A: 94.4 GB, C: 33.3 GB.
  - `cargo check -p fo3_gamebryo_core`: **exit 0** (only the 2 pre-existing unused-dependency warnings slotmap/thiserror, same as CK). Log A:\tmp\s2-batch-gen-s001-sl3-check.log.
  - `cargo test -p fo3_gamebryo_core`: **exit 0 — 108 passed / 0 failed**. Log A:\tmp\s2-batch-gen-s001-sl3-test.log.
  - TRIPWIRE PASS: total = 108 (= 100 baseline + 8 new), NOT the 100 stale-binary signature; all 8 new test names present in the log and ok: set_or_remove_tables_cover_every_row, set_or_remove_creates_stores_and_removes, set_or_remove_zero_keeps_entry_hidden_behind_flag_gate, container_pointer_set_or_remove, child_key_add_walks_and_prepends, child_key_remove_extracts_and_drops_empty_entry, saved_pointer_set_remove_and_take, paired_pointer_set_or_remove.

## FLIPS — DONE (Improvement #13: flip list + counts only)
- Pre-edit 合格 count (own read): **290** ✓ = coordinator baseline. Post-edit 合格 count: **312** exactly (+22) ✓.
- Diff verification vs pre-edit copy: exactly 22 lines changed, on each ONLY field 5 changed (関数がない未実装 → 合格); all 8 fields preserved on every line, every other byte of the file unchanged (844 lines, LF endings preserved).
- Flip list (22): L470 0x0040ddf0, L472 0x0040ded0, L474 0x0040df30, L476 0x0040e010, L528 0x0040ff30, L529 0x0040fff0, L553 0x00411170, L556 0x00411340, L557 0x00411420, L558 0x00411500, L567 0x00411890, L568 0x00411950, L569 0x00411a50, L583 0x00412020, L585 0x00412110, L589 0x00412290, L617 0x00413c60, L618 0x00413d10, L619 0x00413dc0, L646 0x00417100, L647 0x00417150, L648 0x004171a0.

## Result: FULL PASS — snapshot check exit 0, test 108/0 with tripwire satisfied, gate grep clean (six disclosed models all NON-BLOCKING with reasons), 22 flips applied and verified 290 → 312. No code changes.
