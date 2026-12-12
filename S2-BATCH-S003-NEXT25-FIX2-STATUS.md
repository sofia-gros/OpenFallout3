# S2-BATCH-S003-NEXT25-FIX2 — PC BATCH (build/test + ledger flip)

- Row: 00448d10 only
- Commit: 41ee789a85925a1255052802c7be29ec86af1018
- PC worktree: A:\Project\openfo3-s2-w01 (branch port/s2-w01), crate fo3_esm
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S003.tsv
- Scratch: ~/workspace/openfallout3/step2-scratch-batch-next25fix2/
- Started: 2026-12-05 10:36 JST

## Baseline
- Coordinator-measured baseline: 532 合格
- Own pre-edit read: 532 合格 (awk field5 count) — MATCHES, flip permitted
- Row 00448d10 pre-flip: field5 = 関数がない未実装, 8 fields, line 68

## Unproven-marker gate
- Grepped FIX2 RA + FIX2 CK + FIX2 implementation (W3) records for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named
- Hits: only in RA record — section heading "Unproven-marker gate" and its PASS text: "every element ... is proven from THIS lane's own objdump of the real exe ... No unproven element remains."
- Reasoning: markers in ORIGINAL RA describing PRE-FIX defect are historical; gate question is whether FIX2 records prove the FIXED shape. They do: RA PASS with own disassembly (failure edge xor eax,eax; jmp 0x448d4d, all 9 failure-path elements MATCH), CK PASS 284/0. The word "unproven" appears only negated in the PASS gate statement, not as a caveat touching 00448d10's fixed shape.
- GATE RESULT: PASS — no blocking marker.

## Stages
- [x] Status created, baseline verified, gate done
- [x] Telemetry before: RAM 29.2% used (≤85% OK), A: 110.1 GB free, C: 34.4 GB free (≥30 OK), GPU temp ~37C
- [x] Snapshot archive + mtime reset + check/test — DONE: check exit 0, test 284/0 (details below). Ran ~10:40–10:46 JST via A:\tmp\s2-batch-next25fix2.cmd, logs A:\tmp\s2-batch-next25fix2-check.log / -test.log
  - Snapshot: git archive of named commit 41ee789 (NOT live worktree; PC HEAD verified = 41ee789 at archive time), extracted to A:\tmp\s2snap-w01, 407 files
  - Archive SHA-256: d62b69565abb55ebbde0b4b27bd6e5fd5c5e009c472d09875a1958904184590d — MATCHES CK record
  - Mtime reset: ALL extracted files reset to now after extraction (MTIME_RESET_DONE confirmed)
- [x] Telemetry mid-batch: RAM 30.5% used, A: 110.0 GB free, C: 34.4 GB free — all within limits
- [x] Flip + recount — DONE

## Build/test results (PC snapshot, this lane)
- Snapshot dir A:\tmp\s2snap-w01, target A:\tmp\s2t-snap-w01, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless over SSH, driver A:\tmp\s2-batch-next25fix2.cmd
- cargo check -p fo3_esm: CHECK_EXIT=0 (2 pre-existing lib warnings + manifest unused-dependency warning)
- cargo test -p fo3_esm: TEST_EXIT=0
  - lib: 247 passed / 0 failed (NOT 251 — no stale pre-dedup shape)
  - integration: 37 passed / 0 failed (9+1+6+8+5+6+2)
  - doc: 0
  - total: 284 / 0 — matches CK tripwire exactly
- Row's zero-key test present by name in log and ok: `file_state::tests::copy_loads_the_header_first_when_the_key_is_zero ... ok` (the test whose failure-half assertions were rewritten in FIX2)
- Logs: A:\tmp\s2-batch-next25fix2-check.log / -test.log; local copies in scratch

## Flip
- Flip list (this lane only): 00448d10 — field 5 関数がない未実装 → 合格, all 8 fields and row order preserved (line 68, NF=8 verified post-flip)
- Ledger-S003 pre-count: 532 合格
- Ledger-S003 post-count (re-counted from disk): 533 合格 — delta +1, exactly as expected

## Verdict
BATCH PASS + FLIP DONE for 00448d10 at 41ee789a85925a1255052802c7be29ec86af1018.
