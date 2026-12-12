# Integration Round 3 — Phases 6–9 into port/main — STATUS

Lane started 2026-12-04 (JST). Owner pre-authorization in force (proceed without stopping; git/cargo/edits in this project's own worktrees pre-authorized). If a runtime flag attaches to the project's own git/build/test output, note it here and CONTINUE.

## Inputs (all branched from port/main @ abb0141, local only, no push)
- port/main @ abb0141 (A:\Project\openfo3-int; also local branch in A:\Project\OpenFallout3)
- port/p6-saveload @ cfdafa0 (clone A:\Project\openfo3-p6) — new crate fo3_save; 163 tests on its base
- port/p7-combat-vats @ e95069f (clone A:\Project\openfo3-p7) — new crate fo3_combat + WEAP/AMMO fixes + gmst/weapon/ammo maps; 175 tests on its base
- port/p8-ai-packages @ 856a819 (clone A:\Project\openfo3-p8) — PACK full coverage + package-graph globalization + viewer AI semantics; 162 tests on its base
- port/p9-character-pipboy @ 1bd347d (clone A:\Project\openfo3-p9) — 8 character record types + AV system + factions into CTDA context + Pip-Boy/chargen

## Known overlaps to resolve as unions
- fo3_esm master.rs/reader.rs: P7 gmst/weapon/ammo maps; P8 globalize_package_refs; P9 8 new maps AND its own gmst_map (P7+P9 both added gmst_map — must end with exactly one)
- viewer ai.rs: P8 rewrite (schedule gating, sections, Must Complete) + P9 condition-subject population
- fo3_script quest.rs: P6 pub snapshot fields (cfdafa0)

## Known issue (NOT mine to fix)
- Viewer test `streaming_cycles_over_real_data_return_to_baseline` intermittently hangs (separate fix lane owns it). Verification runs may skip exactly that one named test if it hangs; every other test must run and pass. Any skip beyond that one = report, never silent.

## Work
1. Fetch all four branches into openfo3-int; merge into port/main; union resolutions preserving every phase's verified behaviour; re-run affected harness mode after each overlap resolution.
2. Verify: cargo test --workspace (expect ≈215+); harness esm (all types incl. CREA family, NAVM, PACK, RACE/AVIF/PERK/FACT/CLAS/EYES/HDPT/VTYP 0 err/0 drops), loadorder/vfs/context numbers hold, scda PASS, ctda-eval 65,688/0, pack-eval PASS, acre-merged 4,468/4,469.
3. Publish locally: fetch new port/main tip into A:\Project\OpenFallout3 (branch only, no checkout, no push). Canonical tree stays clean on port/staged-changeset.

## Log
- Read PLAN.md §3 (working method), INTEGRATION2-STATUS.md, PHASE6/7/8/9-STATUS.md.
- All 5 trees verified clean at expected tips (int abb0141 on port/main; p6 cfdafa0; p7 e95069f; p8 856a819; p9 1bd347d). Remotes p6–p9 added to openfo3-int and fetched; remote tips match status files exactly.
- Overlap map (git diff --name-only vs abb0141): Cargo.toml = P6∩P7 (workspace members); master.rs = P7∩P8∩P9; reader.rs = P7∩P9 (BOTH added read_gmst_map + master gmst_map — dedup to one); fo3_esm lib.rs = P8∩P9; records/mod.rs = P8∩P9; viewer ai.rs = P8∩P9 (P8 rewrite vs P9 subject population — hand-port); viewer main.rs = P8∩P9 (module registrations); quest.rs = P6 only; loader/actor.rs = P8 only.
- Harness plan: rebuild int1 (loadorder/vfs/context/esm-base), int2 (scda), int3 (ctda-eval), int4 (CREA family/NAVM/acre-merged) against merged tree; NEW int5 from diff-harness-p8 (PACK full consumed table + pack-eval), NEW int6 from diff-harness-p9 (character family esm). Pattern per round 2: robocopy + Cargo.toml path repoint to openfo3-int + cargo build --release.
- MERGE P6: clean, b4e41cc (new fo3_save crate + quest.rs pub fields).
- MERGE P7: conflict only in root Cargo.toml (workspace members) -> union (fo3_save + fo3_combat), fd8e779. cargo check -p fo3_esm/fo3_combat/fo3_save/fo3_script OK.
- MERGE P8: NO conflicts — master.rs auto-merge verified as a true union (P7 gmst/weapon/ammo maps + P8 globalize_package_refs def + call site all present), 69fa7c6. cargo check --workspace OK.
- MERGE P9: conflicts in master.rs / reader.rs / lib.rs / records/mod.rs / viewer ai.rs (main.rs auto-merged). Resolutions (all unions):
  - GMST seam (the deep one): P7 stored gmst_map as HashMap<String, GmstValue> with ORIGINAL-CASE edid keys; P9 stored HashMap<String, GmstRecord> with UPPERCASE keys, and its from_gmst queries uppercase literals while P7's CombatSettings queries mixed case. Unified: ONE map, HashMap<String, GmstValue>, reader inserts UPPERCASE-normalized keys (P9 key semantics + P7 value projection, empty-edid skipped). Adapted consumers: P9 actor_values::from_gmst now takes &HashMap<String, GmstValue> (matches on the value directly); P7 CombatSettings normalizes keys to uppercase in from_gmst_map/get/get_int/set so its mixed-case literals keep hitting. P9's duplicate reader::read_gmst_map (auto-merge had placed BOTH definitions) deleted.
  - master.rs: fields/loads/struct-literal/merge_part = union of P7 maps + P9's 8 character maps; single gmst field/load/merge loop (P7 form).
  - reader.rs: import union; read_character_maps + read_weapon_maps both kept.
  - records/mod.rs + lib.rs: export unions (P8 pack_data/pack_parse/pack_schedule + FLAG_* + ScheduleInstant; P9 perk + 8 record families).
  - viewer ai.rs: P8 structure kept (per-actor cond_ctx built once, schedule gating via package_runnable, Must Complete); P9's subject population ported INTO that cond_ctx (subject: actor_state::subject_for_base(master, state.base_form_id), faction_combat_reactions from master.build_faction_combat_reactions() built once per frame before the actor loop).
  - NOTE (self-inflicted, fixed): the first lib.rs splice used a regex that missed the CRLF `=======` separator and silently truncated lib.rs after the export block. Caught by cargo check (unclosed delimiter). Rebuilt lib.rs from the p9 branch blob + union export block; tails of all other resolved files verified intact (they were spliced after CRLF normalization).
- MERGE P9 committed: 84cf378. cargo check --workspace OK (only pre-existing warnings + P9's chargen/pipboy dead-code warnings, which are P9's own state-model scope). Removed one now-unused GmstRecord import from master.rs as part of the resolution.
- port/main after all four merges: abb0141 -> b4e41cc (P6) -> fd8e779 (P7) -> 69fa7c6 (P8) -> 84cf378 (P9). Tree clean.
- Verification started: harness copies int5 (from p8) + int6 (from p9) to be created; int1–int6 rebuilt against 84cf378; then cargo test --workspace + full harness battery.

## FINAL — INTEGRATION ROUND 3 COMPLETE
port/main tip: **84cf37886dc1d3a295ea3babd1a2fccdb4b9bf1b**
(abb0141 -> b4e41cc merge P6 -> fd8e779 merge P7 -> 69fa7c6 merge P8 -> 84cf378 merge P9)

### Verification on the integrated tree (all green, zero regressions vs phase numbers)
- cargo test --workspace: **EXIT=0 — 229 passed / 0 failed / 1 ignored** (the 1 ignored is a pre-existing fo3_render doctest ignore, animation.rs line 611 — not a skip introduced here). **No test was skipped by me**: the known-flaky viewer test `streaming_cycles_over_real_data_return_to_baseline` PASSED this run (viewer binary 31 passed in 368.27s; the test printed its ">60 seconds" notice and then ok). Per-suite: fo3_esm lib 42, fo3_combat 23 unit + 3 golden real-data, fo3_save 14 (9 unit + 5 roundtrip), fo3_script 52, fo3_viewer 31 (21 round-2 base + 3 P8 ai_tests + 7 P9), real-data integration suites 6+6+2 all ok. Expected ≈215+; actual 229.
  - The overlap adaptations are covered by the phases' own tests inside this run: P7's golden differential (299 weapons, paper-damage + VATS grids) passes through the case-normalized CombatSettings; P9's real_character_test passes through the adapted AvFormulaConstants::from_gmst(&HashMap<String, GmstValue>).
- cargo check --workspace: EXIT=0 (pre-existing warnings only).
- Harness copies int1–int6 all rebuilt against 84cf378 (int5 from diff-harness-p8, int6 from diff-harness-p9, path deps repointed to openfo3-int). Logs: staging\int3-*.log.
- loadorder: 932,168 walked / 930,306 unique / 1,862 overrides / 62 deleted (round-2 identical).
- vfs: 16/16 archives, 159,155 checked, 0 unresolved.
- context: model 8823->14177, script 1257->2303, quest 192->294, info 22327->28516, light 368->467, navm 7198->8407, pack single 3266 -> merged 4560 (all round-2 identical where applicable).
- esm (per type, all 6 ESMs): CREA 906, PROJ 97, EXPL 182, IPCT 110, IPDS 46, CSTY 57, BPTD 46, LVLC 119, RGDL 33, NAVM 8,750 — parse ERRORS 0 and drops 0 for every type. Base spots identical to round 2: GMST 561/0, LIGH 467/914, SOUN 2036/4624, QUST 298/9477, INFO 28607/167635, SCPT 2320/0 (ok/dropped).
- esm PACK (int5, P8's own consumed table): 4,567 records, 0 errors, **0 dropped** (pre-P8: 44,209 — the int4 harness's stale table still reports 44,209 against its own old table, as expected; int5 is authoritative for PACK).
- esm character family (int6, P9's own consumed table): RACE 30, AVIF 60, PERK 115, FACT 451, CLAS 55, EYES 12, HDPT 61, VTYP 131, NPC_ 2,736, HAIR 67 — 0 errors / 0 drops for every type (NPC_ drops 40,615 -> 0 holds on the integrated tree).
- scda: decode 9,992 ok / 0 err; opcode + call-fn mismatches 0; 38,703 statements; 9,216 modelled; 6,491 seam; UNKNOWN 0; SCDA DIFFERENTIAL: PASS.
- ctda-eval: 65,688 evaluated Ok, 0 parse failures, 0 UnsupportedFunction (0 fallback), 0 InvalidComparison, 130/130 indices, 0 census mismatches, 1,139 spot checks 0 failures.
- pack-eval: PASS — merged population 4,560; schedule sweep always 3,491 / windowed 1,069 / never 0; default-schedule violations 0; all reference categories resolved (locations 4,029/4,029, targets 795/795, topics 229/229, idle markers 103/103, idle collections 294/294, combat styles 19/19, 0 missing, 0 deleted winners); NPC->PACK links 9,727/9,746 both global and RAW (P8's globalization fix live); condition gating 2,933 packs, 0 evaluation errors; CG00 Dad ladder 5/10/25/45/85 all PASS; pack-eval failures: 0.
- acre-merged: ACRE total 4,469; resolved to CREA 4,468; to LVLC 0; missing (has NAME) 0; nameless 1 (BrokenSteel.esm) — target hit exactly.
- Process notes: two script-side false starts, both mine, neither a tree regression — (1) int1 esm first invoked with the Data directory instead of the file list (os error 5), re-run with the canonical `esm @esms` form, EXIT=0; (2) the harness esm mode defaults to GMST-only without --type, so int5/int6 were re-run per-type (PACK + 10 character types), all EXIT=0 with the numbers above.

### Published locally
- A:\Project\OpenFallout3: local branch port/main fast-forwarded abb0141 -> 84cf378 by fetch from openfo3-int. Canonical tree NOT checked out (still port/staged-changeset @ f2ad34e, clean). NO push anywhere.
