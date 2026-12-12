# S2-BATCH-GEN-S001-BESPOKE-2 — STATUS

Lane: S2-BATCH-GEN-S001-BESPOKE-2 (PC batch: snapshot build/test + ledger flips)
Scope: commit 003a1bc41a9cc073ae8c2d9eb5579a64b73342d4 on branch port/s2-w27 in A:\Project\openfo3-s2-w27; 25 bespoke rows in crates/fo3_gamebryo_core (extra_data.rs +161, flag_predicates.rs +805).
RA: PASS 25/25, all disclosures NON-BLOCKING. CK: PASS (exit 0, 0 warnings; blobs 21bc430e / 09785e58).
Baseline expected: ledger-S001.tsv 合格 = 399; post-flip expected 424.
Tripwire: cargo test -p fo3_gamebryo_core = 223 passed / 0 failed AND 25 new BESPOKE-2 test names present+ok.
Snapshot: git archive of 003a1bc -> A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, lock A:\tmp\s2snap-w27.lock-S2-BATCH-GEN-S001-BESPOKE-2.

## Stages
- [done] EARLY-STATUS written.
- [done] BASELINE: ledger-S001.tsv 合格 = 399 (matches expected 399). Flip-list lines all verified: NF=8, VA in field 2 matches list, field 5 = 関数がない未実装 for all 25.
- [done] UNPROVEN-MARKER GATE: hits are only modelled/disclosed sentences; every disclosure for the 25 flipped rows is explicitly judged NON-BLOCKING with reasons in the RA record; remaining hits concern exclusion rows not in the flip list. Gate PASS.
- [done] PC snapshot: telemetry pre-run RAM free 15800 MB, A: 87.55 GB, C: 32.77 GB (both >= 30 GB floor), GPU 52 C; no cargo/rustc running. w27 HEAD = 003a1bc41a9cc073ae8c2d9eb5579a64b73342d4, tree clean, commit object exists. Lock A:\tmp\s2snap-w27.lock-S2-BATCH-GEN-S001-BESPOKE-2 written (no other lane lock present). git archive -o FILE form, tar 10711040 bytes, extracted to A:\tmp\s2snap-w27 (383 files), all mtimes reset to now.
- [done] RUN: cargo check exit 0; cargo test exit 0. TRIPWIRE EXACT PASS: **223 passed / 0 failed** (198 baseline + 25 new, not the stale 198 signature) and all 25 new BESPOKE-2 test names present and `ok` in the log (log copied to lane scratch, UTF-16 -> UTF-8 verified). Telemetry mid/post-run: RAM free 15770 MB, A: 87.53 GB, C: 32.77 GB, GPU 51 C.
- [done] FLIPS: exactly the 25 rows below flipped in ledger-S001.tsv, field 5 only (byte-level diff vs pre-flip copy: exactly 25 lines changed, each differing only in field 5, all other fields/bytes preserved). Pre count 399 -> post count **424** exactly.
- [done] Lock file removed after run.

## Flip list (ledger-S001.tsv line + VA)
extra_data: L337 0x0040b970, L304 0x0040aed0, L386 0x0040c530, L408 0x0040cb10, L482 0x0040e260, L393 0x0040c6b0.
flag_predicates: L50 0x00402180, L124 0x00404670, L36 0x00401db0, L43 0x00401f10, L6 0x004010e0, L154 0x00405a00, L41 0x00401eb0, L257 0x0040a110, L517 0x0040ead0, L243 0x00409c70, L755 0x0041df40, L57 0x00402310, L199 0x00408cc0, L14 0x00401650, L210 0x00408ff0, L101 0x00403840, L671 0x0041cb30, L211 0x00409010, L44 0x00401f30.

## Result: DONE — tripwire-exact PASS, 25 flips applied, ledger-S001 合格 399 -> 424.
