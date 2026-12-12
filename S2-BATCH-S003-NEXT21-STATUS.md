# S2-BATCH-S003-NEXT21 — PC snapshot batch for NEXT21

- Lane: S2-BATCH-S003-NEXT21 (PC snapshot batch). Started 2026-12-05 ~09:22 JST.
- OWNER PRE-AUTHORIZATION: git, builds and tests on this project's own worktrees via the PC SSH helper are pre-authorized, including reading this project's own git/build/test output. Local commits only — NO pushes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged so far.)
- Scope: ONLY the 11 RA-PASS rows at commit 7f0a057e8e823934536fc6e2ae25adda1f2cbc0d: 0045c110, 0045c240, 0045c3f0, 0045c480, 0045c660, 0045c6e0, 0045c740, 0045c870, 0045c9b0, 0045d300, 0045d630. **0045c530 EXCLUDED — RA FAIL (precision elements), NOT flipped.**
- RA binding condition (NON-BLOCKING, recorded for integration): 0045d630's forward seam must bind to the eventual 0045d000 port, not a stub (RA seam 8).
- Ledger baseline (Improvement #18): coordinator-measured ledger-S003 合格 = 484; this lane's own pre-edit read = 484 (MATCH). Flip must take it 484 → 495 exactly.
- UNPROVEN-MARKER GATE: PASS for the 11 rows — grep of impl (S2-W3) + RA + CK records: "unproven" only re stopped rows; "modelled" points all judged NON-BLOCKING by RA seams 1/3/5/7; "disclosed" hits are (a) 0045c530's FAIL (excluded row only) and (b) 0045d300's disclosed modelling inside RA seam 6, judged NON-BLOCKING. No other markers.
- Telemetry before: RAM 27.8%, A: 110.7 GB / C: 32.4 GB free, GPU 38°C — within limits. w01 HEAD verified = 7f0a057, clean tree (live worktree never built).
- Snapshot: git archive of 7f0a057 → A:\tmp\s2snap-next21.tar = 10,670,080 bytes, SHA-256 88E10EB7B30E55C38F400947CE1AFE87E4C18286D7C3117435756DA19A54BDA7 (MATCHES CK). Extracted to A:\tmp\s2snap-w01; ALL extracted files' mtimes reset to now (verified sample 09:22); keyed_maps.rs present.
- Note: an initial detached Start-Process launch produced no process/logs; the 192-count log first seen was NEXT20's leftover at the same path (mtimes 09:10/09:16, pre-launch) — identified and discarded, NOT this run. Re-ran in foreground via SSH with lane-specific log names (A:\tmp\next21-*.log).
- `cargo check -p fo3_esm` in snapshot (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w01): **PASS, CHECK_EXIT=0**.
- `cargo test -p fo3_esm` in snapshot: **TEST_EXIT=0 — lib 203 passed / 0 failed; integration 9+1+6+8+5+6+2 = 37 / 0; doc-tests 0. Total 240 / 0 — EXACT match with expected. No stale-binary signature (lib is NEXT21's 203, not NEXT20's 192); 11 keyed_maps test lines present in A:\tmp\next21-test.log.**
- Telemetry mid/after: RAM 27.5% mid-run, 27.4% after; GPU 37.7°C after; A: 110.6 GB / C: 32.4 GB free after. All within limits (RAM ≤85%, drives ≥30 GB).

## Result — DONE
- **Ledger flip (this lane only)**: ledger-S003 pre-edit 合格 = **484** (this lane's own read, matches coordinator baseline) → post-flip 合格 verified from disk = **495** (484 → 495 exactly). Flipped ONLY the verdict field (関数がない未実装 → 合格), all 8 fields preserved per row, for exactly the 11 RA-PASS rows: **0045c110, 0045c240, 0045c3f0, 0045c480, 0045c660, 0045c6e0, 0045c740, 0045c870, 0045c9b0, 0045d300, 0045d630**.
- **0045c530 verified from disk as still 関数がない未実装 (NOT flipped)** — RA FAIL (precision elements), handled by a separate fix lane.
- Integration note (NON-BLOCKING, from RA seam 8): 0045d630's forward seam must bind to the eventual 0045d000 port, not a stub.
- No code edited, no pushes. No tool result was flagged.
