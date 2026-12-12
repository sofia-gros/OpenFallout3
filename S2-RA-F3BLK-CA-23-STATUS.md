# S2-RA-F3BLK-CA-23 status — independent re-audit, f3blk_00ca0000 twenty-third slice (25 rows)

- Lane: S2-RA-F3BLK-CA-23, VM element re-audit; NO PC builds/tests run by this lane; ledger NOT flipped by this lane; NO code edits.
- Target: commit **139738da748f44c8f528fa4c55dc4cb30c8428f8** on port/s2-w05 (stacked on 404112e, CA-22).
- Code obtained independently: PC HEAD verified = 139738da748f44c8f528fa4c55dc4cb30c8428f8, tree clean (no porcelain output); PC `git archive` of 139738d → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-23/ra_ca23_139738d.tar, SHA-256 **b8ef3659c74cd26131d9583185db5cbc2a856ceebacf05e42623e5e98511d114** verified on VM after transfer (matches PC Get-FileHash; size 10,403,840 bytes matches PC). Base archive of 404112e obtained the same way: SHA-256 2f9b9962a8693c974c8589c0069f0c9d207bc1a37a1dda23200e3688c55c5256 (matches PC AND the RA-CA-22 lane's independently recorded hash for its own 404112e archive; size 10,383,360 bytes). Both size AND hash verified BEFORE extraction; the implementation lane's own copies were NOT used as the audit source.
- Archive extraction: iterating members with `tarfile.next()` and writing each file from `extractfile()` reads (every member's full data read and length-checked): 440 members, 377/377 files for BOTH trees.
- Hash chain: after CR normalization, the extracted setting_collection.rs / lib.rs hash to 990deff3… / 04afb46e… — exactly the implementation record's recorded hashes; the base extractions hash to 28b225c8… / fe507803… — exactly RA-CA-22's verified new-file hashes (chain continuity).
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-23/audit.py / audit_out.txt / exe_rows.json (exe), port_compare.py / port_compare.txt + port_compare2.py / port_compare2.txt (port), diff_setting_collection.rs.txt / diff_lib.rs.txt (normalized file diffs vs 404112e). Ledger traces in audit/chunks/ledger-S026.tsv: all 25 rows for 0x00cad020–0x00cad920 present, classified 関数がない未実装, traces consistent with the exe evidence (same objects, singleton, Register, atexit thunks).

## Own exe evidence (this lane)

- All 25 initializers (0x00cad020 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (one normalized signature shared by all 25 plus the frontier row) — calls in order: `call 0x00403080` (ensure); Register via `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx`; `push <thunk>; call 0x00c00d1f` (atexit). **Object VA = the push immediately before `call edx`; thunk VA = the push immediately before `call 0x00c00d1f`** — parsed per initializer, never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8cdc0 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison: every name present exactly once with matching bits, ALL True). Port totals: exactly 575 statics parsed; TWENTY_THIRD_BLOCK_SETTINGS holds exactly the 25 slice-23 statics in exe VA order (array order == exe order verified programmatically); the 25 new initializer fns appear in file order after the block-23 section marker, each doc-named with its row's exe name and each body = `initialize_setting(&<its static>)` (port_compare2.txt: 25/25 OK); the aggregate initializer array `[fn(); 575]` ends with exactly these 25 fns in order, and the registered-count assert is 575.

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5fdec → 0x00f5ff0c with NO interruption in this slice. The frontier continues at 0x00f5ff18 (next row, below).

## Diff scope vs 404112e — additive twenty-third block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat 404112e 139738d` = 2 files, 292 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Normalized local diffs: setting_collection.rs = 291 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 292/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding TWENTY_THIRD_BLOCK_SETTINGS), header doc 550→575 settings / 22→23 blocks (2 lines), initializer array `[fn(); 550]`→`[575]`, registered-count assert 550→575. Added hunks are only: the 25 statics, TWENTY_THIRD_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–22, re-judged below for these 25 rows. Header counts 550→575 / 22→23 blocks confirmed in the new file (Japanese header text: 「575 件の初期化関数 (25 件ずつ 23 ブロック)」).
- Observation (not a verdict element): unlike blocks 1–22, the 25 new initializer fns carry name-only doc comments (/// 初期化関数 (name)。) without the canon-address line used by earlier blocks. Under the owner ruling of 2026-12-05 09:35 this is a comment-form difference only; the computation trace (fn exists, in exe order, body = shared helper on its own static, aggregate array tail in order) is identical, so no row is affected.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for 24 rows and 'i' = 0x69 for iVATSStrangerMaxHP (verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **f32-vs-i32 per row, decoded by this lane**: 24 rows are f-prefixed f32 (first byte 0x66); ONE i32 row: **iVATSStrangerMaxHP** (first byte 0x69 = 'i', bits **0x00000032**, i32 = 50) — read from .data this lane and matched exactly in the port static `GameSetting::new(0x0000_0032, "iVATSStrangerMaxHP")`, with the port test reading it via `value_as_i32()` = 50. The implementation lane's "24 f32 + 1 i32" claim is VERIFIED. The four zero f32 rows fVATSCamTransRBStart / fVATSCamTransRBRampDown / fVATSCamTransRBDownStart / fVATSGrenadeSuccessExplodeTimer = **0x00000000** verified exactly. Canon spelling **fVatsShotgunSpreadRatio** (lowercase "ats") verified byte-exact from .rdata this lane and matched in the port (port contains "fVatsShotgunSpreadRatio" ×3, "fVATSShotgun…" ×0). f32 values decoded from bits for all 24 f32 rows (all match port bits exactly, programmatic): 0.4 / 0.15 / 3.0 / 0.5 / 2.0 / 0.0 / 0.0 / 0.0 / 1.0 / 300.0 / 2.0 / 192.0 / 0.1 / 1.0 / 0.1 / 0.0 / 75.0 / 15.0 / 0.5 / 0.5 / 2.0 / 0.4 / 0.2 / 0.1. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. Canon addresses in the new block appear only in the established aggregate/header count form, as in slices 1–22 (the new fns themselves carry no canon addresses — see observation above).
- **Exclusions**: next row 0x00cad980 read this lane (initializer pushes object 0x00f5ff18, thunk 0x00d8cf50 = `mov ecx,0x00f5ff18; jmp 0x00403170`, vt 0x00db3a94, bits 0x3d4ccccd = 0.05, name fWeaponConditionJam4, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.
- **Owner ruling 2026-12-05 09:35 applied**: verdicts rest on computation-trace identity (ensure → Register(vtable+4, own object) → atexit(own thunk); constants, order, side effects), not on syntactic form; the port's shared-helper shape is the settled equivalent from slices 1–22, unchanged by this diff. No element was left unproven or merely modelled beyond those disclosed settled seams.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in TWENTY_THIRD_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00cad020 | 0x00f5fdec | fVATSGrenadeDistAimZMult | 0x3ecccccd (0.4) | match | PASS |
| 0x00cad080 | 0x00f5fdf8 | fVATSImageSpaceTransitionTime | 0x3e19999a (0.15) | match | PASS |
| 0x00cad0e0 | 0x00f5fe04 | fVATSPlaybackDelay | 0x40400000 (3.0) | match | PASS |
| 0x00cad140 | 0x00f5fe10 | fVATSCamTransRBStrengthCap | 0x3f000000 (0.5) | match | PASS |
| 0x00cad1a0 | 0x00f5fe1c | fVATSCamTransRBRampup | 0x40000000 (2.0) | match | PASS |
| 0x00cad200 | 0x00f5fe28 | fVATSCamTransRBStart | 0x00000000 (0.0) | match | PASS |
| 0x00cad260 | 0x00f5fe34 | fVATSCamTransRBRampDown | 0x00000000 (0.0) | match | PASS |
| 0x00cad2c0 | 0x00f5fe40 | fVATSCamTransRBDownStart | 0x00000000 (0.0) | match | PASS |
| 0x00cad320 | 0x00f5fe4c | fVATSPlayerDamageMult | 0x3f800000 (1.0) | match | PASS |
| 0x00cad380 | 0x00f5fe58 | fVATSMeleeMaxDistance | 0x43960000 (300.0) | match | PASS |
| 0x00cad3e0 | 0x00f5fe64 | fVATSMeleeReachMult | 0x40000000 (2.0) | match | PASS |
| 0x00cad440 | 0x00f5fe70 | fVATSStrangerDistance | 0x43400000 (192.0) | match | PASS |
| 0x00cad4a0 | 0x00f5fe7c | fVATSStrangerOdds | 0x3dcccccd (0.1) | match | PASS |
| 0x00cad500 | 0x00f5fe88 | iVATSStrangerMaxHP | 0x00000032 (i32 50) | match | PASS |
| 0x00cad560 | 0x00f5fe94 | fVatsShotgunSpreadRatio | 0x3f800000 (1.0) | match | PASS |
| 0x00cad5c0 | 0x00f5fea0 | fVATSParalyzePalmChance | 0x3dcccccd (0.1) | match | PASS |
| 0x00cad620 | 0x00f5feac | fVATSGrenadeSuccessExplodeTimer | 0x00000000 (0.0) | match | PASS |
| 0x00cad680 | 0x00f5feb8 | fVATSGrenadeSuccessMaxDistance | 0x42960000 (75.0) | match | PASS |
| 0x00cad6e0 | 0x00f5fec4 | fVATSCriticalChanceBonus | 0x41700000 (15.0) | match | PASS |
| 0x00cad740 | 0x00f5fed0 | fVATSH2HWarpDistanceMult | 0x3f000000 (0.5) | match | PASS |
| 0x00cad7a0 | 0x00f5fedc | fVATSMeleeWarpDistanceMult | 0x3f000000 (0.5) | match | PASS |
| 0x00cad800 | 0x00f5fee8 | fVATSAutomaticMeleeDamageMult | 0x40000000 (2.0) | match | PASS |
| 0x00cad860 | 0x00f5fef4 | fWeaponConditionJam1 | 0x3ecccccd (0.4) | match | PASS |
| 0x00cad8c0 | 0x00f5ff00 | fWeaponConditionJam2 | 0x3e4ccccd (0.2) | match | PASS |
| 0x00cad920 | 0x00f5ff0c | fWeaponConditionJam3 | 0x3dcccccd (0.1) | match | PASS |

## Result

- **Commit audited: 139738da748f44c8f528fa4c55dc4cb30c8428f8 — Flip-ready: 25 / 25 PASS** — VAs 0x00cad020, 0x00cad080, 0x00cad0e0, 0x00cad140, 0x00cad1a0, 0x00cad200, 0x00cad260, 0x00cad2c0, 0x00cad320, 0x00cad380, 0x00cad3e0, 0x00cad440, 0x00cad4a0, 0x00cad500, 0x00cad560, 0x00cad5c0, 0x00cad620, 0x00cad680, 0x00cad6e0, 0x00cad740, 0x00cad7a0, 0x00cad800, 0x00cad860, 0x00cad8c0, 0x00cad920 (all PASS, under the same shared disclosed seams settled in slices 1–22 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5fdec→0x00f5ff0c, push- and thunk-verified per row); frontier continues at 0x00f5ff18.
- f32/i32 claim CONFIRMED: 24 f32 rows + ONE i32 row iVATSStrangerMaxHP (bits 0x00000032 = 50, first byte 0x69); the four 0.0 rows (bits 0x00000000) verified exactly; canon spelling fVatsShotgunSpreadRatio (lowercase "ats") verified byte-exact from .rdata and in the port.
- One non-verdict observation: block-23 initializer fns use name-only doc comments without the canon-address line of blocks 1–22 — comment form only, trace identical, no row affected.
- Next row 0x00cad980 (fWeaponConditionJam4, object 0x00f5ff18, bits 0x3d4ccccd = 0.05, thunk 0x00d8cf50) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~10:15 JST.
