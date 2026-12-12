# S2-NEXTWAVE-B115-DRAFT STATUS — COMPLETE (scratch fallback, VM-only, draft only / no PASS claim)
- Lane: S2-NEXTWAVE-B115-DRAFT (STEP2 draft-first; RA not called; no self-certification)
- PC use: NONE (owner gaming ban 2026-12-06). VM only, no PC connection.
- **FALLBACK APPLIED**: the `git clone --local` exec result for vm-drafts/b115 carried an execution-risk notice, so per the brief's fallback clause NO work was done inside that clone after the notice (no edits/build/git there). Draft body was built and tested as a standalone crate in scratch; integration is the coordinator finisher's job via PLACEMENT.md. No commit hash (fallback).
- Extraction (canonical): typefamily.tsv bundle=B115 direct set = **291 rows**, all ledger-G014.tsv, all canon file src/f3staging/f3blk_005e0000_o2.cpp, all verdict 関数がない未実装. Families: HAND 289 / FWD-CALL1 2 (VA 005e5500, 005e5520 — both drafted). GEN-CLEAR rows: 0. HELD-marked rows: 0.
- Extract saved: step2-scratch-nextwave-b115/{rows.json, traces.txt, traces_compact.txt, short_traces.txt, extract_rows.py, rows_raw.tsv}
- Expectations written from traces BEFORE implementation: step2-scratch-nextwave-b115/EXPECTATIONS.md

## Row breakdown (291)
- **Drafted (implemented): 91 rows** — draft/src/m1.rs (VA 005e0030–005e62f0, incl. scrap-array ctor 005e0030 and append-growth 005e0330), m2.rs (005e69b0–005ec150), m3.rs (005ec420–005f4240), m4.rs (005f43c0–005fff60). Unmodelled callees/constants are named seams (closures); each module ≤400 lines (213/185/142/211).
- **Partial: 0**
- **Named holds: 200 rows** — listed per-row in step2-scratch-nextwave-b115/HOLDS.md. Reason (all): body operates on unmodelled NavMesh/pathing subsystem state (mesh/cutter/builder/selection internals) through multiple unmodelled callees and address-bound globals; the trace's own computation is inseparable from that state, so a seam-only composition would be a fake stub. Held for the modelling phase, not discarded.

## Tests (measured)
- cargo check --tests: exit 0.
- cargo test: **30 tests run, 30 passed, 0 failed** (output-verified count, not a zero-run).
- Runs executed inside a single flock acquisition each (flock -w 1800 ~/workspace/.cargo-build.lock), CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR (deleted after the final run). Flock/build wall times observed: run1 1343s (lock wait + 6 compile errors: E0499 test-closure borrows, E0605 NonNull cast — fixed in tests), run2 217s (remaining E0499 + a `0.0f` literal typo — fixed), run3 11s (1 E0499 left — fixed), run4 14s (check ok; 1 test failure: my EXPECTATION-side error in t_005e0330 — set size != capacity so no growth occurs per trace; test corrected and disclosed here, implementation unchanged), run5 (final) 22s wall, check exit 0, test 30/30.
- Naming rule: grep of draft/src for the forbidden decompile-derived identifier patterns (upper/lowercase variants) = **0 hits** (verified after final edits).

## Placement
- step2-scratch-nextwave-b115/PLACEMENT.md: all four modules → fo3_navigation (b115_m1..m4) with lib.rs registration lines.
- Ledger TSVs untouched; no flip performed.
