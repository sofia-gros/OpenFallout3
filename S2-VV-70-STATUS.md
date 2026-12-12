# S2-VV-70 STATUS — trait-id registry mechanism for rows 0065d590 / 0065d860 / 0065d890
- Lane: VV-70. Started 2026-12-07 20:53 JST. Canon: f3_decomp/src/f3staging/f3blk_00640000_o2.cpp, f3blk_00660000_o2.cpp (MapMenu ctor), f3blk_00be0000_o2.cpp (registrar/lookup). Evidence: inv-11/evidence.txt (read in full).
- Owner pre-authorization applies (project's own git/build/test). No flags so far.

## Placement decision
- B111 scratch crate at step2-scratch-nextwave-b111/crate is a standalone crate (own Cargo.toml, run_tests.sh) and is NOT a git repo (git check: not a repository). Previous lanes treated the scratch files as the working copy (RA-78 ran this crate's tests in place; VV-53 read it read-only). => Edit the scratch crate IN PLACE; no commit possible; exact changed-file list recorded below for the integration lane. The identical copies under vm-drafts/b111/crates/fo3_ui/src/ are NOT touched by this lane (integration lane syncs).

## Canon verification (read at writing time)
- Rows (f3blk_00640000_o2.cpp): 0065d590 line 5524 `tile->FUN_00bee190(DAT_01076b98, 0.0f, true)` — key = contents of global. 0065d860 line ~5609: holder present → `holder->m_pTile->FUN_00bee190(DAT_01076bac, value, 1)`. 0065d890 line ~1770: holder present → `holder->unk38->FUN_00bee190(DAT_01076bac, param_1, 1)`. All pure reads of the globals.
- Sole writer (f3blk_00660000_o2.cpp, MapMenu::MapMenu()): `DAT_01076b98=FUN_00bea9e0("_selected"); DAT_01076bac=FUN_00bea9e0("_Magnification");` — plain value stores of read-only lookup results at ctor time. => Snapshot semantics CONFIRMED: values are copied at construction; later registrations cannot change the stored values.
- Lookup (f3blk_00be0000_o2.cpp, FUN_00bea9e0 @25756): id starts 0x80000000, map GetValueAt overwrites only on hit; read-only, never registers.
- Registrar (FUN_00becd70 @25466): existing name → stored id; else id==-1 → id = counter++ (counter initial 10000 per INV-11 binary read of .data), insert if id>=10000 and name qualifies.

## Work log
- 20:53 read evidence, VV-53 status, crate layout, canon bodies.
- Implemented: new module nw_b111_traits.rs (TraitIdRegistry: register/lookup/snapshot_map_menu_keys; MapMenuTraitKeys; constants TRAIT_ID_UNREGISTERED=0x80000000, TRAIT_ID_FIRST_DYNAMIC=10000). lib.rs registers the module.
- Rewired rows in nw_b111_core.rs: b111_0065d590_tile_set_zero now takes selected_key: u32 (was hardcoded address 0x01076b98); b111_0065d860_set_if_holder now takes magnification_key: u32 (was placeholder 0). Rest of each row's trace unchanged. No other callers of either fn in the crate (grep).
- Tests added to nw_b111_tests.rs: 6 new tests (counter order, re-register stability, lookup sentinel + no registration side effect, snapshot-before-registration keeps sentinel, rows use snapshot keys — registered and sentinel cases).
- Tests run once, batched at the end: `cargo test` in step2-scratch-nextwave-b111/crate under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/vv-70/target (deleted after). Log: ~/workspace/openfallout3/vv-70/test.log. Result read from that log: **15 passed, 0 failed** (9 pre-existing + all 6 new trait tests listed ok in the log). TEST_EXIT 0.
- No commit: the scratch crate is not a git repo. Ledger NOT flipped (re-audit lane judges).

## Changed files (for the integration lane)
- NEW: step2-scratch-nextwave-b111/crate/src/nw_b111_traits.rs — registry mechanism.
- step2-scratch-nextwave-b111/crate/src/lib.rs — added `pub mod nw_b111_traits;`.
- step2-scratch-nextwave-b111/crate/src/nw_b111_core.rs — 0065d590 and 0065d860/890 key source rewired to snapshot-key parameters.
- step2-scratch-nextwave-b111/crate/src/nw_b111_tests.rs — 6 mechanism tests appended.
- Integration note: mirror these into vm-drafts/b111/crates/fo3_ui/src/ (identical filenames there) at integration time.

## Status: COMPLETE
