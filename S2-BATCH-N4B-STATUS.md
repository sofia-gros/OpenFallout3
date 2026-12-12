# S2-BATCH-N4B — Snapshot-test + ledger flip (slice N4-B, 6 bodies)
Fix tip: 60f0300d5647676198456b0327665a0f9ed75737 on port/s2-w100
Scratch: ~/workspace/openfallout3/step2-scratch-batch-n4b/
Status: COMPLETE — 6 rows flipped, all gates exact. Finished 2026-12-06 ~06:16 JST.
STEP2-STATUS.md NOT edited (coordinator records landing).
- Gates already passed per brief: RA-N4B, N4B-FIX 60f0300, RA-N4B-2, CK-N4B-2. Not re-auditing.
- Steps pending: PC HEAD verify, archive SHA, blob hashes, VM test 575/0, FROM census, unproven-marker gate, flip 6, TO census/diff.

## Measured so far
- PC HEAD: 60f0300d5647676198456b0327665a0f9ed75737 on port/s2-w100, tracked tree clean (git status --porcelain --untracked-files=no empty).
- PC archive: git archive --format=tar to A:\tmp\s2-n4b-60f0300.tar — SHA-256 1898762E3D92E670E12315A2A257B2BE31141EB0E1DD4C3F00210B46A4CF66ED, 16,547,840 bytes — matches expected exactly.
- FROM census (self-counted over all 435 ledgers in audit/chunks): total 合格 = 5,889; S002=4, S010=0, S017=12, S018=191, S021=10 — all match coordinator FROM values.
- ROW-REFERENCE GATE: all 6 rows re-verified by VA — field1 == VA and field5 == 関数がない未実装, 8 fields each: S002:371 004310a0; S010:339 00575420; S017:189 006ed320; S017:160 006e84f0; S018:426 0073a4d0; S021:77 00aa4800.
- UNPROVEN-MARKER GATE: grep for unproven / not-element-proven / spot-check over S2-RA-N4B-STATUS.md, S2-RA-N4B-2-STATUS.md, S2-F4-N4B-IMPL-STATUS.md, S2-F4-N4B-FIX-STATUS.md = NO matches. Accepted item present: alloc-failure null-manager fault (RA-N4B pin limit 1 CONFIRMED in-principle; IMPL item 1 same) — the one accepted item per brief.
- NOTE on popped-local item: S2-F4-N4B-IMPL-STATUS.md item (2) still presents "popped-local destruction timing is modelled as part of the TryPop step" as an in-principle pin limit (pre-fix record). Per brief this was REFUTED by RA-N4B (pin limit 2: REFUTED, sole unwind = base dtor) and FIXED in 60f0300 (destroy_popped removed), re-verified PASS by RA-N4B-2. Noted here as required; proceeding on RA-N4B-2 verdict. No other unproven marker on any of the 6 rows.

## Snapshot test (VM)
- Transfer: scp with inline quoted options (no shell variable) PC A:/tmp/s2-n4b-60f0300.tar -> scratch s2-n4b-60f0300.tar, completed; VM SHA-256 = 1898762e3d92e670e12315a2a257b2be31141eb0e1dd4c3f00210b46a4cf66ed, 16,547,840 bytes — PC == VM == expected.
- Extracted to scratch snap/; ALL extracted files' mtimes reset to NOW (find -exec touch) before building (stale-binary guard).
- Blob hashes (LF-normalized git hash-object; extracted files are CRLF, raw hash differs as expected): bst_queue_dtors.rs 67c45b5ba809783a93aa29c2d293a2caaa5323d1 ✓; setting_dtors.rs 2eb06a05e090dfe47d3641d3f21cb44cf9b34a9c ✓; lib.rs c8d6ff15243cf31cd5f267d6a7b450d548abf1fa ✓ — all match expected.
- VM test: `cargo test -p fo3_gamebryo_core` under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=scratch/target, rustup 1.99.1 toolchain PATH. Exit 0. Result: **575 passed / 0 failed** exactly (doc-tests 0/0). Log: step2-scratch-batch-n4b/test.log.

## Flip — DONE
- Backups: ledger-S002.tsv.bak-batch-n4b, ledger-S010.tsv.bak-batch-n4b, ledger-S017.tsv.bak-batch-n4b, ledger-S018.tsv.bak-batch-n4b, ledger-S021.tsv.bak-batch-n4b (in audit/chunks/).
- At edit time each row re-verified: field1 == VA and field5 == 関数がない未実装 (asserted in the flip script); flip = field5 -> 合格 only.
- Flipped: S002:371 004310a0; S010:339 00575420; S017:189 006ed320; S017:160 006e84f0; S018:426 0073a4d0; S021:77 00aa4800.
- TO census (full, all 435 ledgers): total 合格 = **5,895** exactly; S002=5, S010=1, S017=14, S018=192, S021=11 — all match expected.
- Programmatic diff vs backups: exactly 6 lines changed, differing field index == [4] only for every changed line, all other fields byte-identical, line counts unchanged (S002 596, S010 428, S017 674, S018 660, S021 518), trailing newline preserved.

## Result: PASS — 6/6 flipped with full proof chain.
