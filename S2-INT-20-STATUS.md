# S2-INT-20 Status — PC integration lane

Started: 2026-12-05 17:42 JST
Scope: Merge w36 (4c289f33), w37 (b8c1e9f), w38 (eea9c8e) in order into A:\Project\openfo3-int6 @ b206d0e (port/int-20261205)
Contained count: 5,030 (no flips expected, no exe build)

## Stage log
- [17:42] Lane started, status file created. Verifying PC access + int6 HEAD/clean + cap merge-bases.

## Telemetry
- Pre: GPU temp ~42C (nvidia-smi), A: free 100,404,793,344 bytes (~93.5 GiB), C: free 35,710,038,016 bytes (~33.3 GiB) — both above 30 GB floor (C: close, monitor). RAM check pending in smoke stage.

## Pre-merge verification
- int6 HEAD == b206d0e29155f889e0cf99ab57c4dea61b04001c, branch port/int-20261205, tree CLEAN (empty porcelain) — PASS
- Caps: w36 HEAD 4c289f33e144bd493e3d6dca9d2582d3415a5fff, w37 HEAD b8c1e9fb35703d0dd70b96fc0571c974a0b74240 (full hash resolved), w38 HEAD eea9c8ece49f2f9cf33a3bfbca880c88b6435d36
- int6 initially lacked cap objects; fetched each cap via `git fetch A:\Project\openfo3-s2-w3x HEAD` (local fetch only, no push)
- Merge-bases vs int6 HEAD: all three == 23d1ba9abe8be21a817aeba10851441fa323796c — PASS as briefed

## Merges
- Merge 1 (w36 GIGM 4c289f3): CLEAN merge, no conflicts, +656 lines, merge commit 50c9500dadbb92d654c10dc245d1bed23918223f. Multiset verify vs parents b206d0e+4c289f3 (base 23d1ba9): fn expected 769 == actual 769 OK; test expected 79 == actual 79 OK (+23 GIGM tests over 56 base).
- Merge 2 (w37 STRICT b8c1e9fb35703d0dd70b96fc0571c974a0b74240): CONFLICT — 6 hunks, all in test-module region (working-file lines 7201-7942): the GIGM and STRICT test modules, both inserted at the same anchor at EOF, interleaved fragment-wise by git. Purely additive add/add (no fn edited differently by both sides; verified by hunk inspection: HEAD fragments = GIGM module continuations, OTHER fragments = STRICT module continuations). Mechanical resolution: replaced the whole interleaved span with the two complete modules as sequential siblings — prefix (auto-merged production region, incl. STRICT production additions) + complete GIGM module verbatim from 50c9500 + complete STRICT module verbatim from b8c1e9f; script asserted both module blocks present verbatim and no markers remain. Multiset verify vs parents 50c9500+b8c1e9f (base 23d1ba9): fn expected 810 == actual 810 OK; test expected 89 == actual 89 OK (+10 STRICT). Merge commit 11585c570a7d21ee02e232f13594c8d1390389f9 (+540 lines vs first parent).
- Merge 3 (w38 SL12 eea9c8ece49f2f9cf33a3bfbca880c88b6435d36): CONFLICT — 4 hunks. Hunks 1-3 (working lines 2342-2430, production impl): GIGM's new fns triple()/set_triple() and SL12's new fns payload_byte_at()/payload_dword_ref()/set_payload_byte_at()/set_payload_float_at() inserted at the same anchor before is_not_equal, interleaved fragment-wise (shared `_ => None/false, } }` tails) — purely additive, distinct fn names, no fn edited by both sides. Hunk 4 (lines 5883-7093): HEAD = complete GIGM `impl ExtraDataList` block (64 lines); OTHER = SL12's complete `impl ExtraDataList` block + complete sl12_rehome_tests module (1144 lines) — both complete top-level units. Mechanical resolution: hunks 1-3 region replaced with the six complete fn texts extracted verbatim (with doc comments) from the two parents, GIGM first then SL12 in source order; hunk 4 resolved as HEAD block followed by OTHER block. Multiset verify vs parents 11585c5+eea9c8e (base 23d1ba9): fn expected 901 == actual 901 OK; test expected 109 == actual 109 OK (+20 SL12). Module verbatim check: gi_gj_gk1_gl_gm_rehome_tests, strict_ctor_rehome_tests, sl12_rehome_tests all present verbatim. Merge commit b791dd75a703ed2d7c824ec37639e5a94908c534.
- Final HEAD after merges: b791dd75a703ed2d7c824ec37639e5a94908c534, tree clean.
- [stage] Smoke starting (cargo check + cargo test -p fo3_gamebryo_core, CARGO_BUILD_JOBS=3, int6 own target dir, windowless, alone)

## Smoke (run ~17:52 JST, after HEAD re-verification)
- HEAD re-verified immediately before build: b791dd75a703ed2d7c824ec37639e5a94908c534, clean. Telemetry pre-build: RAM 50.6% used, GPU 46.9C, A: 100,390,797,312 free, C: 35,722,833,920 free. Post: RAM 47.7%, GPU 46.6C, A: 100,375,941,120, C: 35,762,630,656 — all within limits (RAM ≤85%, drives ≥30 GB floor).
- cargo check -p fo3_gamebryo_core: PASS (Finished dev profile; only pre-existing unused_dependencies warning for slotmap).
- cargo test -p fo3_gamebryo_core: **139 passed / 0 failed** — exactly the expected total (86 at b206d0e + 23 GIGM + 10 STRICT + 20 SL12).
- Name-list verification: `cargo test -- --list` count == 139. Cross-check by construction: only extra_data.rs changed vs b206d0e (git diff --stat: 1 file); extra_data test multiset 109 == 56 base + 23 + 10 + 20 (per-merge union verifications above); remaining 30 tests live in untouched files (86-56=30; 109+30=139). No name-list disagreement to diagnose.
- Line-multiset audit vs base 23d1ba9: merged extra_data.rs == exact additive union of base + w36 + w37 + w38 line multisets, except ONE blank separator line fewer at a reconstruction junction (484 vs 485 blank lines) — no content line lost, added, or altered. (git diff's 121 "deletions" vs b206d0e are diff-alignment artifacts of the inserted blocks preceding ga_accessor_tests; the multiset audit is the ground truth.)
- Note: the ssh pipeline carrying cargo output reported exit 1 from the PowerShell Select-Object pipeline wrapper on both smoke calls, while cargo's own output shows check Finished and test result ok 139/0; the --list recount (139) and check Finished line confirm the results independently.

## Contained count
- Re-points add NO flips: integrated verified-PASS total stays **5,030**. NO exe build follows this integration (contained unchanged).

## Result
- INT-20 COMPLETE. int6 @ b791dd75a703ed2d7c824ec37639e5a94908c534 (port/int-20261205), tree clean, local commits only, no pushes.
- Merge commits: 50c9500dadbb92d654c10dc245d1bed23918223f (GIGM), 11585c570a7d21ee02e232f13594c8d1390389f9 (STRICT), b791dd75a703ed2d7c824ec37639e5a94908c534 (SL12).
- Helper scripts staged on PC at A:\Project\openfo3-re\staging\int20_*.py; local copies in ~/workspace/openfallout3/int20_*.py.
