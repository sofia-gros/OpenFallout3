# S2-NEXTWAVE-B112-DRAFT — STATUS: COMPLETE (draft in scratch, fallback route)

- Lane: S2-NEXTWAVE-B112-DRAFT (STEP 2 draft-first, bundle B112).
- PC use: NONE (owner gaming ban 2026-12-06). VM only. No PC connection made.
- **Scratch fallback route (per brief)**: the `git clone --local` exec result
  for `vm-drafts/b112` carried an execution-risk notice, so NO work was done
  inside that clone (no edits / build / git there; the clone was created and
  branch `nextwave-b112-draft` checked out before the notice arrived, and was
  not touched afterwards). Draft body was built and tested as a standalone
  crate in scratch; integration is for a coordinator-dispatched finisher.
  **No commit exists for this lane** (fallback route) — the draft lives at
  `~/workspace/openfallout3/step2-scratch-nextwave-b112/draft/` and the
  placement map is `~/workspace/openfallout3/step2-scratch-nextwave-b112/PLACEMENT.md`.

## Extraction (canonical basis)
- Source: `step2-scratch-typefamily-census/typefamily.tsv`, bundle=B112,
  joined with census `queue_rows.json` on (ledger, line).
- **268 rows**, all ledger-G019.tsv, all canon file
  `src/f3staging/f3blk_00740000_o2.cpp`, all verdict 関数がない未実装,
  family HAND. GEN-CLEAR rows: **0**. HELD-marked rows: **1** (G019:151).
- Saved in scratch: `rows.tsv`, `rows.json`, `traces.txt`, `traces_sorted.txt`,
  `classification.json`.

## Result totals (268 rows)
- Implemented (trace-faithful over modelled fields; unmodelled callees as
  named seams — closures / Events log): **111**
- Partially implemented (determined core drafted; named remainder held
  because the trace abbreviates nesting or omits a return path): **16**
  (G019:39, 60, 72, 77, 82, 83, 94, 116, 146, 178, 184, 212, 220, 226, 231, 269)
- Named holds: **140** — reason (common): the ledger trace for these rows is
  a lossy summary whose control-flow nesting cannot be recovered from the
  trace alone (bundle-wide: 1942 IF/FOR/SWITCH opens vs 828 closes), and the
  bodies run over unmodelled subsystems (save-stream serializers, actor
  process state machines, package/procedure runtimes). Drafting them from
  the trace alone would require inventing branch structure, so they are
  held for a lane that recovers bodies from the canon source file
  (f3_decomp `src/f3staging/f3blk_00740000_o2.cpp`, VA-annotated) first.
  Includes very large rows (G019:35 trace 21064 chars; G019:2/5/26/36/234/257
  > 5800 chars).
- HELD (bundle mark): **1** — G019:151 (VA 00752230): recorded as named
  hold per the bundle's HELD mark; not drafted.

## Tests (measured, actually executed)
- Method: standalone crate in scratch; expected values written from the
  traces only (constants 3600.0 / 0x25 / 0x0C / 0x7fffffff / -1 / 3 /
  0.1428767293691635 / mask tables / 0xc+0x2c+8+8 size arithmetic etc.),
  never derived from the implementation.
- Run 1 (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch,
  deleted afterwards): compile error E0499 in one test (two closures
  borrowing one Events) — **0 tests executed**, fixed by splitting the
  borrow into two Vec logs. Total elapsed incl. lock wait: 1460 s.
- Run 2 (same flock acquisition for `cargo check --tests` then
  `cargo test`): **flock wait measured 75 s**; check clean;
  **37 tests executed, 37 passed / 0 failed** (output line
  "running 37 tests ... test result: ok. 37 passed" confirmed).
- Warnings in touched files: **0** (final check grep for warning/error
  lines returned none).
- Naming grep over all draft .rs files for the banned decompiler
  identifier prefixes: **0 hits** (verified after final edits).

