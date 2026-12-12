# S2-BATCH-CA-15-FIN status — finisher for F3BLK-CA-15 batch (25 rows) — DONE

- Lane: S2-BATCH-CA-15-FIN. Target commit 302cfb84e3370a5972de31bc84341bac273ddb55 (port/s2-w05). RA: S2-RA-F3BLK-CA-15 = 25/25 PASS. CK: CHECK-PASS @ 302cfb8, fo3_ui 71/0 expected.

## Inventory of what the first lane (S2-BATCH-CA-15) left

- Its status file ends at "Proceeding to PC snapshot build" (~09:00 JST, after CA-14's flip landed 325→350). No final report from it.
- It DID run a snapshot build on the PC: A:\tmp\s2snap-ca15.tar (created 08:59:55), A:\tmp\s2snap-ca15-check.log (09:00:20), A:\tmp\s2snap-ca15-test.log (09:00:21), snapshot extracted in A:\tmp\s2snap-w05, target dir A:\tmp\s2t-snap-w05.
- **Its run is NOT attributable as a PASS for 302cfb8.** Tar SHA-256 verified by this lane = C93029DB0460F019A0EEEC6EBE47B6034962CE359EABD9E4626C33C9080ED641 — exactly the RA lane's independently verified hash for the 302cfb8 archive, and the extracted setting_collection.rs does contain the fifteenth block (8 FIFTEENTH_BLOCK_SETTINGS hits, 228,050 bytes). BUT its test log shows only **69 tests, 0 failed** (66 lib + 1 + 2 + 0) with NO fifteenth-block tests. Root cause: git-archive extraction preserved the commit-time mtime on the sources (setting_collection.rs mtime 08:51:57), OLDER than the CA-14 build already in the shared target dir (~08:58), so cargo's mtime fingerprint judged fo3_ui unchanged and re-ran CA-14's stale test binary ("Finished test profile in 0.26s"). The first lane's run therefore completed but tested the wrong tree — unattributable, flip correctly never happened (ledger still 350 when this lane started, verified independently).
- No cargo/rustc from the first lane was still running. One unrelated cargo (`cargo test -p fo3_esm`, pid 3472, started 08:56:21, matching the s2t-snap-w01 lane) was present at inventory time and gone by mid-run; it never used the w05 snapshot/target dirs and was not touched.

## This lane's re-run (Improvement #20 protocol, mtime-fixed)

- Fresh extraction of the hash-verified 302cfb8 tar into A:\tmp\s2snap-w05 (old dir removed first), then ALL extracted file mtimes set to now (09:03:09) to defeat the stale-fingerprint trap. Verified in-tree: FIFTEENTH_BLOCK_SETTINGS present (8 hits), setting_collection.rs 228,050 bytes.
- Note: a first launch attempt via Start-Process of a driver .cmd died silently with no logs (session-0 detach quirk); the successful run used detached cmd `&` launches from the ssh session, verified alive via log growth. Driver file A:\tmp\s2ca15fin-run.cmd remains as a leftover (harmless; its recorded exit codes were mangled to 0 by shell expansion — not used as evidence).
- cargo check -p fo3_ui (CARGO_TARGET_DIR=A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3): **PASS** — "Checking fo3_ui v0.1.0 (A:\tmp\s2snap-w05\crates\fo3_ui)", Finished in 3.08s, warnings only (pre-existing fo3_esm). Log: A:\tmp\s2snap-ca15fin-check.log.
- cargo test -p fo3_ui: **71 passed / 0 failed exactly** (lib 68 + golden_formulas 1 + golden_real_data 2 + doc 0). Both new tests present and ok: fifteenth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_fifteenth_block_setting_once_and_lookup_finds_it. Log: A:\tmp\s2snap-ca15fin-test.log.
- Telemetry: before — RAM free 72.6%, A: 111 GB free, C: 32.4 GB free, GPU 37°C. Mid/post — RAM free 72.7–72.8%, A: 110.9 GB, C: 32.4 GB, GPU ~37°C. No anomalies.

## UNPROVEN-MARKER GATE (re-run by this lane on S2-RA-F3BLK-CA-15-STATUS.md)

- Exactly ONE hit: "shared disclosed seams" in the Flip-ready line. The RA file's "Standing seams — re-judged for THESE 25 rows" section explicitly re-judges all 6 seams for these rows with per-row evidence, including binary proof that the 0x53-gate cleanup is unreachable for all 25 names (first bytes 'f'=0x66 ×24, 'i'=0x69 ×1, none 0x53). Judged NON-BLOCKING per protocol (same pattern as CA-14). No other marker hits. **GATE PASS.**

## Ledger flip (ledger-S026.tsv, field 5 verdict → 合格, all 8 fields preserved)

- Pre-flip 合格 = **350** (this lane's own read; matches coordinator baseline). Each of the 25 rows asserted pre-flip verdict = 関数がない未実装 before editing.
- Post-flip 合格 = **375** (verified by field-5 count and by grep, two ways).
- Flip list (25): 0x00ca8520, 0x00ca8580, 0x00ca85e0, 0x00ca8640, 0x00ca86a0, 0x00ca8700, 0x00ca8760, 0x00ca87c0, 0x00ca8820, 0x00ca8880, 0x00ca88e0, 0x00ca8940, 0x00ca89a0, 0x00ca8a00, 0x00ca8a60, 0x00ca8ac0, 0x00ca8b20, 0x00ca8b80, 0x00ca8be0, 0x00ca8c40, 0x00ca8ca0, 0x00ca8d00, 0x00ca8d60, 0x00ca8dc0, 0x00ca8e20.

## Result

- BATCH-CA-15 COMPLETE: snapshot check PASS, test 71/0 at 302cfb8, gate PASS, 25 rows flipped, ledger-S026 at 375 合格. No pushes, no GitHub writes (local ledger edit only).
- Lesson for later batch lanes: after extracting a git-archive snapshot into a previously used target dir's workspace, reset extracted file mtimes to now before building, or cargo may silently re-run the previous slice's binary.
