# S2-NEXTWAVE-B104-DRAFT — STATUS: DONE (scratch fallback, VM-only)

- Lane: S2-NEXTWAVE-B104-DRAFT (STEP2 draft-first, bundle B104).
- Mode: SCRATCH FALLBACK — the exec result creating the work clone (~/workspace/openfallout3/vm-drafts/b104, base da77641, branch nextwave-b104-draft created locally, no origin push) was flagged by an execution-risk check. Per the brief's fallback clause: NO editing/build/git inside the clone. Draft body + tests completed in the independent scratch crate ~/workspace/openfallout3/step2-scratch-nextwave-b104/crate/, with PLACEMENT.md in the scratch root. No commit hash (fallback); integration is the coordinator's finisher lane.
- PC use: none (VM only, owner gaming ban 2026-12-06).
- Extraction: direct from typefamily.tsv bundle=B104 set = 144 rows (143 HAND + 1 ACC-CONSTRET HELD), all ledger-G348, canon src/staging/blk_00c80000_o2.cpp. No GEN-CLEAR rows, so none excluded. rows.json / rows_full.json / traces.txt in scratch (traces taken from audit/chunks/ledger-G348.tsv canon_trace column; the f3_decomp staging file contains none of these VAs, so no canon-file recovery was available/needed except as noted).
- Breakdown: drafted 143, partial 1, named-hold 0.
  - Partial: ledger-G348.tsv:107 (VA 008fc6d0) — ledger trace is truncated mid-case-2; draft covers recorded cases 1 and 2 only, other types return 0.
  - HELD row ledger-G348.tsv:16 (VA 00887da0, ACC-CONSTRET) was DRAFTED, not held: its whole body is the constant `return 0`, a trivial self-evident shape with no identity ambiguity, matching the brief's exception for trivial getter-like bodies.
- Tests (measured, execution confirmed from cargo test output listing each test name): first run 62 passed / 1 failed (masks layer-color case 30 constant was wrong in the draft — fixed to (1.0, 1.0, 0.0) per trace); re-run **63 passed / 0 failed**. cargo check --tests and cargo test were run inside a single flock acquisition in run_tests.sh.
- flock wait: run 1 total wall 404 s (lock contention with parallel lanes; check+test inside the lock itself was ~1 s of compile after cache), run 2 total wall 74 s, warning re-check wall 178 s. Private CARGO_TARGET_DIR was inside scratch and was deleted after the runs.
- Warnings in touched files: 0 (initial 2 unused-import warnings in the generated masks_init files were removed; final cargo check --tests showed no warning lines).
- Naming-rule correction (rule guard, 2026-12-06): grep of the scratch crate .rs files for the forbidden decompiler identifier prefixes found 2 hits, both in comments — masks_init.rs (wide-mask seam comment) and objects_f.rs (interpolation seam comment). Both were renamed to descriptive names; re-grep = 0 hits in the scratch crate. The work clone's .rs files contain 360 grep hits, but those are all pre-existing base-snapshot content (this lane made zero edits/commits in the clone under the fallback clause), so they are not this lane's draft and were not modified; the finisher should note they predate B104.
- No RA call, no PASS self-certification (draft-maximization mode).

## Row table (ledger line | VA | draft location)

