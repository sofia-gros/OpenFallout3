# S2-RA-GEN-NOOP-STDCALL — independent element re-audit (read-only)

Lane: RA re-audit of empty-stdcall-noop family, 38 rows.
Scope commit: 7a4f1fbc3ac9bd3c09a2e0e78b51807b24123b46 on port/s2-w53 (worktree A:\Project\openfo3-s2-w53, base 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5).
Impl record: ~/workspace/openfallout3/S2-GEN-NOOP-STDCALL-STATUS.md
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-noop-stdcall/
Read-only: no code edits, no ledger edits, no commits.

## Enumeration of 38 rows (from impl record, BEFORE auditing)

### fo3_gamebryo_core GAMEBRYO registry (2)
| # | VA | ledger | line | claimed ret |
|---|---|---|---|---|
| 1 | 0x00634f80 | G072 | L8 | 8 |
| 2 | 0x009905c0 | G069 | L439 | 16 |

### fo3_gamebryo_core STAGING registry (11)
| # | VA | ledger | line | claimed ret |
|---|---|---|---|---|
| 3 | 0x007270c0 | S018 | L148 | 28 |
| 4 | 0x007270d0 | S018 | L149 | 44 |
| 5 | 0x00727160 | G345 | L358 | 24 |
| 6 | 0x00727180 | G349 | L180 | 20 |
| 7 | 0x0078c030 | G345 | L224 | 4 |
| 8 | 0x0084c220 | G345 | L232 | 32 |
| 9 | 0x0096aaf0 | G349 | L162 | 16 |
| 10 | 0x0096ab00 | G349 | L163 | 16 |
| 11 | 0x0098c1d0 | G349 | L219 | 4 |
| 12 | 0x0099d1a0 | G349 | L229 | 4 |
| 13 | 0x009e6e00 | G349 | L304 | 4 |

### fo3_physics HAVOK registry (25)
| # | VA | ledger | line | claimed ret |
|---|---|---|---|---|
| 14 | 0x0090e940 | G244 | L2 | 12 |
| 15 | 0x00979f70 | G279 | L7 | 4 |
| 16 | 0x00981780 | G279 | L11 | 4 |
| 17 | 0x00981790 | G290 | L14 | 12 |
| 18 | 0x0099d1d0 | G290 | L15 | 4 |
| 19 | 0x0099d1e0 | G290 | L16 | 4 |
| 20 | 0x0099d1f0 | G290 | L17 | 8 |
| 21 | 0x0099d200 | G290 | L18 | 4 |
| 22 | 0x0099d210 | G290 | L19 | 8 |
| 23 | 0x0099d220 | G243 | L2 | 12 |
| 24 | 0x0099d230 | G290 | L20 | 8 |
| 25 | 0x0099d240 | G290 | L21 | 8 |
| 26 | 0x0099e100 | G290 | L9 | 8 |
| 27 | 0x0099e110 | G290 | L22 | 4 |
| 28 | 0x0099e120 | G290 | L23 | 4 |
| 29 | 0x009a1a80 | G259 | L2 | 24 |
| 30 | 0x009a3090 | G290 | L24 | 4 |
| 31 | 0x009a5e30 | G290 | L11 | 4 |
| 32 | 0x009cd150 | G185 | L3 | 16 |
| 33 | 0x009cd1a0 | G185 | L6 | 16 |
| 34 | 0x009cd1c0 | G185 | L7 | 20 |
| 35 | 0x009e3390 | G290 | L12 | 4 |
| 36 | 0x00a34870 | G174 | L2 | 16 |
| 37 | 0x00a762a0 | G273 | L7 | 4 |
| 38 | 0x00a8ad10 | G077 | L2 | 4 |

Claimed grouping (to re-derive independently, NOT trusted): ret4 x16, ret8 x6, ret12 x3, ret16 x6, ret20 x2, ret24 x2, ret28 x1, ret32 x1, ret44 x1 = 38.

## Stages
- [x] Status file written first with full enumeration
- [x] Exe MD5 verified: cca1519163124089e768cfe336c416a5 (matches brief)
- [x] Independent capstone re-verification of all 38 bodies — DONE, see below
- [x] Independent identity-observability re-run — DONE, see below
- [x] Port shape verification at 7a4f1fbc (PC worktree, read-only git) — DONE
- [x] Naming grep — DONE, clean
- [x] Per-row verdicts — DONE: 38 PASS / 0 FAIL

## Independent body verification (own script ra_audit.py, own PE parse + capstone)
- Exe: size 15,038,976, image base 0x00400000, MD5 cca1519163124089e768cfe336c416a5 = brief.
- **38/38 bodies are exactly one 3-byte `ret IMM` (C2 imm16 00) with IMM = the registry-claimed value. Zero exceptions, zero failures.** This includes both non-SIG-only rows (0x00a8ad10 G077, 0x009e3390 G290): both C2 04 00 confirmed from the binary directly.
- **Re-derived arity grouping (from binary bytes alone): ret 4 ×16, ret 8 ×6, ret 12 ×3, ret 16 ×6, ret 20 ×2, ret 24 ×2, ret 28 ×1, ret 32 ×1, ret 44 ×1 = 38.** Identical to the impl record's grouping.
- Evidence: step2-scratch-ra-gen-noop-stdcall/ra_audit.py + ra_results.json (bodies section, per-VA bytes/disasm).

