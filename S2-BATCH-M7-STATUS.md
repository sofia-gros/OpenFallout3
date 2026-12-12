# S2-BATCH-M7 — snapshot-test M7 @ 31e065d and flip 5 ledger rows

Scratch: ~/workspace/openfallout3/step2-scratch-batch-m7/
Source: PC A:\Project\openfo3-s2-w90 @ 31e065d
Expected archive SHA-256: a3a22ba9275b1bd53424854867fcba3bd9d4c4b7bd3201bc733300dc19e9cc11
Expected tests: fo3_gamebryo_core 501/0, fo3_nif 172/0

## Stage log
- START 2026-12-06: status created. RA-M7 file checked: no unproven/modelled/spot-check markers (grep exit 1 on RA file). Only the 2 known TEST-PIN notes in STEP2-STATUS 04:09 entry (reset-before-load not test-pinnable; bhk counter address caller-supplied) — coordinator judged non-blocking.
- Pre-flip ledger verification (initial): all 5 lines match VA and field5=関数がない未実装:
  G072:222 00ac54f0, G345:160 00837e80, G059:2 0084c290, G349:318 00952240, G027:189 0094d410.
- Snapshot: PC git archive @ 31e065d68c5c2fea7cd0684e32720979a026d77c, PC SHA-256 A3A22BA9… == VM SHA-256 a3a22ba9275b1bd53424854867fcba3bd9d4c4b7bd3201bc733300dc19e9cc11 — MATCH (16,322,560 bytes). PC blobs: ni_runtime_dtors.rs 2d22bc1b06072242c1e7d496bd326fce591ace23, bhk_runtime_dtors.rs 9ee1132814f3d280175b33a8fa828505f58f10cb — VM LF-normalized hash-object MATCH both.
- Extracted to scratch/src, ALL mtimes reset to now before building.
- Baseline census (pre-flip): total 5,817; per-ledger G072=104, G345=3, G059=0, G349=8, G027=0 — as expected.
- Tests: PASS exact — cargo test -p fo3_gamebryo_core = 501 passed / 0 failed; -p fo3_nif = 172 passed / 0 failed (flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch; logs test_core.log / test_nif.log in scratch). Note: first attempt failed exit 127 (cargo not on default PATH); rerun with rustup 1.99.1 toolchain PATH — no code/test impact.
- UNPROVEN-MARKER GATE: PASS — RA-M7 status file contains no unproven/modelled/not-element-proven/spot-check markers; only the 2 known non-blocking TEST-PIN notes.
- FLIPS DONE (each row re-verified at edit time: field1==VA, field5==関数がない未実装 → 合格 only):
  G072:222 00ac54f0, G345:160 00837e80, G059:2 0084c290, G349:318 00952240, G027:189 0094d410. No line-number discrepancies.
  Backups: <ledger>.bak-batch-m7 for all 5 ledgers in audit/chunks/.
- POST-FLIP PROOF: full census over all 435 ledgers = 5,822 合格 exactly. Per-ledger: G072 104→105, G345 3→4, G059 0→1, G349 8→9, G027 0→1. Diff audit vs backups: exactly 1 line changed per ledger, only field 5 differs (0-based field index 4), all other fields byte-identical.
- Cleanup: snapshot target dir and extracted src deleted; archive + test logs + flip script + STATUS kept.
- RESULT: PASS complete — +5 flips, cumulative 5,822.
