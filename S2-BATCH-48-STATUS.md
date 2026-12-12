# S2-BATCH-48 — PC batch verification+flip, S003-NEXT13 (23 rows) — DONE

- Worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD verified 2172e7bcc90c3250b8fe3ba59ef5f101733506ce (git log/status on PC: HEAD exact, tree clean).
- Crate: fo3_esm. cargo = C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=5, private target dir A:\tmp\s2t-w01, ONE slot.
- Telemetry PRE (2026-12-05 ~06:30 JST): MEM_USED_PCT=27.2; GPU 37 C / ~29 W / 0% util (nvidia-smi "37, 29, 0 %" — rendered "37.29, [N/A], 0 %" in raw output); C_FREE_GB=32.4 (>=30 floor OK); A_FREE_GB=109.1.
- Telemetry MID/POST (after test re-run): MEM_USED_PCT=27.2; GPU 36 C; C_FREE_GB=32.4; A_FREE_GB=109.1. No anomalies (no WHEA/driver reset/job deaths). Concurrency stayed 1 slot throughout.
- cargo check -p fo3_esm: exit 0 (CHECK_EXIT=0). Warnings only: 2 pre-existing lib warnings + 1 manifest warning (unused dependency thiserror) — no errors.
- cargo test -p fo3_esm: exit 0 (TEST_EXIT=0). Suites: 73 + 9 + 1 + 6 + 8 + 5 + 6 + 2 + 0 = **110 passed / 0 failed** — matches the stated baseline 110/0 exactly. (First run's tail-truncated output showed only the last suites; a second summary-filtered run on the warm target produced the full per-suite counts above.)
- UNPROVEN-MARKER GATE: grep of S2-RA-S003-NEXT13-STATUS.md for unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named — hits ONLY at lines 51/53/56/57, all inside the NOT-PASS sections for 00448830 and 0044a250. No marker against any of the 23 flip rows; the RA enumerates all 23 as PASS row by row. GATE PASS.
- FLIP: ledger-S003.tsv verdict column only, 23 rows flipped to 合格. Pre-flip 合格 count 310 (expected 310), post-flip 333 — increase exactly +23 (expected 333).
- Flipped: 00442150, 00442880, 00446e20, 00446e40, 00446e50, 00446e90, 00446eb0, 00446f10, 00446f20, 00446f30, 00446f50, 00446f60, 00446f80, 004470d0, 00447100, 00447200, 00447220, 00447230, 00447350, 004475c0, 00447620, 004487d0, 00449ee0.
- NOT flipped (verified still 関数がない未実装 in ledger): 00448830 (short-read overwrite divergence + helper count contract unestablished), 0044a250 (_ftol2 dispatch — cvttsd2si truncation vs port's round-to-nearest-even). Fix lane follows per brief.
- STEP2-STATUS.md: per-batch entry appended (batch id, worktree/HEAD, crate, flipped addresses, ledger pre/post counts, build/test result) — no cumulative total written, per TOTALS RULE.
- No worktree edits, no implementation changes, no pushes/GitHub writes. No tool result was flagged in this lane.