| ledger | VA | location |
|---|---|---|
| ledger-G348.tsv:3 | 0045bd00 | objects_a f_0045bd00 |
| ledger-G348.tsv:4 | 00464c90 | objects_a f_00464c90 |
| ledger-G348.tsv:7 | 004c25a0 | nodes f_004c25a0 |
| ledger-G348.tsv:8 | 004e6160 | objects_a f_004e6160_checked |
| ledger-G348.tsv:9 | 00568600 | objects_a f_00568600 |
| ledger-G348.tsv:11 | 005ad270 | objects_a f_005ad270 |
| ledger-G348.tsv:12 | 005b5fd0 | nodes f_005b5fd0 |
| ledger-G348.tsv:13 | 005e5540 | nodes f_005e5540 |
| ledger-G348.tsv:14 | 007a8b20 | objects_a f_007a8b20 |
| ledger-G348.tsv:15 | 0086b730 | objects_a f_0086b730 |
| ledger-G348.tsv:16 | 00887da0 | objects_a f_00887da0 (HELD, drafted: constant 0 return, trivial) |
| ledger-G348.tsv:35 | 008f17d0 | objects_a f_008f17d0 |
| ledger-G348.tsv:37 | 008f1b80 | objects_a f_008f1b80 |
| ledger-G348.tsv:38 | 008f1c80 | objects_a f_008f1c80 |
| ledger-G348.tsv:39 | 008f1d80 | nodes f_008f1d80 |
| ledger-G348.tsv:40 | 008f1df0 | nodes2 f_008f1df0 |
| ledger-G348.tsv:41 | 008f2610 | objects_a f_008f2610 |
| ledger-G348.tsv:42 | 008f2680 | objects_a f_008f2680 |
| ledger-G348.tsv:43 | 008f2760 | nodes2 f_008f2760 |
| ledger-G348.tsv:44 | 008f3010 | objects_b f_008f3010 |
| ledger-G348.tsv:46 | 008f3040 | objects_b f_008f3040 |
| ledger-G348.tsv:47 | 008f3070 | objects_b f_008f3070 |
| ledger-G348.tsv:48 | 008f30d0 | objects_b f_008f30d0 |
| ledger-G348.tsv:50 | 008f31a0 | objects_b f_008f31a0 |
| ledger-G348.tsv:51 | 008f3260 | objects_b f_008f3260 |
| ledger-G348.tsv:52 | 008f3310 | objects_b f_008f3310 |
| ledger-G348.tsv:53 | 008f3360 | objects_b f_008f3360 |
| ledger-G348.tsv:54 | 008f3460 | objects_b f_008f3460 |
| ledger-G348.tsv:55 | 008f3760 | objects_b f_008f3760 |
| ledger-G348.tsv:56 | 008f37b0 | objects_b f_008f37b0 |
| ledger-G348.tsv:57 | 008f37f0 | objects_b f_008f37f0 |
| ledger-G348.tsv:58 | 008f3850 | objects_b f_008f3850 |
| ledger-G348.tsv:59 | 008f38a0 | objects_b f_008f38a0 |
| ledger-G348.tsv:60 | 008f3950 | objects_b f_008f3950 |
| ledger-G348.tsv:61 | 008f4200 | objects_b f_008f4200 |
| ledger-G348.tsv:62 | 008f4230 | objects_b f_008f4230 |
| ledger-G348.tsv:63 | 008f4400 | masks f_008f4400 |
| ledger-G348.tsv:64 | 008f4500 | masks_init f_008f4500 (generated from trace, 677 statements) |
| ledger-G348.tsv:65 | 008f6020 | masks f_008f6020 |
| ledger-G348.tsv:66 | 008f62d0 | masks f_008f62d0 |
| ledger-G348.tsv:67 | 008f6410 | masks f_008f6410 |
| ledger-G348.tsv:68 | 008f6440 | masks f_008f6440 |
| ledger-G348.tsv:69 | 008f6490 | masks f_008f6490 |
| ledger-G348.tsv:70 | 008f64c0 | masks f_008f64c0 |
| ledger-G348.tsv:71 | 008f64f0 | masks f_008f64f0 |
| ledger-G348.tsv:72 | 008f6540 | masks f_008f6540 |
| ledger-G348.tsv:73 | 008f7460 | masks f_008f7460 |
| ledger-G348.tsv:74 | 008f7490 | objects_c f_008f7490 |
| ledger-G348.tsv:75 | 008f74e0 | objects_c f_008f74e0 |
| ledger-G348.tsv:76 | 008f7550 | objects_c f_008f7550 |
| ledger-G348.tsv:77 | 008f7580 | objects_c f_008f7580 |
| ledger-G348.tsv:78 | 008f75e0 | objects_c f_008f75e0 |
| ledger-G348.tsv:79 | 008f7610 | objects_c f_008f7610 |
| ledger-G348.tsv:80 | 008f7650 | objects_c f_008f7650 |
| ledger-G348.tsv:81 | 008f76a0 | objects_c f_008f76a0 |
| ledger-G348.tsv:82 | 008f7c30 | objects_c f_008f7c30 |
| ledger-G348.tsv:84 | 008f7e50 | objects_c f_008f7e50 |
| ledger-G348.tsv:85 | 008f7ea0 | objects_c f_008f7ea0 |
| ledger-G348.tsv:86 | 008f7ec0 | objects_c f_008f7ec0 |
| ledger-G348.tsv:87 | 008f7f20 | objects_c f_008f7f20 |
| ledger-G348.tsv:88 | 008f7f40 | objects_c f_008f7f40 |
| ledger-G348.tsv:89 | 008f7fa0 | objects_c f_008f7fa0 |
| ledger-G348.tsv:90 | 008f8060 | objects_c f_008f8060 |
| ledger-G348.tsv:91 | 008f8190 | objects_c f_008f8190 |
| ledger-G348.tsv:92 | 008f81c0 | objects_c f_008f81c0 |
| ledger-G348.tsv:93 | 008f81f0 | objects_c f_008f81f0 |
| ledger-G348.tsv:94 | 008f8210 | objects_c f_008f8210 |
| ledger-G348.tsv:95 | 008f9a50 | objects_d f_008f9a50 |
| ledger-G348.tsv:96 | 008f9a90 | objects_d f_008f9a90 |
| ledger-G348.tsv:97 | 008fa0e0 | objects_d f_008fa0e0 |
| ledger-G348.tsv:98 | 008fa3f0 | objects_d f_008fa3f0 |
| ledger-G348.tsv:99 | 008fa480 | objects_d f_008fa480 |
| ledger-G348.tsv:100 | 008fa4f0 | nodes2 f_008fa4f0 |
| ledger-G348.tsv:101 | 008fa770 | objects_d f_008fa770 |
| ledger-G348.tsv:102 | 008fb470 | objects_d f_008fb470 |
| ledger-G348.tsv:104 | 008fb630 | objects_d f_008fb630 |
| ledger-G348.tsv:105 | 008fb680 | objects_d f_008fb680 |
| ledger-G348.tsv:106 | 008fb740 | objects_d f_008fb740 |
| ledger-G348.tsv:107 | 008fb780 | objects_d f_008fb780 |
| ledger-G348.tsv:108 | 008fb7f0 | objects_d f_008fb7f0 |
| ledger-G348.tsv:109 | 008fb870 | objects_d f_008fb870 |
| ledger-G348.tsv:110 | 008fb8b0 | objects_d f_008fb8b0 |
| ledger-G348.tsv:111 | 008fb8d0 | objects_d f_008fb8d0 |
| ledger-G348.tsv:112 | 008fb960 | objects_d f_008fb960 |
| ledger-G348.tsv:113 | 008fb9a0 | objects_d f_008fb9a0 |
| ledger-G348.tsv:115 | 008fbc00 | objects_d f_008fbc00 |
| ledger-G348.tsv:116 | 008fbe10 | objects_d f_008fbe10 |
| ledger-G348.tsv:117 | 008fbef0 | objects_d f_008fbef0 |
| ledger-G348.tsv:118 | 008fbf30 | objects_d f_008fbf30 |
| ledger-G348.tsv:119 | 008fbf70 | objects_d f_008fbf70 |
| ledger-G348.tsv:120 | 008fc120 | objects_d f_008fc120 |
| ledger-G348.tsv:121 | 008fc200 | objects_e f_008fc200 |
| ledger-G348.tsv:122 | 008fc580 | objects_e f_008fc580 |
| ledger-G348.tsv:123 | 008fc5d0 | objects_e f_008fc5d0 |
| ledger-G348.tsv:124 | 008fc6d0 | objects_e f_008fc6d0 PARTIAL (ledger trace truncated mid-case-2; recorded cases 1/2 only) |
| ledger-G348.tsv:125 | 008fc870 | objects_e f_008fc870 |
| ledger-G348.tsv:127 | 008fcaf0 | objects_e f_008fcaf0 |
| ledger-G348.tsv:128 | 008fcc70 | objects_e f_008fcc70 |
| ledger-G348.tsv:129 | 008fcd00 | objects_e f_008fcd00 |
| ledger-G348.tsv:130 | 008fcd80 | objects_e f_008fcd80 |
| ledger-G348.tsv:131 | 008fceb0 | objects_e f_008fceb0 |
| ledger-G348.tsv:132 | 008fcfe0 | objects_e f_008fcfe0 |
| ledger-G348.tsv:133 | 008fd050 | objects_e f_008fd050 |
| ledger-G348.tsv:134 | 008fd120 | objects_e f_008fd120 |
| ledger-G348.tsv:135 | 008fd150 | objects_e f_008fd150 |
| ledger-G348.tsv:136 | 008fd1e0 | objects_e f_008fd1e0 |
| ledger-G348.tsv:137 | 008fd250 | objects_e f_008fd250b |
| ledger-G348.tsv:138 | 008fd620 | objects_e f_008fd620 |
| ledger-G348.tsv:139 | 008fd7e0 | objects_e f_008fd7e0 |
| ledger-G348.tsv:140 | 008fdb40 | objects_e f_008fdb40 |
| ledger-G348.tsv:141 | 008fe460 | objects_e f_008fe460 |
| ledger-G348.tsv:144 | 008fe8b0 | objects_e f_008fe8b0 |
| ledger-G348.tsv:145 | 008fe8f0 | objects_e f_008fe8f0 |
| ledger-G348.tsv:146 | 00901b10 | objects_e f_00901b10 |
| ledger-G348.tsv:148 | 00901b70 | objects_e f_00901b70 |
| ledger-G348.tsv:149 | 00901c40 | objects_e f_00901c40 |
| ledger-G348.tsv:150 | 00901ce0 | objects_e f_00901ce0 |
| ledger-G348.tsv:152 | 00903700 | objects_f f_00903700 |
| ledger-G348.tsv:154 | 00908c40 | objects_f f_00908c40 |
| ledger-G348.tsv:155 | 0090a750 | objects_f f_0090a750 |
| ledger-G348.tsv:156 | 0090a7e0 | objects_f f_0090a7e0 |
| ledger-G348.tsv:157 | 0090a8b0 | objects_f f_0090a8b0 |
| ledger-G348.tsv:158 | 0090ab60 | objects_f f_0090ab60 |
| ledger-G348.tsv:159 | 0090dec0 | objects_f f_0090dec0 |
| ledger-G348.tsv:160 | 00914730 | objects_f f_00914730 |
| ledger-G348.tsv:161 | 00914770 | objects_f f_00914770 |
| ledger-G348.tsv:162 | 009147c0 | objects_f f_009147c0 |
| ledger-G348.tsv:164 | 00914a90 | objects_f f_00914a90_full |
| ledger-G348.tsv:165 | 00914c00 | objects_f f_00914c00 |
| ledger-G348.tsv:166 | 00914c20 | objects_f f_00914c20 |
| ledger-G348.tsv:168 | 00914cc0 | objects_f f_00914cc0 |
| ledger-G348.tsv:169 | 00914d40 | objects_f f_00914d40 |
| ledger-G348.tsv:170 | 00914db0 | objects_f f_00914db0 |
| ledger-G348.tsv:171 | 00915000 | objects_f f_00915000 |
| ledger-G348.tsv:172 | 009151c0 | objects_f f_009151c0 |
| ledger-G348.tsv:364 | 00c80130 | objects_f f_00c80130 |
| ledger-G348.tsv:365 | 00c80240 | objects_f f_00c80240 |
| ledger-G348.tsv:366 | 00c80330 | nodes f_00c80330 |
| ledger-G348.tsv:368 | 00c80930 | nodes2 f_00c80930 |
| ledger-G348.tsv:369 | 00c809e0 | nodes2 f_00c809e0 |
| ledger-G348.tsv:370 | - | objects_f f_00c811f0 |
| ledger-G348.tsv:371 | - | objects_f f_00c81600 |
| ledger-G348.tsv:372 | 00c81730 | objects_f f_00c81730 |
| ledger-G348.tsv:373 | - | nodes2 f_00c81db0 |
