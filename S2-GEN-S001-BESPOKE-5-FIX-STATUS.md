# S2-GEN-S001-BESPOKE-5-FIX — STATUS

Lane: S2-GEN-S001-BESPOKE-5-FIX (PC implementation, fix 2 RA-FAIL rows of BESPOKE-5)
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27
Expected baseline HEAD: f63768e3739ee691222f06687017e0d4b77add51 (verify on PC; STOP if different)
Improvement #29: runs in parallel with batch for PASS rows; batch uses git-archive snapshot, never touches live w27.

## The two fixes (binary arbitrates; evidence in S2-RA-GEN-S001-BESPOKE-5-STATUS.md)

1. L312 extra_data 0x0040b160 (extra_data.rs): MISSING create-on-absent branch.
   Canon 0x40b1a9-0x40b1db: on lookup miss, allocate 0x10 bytes (allocator 0x86b930),
   ctor 0x41d330 (vtable 0xdb5880, type byte 0x25 at +4, next=0 at +8, float arg at +0xC),
   then add via 0x40a320. Allocator-failure (null into add) is UB-class per owner
   2026-12-05 ruling — model success path only.
   REWRITE test: pin BOTH branches (present: store only; absent: entry created with
   ctor's exact stores, then value stored). Old test asserted no entry after call on
   empty list — wrong.

2. L88 flag_predicates 0x00403360 (flag_predicates.rs): arg2/arg3 gates SWAPPED in
   total_for(archetype, range, associated).
   Canon (ret 0xC): arg2 bypasses on 3 and gates item field +0xC; arg3 bypasses on
   0x49 and gates holder field +0x9C via table dword-0 bit 1.
   Restore canon positional mapping; keep all other elements exactly as RA-verified
   (double count-getter call, imul->f32 single rounding, bit-2 sign, per-item f32 store).
   REWRITE test: discriminating case — canon (2,7,1) on fixture yields 0; swapped
   model yields 28 — or equivalent computed from canon.

## Expected test count
Baseline at f63768e: 274 passed. Both rewritten tests replace the old ones 1:1
(L312 test renamed, still one test; L88 test still one test, with more assertions
inside). EXPECTED post-fix count stated BEFORE the run: **274 passed / 0 failed**.

## Stage log
- Started; read RA status + original slice status in full.
- PC verified: HEAD f63768e3739ee691222f06687017e0d4b77add51 on port/s2-w27, tree
  clean, no cargo/rustc running at check time. Drives: A: ~87.4 GB, C: ~34.6 GB free.
- Model study: type-37 ctor already exists in the tree (BsExtraData::new_for_type_37,
  payload dword 0 = float argument bits — exactly the canon ctor stores: type byte
  0x25, next empty, float at payload start). Add-body link position for type 37:
  RA's add assessment — prepend set is types {0x0C,0x0D,0x0E,0x15,0x2B}; 37 is not
  in it, so append = the model's add_entry_at_tail, which also sets the presence
  flag. Sibling float set-or-create helpers use the same construct-then-tail-add
  shape. L312 fix follows it directly (present: store only; absent: construct with
  the argument, tail-add).
- L88 fix: swapped the two gates back to canon positions (associated = 0x49 bypass
  + holder range gate via table bit 1, evaluated first; range = 3 bypass + item
  presence gate, evaluated second); all other elements untouched.
- L88 test expectations computed from canon, not the implementation: (2,7,1) -> 0
  (the RA counterexample; swapped model gave 28), bypass pair (2,3,0x49) -> 128,
  (2,1,7) -> 28, (2,3,7) -> 28, (2,1,0x49) -> 128, (2,2,0x49) -> 0, table bit 1
  clear with (2,1,999) -> 128, empty chain -> 0.
- Edits made in local scratch copies; copied back to PC; diff verified on PC
  (2 files, +61/-28, only the two rows + their tests).

## TEST RUN
- Scoped suite in the LIVE w27 worktree, private target dir A:\tmp\s2t-w27,
  CARGO_BUILD_JOBS=2, staged ASCII script A:\Project\openfo3-re\staging\run_b5fix_tests.cmd,
  log A:\tmp\s2t-w27-b5fix-post.log. Telemetry before: no cargo/rustc running;
  A: ~87.4 GB free, C: ~31.9 GB free (above the 30 GB floor).
- Result: **274 passed / 0 failed** — exactly the expected count stated before the
  run (both rewritten tests replaced 1:1). Both rewritten tests pass by name:
  set_float_for_type_37_stores_or_creates_when_absent, and
  effect_chain_total_adds_and_subtracts_gated_items.

## COMMIT (recorded immediately after commit, Improvement #19)
- Commit: **b1db4de01d0f32bd1f0661691d4450fcc64604e0** on port/s2-w27, stacked on
  f63768e3739ee691222f06687017e0d4b77add51. Tree clean after commit. Local only, no push.
- Process check immediately before committing: no cargo/rustc processes at all on
  the PC (checked via Win32_Process), so nothing was building against w27.
- Fixed rows (2):
  - L312 extra_data (type-37 float setter): create-on-absent branch implemented —
    present branch stores only; absent branch constructs the type-37 entry with
    the existing ctor (type byte, empty next link, float argument at payload
    dword 0) and tail-adds it (type 37 is outside the add body's prepend set).
    Allocator-failure path not modelled (UB class, owner ruling). Test rewritten
    to pin both branches, including payload preservation on the present branch.
  - L88 flag_predicates (EffectChain::total_for): arg2/arg3 gates un-swapped —
    arg2 (range) bypasses on 3 and gates the item presence field; arg3
    (associated) bypasses on 0x49 and gates the holder range field via the
    record-type table dword-0 bit 1, evaluated first. All other elements kept
    exactly as RA-verified. Test rewritten with canon-computed expectations,
    including the discriminating call (2,7,1) -> 0.
- No ledger edits by this lane (coordinator flips after RA-FIX + CK-FIX + fix batch).
- Files changed: crates/fo3_gamebryo_core/src/extra_data.rs,
  crates/fo3_gamebryo_core/src/flag_predicates.rs (code + tests only).