## Per-row table (G019 line — VA — outcome)
| G019:2 | 00740460 | HOLD |
| G019:3 | 00740df0 | HOLD |
| G019:4 | 00740ff0 | HOLD |
| G019:5 | 007411b0 | HOLD |
| G019:6 | 00741c20 | HOLD |
| G019:7 | 00742240 | HOLD |
| G019:8 | 00742370 | HOLD |
| G019:9 | 00742640 | HOLD |
| G019:10 | 00742790 | HOLD |
| G019:11 | 00742a40 | HOLD |
| G019:12 | 00742d40 | IMPL |
| G019:13 | 00742da0 | IMPL |
| G019:14 | 00742df0 | HOLD |
| G019:15 | 00742f20 | HOLD |
| G019:16 | 00743250 | HOLD |
| G019:19 | 007433b0 | HOLD |
| G019:20 | 00743410 | IMPL |
| G019:21 | 007434e0 | IMPL |
| G019:22 | 00743540 | IMPL |
| G019:24 | 00743b00 | HOLD |
| G019:25 | 00743ee0 | HOLD |
| G019:26 | 00744420 | HOLD |
| G019:27 | 00744d80 | HOLD |
| G019:28 | 00745040 | HOLD |
| G019:29 | 00745320 | HOLD |
| G019:30 | 007458b0 | HOLD |
| G019:31 | 00745c60 | IMPL |
| G019:32 | 00745c90 | IMPL |
| G019:33 | 00745d10 | HOLD |
| G019:34 | 00745f90 | HOLD |
| G019:35 | 00746300 | HOLD |
| G019:36 | 00748060 | HOLD |
| G019:37 | 007487f0 | IMPL |
| G019:38 | 00748850 | HOLD |
| G019:39 | 00748cc0 | PARTIAL |
| G019:40 | 00748d80 | IMPL |
| G019:41 | 00748e90 | HOLD |
| G019:42 | 00748f40 | IMPL |
| G019:43 | 00748fd0 | IMPL |
| G019:44 | 00749080 | IMPL |
| G019:45 | 007491b0 | IMPL |
| G019:46 | 007492d0 | HOLD |
| G019:47 | 00749570 | HOLD |
| G019:48 | 00749700 | IMPL |
| G019:49 | 00749780 | HOLD |
| G019:50 | 00749830 | HOLD |
| G019:51 | 00749920 | HOLD |
| G019:52 | 00749a00 | IMPL |
| G019:53 | 00749a50 | IMPL |
| G019:54 | 00749aa0 | IMPL |
| G019:55 | 00749ae0 | IMPL |
| G019:56 | 00749b80 | IMPL |
| G019:57 | 00749ba0 | IMPL |
| G019:58 | 00749c90 | IMPL |
| G019:59 | 00749cc0 | IMPL |
| G019:60 | 00749d20 | PARTIAL |
| G019:61 | 00749dc0 | IMPL |
| G019:62 | 00749e60 | IMPL |
| G019:63 | 00749e80 | IMPL |
| G019:65 | 00749f00 | IMPL |
| G019:66 | 00749fb0 | IMPL |
| G019:67 | 00749fd0 | IMPL |
| G019:71 | 0074a030 | IMPL |
| G019:72 | 0074a110 | PARTIAL |
| G019:74 | 0074a1d0 | IMPL |
| G019:75 | 0074a240 | HOLD |
| G019:76 | 0074a480 | HOLD |
| G019:77 | 0074a5d0 | PARTIAL |
| G019:78 | 0074a660 | IMPL |
| G019:79 | 0074a680 | HOLD |
| G019:80 | 0074a8f0 | HOLD |
| G019:81 | 0074a9c0 | IMPL |
| G019:82 | 0074a9e0 | PARTIAL |
| G019:83 | 0074aa30 | PARTIAL |
| G019:84 | 0074aad0 | HOLD |
| G019:85 | 0074acb0 | IMPL |
| G019:86 | 0074ad20 | IMPL |
| G019:87 | 0074ad80 | HOLD |
| G019:88 | 0074ae50 | IMPL |
| G019:89 | 0074aeb0 | IMPL |
| G019:90 | 0074af00 | HOLD |
| G019:91 | 0074b090 | IMPL |
| G019:92 | 0074b130 | IMPL |
| G019:93 | 0074b1c0 | HOLD |
| G019:94 | 0074b5e0 | PARTIAL |
| G019:95 | 0074b6b0 | HOLD |
| G019:96 | 0074b850 | HOLD |
| G019:97 | 0074baa0 | HOLD |
| G019:98 | 0074bc40 | HOLD |
| G019:100 | 0074bf30 | HOLD |
| G019:101 | 0074c040 | HOLD |
| G019:102 | 0074c230 | HOLD |
| G019:103 | 0074c620 | IMPL |
| G019:104 | 0074c6b0 | HOLD |
| G019:105 | 0074c7d0 | IMPL |
| G019:107 | 0074c8c0 | IMPL |
| G019:108 | 0074c8f0 | IMPL |
| G019:109 | 0074c910 | HOLD |
| G019:110 | 0074cac0 | IMPL |
| G019:111 | 0074cb30 | HOLD |
| G019:112 | 0074cd00 | IMPL |
| G019:113 | 0074cd20 | HOLD |
| G019:114 | 0074ceb0 | HOLD |
| G019:115 | 0074d080 | HOLD |
| G019:116 | 0074d310 | PARTIAL |
| G019:117 | 0074d3f0 | HOLD |
| G019:118 | 0074d570 | IMPL |
| G019:119 | 0074d5b0 | IMPL |
| G019:120 | 0074d5e0 | IMPL |
| G019:121 | 0074d640 | IMPL |
| G019:122 | 0074d6a0 | IMPL |
| G019:123 | 0074d700 | HOLD |
| G019:124 | 0074d7a0 | IMPL |
| G019:125 | 0074d810 | HOLD |
| G019:126 | 0074dd30 | HOLD |
| G019:127 | 0074deb0 | HOLD |
| G019:128 | 0074e000 | HOLD |
| G019:129 | 0074e3d0 | IMPL |
| G019:130 | 0074e430 | IMPL |
| G019:131 | 0074e520 | HOLD |
| G019:132 | 0074e8b0 | HOLD |
| G019:133 | 0074ed80 | HOLD |
| G019:134 | 0074f240 | HOLD |
| G019:135 | 0074f430 | HOLD |
| G019:136 | 0074f5f0 | HOLD |
| G019:137 | 0074fc80 | HOLD |
| G019:138 | 0074ff20 | HOLD |
| G019:139 | 00750010 | HOLD |
| G019:140 | 007500f0 | HOLD |
| G019:141 | 00750600 | HOLD |
| G019:142 | 007507f0 | HOLD |
| G019:144 | 00751bf0 | HOLD |
| G019:145 | 00751d00 | HOLD |
| G019:146 | 00751e10 | PARTIAL |
| G019:147 | 00751ec0 | HOLD |
| G019:148 | 00752030 | IMPL |
| G019:149 | 007520a0 | IMPL |
| G019:150 | 00752160 | IMPL |
| G019:151 | 00752230 | HELD (bundle mark) |
| G019:152 | 00752250 | IMPL |
| G019:153 | 007522a0 | IMPL |
| G019:154 | 007522d0 | IMPL |
| G019:155 | 007522f0 | HOLD |
| G019:156 | 007523c0 | HOLD |
| G019:157 | 007524a0 | IMPL |
| G019:158 | 00752510 | IMPL |
| G019:159 | 00752560 | IMPL |
| G019:160 | 007525d0 | HOLD |
| G019:164 | 007526f0 | IMPL |
| G019:165 | 00752740 | IMPL |
| G019:166 | 007527d0 | IMPL |
| G019:167 | 00752830 | HOLD |
| G019:168 | 00752bb0 | HOLD |
| G019:169 | 00752d90 | HOLD |
| G019:170 | 007530f0 | HOLD |
| G019:171 | 007531e0 | IMPL |
| G019:172 | 00753200 | IMPL |
| G019:173 | 00753220 | HOLD |
| G019:174 | 00753560 | HOLD |
| G019:175 | 007537b0 | HOLD |
| G019:176 | 00753910 | HOLD |
| G019:177 | 00753a40 | IMPL |
| G019:178 | 00753a90 | PARTIAL |
| G019:179 | 00753b20 | IMPL |
| G019:180 | 00753b80 | IMPL |
| G019:181 | 00753be0 | IMPL |
| G019:182 | 00753c10 | IMPL |
| G019:183 | 00753c40 | IMPL |
| G019:184 | 00753c60 | PARTIAL |
| G019:185 | 00753d60 | IMPL |
| G019:186 | 00753da0 | IMPL |
| G019:187 | 00753dd0 | IMPL |
| G019:188 | 00753e40 | IMPL |
| G019:189 | 00753e50 | HOLD |
| G019:190 | 00753f20 | IMPL |
| G019:191 | 00753f40 | HOLD |
| G019:192 | 00754250 | HOLD |
| G019:193 | 00754410 | IMPL |
| G019:194 | 007544d0 | IMPL |
| G019:195 | 00754520 | IMPL |
| G019:197 | 00754590 | HOLD |
| G019:198 | 00754680 | HOLD |
| G019:199 | 00754750 | IMPL |
| G019:200 | 007547f0 | HOLD |
| G019:202 | 00754dd0 | IMPL |
| G019:203 | 00754df0 | IMPL |
| G019:206 | 00754e30 | IMPL |
| G019:207 | 00754e70 | HOLD |
| G019:208 | 00754f40 | IMPL |
| G019:209 | 00754fc0 | HOLD |
| G019:210 | 00755170 | HOLD |
| G019:211 | 00755300 | IMPL |
| G019:212 | 00755330 | PARTIAL |
| G019:213 | 00755380 | IMPL |
| G019:214 | 007553c0 | HOLD |
| G019:216 | 007556a0 | IMPL |
| G019:217 | 007556f0 | HOLD |
| G019:218 | 00755840 | IMPL |
| G019:219 | 007558c0 | IMPL |
| G019:220 | 00755960 | PARTIAL |
| G019:221 | 007559b0 | HOLD |
| G019:222 | 00755b60 | HOLD |
| G019:223 | 00755ec0 | HOLD |
| G019:224 | 00755f50 | HOLD |
| G019:225 | 00756180 | IMPL |
| G019:226 | 007561b0 | PARTIAL |
| G019:228 | 007561f0 | IMPL |
| G019:229 | 00756290 | IMPL |
| G019:230 | 007562c0 | IMPL |
| G019:231 | 00756300 | PARTIAL |
| G019:232 | 00756340 | IMPL |
| G019:233 | 007563d0 | IMPL |
| G019:234 | 00756470 | HOLD |
| G019:235 | 007564f0 | IMPL |
| G019:236 | 007565d0 | IMPL |
| G019:237 | 007565e0 | IMPL |
| G019:240 | 007566c0 | IMPL |
| G019:241 | 00756710 | HOLD |
| G019:242 | 00756da0 | HOLD |
| G019:243 | 007571d0 | HOLD |
| G019:244 | 007578a0 | IMPL |
| G019:245 | 007578c0 | HOLD |
| G019:246 | 00757ce0 | HOLD |
| G019:247 | 007585c0 | HOLD |
| G019:248 | 00758630 | IMPL |
| G019:249 | 007586a0 | IMPL |
| G019:250 | 007586f0 | HOLD |
| G019:251 | 00758880 | HOLD |
| G019:252 | 00758a20 | HOLD |
| G019:253 | 00758c40 | HOLD |
| G019:254 | 007593d0 | HOLD |
| G019:255 | 007594e0 | HOLD |
| G019:256 | 00759690 | IMPL |
| G019:257 | 00759700 | HOLD |
| G019:258 | 00759ee0 | HOLD |
| G019:259 | 0075a290 | HOLD |
| G019:260 | 0075a4c0 | HOLD |
| G019:261 | 0075a650 | HOLD |
| G019:262 | 0075aaf0 | HOLD |
| G019:263 | 0075b130 | HOLD |
| G019:264 | 0075b550 | HOLD |
| G019:265 | 0075b830 | HOLD |
| G019:266 | 0075ba40 | IMPL |
| G019:267 | 0075bac0 | HOLD |
| G019:268 | 0075bd10 | HOLD |
| G019:269 | 0075c010 | PARTIAL |
| G019:270 | 0075c080 | IMPL |
| G019:271 | 0075c0e0 | HOLD |
| G019:272 | 0075c7e0 | HOLD |
| G019:273 | 0075c9c0 | HOLD |
| G019:274 | 0075ca70 | HOLD |
| G019:275 | 0075cbe0 | IMPL |
| G019:276 | 0075cd40 | IMPL |
| G019:277 | 0075cd90 | IMPL |
| G019:278 | 0075ce10 | HOLD |
| G019:279 | 0075d070 | HOLD |
| G019:281 | 0075d440 | HOLD |
| G019:282 | 0075dac0 | IMPL |
| G019:283 | 0075dc20 | HOLD |
| G019:284 | 0075de50 | HOLD |
| G019:285 | 0075e620 | HOLD |
| G019:286 | 0075eb10 | HOLD |
| G019:287 | 0075eeb0 | HOLD |
| G019:288 | 0075f5d0 | HOLD |
| G019:289 | 0075f960 | HOLD |
| G019:290 | 0075fcc0 | HOLD |
| G019:291 | 0075fde0 | IMPL |
| G019:292 | 0075fe70 | HOLD |
