# S2-INT-18 — Integration Round 18 (ExtraData re-home lineage, w35 cap)

Started: 2026-12-05 16:51 JST
Lane: S2-INT-18
Machine: Gros's PC (DESKTOP-RF3JTNI) via ssh-pc.sh, windowless

## Plan
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD 39d7d22f33508c211e3f23b62c71186a2c4fe550 (INT-17), contained verified-PASS 4,997
- Merge source: A:\Project\openfo3-s2-w35, branch port/s2-w35, cap 688c04f73d14220b6f27aba6d811a23cc3114a2d
- Expected merge-base: f28e94b43ee82ab03097cf9ede2d190a2ce5020e
- Expected delta: crates/fo3_gamebryo_core/src/extra_data.rs only
- No new flips — contained stays 4,997. No exe build this round.

## Stage log
- [16:51] Lane started, status file created. Telemetry + verification next.
- [16:53] Telemetry: RAM free 19.99 GB / 31.92 GB total; A: free 97.46 GB; C: free 30.86 GB (at 30 GB floor, OK); GPU nvidia-smi: temp ~36C, mem 1591/8188 MiB. One cargo process (PID 29888) traced via parent chain to `A:\Project\openfo3-s2-w31` (cargo test, private target A:\tmp\s2t-w31) — NOT against int6. No cargo/rustc running against int6. Proceeding to git verification.
- [16:55] int6 verified: branch port/int-20261205, HEAD 39d7d22f33508c211e3f23b62c71186a2c4fe550, tree clean. w35 verified: branch port/s2-w35, HEAD 688c04f73d14220b6f27aba6d811a23cc3114a2d, tree clean.
- [16:56] int6 clone did not yet hold the w35 objects; fetched locally from A:\Project\openfo3-s2-w35 (port/s2-w35 -> FETCH_HEAD = 688c04f). Merge-base VERIFIED: f28e94b43ee82ab03097cf9ede2d190a2ce5020e (matches expected). Delta merge-base..w35cap: ONLY `M crates/fo3_gamebryo_core/src/extra_data.rs`. Lineage: 49fef2a (REHOME-GDE-GFG, 32 rows), 57c1c11 (REHOME-GH, 14 rows), 688c04f (line-277 fix). Blobs: extra_data.rs @merge-base = c5bd7458c3345f83e058dd29fd4cdb1c26dee593; @int6 HEAD = c5bd7458… (identical to merge-base, as expected); @w35 cap = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 (matches expected 3bfde4f2…). int6 advance since base touches ai_process.rs, form_accessors.rs, bound_accessors.rs (new), gamebryo lib.rs, mobile_object.rs, fo3_ui display/menu_accessors + lib.rs — NOT extra_data.rs. Clean merge expected. Merging now.
- [16:58] MERGE DONE, clean: merge commit **23d1ba9abe8be21a817aeba10851441fa323796c** (recursive strategy, 1 file changed: extra_data.rs, +1294/-2), tree clean after merge. Post-merge identity check PASS: merged extra_data.rs blob = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 == w35 cap blob @688c04f exactly. Smoke next (private target A:\tmp\s2t-int18, CARGO_BUILD_JOBS=3): cargo check --workspace, then cargo test -p fo3_gamebryo_core, expected 84 passed / 0 failed.
- [16:59] Source-diff prep: w35 extra_data.rs adds 47 new fn names vs merge-base (35 tests + 12 helpers, e.g. dword_entry/planted_entry/stored_dword). Authoritative name-list diff will be taken from the cargo test run itself (re-home module test names counted in the passed list).
- [17:00] SMOKE RUNNING since 17:00 JST: cargo check --workspace then cargo test -p fo3_gamebryo_core on merged int6, CARGO_TARGET_DIR=A:\tmp\s2t-int18, CARGO_BUILD_JOBS=3, log A:\tmp\s2t-int18-smoke.log. (w31 lane's scoped test also running in parallel on its own target dir.)
- [17:05] SMOKE PASS: cargo check --workspace Finished dev profile in 54.32s, no errors (only pre-existing warnings). cargo test -p fo3_gamebryo_core: **84 passed / 0 failed** (plus 0-test doc/binary suite ok). FAILED entries: 0.
- Name-list diff VERIFIED: 84 passed names saved at A:\tmp\int18_passed.txt on PC. w35 lineage tests all present: gd_ge_gf_gg_rehome_tests = 22/22, gh_rehome_tests = 13/13 (35 total; every one of the 35 names confirmed new vs merge-base in the source diff, and int6's extra_data.rs was blob-identical to merge-base). Remainder = 49 = int6 pre-merge passing set. 49 + 35 = 84 exactly as expected.
- [17:06] Final state: int6 HEAD = merge commit 23d1ba9abe8be21a817aeba10851441fa323796c, parents 39d7d22f… (INT-17) / 688c04f7… (w35 cap), tree clean, extra_data.rs blob 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3.

## Result — INT-18 COMPLETE
- Merge commit: **23d1ba9abe8be21a817aeba10851441fa323796c** on port/int-20261205 (local only, no push)
- Merged: w35 lineage 49fef2a + 57c1c11 + 688c04f (extra_data.rs only, +1294/-2), no conflicts
- Merge-base verified: f28e94b43ee82ab03097cf9ede2d190a2ce5020e
- Post-merge blob identity: PASS (3bfde4f2… == w35 cap blob)
- Smoke: check --workspace OK; test -p fo3_gamebryo_core 84 passed / 0 failed (49 pre-merge + 35 w35)
- Contained verified-PASS: **4,997 (unchanged)** — no ledger flips, no exe build this round (per brief)
- The ExtraData re-home programme is now fully merged into the integration tree.
