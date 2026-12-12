# Integration Round 4 — FIX1 + Phases 10a/10b/10c + Save-Verify into port/main — STATUS

Lane started 2026-12-04 (JST). Owner pre-authorization in force (proceed without stopping; git/cargo/edits in this project's own worktrees pre-authorized). If a runtime flag attaches to the project's own git/build/test output, note it here and CONTINUE.

## Inputs (all branched from port/main @ 84cf378, local only, no push)
- port/main @ 84cf378 (base; canonical repo A:\Project\OpenFallout3)
- FIX1: port/fix-streaming-hang @ 868dceb (clone A:\Project\openfo3-fix1) — query.rs region-walk pruning fix
- 10a: port/p10a-effects @ bc90189 (clone A:\Project\openfo3-p10a) — SPEL/MGEF/ENCH/EFSH/INGR/ALCH typed
- 10b: port/p10b-environment @ 969c192 (clone A:\Project\openfo3-p10b) — WTHR/CLMT/WATR/PWAT/REGN/LGTM/GRAS/TREE + CELL env subrecords
- 10c: port/p10c-renderer @ 408b249 (clone A:\Project\openfo3-p10c) — NIF particles/lights/billboards/decals, IMGS/IMAD, HDR chain, shadows; includes bbd2bee streaming-test literal fix
- save: port/save-real-verify @ 8a2e7dc (clone A:\Project\openfo3-saveverify) — fo3_save header semantics + QUST spacer grammar

## Merge order
FIX1 → 10a → 10b → 10c → save-verify. One merge commit per branch, message "Integration R4: merge ...".

## Known hotspots
- fo3_esm master.rs / records mod: 10a/10b/10c all added maps — union, exactly one map per type.
- query.rs: FIX1 pruning fix vs 10c bbd2bee streaming-test literal fix — both must survive.
- fo3_save: save-verify only.

## Verify (merged tree, PC)
- cargo test --workspace: ALL green, expect ≈250+; both streaming tests must pass.
- Harness (fresh diff-harness copy → merged tree): loadorder 932,168; scda DIFFERENTIAL PASS; ctda-eval 65,688 / 0 fallback; pack-eval PASS; esm census: environment 8 types + effects types + IMGS 74 / IMAD 183 all 0 errors / 0 drops.
- fo3_save tests green.

## Publish
Update A:\Project\OpenFallout3 local port/main ref only (canonical tree stays on port/staged-changeset, untouched). NO push anywhere.

## Log
- Lane started. Read INTEGRATION3-STATUS.md (round-3 pattern), SAVE-VERIFY-STATUS.md (save clone = A:\Project\openfo3-saveverify, branch port/save-real-verify @ 8a2e7dc).
- All 5 source trees verified at expected tips: fix1 868dceb, p10a bc90189, p10b 969c192, p10c 408b249, saveverify 8a2e7dc. Canonical port/main = 84cf378, canonical checkout = port/staged-changeset.
- Clone created: A:\Project\openfo3-int4 (git clone --local), origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, identity set, port/main @ 84cf378 checked out, tree clean.
- NOTE: a runtime execution-risk flag attached to this lane's own git clone output (the project's own repo output). Per the owner's standing pre-authorization (2026-11-26 rule + this lane's brief), noted here and CONTINUING.
- Overlap map: FIX1's merge-base is abb0141 (not 84cf378) but its own diff is exactly query.rs +24/-6, so it merges cleanly. 10a/10b/10c/save all based directly on 84cf378. Real overlaps: lib.rs/master.rs/reader.rs/records/mod.rs/types.rs (10a∩10b∩10c), records/cell.rs (10b∩10c), fo3_save (save only), query.rs (FIX1 only; 10c's literal fix is in viewer streaming_tests.rs).
- MERGE FIX1: clean, 65bfb59 (query.rs only).
- MERGE 10a: clean, 44287e8.
- MERGE 10b: conflicts in lib.rs (2 hunks), master.rs (5), reader.rs (2), types.rs (1) — all "both sides added distinct items at the same anchor". Resolved by scripted union (token-union for comma lists in lib.rs/reader.rs, block-concat for master.rs/types.rs; CRLF preserved). One semantic catch: master.rs destructure hunk shared the `let (` prefix, so the second block needed its own `let (` inserted. cargo check -p fo3_esm OK. Committed c824eb4.
- MERGE 10c: conflicts in lib.rs (1), master.rs (3), reader.rs (2), records/cell.rs (4), records/mod.rs (1) — same union pattern (10c's IMGS/IMAD maps + XCIM cell field vs HEAD's effects+environment). Custom resolutions: cell.rs import hunk (kept 10b's LgtmRecord use + token-union of SUB_* list incl. SUB_XCIM), mod.rs export hunk (HEAD block + image_space line only; 10c's cell re-export line was a subset of HEAD's). Auto-merge verified to have kept: read_image_space_maps destructure + fn, pub mod image_space, SUB_XCIM match arm. Extra catch in auto-merged types.rs: SUB_DNAM/SUB_BNAM/SUB_XNAM were defined twice (identical definitions from both sides) — removed the second copies, full-file dup scan clean. cargo check --workspace OK. Committed 0eb15df.
- MERGE save-verify: clean, fa42bbd (fo3_save only, 6 files).
- port/main chain: 84cf378 -> 65bfb59 (FIX1) -> 44287e8 (10a) -> c824eb4 (10b) -> 0eb15df (10c) -> fa42bbd (save). Tree clean. Verification started.
- cargo test --workspace on the merged tree: **274 passed / 0 failed / 1 ignored** (36 suites; the 1 ignored is the pre-existing fo3_render doctest ignore). Both streaming tests PASS (FIX1 + 10c finisher both live). No test skipped.
- Harness copies prepared: diff-harness-r4 (from p10c; Cargo.toml -> int4; typed_parse gained the 13 effects+environment arms; consumed_table.rs regenerated as the per-signature union of the p10a/p10b/p10c tables — 70 sigs, CELL = 13 subs incl. XCIM + XCCM/XCLR/XCLW/XCWT/XNAM, ALCH = p10a's 16-sub superset); diff-harness-r4b (from int1, loadorder/vfs/context, -> int4); diff-harness-r4c (from p8, pack-eval, -> int4); diff-harness-r4d (from int3, ctda-eval, -> int4).
- Harness driver (staging\int4_driver.ps1): release builds of r4/r4b/r4c/r4d all EXIT=0; all runs EXIT=0. Logs: staging\int4-*.log.

## FINAL — INTEGRATION ROUND 4 COMPLETE
port/main tip: **fa42bbd4eb438c35887004f223f8cb31d10a7179**
(84cf378 -> 65bfb59 merge FIX1 -> 44287e8 merge 10a -> c824eb4 merge 10b -> 0eb15df merge 10c -> fa42bbd merge save-verify)

### Verification on the integrated tree (all green, zero regressions vs phase numbers)
- cargo test --workspace: **274 passed / 0 failed / 1 ignored** (36 suites; the 1 ignored is the pre-existing fo3_render doctest ignore from round 3). NO test skipped. Both streaming tests PASS — `streaming_cycles_over_real_data_return_to_baseline` and `interior_cell_load_unload_returns_to_baseline` (FIX1's query.rs pruning + 10c finisher's bind-group fix both live). fo3_save's 14 tests (real-save grammar) are inside the 274.
- cargo check --workspace: OK (pre-existing warnings only).
- loadorder: 932,168 walked / 930,306 unique / 1,862 overrides / 62 deleted (round-3 identical).
- vfs: 16/16 archives mounted, 159,155 entries checked, 0 NOT resolving.
- context: model 8823->14177, script 1257->2303, quest 192->294, info 22327->28516, light 368->467, navm 7198->8407, pack 3266->4560 (all round-3 identical).
- scda (diff-harness-r4e, from p2 — the p10c copy's vm mode is a reduced execute-only variant): decode 9,992 ok / 0 err; structural opcode mismatches 0; call function mismatches 0; 38,703 statements; 9,216 modelled; 6,491 seam; UNKNOWN 0; **SCDA DIFFERENTIAL: PASS**.
- ctda-eval: 65,688 evaluated Ok, 0 parse failures, 0 UnsupportedFunction (0 fallback), 130/130 indices, 0 census mismatches, 1,139 spot checks 0 failures.
- pack-eval: PASS — merged population 4,560; NPC->PACK links 9,727/9,746 (global and RAW); CG00 Dad ladder 5/10/25/45/85 all PASS; pack-eval failures: 0.
- esm census (diff-harness-r4, union table): parse ERRORS 0 for every type run.
  - Effects (10a): SPEL 207, MGEF 202, ENCH 139, EFSH 68, INGR 1, ALCH 83 — 0 errors / 0 drops each.
  - Environment (10b): WTHR 45, CLMT 29, WATR 62, PWAT 65, REGN 170, LGTM 24, GRAS 16, TREE 9 — 0 errors / 0 drops each. LTEX 76 also 0/0.
  - Image space (10c): IMGS 74 — 0 errors / 0 drops. IMAD 183 — 0 errors; 1,098 "not consumed" occurrences are the harness table's documented representational limit (6 control-char IAD slot names x 183; the parser consumes them via the byte-pattern arm — PHASE10C-STATUS.md states this verbatim; the merged tree reproduces the 10c branch's own harness result exactly).
  - CELL: 51,106 records, 0 parse errors; drops 1,813 = 10b's post-merge residual 2,413 minus XCIM 600 (now consumed via 10c) — the remainder is other lanes' subrecords (XCAS/XCMO/XEZN/XOWN/XRNK/IMPF/XCET/XCMT; Phase 11 material), as 10b documented.
  - Base spot: GMST 561 — 0 errors / 0 drops.

### Published locally
- A:\Project\OpenFallout3: local branch port/main fast-forwarded 84cf378 -> fa42bbd by fetch from openfo3-int4. Canonical tree NOT checked out (still port/staged-changeset @ f2ad34e, clean). NO push anywhere.
