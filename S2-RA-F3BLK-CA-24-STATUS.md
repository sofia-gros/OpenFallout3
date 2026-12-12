# S2-RA-F3BLK-CA-24 status — independent re-audit, f3blk_00ca0000 twenty-fourth slice (25 rows)

- Lane: S2-RA-F3BLK-CA-24, VM element re-audit; NO PC builds/tests run by this lane; ledger NOT flipped by this lane; NO code edits.
- Target: commit **78def22fcc7241c222d90546d52397590f439b51** on port/s2-w05 (stacked on 139738d, CA-23).
- Code obtained independently: PC HEAD verified = 78def22fcc7241c222d90546d52397590f439b51, branch port/s2-w05, tree clean (no porcelain output); PC `git archive` of 78def22 → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-24/ra_ca24_78def22.tar, SHA-256 **6108c0c15f1dbae1a97ab413a80157d51f55f0c3c7ffdde2055bdf2a875373d4** verified on VM after transfer (matches PC Get-FileHash; size 10,414,080 bytes matches PC). Base archive of 139738d obtained the same way: SHA-256 b8ef3659c74cd26131d9583185db5cbc2a856ceebacf05e42623e5e98511d114 (matches PC AND the RA-CA-23 lane's independently recorded hash for its own 139738d archive; size 10,403,840 bytes). Both size AND hash verified BEFORE extraction; the implementation lane's own copies were NOT used as the audit source. (One earlier scp attempt was interrupted by a runtime restart at 670,720 bytes; the partial file was deleted and re-transferred, and only the hash+size-verified copy was used.)
- Archive extraction: iterating members with `tarfile.next()` and writing each file from `extractfile()` reads (every member's full data read and length-checked): 440 members, 377/377 files for BOTH trees.
- Hash chain: after CR normalization, the extracted setting_collection.rs / lib.rs hash to e8ac2826… / 7b68d541… — exactly the implementation record's recorded hashes; the base extractions hash to 990deff3… / 04afb46e… — exactly RA-CA-23's verified new-file hashes (chain continuity).
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-24/audit.py / audit_out.txt / exe_rows.json (exe), port_compare.py / port_compare.txt (port), diff_setting_collection.rs.txt (normalized file diff vs 139738d). Ledger traces in audit/chunks/ledger-S026.tsv: all 25 rows for 0x00cad980–0x00cae280 present, classified 関数がない未実装, traces consistent with the exe evidence (same objects, singleton, Register, atexit thunks).

## Own exe evidence (this lane)

- All 25 initializers (0x00cad980 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (one normalized signature shared by all 25 plus the frontier row, 26/26) — calls in order: `call 0x00403080` (ensure); Register via `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx`; `push <thunk>; call 0x00c00d1f` (atexit). **Object VA = the push immediately before `call edx`; thunk VA = the push immediately before `call 0x00c00d1f`** — parsed per initializer, never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8cf50 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison: every name present exactly once with matching bits, ALL True). Port totals: exactly 600 statics parsed; TWENTY_FOURTH_BLOCK_SETTINGS holds exactly the 25 slice-24 statics in exe VA order (array order == exe order verified programmatically); the 25 new initializer fns appear in file order after the block-24 section marker, each doc-named with its row's exe name and each body = `initialize_setting(&<its static>)` (port_compare.txt: 25/25 OK); the aggregate initializer array `[fn(); 600]` ends with exactly these 25 fns in order, and the registered-count assert is 600.

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5ff18 → 0x00f60038 with NO interruption in this slice. The frontier continues at 0x00f60044 (next row, below).

## Diff scope vs 139738d — additive twenty-fourth block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat 139738d 78def22` = 2 files, 300 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Local diffs: setting_collection.rs = 299 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 300/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding TWENTY_FOURTH_BLOCK_SETTINGS), header doc 575→600 settings / 23→24 blocks (2 lines), initializer array `[fn(); 575]`→`[600]`, registered-count assert 575→600. Added hunks are only: the 25 statics, TWENTY_FOURTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–23, re-judged below for these 25 rows. Header counts 575→600 / 23→24 blocks confirmed in the new file (Japanese header text: 「600 件の初期化関数 (25 件ずつ 24 ブロック)」).
- Observation (not a verdict element): as in block 23, the 25 new initializer fns carry name-only doc comments (/// 初期化関数 (name)。) without the canon-address line used by blocks 1–22. Under the owner ruling of 2026-12-05 09:35 this is a comment-form difference only; the computation trace (fn exists, in exe order, body = shared helper on its own static, aggregate array tail in order) is identical, so no row is affected.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for all 25 rows (verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **f32-vs-i32 per row, decoded by this lane**: ALL 25 rows are f-prefixed f32 (first byte 0x66 = 'f' for every row, read individually from each row's .rdata name this lane); there is **NO i32 row in this slice** — the implementation lane's "all 25 are f32, no i32 row" claim is VERIFIED independently (this lane specifically checked every row's type, per the brief's warning; unlike slices such as CA-23 with its one i-prefixed row, this span contains no 'i'-prefixed name at all). The port test reads all 25 via `value_as_f32()` (25 hits) and `value_as_i32()` zero times in the block-24 test. The nine zero rows fWeaponConditionJam5–Jam10 and fWeaponConditionReloadJam6–Jam8 = **0x00000000** verified exactly. f32 values decoded from bits for all 25 rows (all match port bits exactly, programmatic): 0.05 / 0.0 ×6 / 0.5 / 0.55 / 0.6 / 0.65 / 0.7 / 0.75 / 0.8 / 0.85 / 0.9 / 1.0 / 1.0 / 0.75 / 0.5 / 0.25 / 0.1 / 0.0 ×3. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. (lib.rs contains pre-existing `FUN_` mentions in unrelated module docs — 15 lines in BOTH the base and new lib.rs, unchanged by this commit and not in any added line; they do not touch these 25 rows.) Canon addresses in the new block appear only in the established aggregate/header count form, as in slices 1–23 (the new fns themselves carry no canon addresses — see observation above).
- **Exclusions**: next row 0x00cae2e0 read this lane (initializer pushes object 0x00f60044, thunk 0x00d8d0e0 = `mov ecx,0x00f60044; jmp 0x00403170`, vt 0x00db3a94, bits 0x00000000 = 0.0, name fWeaponConditionReloadJam9, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.
- **Owner ruling 2026-12-05 09:35 applied**: verdicts rest on computation-trace identity (ensure → Register(vtable+4, own object) → atexit(own thunk); constants, order, side effects), not on syntactic form; the port's shared-helper shape is the settled equivalent from slices 1–23, unchanged by this diff. No element was left unproven or merely modelled beyond those disclosed settled seams.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in TWENTY_FOURTH_BLOCK_SETTINGS[25]. All 25 rows are f32.

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00cad980 | 0x00f5ff18 | fWeaponConditionJam4 | 0x3d4ccccd (0.05) | match | PASS |
| 0x00cad9e0 | 0x00f5ff24 | fWeaponConditionJam5 | 0x00000000 (0.0) | match | PASS |
| 0x00cada40 | 0x00f5ff30 | fWeaponConditionJam6 | 0x00000000 (0.0) | match | PASS |
| 0x00cadaa0 | 0x00f5ff3c | fWeaponConditionJam7 | 0x00000000 (0.0) | match | PASS |
| 0x00cadb00 | 0x00f5ff48 | fWeaponConditionJam8 | 0x00000000 (0.0) | match | PASS |
| 0x00cadb60 | 0x00f5ff54 | fWeaponConditionJam9 | 0x00000000 (0.0) | match | PASS |
| 0x00cadbc0 | 0x00f5ff60 | fWeaponConditionJam10 | 0x00000000 (0.0) | match | PASS |
| 0x00cadc20 | 0x00f5ff6c | fWeaponConditionRateOfFire1 | 0x3f000000 (0.5) | match | PASS |
| 0x00cadc80 | 0x00f5ff78 | fWeaponConditionRateOfFire2 | 0x3f0ccccd (0.55) | match | PASS |
| 0x00cadce0 | 0x00f5ff84 | fWeaponConditionRateOfFire3 | 0x3f19999a (0.6) | match | PASS |
| 0x00cadd40 | 0x00f5ff90 | fWeaponConditionRateOfFire4 | 0x3f266666 (0.65) | match | PASS |
| 0x00cadda0 | 0x00f5ff9c | fWeaponConditionRateOfFire5 | 0x3f333333 (0.7) | match | PASS |
| 0x00cade00 | 0x00f5ffa8 | fWeaponConditionRateOfFire6 | 0x3f400000 (0.75) | match | PASS |
| 0x00cade60 | 0x00f5ffb4 | fWeaponConditionRateOfFire7 | 0x3f4ccccd (0.8) | match | PASS |
| 0x00cadec0 | 0x00f5ffc0 | fWeaponConditionRateOfFire8 | 0x3f59999a (0.85) | match | PASS |
| 0x00cadf20 | 0x00f5ffcc | fWeaponConditionRateOfFire9 | 0x3f666666 (0.9) | match | PASS |
| 0x00cadf80 | 0x00f5ffd8 | fWeaponConditionRateOfFire10 | 0x3f800000 (1.0) | match | PASS |
| 0x00cadfe0 | 0x00f5ffe4 | fWeaponConditionReloadJam1 | 0x3f800000 (1.0) | match | PASS |
| 0x00cae040 | 0x00f5fff0 | fWeaponConditionReloadJam2 | 0x3f400000 (0.75) | match | PASS |
| 0x00cae0a0 | 0x00f5fffc | fWeaponConditionReloadJam3 | 0x3f000000 (0.5) | match | PASS |
| 0x00cae100 | 0x00f60008 | fWeaponConditionReloadJam4 | 0x3e800000 (0.25) | match | PASS |
| 0x00cae160 | 0x00f60014 | fWeaponConditionReloadJam5 | 0x3dcccccd (0.1) | match | PASS |
| 0x00cae1c0 | 0x00f60020 | fWeaponConditionReloadJam6 | 0x00000000 (0.0) | match | PASS |
| 0x00cae220 | 0x00f6002c | fWeaponConditionReloadJam7 | 0x00000000 (0.0) | match | PASS |
| 0x00cae280 | 0x00f60038 | fWeaponConditionReloadJam8 | 0x00000000 (0.0) | match | PASS |

## Result

- **Commit audited: 78def22fcc7241c222d90546d52397590f439b51 — Flip-ready: 25 / 25 PASS** — VAs 0x00cad980, 0x00cad9e0, 0x00cada40, 0x00cadaa0, 0x00cadb00, 0x00cadb60, 0x00cadbc0, 0x00cadc20, 0x00cadc80, 0x00cadce0, 0x00cadd40, 0x00cadda0, 0x00cade00, 0x00cade60, 0x00cadec0, 0x00cadf20, 0x00cadf80, 0x00cadfe0, 0x00cae040, 0x00cae0a0, 0x00cae100, 0x00cae160, 0x00cae1c0, 0x00cae220, 0x00cae280 (all PASS, under the same shared disclosed seams settled in slices 1–23 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5ff18→0x00f60038, push- and thunk-verified per row); frontier continues at 0x00f60044.
- f32/i32 claim CONFIRMED (checked per-row, against the brief's warning): all 25 rows are f32 — every name's first byte from .rdata is 0x66 ('f'), no i-prefixed row exists in this span; the nine 0.0 rows (bits 0x00000000) verified exactly.
- One non-verdict observation: block-24 initializer fns use name-only doc comments without the canon-address line of blocks 1–22 — comment form only, trace identical, no row affected.
- Next row 0x00cae2e0 (fWeaponConditionReloadJam9, object 0x00f60044, bits 0x00000000 = 0.0, thunk 0x00d8d0e0) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~10:10 JST.
