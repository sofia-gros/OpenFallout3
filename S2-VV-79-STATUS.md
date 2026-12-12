# S2-VV-79 STATUS

Lane VV-79: 2 rows of canon file src/f3staging/f3blk_00540000_o2.cpp, VA-specific drafting.
Scratch: ~/workspace/openfallout3/step2-scratch-wv-a/crate (not a git repository — edits in place, changed files listed below).
PC: not touched (connection down per brief).

## Row 1: 005438a0 (new implementation)

Canon basis (read directly):
- Ledger: ~/workspace/openfallout3/vv-72/ledger-S009-sub.tsv, row 005438a0.
- Canon body: f3_decomp/src/f3staging/f3blk_00540000_o2.cpp lines 20074-20080:
  owner struct { int unk00; float value; } (offset 0 = table word of the polymorphic base, offset 4 = f32 value);
  body: cast = runtime_cast(other, 0, &descriptor_at_0x00f5a8b8, &descriptor_at_0x00f5a944, 0);
  if (!cast) return true; if (value != cast->value) return true; return false.
- Type descriptors resolved via f3_decomp/build/units.json (symbol address table):
  - 0x00f5a8b8 = RTTI type descriptor of BGSEntryPointFunctionData (units[179] symbols: ??_R0?AVBGSEntryPointFunctionData@@@8 = 0x00f5a8b8) -> the SOURCE type of the cast.
  - 0x00f5a944 = next type descriptor after BGSEntryPointFunctionDataLeveledList's (0x00f5a910; its decorated name occupies 0x910+8+43+pad = ends exactly 0x00f5a944) and before the byte at 0x00f5a974; its name field length is exactly that of a 33-char class name, matching BGSEntryPointFunctionDataOneValue (BGSEntryPointFunctionDataTwoValue's descriptor is separately at 0x00f5a8e0). BGSEntryPointFunctionDataOneValue is a real class name attested in f3_decomp layout headers (e.g. src/fallout_shared/tesscriptrunmanager_layout.h:38). -> the TARGET type of the cast is the one-value subclass. This also matches the owner layout: a single f32 value.
  - Descriptor names in the ledger (DAT_00f5a8b8 / DAT_00f5a944) are NOT the addresses; the addresses above are the units.json resolutions (INV-10 lesson applied).
- Sibling models reused: canon sibling rows 005439a0 (two-value) and 00543b10 (leveled-list) in the same canon file (lines 6985-7041) show the same inverted-equality shape; the drafted sibling for 005439a0 lives in step2-scratch-wv-b07/crate/src/m06.rs (two_value_differs). In this scratch, wave2_dependents.rs already hosts the cast-dependent difference checks (value_differs, compare_when_cast_succeeds, copy_form_data_when_cast), so the new body goes there in the same seam style.

Model adopted (wave2_dependents.rs):
- struct EntryPointFunctionDataOneValue { table: usize, value: f32 } (repr(C), offsets 0 and 4).
- fn one_value_differs(data, other, cast_to_one_value) -> bool: run the cast seam on other
  (the seam stands for the runtime cast from the base entry-point function data type to the
  one-value type); null cast -> true; value != cast value (f32 !=) -> true; else false.

Tests: one_value_differs_cast_and_value — PASSED (log: ~/workspace/openfallout3/vv-79/cargo-test.log).
Discriminating cases: failed cast (null) -> true; seam receives exactly the passed object
pointer; equal f32 (2.5 vs 2.5) -> false; unequal f32 (2.5 vs -2.5) -> true; NaN vs NaN -> true
(the last case fails under an equality-based model, proving the f32 != trace shape).

## Row 2: 00545f50 (family-generic -> VA-specific instance)

Canon basis (read directly):
- Ledger: ~/workspace/openfallout3/vv-72/ledger-S009-sub.tsv, row 00545f50.
- Canon body: f3_decomp/src/f3staging/f3blk_00540000_o2.cpp lines 51320-51339:
  scalar deleting destructor: this->~Target(); if (flags & 1) MemoryHeap(g_heap).Free(this); return this.
  The Free is the unsized heap free (single pointer argument, no size) -> the manager-delete
  form among the held_dtors.rs instance shapes (not a sized-delete form).
- Class identity HOLD (named precisely, not guessed): the canon staging text names the class
  only with the placeholder "Target" inside namespace fn_00545f50; no other f3_decomp source
  file mentions this VA, and units.json carries no class symbol for it. The real class name is
  therefore NOT identifiable from the decomp text available on the VM; the binary that would
  settle it is on the owner's PC, which is unreachable and must not be touched per this brief.
  The behaviour (body dtor -> flags&1 -> unsized heap free -> return this) is fully grounded
  in the canon body above; only the class's proper name is held.

Model adopted (held_dtors.rs): next VA-specific instance held_scalar_deleting_destroy_22 in
the exact shape of the sibling manager-delete instances already in that file.

Tests: held_scalar_deleting_destroy_22_order_and_flag — PASSED (same log).
Discriminating cases: flags=0 -> body dtor only; flags=2 -> still no free (fails under a
"flags != 0" model, proving the flags & 1 trace); flags=1 and flags=3 -> dtor then unsized
free, order verified by counter weights (body +1, free +2); returned pointer equals the
object pointer in every case.

## Changed files
- ~/workspace/openfallout3/step2-scratch-wv-a/crate/src/wave2_dependents.rs
  (added struct EntryPointFunctionDataOneValue, fn one_value_differs, test
  one_value_differs_cast_and_value)
- ~/workspace/openfallout3/step2-scratch-wv-a/crate/src/held_dtors.rs
  (added fn held_scalar_deleting_destroy_22, test
  held_scalar_deleting_destroy_22_order_and_flag)
- Scratch is NOT under git (verified: git status -> not a git repository), so no local
  commit was made; edits are in place and listed here per the brief.
- Naming check: neither changed file contains any FUN_/DAT_/Cls_/GlobalObjectO2
  identifier (grep verified after the edits).

## Test results
- Command: cargo test in step2-scratch-wv-a/crate, serialized through
  flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  CARGO_TARGET_DIR=~/workspace/openfallout3/vv-79/target (deleted after the run).
  cargo was invoked from the rustup toolchain bin directory (cargo is not on PATH
  in this shell; first attempt failed with "failed to execute cargo" and was rerun
  with the toolchain PATH — recorded here, not hidden).
- Log: ~/workspace/openfallout3/vv-79/cargo-test.log
- Result read from the log: 227 passed; 0 failed (lib tests), plus 0 doc/other tests.
  Both new tests are listed as ok in the log.

## Holds
- 00545f50 real class name: NOT identified (see Row 2 above). Behaviour fully
  implemented and tested; only the class's proper name is held, pending a binary
  check that is out of reach in this lane (PC unreachable / not to be touched).
