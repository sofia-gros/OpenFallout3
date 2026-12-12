# Integration Round 2 — Phases 4–5 into port/main + ACRE merged-index seam — STATUS

Lane started 2026-12-04 (JST). Owner pre-authorization in force (proceed without stopping; git/cargo/edits in this project's own worktrees pre-authorized). If a runtime flag attaches to the project's own git/build/test output, note it here and CONTINUE.

## Inputs
- port/main @ 320abc3 (A:\Project\openfo3-int; also local branch in A:\Project\OpenFallout3)
- port/p4-creature-combat-records @ 6332217 (clone A:\Project\openfo3-p4) — 9 record types 0 err/0 drops, CREA 906, tests 109 (f2ad34e base)
- port/p5-streaming @ 8ad23f2 (clone A:\Project\openfo3-p5) — NAVM 8,750 typed, streaming D1–D13 fixed + leak-proof cycle tests, tests 113 (f2ad34e base)

## Work
1. Fetch both phase branches into openfo3-int, merge into port/main; preserve each phase's verified behaviour on conflict.
2. ACRE seam: swap resolve_acre_base from single-file index to Phase 1 merged index (MergedRecordIndex / EsmMasterContext::load_from_load_order). Target ACRE 4,468/4,469 (remaining 1 = NAME-less ACRE; verify on integrated tree).
3. Verify integrated tree: cargo test --workspace (expect ≈149), harness esm/loadorder/vfs/context/scda/ctda-eval, P5 streaming cycle tests. Regressions vs phase numbers = fix before reporting.
4. Publish locally: fetch new port/main tip into A:\Project\OpenFallout3 (no checkout, no push).

## Log
- Read PLAN.md (working method §3), PHASE4-STATUS.md, PHASE5-STATUS.md, INTEGRATION-STATUS.md (round 1).
- All 3 trees verified clean at expected tips (int 320abc3 / p4 6332217 / p5 8ad23f2). Remotes p4/p5 added to openfo3-int and fetched.
- Overlap map: P4∩main = fo3_esm lib.rs + master.rs; P5∩main = fo3_script event.rs; P4∩P5 = reader.rs, viewer loader/{actor,cell,mod}.rs.
- ACRE seam design pinned: P4's resolve_acre_base resolves against the context's own maps; P1's load_from_load_order/merge_part is the merged index. Seam closure = merge P4's 9 maps into EsmMasterContext AND extend merge_part to merge them globalized, so a load-order-built context resolves cross-file ACRE bases.
- MERGE P4: conflicts only in fo3_esm/src/lib.rs (export union) and master.rs (load_from_reader tail). Resolved: lib.rs = union of exports; master.rs = P1 structure (rebuild_indexes + load_from_load_order + merge_part) + P4 fields/loads/total_records + resolve_acre_base/leveled_creature_candidates; merge_part extended with the 9 new maps (seam closure); seam doc comments updated.
- cargo check -p fo3_esm -p fo3_viewer EXIT=0 -> P4 merge committed: 1569273.
- MERGE P5: conflicts in fo3_script/src/event.rs, fo3_viewer/src/loader/cell.rs, fo3_viewer/src/loader/mod.rs — all resolved as unions preserving both verified behaviours:
  - event.rs GameMode loop = P1's SCDA run_scda path + P5's suspended-instance skip (suspended field/methods/tests auto-merged in).
  - cell.rs = P4 import set (try_resolve_creature/CellCreatureSpawn) + P5 CellItem alias; LoadedSceneResult literal = creatures + cell_ids/cells_by_grid/markers_by_cell/script_attachments/refrs_by_cell.
  - loader/mod.rs = struct + both empty literals as the same union.
  - Auto-merges verified as true unions: reader.rs (P4 creature/combat maps + P5 NAVM recursive group descent both present), loader/actor.rs (try_resolve_creature + cell_id tagging).
  - One cross-phase compile break found by check: cell.rs creature InteractableObject initializer (added by P4 after P5 branched) lacked P5's new cell_id field -> added `cell_id: Some(cell.form_id.0)` matching the NPC site exactly.
- cargo check --workspace EXIT=0 -> P5 merge committed: 16a56b3.
- ACRE seam runtime path confirmed: viewer init.rs builds the context via EsmMasterContext::load_from_load_order (line 142; single-file open_and_load only as fallback), so resolve_acre_base now runs against the merged index end-to-end. Stale seam comment in loader/actor.rs updated; seam commit abb0141. port/main tip = abb0141.
- Verification running: cargo test --workspace (background, staging\int2-test.log) + harness battery (int1 loadorder/vfs/context/esm, int4 esm per-type for CREA/PROJ/EXPL/IPCT/IPDS/CSTY/BPTD/LVLC/RGDL/NAVM, int4 acre-merged [new mode: merged context + per-plugin globalization], int2 scda, int3 ctda-eval). diff-harness-int4 created from diff-harness-p4 (path deps -> openfo3-int; NAVM consumed entry updated with EDID per P5; acre-merged mode added).
- NOTE: Start-Process-detached runs of test_all.ps1 / run_harness_int2.ps1 died silently at start (no logs, no processes — SSH-session teardown kills detached children). Re-ran both attached to the manager's exec sessions instead; that path holds.

## FINAL — INTEGRATION ROUND 2 COMPLETE
port/main tip: **abb0141c570cb701b5801f992d7735bf3127cb06**
(1569273 merge P4 -> 16a56b3 merge P5 -> abb0141 seam doc sync; the merge_part seam closure itself is inside the P4 merge resolution 1569273.)

### Verification on the integrated tree (all green, zero regressions vs phase numbers)
- cargo test --workspace: **149 passed / 0 failed** (= 125 round-1 integrated + 10 P4 + 14 P5, exact). Includes P5 streaming cycle tests on the integrated tree: streaming_cycles_over_real_data_return_to_baseline ok, interior_cell_load_unload_returns_to_baseline ok (viewer suite 21 passed).
- cargo check --workspace: EXIT=0.
- loadorder: 932,168 walked / 930,306 unique / 1,862 overrides / 62 deleted (round-1 identical).
- vfs: 16/16 archives, 159,155 checked, 0 unresolved.
- context: model 8823->14177, script 1257->2303, quest 192->294, info 22327->28516, light 368->467 (all round-1 identical); navm 7198->8407 (P5 fix now live in merged context; 8,750 raw per-file sum minus cross-file overrides).
- esm (diff-harness-int4, per type, all 6 ESMs): CREA 906, PROJ 97, EXPL 182, IPCT 110, IPDS 46, CSTY 57, BPTD 46, LVLC 119, RGDL 33, NAVM 8,750 — parse ERRORS 0 and subrecord drops 0 for every type. Base spots via int1/int4 identical to round 1: GMST 561/0, LIGH 467/914, SOUN 2036/4624, QUST 298/9477, INFO 28607/167635, PACK 4567/44209, SCPT 2320/0 (ok/dropped), 0 parse errors.
- scda: decode 9,992 ok / 0 err; opcode + call-fn mismatches 0; 38,703 statements; 9,216 modelled; 6,491 seam; UNKNOWN 0; SCDA DIFFERENTIAL: PASS.
- ctda-eval: 65,688 evaluated Ok, 0 parse failures, 0 UnsupportedFunction (0 fallback), 0 InvalidComparison, 130/130 indices, 0 census mismatches, 1,139 spot checks 0 failures.
- **ACRE seam (diff-harness-int4 new acre-merged mode: merged context via load_from_load_order + per-plugin globalization): ACRE total 4,469; resolved to CREA 4,468; to LVLC 0; missing (has NAME, unresolved) 0; nameless (no NAME subrecord) 1 (in BrokenSteel.esm) — target 4,468/4,469 hit exactly, NAME-less characterization verified on the integrated tree.**
- Harness logs: A:\Project\openfo3-re\staging\int2-*.log; harness copies diff-harness-int1/2/3 rebuilt + diff-harness-int4 created (p4 base, deps -> openfo3-int, NAVM consumed +EDID, acre-merged mode).

### Published locally
- A:\Project\OpenFallout3: local branch port/main fast-forwarded 320abc3 -> abb0141 by fetch from openfo3-int. Canonical tree NOT checked out (still port/staged-changeset @ f2ad34e, clean). NO push anywhere.
