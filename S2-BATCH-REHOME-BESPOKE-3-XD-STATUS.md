# S2-BATCH-REHOME-BESPOKE-3-XD — STATUS (PC snapshot build/test + evidence re-point, NO ledger flips)

Lane: S2-BATCH-REHOME-BESPOKE-3-XD (PC batch lane, OpenFallout3 STEP 2)
Scope: re-point ONLY — 3 rows of ledger-S001 move their evidence basis from w27 to the int6 lineage @ 6a99620. NO ledger edits in this lane, under any circumstances.

## Rows (3, all class A per analysis)
- L345 0x40baf0 — w27 basis cd75122 (BESPOKE-3-FIX)
- L591 0x412450 — w27 basis da5c94a
- L480 0x40e170 — w27 basis da5c94a

## Chain
- Analysis: S2-REHOME-BESPOKE-3-ANALYSIS-STATUS.md — RE-HOME 22/25; XD slice = these 3 rows, all class A.
- Impl: S2-REHOME-BESPOKE-3-XD-STATUS.md — commit 6a99620b76a7382865284fc3c4afda640bb576e9 on branch port/s2-w48 (A:\Project\openfo3-s2-w48, parent int6 @ 2a273f9), extra_data.rs +92/−0, tests 262/0.
- RA: S2-RA-REHOME-BESPOKE-3-XD-STATUS.md — PASS 3/3 (§6.1 seam preserved; §6.2 FIX body carried; §6.3 ungated-remove pin proven by the wrapper's literal call target; §6.4 L591 followers↔chain correspondence CONFIRMED; type-20 test-control correction verified correct).
- CK: S2-CK-REHOME-BESPOKE-3-XD-STATUS.md — PASS (exit 0, no warnings in the changed file; blob f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf).

## TRIPWIRE
Snapshot cargo test -p fo3_gamebryo_core must show exactly 262 passed / 0 failed (259 post-INT-24 baseline + 3) AND all 3 BESPOKE-3 XD test names present in the log. 259 or any other count = stale-binary signature → STOP, record nothing further, diagnose.

## UNPROVEN-MARKER GATE — PASS
Grep of the RA record for unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named: 2 hits, both "modelled/modelling", both explicitly judged in the RA record itself:
1. L480 section: "The argument is modelled as the dword at source+0x2C, per the landed w27 modelling judged PASS by RA-B3" — pre-existing modelling, already judged PASS, re-stated by this RA.
2. Gate-marker summary: "No modelled/unproven items introduced by this slice: all three traces are binary-verified element-for-element above; the only modelling carried in is the pre-existing, already-judged L480 source-dword modelling (RA-B3 PASS) and the §6.1 seam precedent, both re-judged here."
Both hits are therefore NON-BLOCKING with reasons stated in the RA record. No unjudged hits. Gate passes.

## LEDGER VERIFICATION (read-only, no edits)
- ledger-S001.tsv: L345 VA 0x0040baf0 field 5 = 合格 ✓; L591 VA 0x00412450 field 5 = 合格 ✓; L480 VA 0x0040e170 field 5 = 合格 ✓ (verified by VA grep, file lines 345/591/480).
- Current 合格 count for ledger-S001: **473** (recounted from raw rows: awk field5==合格 → 473). This is the lower of the brief's expected 473/477 pair, i.e. the concurrent MGEF batch's +4 (if any) had not landed at read time; no delta to attribute beyond that. Nothing changed by this lane.

## SNAPSHOT BUILD/TEST (PC, Improvement #20 + hardening) — PASS
- Pre-run: w48 HEAD == 6a99620b76a7382865284fc3c4afda640bb576e9, clean tree, no other lane's w48 lock present; lane lock A:\tmp\s2snap-w48.lock-rhb3xd written beside the snapshot dir. Telemetry: RAM free 16,411 MB, A: 82.6 GB free, C: 32.6 GB free (both ≥ 30 GB floors), GPU 48 °C.
- Snapshot: `git archive -o` FILE form of 6a99620 → extracted to A:\tmp\s2snap-w48 (456 files), target A:\tmp\s2t-snap-w48; ALL extracted files' mtimes reset to now after extraction. Snapshot extra_data.rs git blob == f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf ✓ (matches CK).
- cargo check -p fo3_gamebryo_core: exit 0.
- cargo test -p fo3_gamebryo_core (CARGO_BUILD_JOBS=3): **262 passed / 0 failed** exactly — TRIPWIRE PASS (259 post-INT-24 baseline + 3). All 3 XD test names present and ok in the log:
  - extra_data::rehome_bespoke_xd_tests::mask_matches_type_14_payload_byte_tests_the_stored_byte ... ok
  - extra_data::rehome_bespoke_xd_tests::key_present_in_type_29_linked_list_walks_the_keys ... ok
  - extra_data::rehome_bespoke_xd_tests::remove_effect_types_for_flag_source_removes_in_order_and_gates_type_18 ... ok
- HEAD-stability: w48 HEAD re-verified == 6a99620 after the run, tree clean. Lane lock file removed on completion.

## RE-POINT RECORD
The 3 rows' evidence basis moves from w27 (L345 @ cd75122; L591/L480 @ da5c94a) to the int6 lineage @ **6a99620b76a7382865284fc3c4afda640bb576e9** (branch port/s2-w48, base int6 @ 2a273f9ae072ba94471b7d3d4e79415b330a966d), with the full evidence chain: S2-REHOME-BESPOKE-3-ANALYSIS-STATUS.md + S2-REHOME-BESPOKE-3-XD-STATUS.md (impl) + S2-RA-REHOME-BESPOKE-3-XD-STATUS.md (independent RA, PASS 3/3) + S2-CK-REHOME-BESPOKE-3-XD-STATUS.md (CK PASS) + this batch status (PC snapshot build/test PASS, fo3_gamebryo_core 262/0). This supersedes commits da5c94a (BESPOKE-3) and cd75122 (BESPOKE-3-FIX, for line 345) on port/s2-w27 as the evidence basis for ledger-S001 lines 345 (0x40baf0), 591 (0x412450) and 480 (0x40e170). The coordinator carries this into STEP2-STATUS.md. No ledger edits were made by this lane; ledger-S001 合格 count read as 473 (see ledger verification above).

## Stage log
- [x] Stage 0: status file written; chain records read; unproven-marker gate PASS (above); ledger verification done (473, all 3 rows 合格, VAs match).
- [x] Stage 1: PC snapshot build/test PASS (262/0, tripwire satisfied); HEAD stability re-verified; lock removed. DONE.
- Flags: none in this lane. No tool result was flagged.
