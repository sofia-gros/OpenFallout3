# S2-V-TESOBJREFR verification status

- Done 2026-12-05 JST. Worktree A:\Project\openfo3-s2-w23 (port/s2-w23),
  stacked HEAD c76da5b (BIND) on 53e3b85 (FIX1) on 84ef8ff (implementation),
  verified via `git log` on the PC (matches the brief exactly, tree clean).
- Disk before build: A: 121.31 GB free / C: 32.66 GB free — both ≥30 GB floor, build proceeded.
- **VERDICT: NOT flipped — build FAILS.** The 38 TESOBJREFR rows stay
  関数がない未実装 pending a fix lane (lifetime signatures, below) + re-run.

## Independent element re-audit (vs ledger-G051 traces + f3_decomp bodies)

Scope: the 38 missing rows = tesobjectrefr_o2_variant 33 +
tesobjectrefr_o2_nood_variant 3 (0090e280 / 00925880 / 00c6e390) +
tesobjectrefr.cpp 1 (004471d0) + tesobjectcell_o2_variant 1 (00b352e0),
all in crates/fo3_physics/src/refr_runtime.rs.

- Bodies: element-checked against the traces in
  step2-scratch-tesobjrefr/traces.txt and spot-confirmed against the
  decomp source. PASS on the elements, e.g.: load_world_object
  (008f9cf0) — Prepare → base load → endian swap → clear → flags swap →
  version<9 bit 0x20→0x8000 migration → kind (flags&0x7f) 8/0x1d clears
  0x4000, order and constants exact (decomp tesobjectrefr_o2_variant.cpp
  LoadObject::FUN_00c85f20 body agrees; the port additionally guards the
  post-clear steps on data presence, where canon dereferences
  unconditionally — no observable difference on the non-null path);
  save_single_object (008f9de0) — mode!=1 gate, kind/fixup/value swap,
  clear, WriteRef(link ? ref : 0), base serialize, release, in order;
  the swap-family bodies use the canon offsets (word 0x1a with endian
  bytes 0x1e5/0x1e4 per body, dword at +4, eight words in the canon
  0x30,0x34,0x38,0x3c,0x20,0x24,0x28,0x2c order, four words [4..8]
  before/after per body); pivot swaps B-then-A bracketing the base save;
  broad-phase loop counts down from count-1, breaks on exhausted range,
  type index = first shape type + 13; sphere geometry 10×10, flag 0,
  name "bhkSphereShape", submit flag 1, early return on create failure;
  task-record init writes word 7 (=0x1c) = 0, helper, word 6 (=0x18) =
  target, secondary only when target present.
- FIX1 (00c6e390 MotionObject): PRESENT AND CORRECT. Decomp body
  (tesobjectrefr_o2_nood_variant.cpp, MotionObject::FUN_00c6e390)
  checked line-by-line: base = linked ? linked->m_08 : 0, then +0xb0
  unconditionally; vector loaded with the local 9-word block at 0x570;
  component-wise add; target (m_08) read after the sum; only when
  present: guard, apply sum, zero target vector at 0x20, guard.
  Port `MotionObject::apply_offset_vector` matches exactly.
- Closures / BIND spot-check (3 of the BIND lane's claims, all CONFIRMED —
  canon bodies do NOT call TESCORE foundation functions):
  1. run_two_phase_lookup primary_lookup = FUN_008e96a0, a private
     key-membership (Has) scan (f3blk_008e0000_o2.cpp declarations/bodies);
     export_step = FUN_00931740, an entry-array store (scan-for-duplicate
     then append; f3blk_00920000_o2.cpp body read in full) — neither is
     FormGlobals::lookup_form (no removal/registry semantics involved).
  2. MotionObject load_vector = Vec16Helper FUN_00c7f700 over the linked
     block — Havok/vector machinery, not TesFile/TesForm.
  3. load_world_object swap_object_endian = SwapHavokObjectEndian(data,
     cls, &data->data) — Havok packfile serialization, not the ESM
     record/chunk reader.
  All 79 closures correctly stay; no fo3_esm dependency in
  fo3_physics/Cargo.toml (verified), lib.rs registers `pub mod refr_runtime;`.
- Self-contained / naming: PASS. Module depends only on closures/traits
  defined in-file; grep of the PC file for FUN_/DAT_/Cls_/param_/unkNN
  identifiers = zero (code and comments).
- Modelled items noted for the fix lane (not the fail basis):
  collect_world_object_debug_strings pushes the "%s: 0x%8X" buffer
  content but never passes canon's MakeDebugLine("Shape", buf) label;
  shared_registry_entry returns 0 instead of the canon static's address
  (substrate identity, no Rust counterpart); construct_singleton_helper
  returns a zeroed 10-word block for the placement-constructed 0x50-byte
  object.

## Scoped build+test (PC, windowless, CARGO_TARGET_DIR=A:\tmp\s2t-w23, JOBS=6)

- `cargo check -p fo3_physics`: **FAIL, CHECK_EXIT=101** — 6 errors, all
  E0106 "missing lifetime specifier" in refr_runtime.rs: the record-getter
  closures return `Option<&mut [u8]>` / `Option<&mut [u32]>` with no
  lifetime parameter to borrow from (lines 365 virtual_get, 383
  get_record, 465 get_record, 524 get_record, plus the two four-word
  [u32] variants). Full log: A:\tmp\s2t-w23-check.log.
- `cargo test -p fo3_physics`: **FAIL, TEST_EXIT=101** — same 6 compile
  errors; 0 tests ran. Log: A:\tmp\s2t-w23-test.log.

## Fix needed (fix lane, not this lane — verification never fixes code)

Give the six record-getter closure signatures an explicit lifetime
(e.g. a named lifetime parameter on the functions, or return owned
buffers) in load_then_swap_record_word, swap_save_swap_record_word,
save_then_swap_record_dword, load_then_swap_eight_record_words,
save_wrapped_then_swap_four_words, swap_save_swap_four_words; then
S2-V-TESOBJREFR re-run. The element re-audit above stands and does not
need repeating except for the changed signatures/call sites.
