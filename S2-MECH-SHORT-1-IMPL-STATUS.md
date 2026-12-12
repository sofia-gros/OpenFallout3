# S2-MECH-SHORT-1-IMPL — STATUS

Lane: SHORT-family rows #1–250 (of 727), VA-ascending, from step2-scratch-mech-census-2.
Base: 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (verified = openfo3-int6 HEAD on PC, 2026-12-06).
Worktree: A:\Project\openfo3-s2-w114, branch port/s2-w114 (to create, local clone from openfo3-int6).
Exe: p12-3-scratch/Fallout3.exe md5 cca1519163124089e768cfe336c416a5 ✓ (VM copy verified).
Scratch: ~/workspace/openfallout3/step2-scratch-mech-short-1-impl/ (slice250.json / slice250.tsv).

## Slice (ledger, line, VA)
Full 250-row list in scratch slice250.tsv (n, ledger, line, VA, skeleton, canon file).
VA range: 004023c0 (#1) … 0073b010 (#250). Reconstruction: clean set (excl=[]) with
skeleton instruction-count ≤3 from rows_clustered.json = 727 rows exactly (matches CENSUS §1);
sorted by VA ascending; first 250 taken. All 250 ledger line numbers resolved.

## Stage checklist
- [x] Slice extracted + recorded
- [x] Base HEAD verified on PC (= 6a0fa42…)
- [x] PC worktree created (local clone from openfo3-int6) + git identity set (sofia-gros <sofiagros4@gmail.com>), origin re-pointed, never pushed
- [x] Binary disassembly of all 250 rows (capstone on VM exe copy, md5 verified) — every parameter read from the binary; all 250 bodies element-reviewed against the disassembly (scratch disasm250.json / classified.json)
- [x] Placement: modelled-statics precedent — one modelled module per domain: crates/fo3_gamebryo_core/src/short_rows_1.rs (232 rows) and crates/fo3_physics/src/short_rows_1.rs (10 Havok-file rows). Object fields/globals accessed through an address-keyed byte memory model (ShortRowMemory), so offsets/addresses/widths are the exact binary values; tests set distinguishable non-default values at the exact addresses.
- [x] Implementation: 242 rows implemented, 8 rejected (call rows, below)
- [x] Scoped tests green on PC (CARGO_TARGET_DIR=target-w114 under the worktree, CARGO_BUILD_JOBS=2)
- [x] Commits recorded below

## Execution-risk note
One PC git-clone tool result was flagged by an execution-risk check (the project's own git output). Per the governing authorization (owner standing rule 2026-11-26 + order 2026-12-04), this was noted here and work CONTINUED; the worktree state was verified independently (HEAD/branch correct).

## Test counts (PC, scoped, before -> after)
- fo3_gamebryo_core: 843 passed / 0 failed -> 1075 passed / 0 failed (+232 = exactly the new per-row tests)
- fo3_physics: 43 passed / 0 failed (40 lib + 1 + 2 integration) -> 53 passed / 0 failed (+10 = exactly the new per-row tests)
- All 242 new tests present by name in the post-change log and ok. First post-change run had 2 compile errors in generated code (negative immediate literal; ambiguous hex literal) — fixed in the generator, code only, re-ran green.
- Brief baselines check: "core 843" matches fo3_gamebryo_core's verified 843. fo3_ui not touched.

## Commits (branch port/s2-w114, local only, never pushed)
- 02cb2ebfa3ed7ff832105e2d770bae6969c6f03b — fo3_gamebryo_core: short_rows_1.rs (232 rows) + lib.rs module line
- 089f6b84fd2950eea8179cc4e34839e2cd06d294 — fo3_physics: short_rows_1.rs (10 Havok rows) + lib.rs module line
Tree clean after commits except untracked target-w114/ (the private build dir).

## Rejects (8) — bodies contain a call to a callee that is not modelled; the call is a trace element, so forcing the row into a load/store/return template would not be element-exact
- #76 VA 004c3910: push 0; call 0x8b64c0; ret
- #95 VA 00518a70: push ecx; call 0x5187a0; ret
- #97 VA 0051e270: call 0x619750; mov [0xf50b78], al; ret (stores the callee's return byte)
- #99 VA 0x005224d0: call 0x619ed0; mov al, 1; ret
- #101 VA 0x0052e4e0: call 0x491eb0; mov al, 1; ret
- #102 VA 0x0052e620: call 0x6194f0; mov al, 1; ret
- #191 VA 006b0130: push 0; call 0x6aff40; ret
- #211 VA 006e4030: call dword ptr [0xd9b10c]; ret 4 (indirect call through an unmodelled pointer)

## Binary-vs-trace disagreements (binary governed, recorded per brief)
- Vtable-word store rows (#1 004023c0, #9 00423f40, #11 00424900, #22 0044e820, #25 00451790, #26 00456750, #162 00600960): ledger traces name a different data address for the stored word than the immediate in the binary (e.g. #1 trace names the word at 0x0109c28c; the binary stores the immediate 0x00db3930). The binary immediate was implemented and test-pinned in every case.

## Notes
- No ledger flips, no STEP2-STATUS.md edits (per brief).
- Placement caveat for RA: rows are grouped in the two modelled modules by domain (Havok files -> fo3_physics; all other canon files -> fo3_gamebryo_core modelled home), not scattered into per-owner files, because most owners in this slice have no port home yet; the modelled-statics precedent in the brief sanctions this. Function names are short_<VA> (address only; no decompiler identifiers anywhere — grep for FUN_/DAT_/Cls_/param_ over both new files = 0 hits).

## Full row list (250)
| # | ledger:line | VA | description (from binary) | disposition |
|---|---|---|---|---|
| 1 | ledger-G345.tsv:102 | 004023c0 | store constant 0xdb3930 to dword field at +0x00000000 | IMPL short_004023c0 |
| 2 | ledger-G068.tsv:19 | 00404d90 | zero return (byte) | IMPL short_00404d90 |
| 3 | ledger-G349.tsv:2 | 00405780 | constant return 0x00000010 | IMPL short_00405780 |
| 4 | ledger-G348.tsv:184 | 00407b60 | load float from global 0x00f46ddc | IMPL short_00407b60 |
| 5 | ledger-G072.tsv:2 | 0041eae0 | store argument to dword field at +0x00000010 | IMPL short_0041eae0 |
| 6 | ledger-S002.tsv:65 | 00422810 | flag bit 0 of byte field at +0x0000000c | IMPL short_00422810 |
| 7 | ledger-S002.tsv:70 | 00422880 | load word field at +0x0000000e, zero-extended | IMPL short_00422880 |
| 8 | ledger-S002.tsv:100 | 00423bd0 | constant return (word) 0x001c | IMPL short_00423bd0 |
| 9 | ledger-G345.tsv:313 | 00423f40 | store constant 0xdb7758 to dword field at +0x00000000 | IMPL short_00423f40 |
| 10 | ledger-S002.tsv:145 | 004248e0 | store byte constant 0x01 through pointer field at +0x00000028, offset +0x00000024 | IMPL short_004248e0 |
| 11 | ledger-G348.tsv:187 | 00424900 | store constant 0xdb7898 to dword field at +0x00000000 | IMPL short_00424900 |
| 12 | ledger-S002.tsv:221 | 004272d0 | store constant 0x0 to byte field at +0x00000010 | IMPL short_004272d0 |
| 13 | ledger-G345.tsv:354 | 004280b0 | store constant 0x0 to dword field at +0x00000000 | IMPL short_004280b0 |
| 14 | ledger-G279.tsv:2 | 0042b3b0 | return first argument unchanged | IMPL short_0042b3b0 |
| 15 | ledger-G062.tsv:3 | 00432f10 | constant return 0x0116d700 | IMPL short_00432f10 |
| 16 | ledger-G040.tsv:110 | 00433530 | load dword from global 0x0106cb70 | IMPL short_00433530 |
| 17 | ledger-S002.tsv:451 | 00433fe0 | store argument to byte field at +0x000000b5 | IMPL short_00433fe0 |
| 18 | ledger-S002.tsv:460 | 004343b0 | add 1 to dword field at +0x000000b8 | IMPL short_004343b0 |
| 19 | ledger-S002.tsv:461 | 004343c0 | add -1 to dword field at +0x000000b8 | IMPL short_004343c0 |
| 20 | ledger-S002.tsv:462 | 004343d0 | load dword field at +0x000000b8 | IMPL short_004343d0 |
| 21 | ledger-S002.tsv:576 | 0043c5f0 | load word field at +0x00000174, zero-extended | IMPL short_0043c5f0 |
| 22 | ledger-G349.tsv:242 | 0044e820 | store constant 0xdbb8fc to dword field at +0x00000000 | IMPL short_0044e820 |
| 23 | ledger-G349.tsv:4 | 0044f5b0 | constant return 0x00000006 | IMPL short_0044f5b0 |
| 24 | ledger-G349.tsv:312 | 0044f5c0 | load float field at +0x00000014 | IMPL short_0044f5c0 |
| 25 | ledger-G312.tsv:4 | 00451790 | store constant 0xdbca38 to dword field at +0x00000000 | IMPL short_00451790 |
| 26 | ledger-G352.tsv:239 | 00456750 | store constant 0xdbd3d8 to dword field at +0x00000000 | IMPL short_00456750 |
| 27 | ledger-G061.tsv:10 | 00456770 | constant return 0x00dbd3f4 | IMPL short_00456770 |
| 28 | ledger-G074.tsv:14 | 00456780 | store constant 0x0 to dword field at +0x00000004 | IMPL short_00456780 |
| 29 | ledger-G349.tsv:5 | 00456960 | store argument to byte field at +0x0000000c | IMPL short_00456960 |
| 30 | ledger-G060.tsv:2 | 0045b8d0 | constant return 0x00dbdf44 | IMPL short_0045b8d0 |
| 31 | ledger-G062.tsv:5 | 0045c930 | constant return 0x01070040 | IMPL short_0045c930 |
| 32 | ledger-G062.tsv:6 | 00465190 | constant return 0x0108f400 | IMPL short_00465190 |
| 33 | ledger-G060.tsv:3 | 00469130 | constant return 0x0116d988 | IMPL short_00469130 |
| 34 | ledger-G349.tsv:313 | 0046c1f0 | load float field at +0x00000018 | IMPL short_0046c1f0 |
| 35 | ledger-G061.tsv:12 | 0046c620 | constant return 0x0116d124 | IMPL short_0046c620 |
| 36 | ledger-G062.tsv:7 | 0046c720 | constant return 0x0116d11c | IMPL short_0046c720 |
| 37 | ledger-G011.tsv:244 | 004750a0 | load word field at +0x00000000 | IMPL short_004750a0 |
| 38 | ledger-G011.tsv:245 | 004750b0 | load word field at +0x00000002 | IMPL short_004750b0 |
| 39 | ledger-G061.tsv:13 | 00475600 | constant return 0x010f318c | IMPL short_00475600 |
| 40 | ledger-G061.tsv:14 | 00475630 | constant return 0x010f31b0 | IMPL short_00475630 |
| 41 | ledger-G062.tsv:8 | 00475770 | constant return 0x010f31bc | IMPL short_00475770 |
| 42 | ledger-G060.tsv:8 | 00475820 | constant return 0x010f31c8 | IMPL short_00475820 |
| 43 | ledger-G011.tsv:332 | 0047aee0 | store constant 0xdc0b1c to dword field at +0x00000000 | IMPL short_0047aee0 |
| 44 | ledger-G060.tsv:10 | 00491880 | constant return 0x0106fd00 | IMPL short_00491880 |
| 45 | ledger-G040.tsv:111 | 00494140 | load dword from global 0x0106ff08 | IMPL short_00494140 |
| 46 | ledger-G061.tsv:15 | 0049c560 | constant return 0x0107000c | IMPL short_0049c560 |
| 47 | ledger-G266.tsv:2 | 004a0640 | constant return 0x00000007 | IMPL short_004a0640 |
| 48 | ledger-S004.tsv:15 | 004a07f0 | compare dword field at +0x00000008 with 0, sete | IMPL short_004a07f0 |
| 49 | ledger-S004.tsv:80 | 004a3320 | clear dword field at +0x108 and return true | IMPL short_004a3320 |
| 50 | ledger-G348.tsv:193 | 004a4bc0 | address of field at +0x00000074 | IMPL short_004a4bc0 |
| 51 | ledger-G347.tsv:14 | 004a7c60 | load dword field at +0x00000084 | IMPL short_004a7c60 |
| 52 | ledger-S004.tsv:289 | 004add40 | test bit mask 0x80000000 of dword field at +0x00000084 | IMPL short_004add40 |
| 53 | ledger-S004.tsv:307 | 004ae3b0 | store argument to word field at +0x0000004c | IMPL short_004ae3b0 |
| 54 | ledger-S004.tsv:313 | 004ae420 | flag bit 0 of byte field at +0x00000064 | IMPL short_004ae420 |
| 55 | ledger-G040.tsv:112 | 004af1b0 | load dword from global 0x00f4e534 | IMPL short_004af1b0 |
| 56 | ledger-G345.tsv:355 | 004af640 | load dword from global 0x00f4e56c | IMPL short_004af640 |
| 57 | ledger-G105.tsv:3 | 004afa40 | load dword from global 0x00f4e584 | IMPL short_004afa40 |
| 58 | ledger-S004.tsv:437 | 004b4470 | store constant 0x0 to dword field at +0x00000178 | IMPL short_004b4470 |
| 59 | ledger-S004.tsv:444 | 004b4cf0 | store constants to dword fields at +0x00000178 and +0x00000054 | IMPL short_004b4cf0 |
| 60 | ledger-S004.tsv:449 | 004b4f80 | byte field at +0x00000078 shifted right by 7 | IMPL short_004b4f80 |
| 61 | ledger-G060.tsv:16 | 004ba4e0 | constant return 0x011761c0 | IMPL short_004ba4e0 |
| 62 | ledger-G060.tsv:18 | 004ba670 | constant return 0x0108f4a0 | IMPL short_004ba670 |
| 63 | ledger-G351.tsv:3 | 004bb080 | load float field at +0x00000084 | IMPL short_004bb080 |
| 64 | ledger-G351.tsv:4 | 004bb0a0 | load float field at +0x00000088 | IMPL short_004bb0a0 |
| 65 | ledger-G060.tsv:19 | 004bb5e0 | constant return 0x011761c8 | IMPL short_004bb5e0 |
| 66 | ledger-S004.tsv:579 | 004bc700 | load byte field at +0x0000011d, zero-extended | IMPL short_004bc700 |
| 67 | ledger-S004.tsv:580 | 004bc710 | load byte field at +0x00000101, zero-extended | IMPL short_004bc710 |
| 68 | ledger-S004.tsv:604 | 004bf4f0 | load dword from global table at 0x00f4eba0 indexed by signed byte field at +0x000000f4 | IMPL short_004bf4f0 |
| 69 | ledger-G068.tsv:68 | 004c0120 | load dword field at +0x0000001c | IMPL short_004c0120 |
| 70 | ledger-S005.tsv:4 | 004c0150 | load float field at +0x00000028 | IMPL short_004c0150 |
| 71 | ledger-S005.tsv:5 | 004c0160 | load float field at +0x0000003c | IMPL short_004c0160 |
| 72 | ledger-S005.tsv:6 | 004c0170 | load float field at +0x00000038 | IMPL short_004c0170 |
| 73 | ledger-G060.tsv:21 | 004c1f40 | constant return 0x0108ed88 | IMPL short_004c1f40 |
| 74 | ledger-G060.tsv:25 | 004c38b0 | constant return 0x01091f80 | IMPL short_004c38b0 |
| 75 | ledger-G060.tsv:27 | 004c38e0 | constant return 0x01091f88 | IMPL short_004c38e0 |
| 76 | ledger-S005.tsv:90 | 004c3910 | — | REJECT: call to unmodelled callee 0x8b64c0 (push 0; call; ret) — callee side effects not in skeleton, cannot pin |
| 77 | ledger-S005.tsv:191 | 004d2b10 | load byte field at +0x0000001c, zero-extended | IMPL short_004d2b10 |
| 78 | ledger-S005.tsv:192 | 004d2b20 | load byte field at +0x0000001f | IMPL short_004d2b20 |
| 79 | ledger-S005.tsv:252 | 004d3f10 | load byte field at +0x000000d0 | IMPL short_004d3f10 |
| 80 | ledger-S005.tsv:286 | 004d5110 | load dword field at +0x000000d4 | IMPL short_004d5110 |
| 81 | ledger-G062.tsv:15 | 004e5cd0 | constant return 0x010f31dc | IMPL short_004e5cd0 |
| 82 | ledger-G062.tsv:16 | 004e5d40 | constant return 0x010f3250 | IMPL short_004e5d40 |
| 83 | ledger-G061.tsv:17 | 004e6350 | constant return 0x01092a48 | IMPL short_004e6350 |
| 84 | ledger-G061.tsv:18 | 004e6480 | constant return 0x010f3298 | IMPL short_004e6480 |
| 85 | ledger-S006.tsv:431 | 004fe210 | flag bit 0 of byte field at +0x00000071 | IMPL short_004fe210 |
| 86 | ledger-G351.tsv:5 | 005010f0 | load dword field at +0x0000009c | IMPL short_005010f0 |
| 87 | ledger-S007.tsv:21 | 00501100 | flag bit 0 of byte field at +0x0000004c | IMPL short_00501100 |
| 88 | ledger-S007.tsv:28 | 00501180 | byte field at +0x0000004c shifted right by 7 | IMPL short_00501180 |
| 89 | ledger-S007.tsv:32 | 00501200 | load dword field at +0x00000070 | IMPL short_00501200 |
| 90 | ledger-S007.tsv:104 | 00506390 | byte field at +0x00000028 shifted right by 7 | IMPL short_00506390 |
| 91 | ledger-S007.tsv:106 | 005063b0 | flag bit 0 of byte field at +0x00000028 | IMPL short_005063b0 |
| 92 | ledger-G105.tsv:4 | 00507290 | load dword from global 0x01071960 | IMPL short_00507290 |
| 93 | ledger-G041.tsv:13 | 0050c9d0 | store constant 0x0 to dword global at 0x01071a50 | IMPL short_0050c9d0 |
| 94 | ledger-G074.tsv:3 | 00516780 | load byte from global 0x00f50b79 | IMPL short_00516780 |
| 95 | ledger-G041.tsv:14 | 00518a70 | — | REJECT: call to unmodelled callee 0x5187a0 (push ecx; call; ret) — callee side effects not in skeleton |
| 96 | ledger-G061.tsv:19 | 0051e130 | constant return 0x00dd5ce0 | IMPL short_0051e130 |
| 97 | ledger-S007.tsv:614 | 0051e270 | — | REJECT: call to unmodelled callee 0x619750 whose return byte is stored to a global — callee not modelled, cannot pin |
| 98 | ledger-S007.tsv:632 | 0051ea20 | set byte global at 0x0116fd48 to 1 and return 1 | IMPL short_0051ea20 |
| 99 | ledger-S008.tsv:63 | 0x005224d0 | — | REJECT: call to unmodelled callee 0x619ed0 before constant return — call is a trace element, callee not modelled |
| 100 | ledger-G346.tsv:22 | 0052a5e0 | constant return (byte) 0x01 | IMPL short_0052a5e0 |
| 101 | ledger-S008.tsv:478 | 0x0052e4e0 | — | REJECT: call to unmodelled callee 0x491eb0 before constant return — call is a trace element, callee not modelled |
| 102 | ledger-S008.tsv:483 | 0x0052e620 | — | REJECT: call to unmodelled callee 0x6194f0 before constant return — call is a trace element, callee not modelled |
| 103 | ledger-S008.tsv:529 | 0x0052fa30 | clear dword global at 0x01079048 and return 1 | IMPL short_0052fa30 |
| 104 | ledger-G062.tsv:17 | 0053dcd0 | constant return 0x00dd9510 | IMPL short_0053dcd0 |
| 105 | ledger-G062.tsv:18 | 0053dd10 | constant return 0x00dd9540 | IMPL short_0053dd10 |
| 106 | ledger-S009.tsv:40 | 005429f0 | address of field at +0x00000034 | IMPL short_005429f0 |
| 107 | ledger-S009.tsv:86 | 00544680 | flag bit 0 of byte field at +0x00000044 | IMPL short_00544680 |
| 108 | ledger-S009.tsv:262 | 0054b770 | load word field at +0x00000010 | IMPL short_0054b770 |
| 109 | ledger-S009.tsv:263 | 0054b780 | return low byte of first argument, zero-extended | IMPL short_0054b780 |
| 110 | ledger-S009.tsv:281 | 0054bd60 | load byte field at +0x00000028 | IMPL short_0054bd60 |
| 111 | ledger-S009.tsv:289 | 0054bef0 | load byte field at +0x00000010, zero-extended | IMPL short_0054bef0 |
| 112 | ledger-S009.tsv:314 | 0054dc30 | zero return (word) | IMPL short_0054dc30 |
| 113 | ledger-S009.tsv:323 | 0054de70 | flag bit 0 of byte field at +0x00000006 | IMPL short_0054de70 |
| 114 | ledger-S009.tsv:325 | 0054de90 | flag bit 0 of byte field at +0x00000037 | IMPL short_0054de90 |
| 115 | ledger-S009.tsv:368 | 00551030 | flag bit 0 of byte field at +0x00000030 | IMPL short_00551030 |
| 116 | ledger-S009.tsv:403 | 005524e0 | flag bit 0 of byte field at +0x00000048 | IMPL short_005524e0 |
| 117 | ledger-S009.tsv:413 | 00552a10 | byte field at +0x00000038 masked with 0x0000003f | IMPL short_00552a10 |
| 118 | ledger-S009.tsv:414 | 00552a20 | byte field at +0x00000038 shifted right by 7 | IMPL short_00552a20 |
| 119 | ledger-S009.tsv:415 | 00552a30 | flag bit 0 of byte field at +0x0000003e | IMPL short_00552a30 |
| 120 | ledger-S009.tsv:432 | 005539b0 | store argument to dword global at 0x010721bc | IMPL short_005539b0 |
| 121 | ledger-S009.tsv:433 | 005539d0 | store argument to dword global at 0x00f5c8b4 | IMPL short_005539d0 |
| 122 | ledger-G347.tsv:241 | 005539e0 | load byte from global 0x010721c0 | IMPL short_005539e0 |
| 123 | ledger-G040.tsv:353 | 005539f0 | store argument to byte global at 0x010721c0 | IMPL short_005539f0 |
| 124 | ledger-S009.tsv:522 | 0055a020 | store argument to dword field at +0x00000194 | IMPL short_0055a020 |
| 125 | ledger-S009.tsv:534 | 0055c780 | load byte field at +0x00000060, zero-extended | IMPL short_0055c780 |
| 126 | ledger-S009.tsv:582 | 0055f000 | flag bit 0 of byte field at +0x00000000 | IMPL short_0055f000 |
| 127 | ledger-S009.tsv:588 | 0055f3f0 | load dword array element at +0x00000094 indexed by argument | IMPL short_0055f3f0 |
| 128 | ledger-S010.tsv:38 | 00563f50 | test first argument byte against 0x46 | IMPL short_00563f50 |
| 129 | ledger-S010.tsv:79 | 00565da0 | store argument to word field at +0x00000020 | IMPL short_00565da0 |
| 130 | ledger-G061.tsv:21 | 00569370 | constant return 0x010f335c | IMPL short_00569370 |
| 131 | ledger-S010.tsv:364 | 00578180 | copy dword global at 0x0107a424 to field at +0x0000000c | IMPL short_00578180 |
| 132 | ledger-S010.tsv:419 | 0057f110 | store constant 0x0 to byte field at +0x00000024 | IMPL short_0057f110 |
| 133 | ledger-S011.tsv:25 | 0x00581a50 | return float argument unchanged | IMPL short_00581a50 |
| 134 | ledger-S011.tsv:41 | 0x00582630 | convert second integer argument to float | IMPL short_00582630 |
| 135 | ledger-G263.tsv:3 | 00589a00 | load float field at +0x00000008 | IMPL short_00589a00 |
| 136 | ledger-G068.tsv:255 | 005938f0 | constant return 0x01073b60 | IMPL short_005938f0 |
| 137 | ledger-G060.tsv:39 | 0059acc0 | store constant 0x0 to dword field at +0x00000000 | IMPL short_0059acc0 |
| 138 | ledger-G349.tsv:15 | 0059fa50 | constant return 0x00000050 | IMPL short_0059fa50 |
| 139 | ledger-G060.tsv:40 | 0059fb20 | constant return 0x010f3350 | IMPL short_0059fb20 |
| 140 | ledger-G349.tsv:16 | 0059ff00 | load dword field at +0x000000e4 | IMPL short_0059ff00 |
| 141 | ledger-S011.tsv:495 | 0x0059ff10 | load dword through pointer field at +0x000000a0, offset +0x00000000 | IMPL short_0059ff10 |
| 142 | ledger-S011.tsv:496 | 0x0059ff20 | load dword through pointer field at +0x000000a0, offset +0x00000004 | IMPL short_0059ff20 |
| 143 | ledger-S011.tsv:497 | 0x0059ff30 | load dword through pointer field at +0x000000a0, offset +0x00000008 | IMPL short_0059ff30 |
| 144 | ledger-S012.tsv:67 | 005a3b80 | byte field at +0x0000001c shifted right by 7 | IMPL short_005a3b80 |
| 145 | ledger-S012.tsv:134 | 005a7730 | load dword from global table at 0x00f66798 indexed by signed byte field at +0x00000020 | IMPL short_005a7730 |
| 146 | ledger-S012.tsv:220 | 005abc80 | store constant 0x0 to dword field at +0x00000004 | IMPL short_005abc80 |
| 147 | ledger-S012.tsv:238 | 005acce0 | load byte field at +0x00000000, sign-extended | IMPL short_005acce0 |
| 148 | ledger-S012.tsv:250 | 005ad260 | compare byte field at +0x00000000 with 3, setg | IMPL short_005ad260 |
| 149 | ledger-S012.tsv:266 | 005ad6b0 | load byte field at +0x00000000, zero-extended | IMPL short_005ad6b0 |
| 150 | ledger-G061.tsv:23 | 005af1c0 | constant return 0x010904f0 | IMPL short_005af1c0 |
| 151 | ledger-G060.tsv:41 | 005af380 | constant return 0x0107431c | IMPL short_005af380 |
| 152 | ledger-G060.tsv:42 | 005b0510 | constant return 0x01090518 | IMPL short_005b0510 |
| 153 | ledger-G060.tsv:43 | 005b05e0 | constant return 0x010743ac | IMPL short_005b05e0 |
| 154 | ledger-G061.tsv:27 | 005b60d0 | constant return 0x01074474 | IMPL short_005b60d0 |
| 155 | ledger-G347.tsv:15 | 005b84c0 | load dword field at +0x00000104 | IMPL short_005b84c0 |
| 156 | ledger-S012.tsv:391 | 005b84d0 | store argument to dword field at +0x00000104 | IMPL short_005b84d0 |
| 157 | ledger-S012.tsv:392 | 005b84e0 | square of dword field at +0x000000a8 | IMPL short_005b84e0 |
| 158 | ledger-S012.tsv:412 | 005b8e30 | load dword field at +0x000000fc | IMPL short_005b8e30 |
| 159 | ledger-G014.tsv:27 | 005e3000 | store constant 0x1 to byte field at +0x00000018 | IMPL short_005e3000 |
| 160 | ledger-G014.tsv:293 | 005fc720 | store argument to word field at +0x00000024 | IMPL short_005fc720 |
| 161 | ledger-G014.tsv:296 | 005fc770 | store constant 0xffff to word field at +0x00000024 | IMPL short_005fc770 |
| 162 | ledger-S013.tsv:7 | 00600960 | store constant 0xdc4dc0 to dword field at +0x00000004 | IMPL short_00600960 |
| 163 | ledger-S013.tsv:135 | 00607030 | store constant 0x0 to dword field at +0x00000008 | IMPL short_00607030 |
| 164 | ledger-S013.tsv:375 | 006154f0 | store constant 0x1 to byte global at 0x01090530 | IMPL short_006154f0 |
| 165 | ledger-S013.tsv:376 | 00615500 | store constant 0x0 to byte global at 0x01090530 | IMPL short_00615500 |
| 166 | ledger-G277.tsv:6 | 006191e0 | constant return 0x0000000a | IMPL short_006191e0 |
| 167 | ledger-G040.tsv:315 | 00619a80 | load byte from global 0x011797c5 | IMPL short_00619a80 |
| 168 | ledger-G040.tsv:316 | 0061a040 | load byte from global 0x011797ca | IMPL short_0061a040 |
| 169 | ledger-S013.tsv:521 | 0061a5b0 | load dword through global pointer at 0x01075b24, offset +0x0000009c | IMPL short_0061a5b0 |
| 170 | ledger-S013.tsv:522 | 0061a5c0 | load dword through global pointer at 0x01075b24, offset +0x000000a0 | IMPL short_0061a5c0 |
| 171 | ledger-S013.tsv:523 | 0061a5d0 | load dword through global pointer at 0x01075b24, offset +0x000000a4 | IMPL short_0061a5d0 |
| 172 | ledger-S013.tsv:524 | 0061a5e0 | load dword through global pointer at 0x01075b24, offset +0x00000080 | IMPL short_0061a5e0 |
| 173 | ledger-S013.tsv:525 | 0061a5f0 | load byte through global pointer at 0x01075b24, offset +0x000000ec | IMPL short_0061a5f0 |
| 174 | ledger-S013.tsv:530 | 0061a680 | load float through global pointer at 0x01075b24, offset +0x000004d0 | IMPL short_0061a680 |
| 175 | ledger-S013.tsv:536 | 0061a810 | load dword through global pointer at 0x01075b24, offset +0x000000cc | IMPL short_0061a810 |
| 176 | ledger-S013.tsv:538 | 0061a840 | load dword through global pointer at 0x01075b24, offset +0x000000d0 | IMPL short_0061a840 |
| 177 | ledger-S013.tsv:540 | 0061a870 | load dword through global pointer at 0x01075b24, offset +0x00000028 | IMPL short_0061a870 |
| 178 | ledger-G040.tsv:317 | 0061a9d0 | load byte from global 0x0106f623 | IMPL short_0061a9d0 |
| 179 | ledger-G040.tsv:318 | 0061ab40 | load byte from global 0x0107744c | IMPL short_0061ab40 |
| 180 | ledger-S013.tsv:627 | 0061e240 | load dword array element at +0x00000114 indexed by argument | IMPL short_0061e240 |
| 181 | ledger-S013.tsv:640 | 0061e7a0 | load byte field at +0x00000021 | IMPL short_0061e7a0 |
| 182 | ledger-H001.tsv:15 | 0068b850 | constant return (byte) 0x01 | IMPL short_0068b850 |
| 183 | ledger-G017.tsv:220 | 006995c0 | load byte field at +0x000000b9 | IMPL short_006995c0 |
| 184 | ledger-G017.tsv:284 | 0069e400 | store constant 0x0 to byte field at +0x00000118 | IMPL short_0069e400 |
| 185 | ledger-G017.tsv:287 | 0069e4d0 | store constant 0x0 to dword field at +0x00000004 | IMPL short_0069e4d0 |
| 186 | ledger-G068.tsv:20 | 006a0250 | zero return (dword) | IMPL short_006a0250 |
| 187 | ledger-S015.tsv:129 | 006a05b0 | store argument to dword field at +0x00000048 | IMPL short_006a05b0 |
| 188 | ledger-G069.tsv:31 | 006a05c0 | load dword field at +0x00000048 | IMPL short_006a05c0 |
| 189 | ledger-G062.tsv:29 | 006a30b0 | constant return 0x010f33d4 | IMPL short_006a30b0 |
| 190 | ledger-S015.tsv:230 | 006a7210 | store constant 0x0 to byte global at 0x010781b0 | IMPL short_006a7210 |
| 191 | ledger-S015.tsv:227 | 006b0130 | — | REJECT: call to unmodelled callee 0x6aff40 (push 0; call; ret) — callee side effects not in skeleton |
| 192 | ledger-G062.tsv:30 | 006b19c0 | constant return 0x010786b4 | IMPL short_006b19c0 |
| 193 | ledger-G060.tsv:51 | 006b5ad0 | constant return 0x010787c4 | IMPL short_006b5ad0 |
| 194 | ledger-G061.tsv:34 | 006b75f0 | zero return (byte) | IMPL short_006b75f0 |
| 195 | ledger-G349.tsv:314 | 006b8970 | load dword field at +0x00000014 | IMPL short_006b8970 |
| 196 | ledger-G242.tsv:2 | 006b8c10 | address of field at +0x00000014 | IMPL short_006b8c10 |
| 197 | ledger-S015.tsv:130 | 006bc580 | store argument to dword field at +0x0000004c | IMPL short_006bc580 |
| 198 | ledger-G068.tsv:402 | 006be840 | zero return (dword) | IMPL short_006be840 |
| 199 | ledger-S016.tsv:14 | 006c0eb0 | constant return (byte) 0x03 | IMPL short_006c0eb0 |
| 200 | ledger-S016.tsv:111 | 006c8430 | load dword through pointer field at +0x00000004, offset +0x00000000 | IMPL short_006c8430 |
| 201 | ledger-S016.tsv:193 | 006cd5f0 | load dword from global table at 0x00f6cd90 indexed by argument | IMPL short_006cd5f0 |
| 202 | ledger-S016.tsv:230 | 006ce2b0 | load byte field at +0x00000248 | IMPL short_006ce2b0 |
| 203 | ledger-G349.tsv:17 | 006d4170 | constant return 0x00000030 | IMPL short_006d4170 |
| 204 | ledger-S016.tsv:321 | 006d4290 | compare dword field at +0x00000010 with 0, setne | IMPL short_006d4290 |
| 205 | ledger-S016.tsv:330 | 006d45c0 | store constant 0x1 to byte field at +0x0000000e | IMPL short_006d45c0 |
| 206 | ledger-S016.tsv:331 | 006d45d0 | store constant 0x1 to byte field at +0x0000000f | IMPL short_006d45d0 |
| 207 | ledger-S016.tsv:382 | 006d82a0 | add argument into dword field at +0x00000014 | IMPL short_006d82a0 |
| 208 | ledger-S017.tsv:70 | 006e2640 | load dword through global pointer at 0x0106f8d8, offset +0x00000288 | IMPL short_006e2640 |
| 209 | ledger-S017.tsv:79 | 006e28a0 | load float through pointer field at +0x00000014, offset +0x00000024 | IMPL short_006e28a0 |
| 210 | ledger-G040.tsv:364 | 006e2d90 | store argument to byte global at 0x00f6dad0 | IMPL short_006e2d90 |
| 211 | ledger-S017.tsv:107 | 006e4030 | — | REJECT: indirect call through unmodelled pointer at 0xd9b10c — callee not modelled |
| 212 | ledger-G067.tsv:141 | 006e4040 | constant return 0x01177cf0 | IMPL short_006e4040 |
| 213 | ledger-G041.tsv:38 | 006f0300 | load float from global 0x00f6e038 | IMPL short_006f0300 |
| 214 | ledger-S017.tsv:349 | 006f4c20 | compare dword field at +0x00000164 with 0, setne | IMPL short_006f4c20 |
| 215 | ledger-S017.tsv:364 | 006f50b0 | return second (float) argument unchanged | IMPL short_006f50b0 |
| 216 | ledger-S017.tsv:382 | 006f57f0 | load word through pointer field at +0x0000001c, offset +0x0000003a | IMPL short_006f57f0 |
| 217 | ledger-S017.tsv:495 | 006f7f40 | store argument to byte field at +0x0000011a | IMPL short_006f7f40 |
| 218 | ledger-S017.tsv:525 | 006f8d00 | store byte constant 0x00 through pointer field at +0x00000184, offset +0x00000072 | IMPL short_006f8d00 |
| 219 | ledger-S017.tsv:527 | 006f8d60 | load byte through pointer field at +0x00000184, offset +0x00000070 | IMPL short_006f8d60 |
| 220 | ledger-S017.tsv:530 | 006f8d90 | load byte through pointer field at +0x00000184, offset +0x00000074 | IMPL short_006f8d90 |
| 221 | ledger-S017.tsv:533 | 006f8dc0 | load byte through pointer field at +0x00000184, offset +0x00000072 | IMPL short_006f8dc0 |
| 222 | ledger-S017.tsv:537 | 006f8e20 | pointer field at +0x00000184 plus 0x00000010 | IMPL short_006f8e20 |
| 223 | ledger-G018.tsv:29 | 00702da0 | load dword through pointer field at +0x00000184, offset +0x0000001c | IMPL short_00702da0 |
| 224 | ledger-S018.tsv:14 | 00721970 | copy float global at 0x00db38b8 to field at +0x00000190 | IMPL short_00721970 |
| 225 | ledger-S018.tsv:21 | 00721a40 | zero return (byte) | IMPL short_00721a40 |
| 226 | ledger-G068.tsv:21 | 00727080 | zero return (byte) | IMPL short_00727080 |
| 227 | ledger-G071.tsv:30 | 007270e0 | zero return (byte) | IMPL short_007270e0 |
| 228 | ledger-G074.tsv:4 | 007270f0 | load dword field at +0x00000004 | IMPL short_007270f0 |
| 229 | ledger-S018.tsv:150 | 00727110 | add argument into dword field at +0x00000010 | IMPL short_00727110 |
| 230 | ledger-G068.tsv:56 | 00727170 | constant return (byte) 0x01 | IMPL short_00727170 |
| 231 | ledger-S018.tsv:154 | 00727190 | zero return (byte) | IMPL short_00727190 |
| 232 | ledger-S018.tsv:156 | 007271b0 | all-ones return | IMPL short_007271b0 |
| 233 | ledger-G347.tsv:244 | 007271f0 | float constant 1.0 return | IMPL short_007271f0 |
| 234 | ledger-G344.tsv:355 | 00727200 | float constant 0.0 return | IMPL short_00727200 |
| 235 | ledger-G041.tsv:42 | 007279a0 | load float from global 0x00db8d0c | IMPL short_007279a0 |
| 236 | ledger-S018.tsv:177 | 00727ad0 | store float argument to field at +0x34 | IMPL short_00727ad0 |
| 237 | ledger-G041.tsv:43 | 00727d90 | load float from global 0x0107b34c | IMPL short_00727d90 |
| 238 | ledger-G041.tsv:44 | 00727da0 | load float from global 0x0107b350 | IMPL short_00727da0 |
| 239 | ledger-S018.tsv:187 | 007281e0 | load dword through pointer field at +0x0000001c, offset +0x00000110 | IMPL short_007281e0 |
| 240 | ledger-S018.tsv:193 | 00728240 | copy float global at 0x00db38b8 to field at +0x000001a4 | IMPL short_00728240 |
| 241 | ledger-G041.tsv:45 | 007289b0 | load float from global 0x00f5eaa0 | IMPL short_007289b0 |
| 242 | ledger-S018.tsv:248 | 0072a3c0 | load byte through pointer field at +0 into low byte of the pointer value, offset +0x00000000 | IMPL short_0072a3c0 |
| 243 | ledger-S018.tsv:347 | 007307a0 | compare byte field at +0x00000404 with 0, sete | IMPL short_007307a0 |
| 244 | ledger-S018.tsv:351 | 00730960 | load dword array element at +0x000003e8 indexed by argument | IMPL short_00730960 |
| 245 | ledger-S018.tsv:363 | 00730ee0 | or argument into dword field at +0x00000414 | IMPL short_00730ee0 |
| 246 | ledger-S018.tsv:390 | 007348c0 | compare dword field at +0x00000424 with 0, setne | IMPL short_007348c0 |
| 247 | ledger-S018.tsv:443 | 0073aee0 | byte field at +0x00000030 masked with 0x00000001 | IMPL short_0073aee0 |
| 248 | ledger-S018.tsv:447 | 0073af40 | byte field at +0x00000030 shifted right by 7 | IMPL short_0073af40 |
| 249 | ledger-G261.tsv:2 | 0073afa0 | load float field at +0x000000a8 | IMPL short_0073afa0 |
| 250 | ledger-G294.tsv:6 | 0073b010 | load dword field at +0x000001bc | IMPL short_0073b010 |
