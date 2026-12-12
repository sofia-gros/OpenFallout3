# S2-MECH-TJ-FIX STATUS
Started: 2026-12-06 07:46 JST | Completed: 2026-12-06
Task: fix 4 misclassified stack-argument-load rows in THUNK-JMP + de-self-reference census tests
Base: e1aef79d74ff01d435b80bf250a9b8db90b3f4dd on port/s2-w119, PC worktree A:\Project\openfo3-s2-w119 (HEAD/branch verified before work; only pre-existing untracked target-w119/ present)

## RESULT: DONE — commit 72e8414c287467b0133d8ddc8a0abb5ee1416de9
- One commit on top of e1aef79, NOT pushed. 1 file changed: crates/fo3_ui/src/thunk_forwarding.rs (+501/-84). lib.rs untouched (module line stays). No ledger rows flipped. STEP2-STATUS.md untouched.

## Fix 1 — fourth shape (stack-argument load)
- Binary verification (own, before remodelling): objdump at each VA on the canon exe (md5 cca1519163124089e768cfe336c416a5 ✓) shows all 4 bodies are `mov ecx, dword ptr [esp+4]; jmp target`:
  0x0096ce70 -> 0x0096cac0 | 0x009b4a70 -> 0x009b4a40 | 0x009d62f0 -> 0x009e45a0 | 0x009f7b80 -> 0x0090c1b0 (bytes 8b4c2404 e9...).
- Seam extended: new ThunkShape::StackArg variant; transformed_receiver / forward_one / forward_chain / per-row fns / THUNK_FORWARDER_FUNCTIONS now take an explicit `stack_arg: u32` input (the word at entry [esp+4]). For StackArg rows receiver_out = stack_arg, independent of receiver and member object. Exactly the 4 named rows remodelled Member -> StackArg (immediate 4 and targets unchanged). All other 249 table entries verified byte-identical to e1aef79 (mechanical parse diff: only the 4 shape fields differ).
- Per-row tests (4 new): stackarg_row_0096ce70 / _009b4a70 / _009d62f0 / _009f7b80 _loads_stack_argument_not_member — member slot 4 carries sentinel 0xbadc0de4, stack slot carries STACK_ARG 0x57ac4604; receiver_out must equal the stack sentinel (and != member sentinel), via forward_one, via the per-row function, and with member=None.

## Fix 2 — census tests de-self-referenced
- Own extraction: step2-scratch-mech-tj-fix/extract_mine.py (manual byte-level x86 decode, no disassembler lib; population VAs + slice labels only from thunkjmp_rows.tsv, shape/imm/target decoded solely from exe bytes) -> my_rows.json + expected_table.rs.txt. Result: 152 Plain / 58 Adjustor / 39 Member / 4 StackArg, slices 79/73/58/43, 243 distinct targets; normalized comparison vs the RA-TJ auditor's extraction: 0 disagreements.
- Test module now carries a hardcoded EXPECTED table (253 rows: address, shape, immediate, target, slice) generated from that extraction. New test table_matches_independent_expected compares THUNK_FORWARDERS entry-by-entry against EXPECTED; census_slice is driven by EXPECTED (expected receiver_out computed from the EXPECTED row, not the table row). The old self-referential helper expected_out() was removed (it also eliminated the only warning). family_counts updated: Member 43 -> 39, StackArg 4 added.
- PROPERTY: mutating any single row's target or immediate (or shape) in THUNK_FORWARDERS fails a test. Verified by spot mutation experiments on the PC working copy (mutations NOT committed; good file restored and SHA-256 re-verified after):
  - Mut1: swapped targets of two same-shape plain rows 0x00401850 <-> 0x00425d70 -> FAILED as required (census_tj1_every_row, census_tj2_every_row, table_matches_independent_expected; 59 passed / 3 failed in thunk_forwarding filter).
  - Mut2: flipped 0x0096ce70 shape StackArg -> Member -> FAILED as required (census_tj4_every_row, family_counts_match_the_census, stackarg_row_0096ce70_..., table_matches_independent_expected; 58 passed / 4 failed).

## Verification (PC, windowless, private CARGO_TARGET_DIR A:\Project\openfo3-s2-w119\target-tjfix, removed after)
- cargo test -p fo3_ui: EXIT 0 — lib 282 passed / 0 failed, + 1 + 2 + 0 doc/integration = 285 passed / 0 failed total. Baseline at e1aef79 was 280 total (277 lib); delta = +5 lib tests (4 stackarg per-row + 1 independent-table). thunk_forwarding filter: 62 passed (57 baseline + 5 new).
- Warnings in thunk_forwarding.rs: 0 (final log has no fo3_ui warning; the only warnings in the build are pre-existing fo3_bsa 1 + fo3_esm 2, untouched crates).
- File transfer: edited on VM, scp with inline quoted options, SHA-256 verified on PC before and after restore (final file sha256 0392697493b871d5b28418e235833ca513214af4c911f0abe183348902377fdb).

Scratch: ~/workspace/openfallout3/step2-scratch-mech-tj-fix/ (extract_mine.py, my_rows.json, expected_table.rs.txt, transform.py, thunk_forwarding.rs.orig/.rs, mut1.rs, mut2.rs).