## Independent identity-observability re-run (own whole-image scan)
Method: for each VA, byte-scan the entire image for the VA as a little-endian dword, classify every hit by PE section; separately count rel32 (E8/E9) references in .text; cmp/test-operand check — a cmp/test immediate equal to a VA would itself appear as a dword occurrence inside .text, so the .text dword census decides it (window-disassembly check also run, vacuous given zero hits).
- **All 38 VAs: ZERO dword occurrences inside .text. Zero cmp/test comparison operands anywhere. NO row is identity-observable.**
- All dword hits are stored pointer values in .rdata (vtable/callback/table slots, call-through only); rel32 refs are ordinary direct calls. Spot cross-checks against impl record agree exactly: 0x0078c030 = 171 direct calls + 4,660 stored slots; 0x00634f80 = 36 direct calls + 790 stored slots.
- Three VAs have no dword occurrence anywhere at all (0x009a1a80, 0x009a5e30, 0x009e3390) — reachable only via direct call.
- Minor record discrepancy (no effect on conclusion): impl record said stored hits were in ".data/.rdata"; my section-classified scan found every hit in .rdata and none in .data.
- **Conclusion: the shared-per-arity-function shape is legitimate for all 38 rows (f005_0 / ledger-G036 precedent). No row needs a distinct function.**

## Port shape at 7a4f1fbc (read-only git on PC worktree)
- Commit 7a4f1fbc3ac9bd3c09a2e0e78b51807b24123b46, tree 3901e2220935017a2a67776333693a64e5fba101, parent 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (= stated base), worktree clean, 4 files +379 (matches record).
- Blobs: fo3_gamebryo_core/src/stdcall_noops.rs = aafc0da2af37b9e1f7c809f61a6dad6f244270b9 (230 lines); fo3_physics/src/stdcall_noops.rs = 26a6ba3723283538850d9ef8ba99e214d6d218fa (147 lines); lib.rs blobs 846e12de23e3e940a3d1bf569cd751ed015867a9 / 0b1e102a95ed8046aa5cb8e0439550c9ebcd9fa8, each gaining exactly `pub mod stdcall_noops;`.
- fo3_gamebryo_core stdcall_noops.rs: #[inline(never)] empty fns stdcall_noop_{1,2,4,5,6,7,8,11} (i32 params). GAMEBRYO registry = arity2 ×1 + arity4 ×1 = 2 ✓. STAGING registry = arity1 ×4, arity4 ×2, arity5 ×1, arity6 ×1, arity7 ×1, arity8 ×1, arity11 ×1 = 11 ✓. Per-arity counts match my binary-derived census for those exact rows.
- fo3_physics stdcall_noops.rs: #[inline(never)] empty fns stdcall_noop_{1..=6}. HAVOK registry = arity1 ×12, arity2 ×5, arity3 ×3, arity4 ×3, arity5 ×1, arity6 ×1 = 25 ✓, matching my binary-derived census.
- Placement as recorded: Gamebryo 2 + staging 11 → fo3_gamebryo_core; Havok 25 → fo3_physics. ✓
- Naming grep over the full commit diff: zero hits for FUN_, DAT_, Cls_, GlobalObjectO2, and zero canon-address literals (0x00…). Descriptive names only. ✓
- Tests: taken from impl record (gamebryo_core 282/0, physics 25/0, deltas +4/+4 over baselines 278/21). NOT independently re-run by this RA lane — stated explicitly; the in-code test assertions (registry lengths, per-arity census, slot identity, call-through no-effect) were read and match the independently measured census.

## Per-row verdicts — 38 PASS / 0 FAIL
Every row: body = exactly `ret IMM` with claimed IMM (binary-verified), identity-unobservable (binary-verified), registry slot present with correct arity in the correct crate (code-verified).
- GAMEBRYO (fo3_gamebryo_core): 0x00634f80 G072 ret8 PASS; 0x009905c0 G069 ret16 PASS.
- STAGING (fo3_gamebryo_core): 0x007270c0 S018 ret28 PASS; 0x007270d0 S018 ret44 PASS; 0x00727160 G345 ret24 PASS; 0x00727180 G349 ret20 PASS; 0x0078c030 G345 ret4 PASS; 0x0084c220 G345 ret32 PASS; 0x0096aaf0 G349 ret16 PASS; 0x0096ab00 G349 ret16 PASS; 0x0098c1d0 G349 ret4 PASS; 0x0099d1a0 G349 ret4 PASS; 0x009e6e00 G349 ret4 PASS.
- HAVOK (fo3_physics): 0x0090e940 G244 ret12 PASS; 0x00979f70 G279 ret4 PASS; 0x00981780 G279 ret4 PASS; 0x00981790 G290 ret12 PASS; 0x0099d1d0 G290 ret4 PASS; 0x0099d1e0 G290 ret4 PASS; 0x0099d1f0 G290 ret8 PASS; 0x0099d200 G290 ret4 PASS; 0x0099d210 G290 ret8 PASS; 0x0099d220 G243 ret12 PASS; 0x0099d230 G290 ret8 PASS; 0x0099d240 G290 ret8 PASS; 0x0099e100 G290 ret8 PASS; 0x0099e110 G290 ret4 PASS; 0x0099e120 G290 ret4 PASS; 0x009a1a80 G259 ret24 PASS; 0x009a3090 G290 ret4 PASS; 0x009a5e30 G290 ret4 PASS; 0x009cd150 G185 ret16 PASS; 0x009cd1a0 G185 ret16 PASS; 0x009cd1c0 G185 ret20 PASS; 0x009e3390 G290 ret4 PASS; 0x00a34870 G174 ret16 PASS; 0x00a762a0 G273 ret4 PASS; 0x00a8ad10 G077 ret4 PASS.

## Unproven elements
- None for the audited claims (bodies, grouping, identity-observability, port shape, naming). Only non-re-verified item: the cargo test counts (282/0, 25/0) are from the impl record, not re-run by this lane (outside this RA's assigned steps; in-code assertions were read and agree with the independent census).

RA DONE — 38 PASS / 0 FAIL.
