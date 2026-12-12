# S2-WV-B26 STATUS (draft lane, f3blk_00560000_o2.cpp, wave-B-26, ledger-S010)

- Started 2026-12-07 09:02 JST lane WV-B26 (draft-only; no flip). Same lane/role as WV-B11.
- Candidates: 187 rows (185 VA + 2 no-VA data rows, ledger-S010 lines 427/428).
- Clone: vm-drafts/wv-b26 (HEAD da77641, branch wv-b26, clean — coordinator-confirmed).
- Landed check: DONE. Sources: (A) all step2-scratch-*/drafted.tsv (0 hits), (B) vm-drafts git logs (0 hits), (C) STEP2-STATUS.md + S2-*-STATUS.md (31 VA mentions), PLUS per-lane verification: NEXTWAVE-B126 rows.tsv minus holds.tsv, REATK-R3/R4 status lists, UNLOCK-DELDTOR final results, MECH-SHORT4 implemented code. landed_va_from_scratch_tsv.tsv NOT used (known false-positive source).
- Already landed: 77 rows — NEXTWAVE-B126 54, REATK-R3 9, REATK-R4 11, UNLOCK-DELDTOR 2 (0056b480 core, 0056b760 full), MECH-SHORT4 1 (005685e0). Detail: step2-scratch-wv-b26/excluded_landed.tsv.
- Prior ruling recorded BEFORE drafting (duplicate/prior-adjudication rule): 0057e780 was returned as a named hold by REATK-R3 (allocation guard + construction + NiPointer assignment + vtable Attach bundled in one body, plus a null-created dereference path). It is NOT counted as landed; it stays a target of this wave and will be re-examined — if it still cannot be drafted faithfully it becomes a named hold here too, citing the R3 ruling. Also noted: 0056b700 is a Havok core that UNLOCK-DELDTOR deliberately left as a seam under the modernization-layer adjudication (its shell rows only); the function itself was not implemented, so it remains a target.
- Confirmed targets: 110 rows (108 VA + 2 no-VA data rows) — step2-scratch-wv-b26/targets.tsv.
- Module convention (Window 137): scratch modules live under src/wv_b26/ from the start; cross-module paths written as crate::wv_b26:: from the beginning (no FIN path rewrite).

## Wave complete (2026-12-07)

- Drafting: 107 of 108 VA targets drafted in scratch crate
  `step2-scratch-wv-b26/crate/` (modules `wv_b26::m01`..`m08`), each
  body read from the canon file and reproduced trace-faithfully with
  closure/trait seams for unported callees and globals.
- Scratch verification: `cargo check` clean; scratch `cargo test`
  15 trace tests passed / 0 failed.
- Named holds (3): 0057e780 (prior REATK-R3 adjudication, see
  `step2-scratch-wv-b26/named_holds.tsv`) and the two no-VA data rows
  at ledger-S010 lines 427 and 428.
- FIN placement: single commit **3ea83ff** in clone
  `vm-drafts/wv-b26` (branch wv-b26) — module files copied
  byte-identical from the scratch crate (cmp verified), `pub mod
  wv_b26;` appended to `crates/fo3_gamebryo_core/src/lib.rs`, trace
  tests placed at `crates/fo3_gamebryo_core/tests/wv_b26_trace_tests.rs`
  with the use-path prefix rewritten. No adjustment commit was needed.
- Scoped test (once, flock + private CARGO_TARGET_DIR under the
  scratch dir): `cargo test -p fo3_gamebryo_core` —
  **1028 passed / 0 failed** (1013 lib + 15 trace).
- Cleanup: both private target dirs (scratch crate target and
  fin-target) deleted; clone verified clean after the commit.
- Identifier rule: grep for decompiler identifiers over the placed
  code and tests = 0.
- Count check: candidates 187 = already landed 77 + targets 110;
  targets 110 = drafted 107 + named holds 3. Both equations balance
  with no discrepancy.
