# S2-RA-N5A — STATUS (independent re-audit, slice N5-A ListBox 15 dtors)

Target: commit a20779c on port/s2-w105, parent e52c7ab. Impl: S2-F4-N5A-IMPL-STATUS.md.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-n5a/ (disasm/ = my own objdump dumps, results.json, code/ = fetched copies)

## Checklist
- [x] 1. Provenance/shape: diff = only lib.rs (+1) + listbox_dtors.rs (+530) = +531; blob hashes match (listbox ff08007 direct; lib.rs 95b13c6 after LF-normalisation of CRLF worktree copy); decompiler-id grep (FUN_/DAT_/param_/Cls_) = 0 hits in both files; parent e52c7ab confirmed; tracked tree clean.
- [x] 2. Independent disassembly all 15 bodies (exe MD5 cca1519163124089e768cfe336c416a5 verified). Uniformity CONFIRMED: every body spans 113 B (ret at +0x70), normalised instruction-sequence MD5 identical across all 15 (d7da6c7fbf5c815e64cc76246168c817). Minor numeric correction: real instruction count is 30, not 32 — the "32" in SPEC/impl counts the 2 byte-wrap continuation lines of the 7-byte SEH-state movs as instructions. No structural deviation in any body.
- [x] 3. Shared trace verified per body; all 15 wrappers' constants match their own bodies (programmatic cross-check, 15/15); destroy_list_box unconditional, no gates, owner+0x04 arithmetic correct at the single shared site.
- [x] 4. SPEC correction arbitration: impl CONFIRMED, SPEC §1 "own vtable 0x0" REFUTED (see below).
- [x] 5. Test-pin gate: PASS with one minor noted gap (per-row element-hook address constants are not wired into wrappers and not asserted by tests; all observable effects are pinned). Re-ran tests myself on PC: filtered 45 passed / 579 filtered out; full crate 624 passed / 0 failed.
- [x] 6. Ledger field 5 == 関数がない未実装 for all 15 rows (anchored by VA at the SPEC physical lines, audit/chunks copies).

## Per-row verdict: PASS ×15
A-1 00630df0 table 0xe04718 hook 0x630240 · A-2 00630e90 0xe04768/0x630380 · A-3 00630f30 0xe04790/0x6304c0 · A-4 00630fd0 0xe047b8/0x630600 · A-5 00631070 0xe047e0/0x630740 · A-6 00633cb0 0xe0498c/0x6339b0 · A-7 00638070 0xe04ce4/0x637c40 · A-8 0063dfc0 0xe04fd8/0x63de00 · A-9 00656760 0xe06098/0x656280 · A-10 00662d40 0xe06988/0x661050 · A-11 00663170 0xe069b0/0x661720 · A-12 006635a0 0xe069d8/0x661d80 · A-13 00664750 0xe06960/0x662c00 · A-14 0067e7d0 0xe0809c/0x67da00 · A-15 0067f130 0xe08074/0x67e690. Every row: calls exactly [own hook, 0x421610, 0x6c8220], ecx=0x1075bd4 at the registry call, no jumps, no object zero stores, no decrefs.

## SPEC-correction arbitration
CONFIRMED (impl right, SPEC §1 wrong). In every body the only store to [this+0] is `mov DWORD PTR [esi],0x<per-row word>` before the hook call. The "0x0" SPEC captured is `mov DWORD PTR [esp+0x1c],0x0` — the SEH state slot on the stack (paired with the later [esp+0x1c]=0xffffffff store before the list-head call; these are exactly SPEC §4's vt stores [['1c','0'],['1c','ffffffff']], i.e. offset 0x1c of the stack frame, not of the object).

## Verdict
PASS — slice N5-A implementation is a faithful port of all 15 bodies; uniformity claim holds (with the 30-vs-32 instruction-count correction); test-pin gate passes with the one minor gap noted in item 5.
