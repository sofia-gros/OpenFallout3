# S2-RA-17 STATUS — independent re-audit of ONE row: 008a51a0 (register_callback_list)

Lane: RA-17 (independent re-audit; did NOT implement or fix this code — judge ≠ implementer).
File: src/generated/crt_callback_status_o2_variant.cpp (ledger-G076). Final form judged: commit **e046890** in clone ~/workspace/openfallout3/vm-drafts/vv-18 (branch nextwave-b058-draft), file crates/fo3_gamebryo_core/src/b058_crt_callbacks.rs, fn `register_callback_list`.
Date: 2026-12-07.

## ⚠ Execution-risk flag (noted, not stopped)
An exec result during my fresh-clone setup (git clone --local from vv-18 → vm-drafts/ra-17) was flagged by an execution-risk check. Per owner pre-authorization (2026-12-07 14:57 JST, builds/tests/git on this project's worktrees pre-approved) and standing rule 2026-11-26, I noted the flag here and continued. No content outside this project's own clones was touched.

## Canon element-v1 trace (read by RA-17 personally)
Canon: f3_decomp/src/generated/crt_callback_status_o2_variant.cpp, FUN_00a2ad80, lines 7264–7288. Ledger-G076 row 008a51a0 (line 13 of ledger-G076.tsv) canon trace agrees with the canon body element-for-element (no truncation).

| # | Canon element |
|---|---|
| 1 | IF (g_A2AD80Initialized) → RET 0 |
| 2 | ASN g_A2AD80Initialized = true |
| 3 | ASN Callback0 = 0 |
| 4 | ASN Callback1 = 0 |
| 5 | ASN Callback2 = 0 |
| 6 | ASN Callback3 = FUN_00a2abc0 |
| 7 | ASN Callback4 = FUN_00a2d690 |
| 8 | ASN Callback5 = FUN_00a2ab10 |
| 9 | ASN Callback6 = FUN_00a2ab40 |
| 10 | ASN Callback7 = FUN_00a2a600 |
| 11 | **ASN g_A2AD80Flags = 0x14 — BETWEEN Callback7 and Callback8** |
| 12 | ASN Callback8 = FUN_00a2ab90 |
| 13 | ASN Callback9 = FUN_00a2d680 |
| 14 | ASN Callback10 = FUN_00a2d670 |
| 15 | ASN Callback11 = FUN_00a2ac30 |
| 16 | RET 1 |

## Port element-v1 trace (final form @ e046890, register_callback_list, b058_crt_callbacks.rs:266–289)

| # | Port element | ↔ Canon |
|---|---|---|
| 1 | `if r.registered { return 0; }` | = #1 guard check / return 0 ✓ |
| 2 | `r.registered = true;` | = #2 guard set, immediately after guard ✓ |
| 3–5 | `list_callbacks = vec![None, None, None, …]` (entries 0–2) | = #3–5 Callback0–2 = 0 ✓ |
| 6 | entry 3 = `Some("op_2abc0")` | = #6 FUN_00a2abc0 ✓ |
| 7 | entry 4 = `Some("op_2d690")` | = #7 FUN_00a2d690 ✓ |
| 8 | entry 5 = `Some("op_2ab10")` | = #8 FUN_00a2ab10 ✓ |
| 9 | entry 6 = `Some("op_2ab40")` | = #9 FUN_00a2ab40 ✓ |
| 10 | entry 7 = `Some("op_2a600")` | = #10 FUN_00a2a600 ✓ |
| 11 | `r.list_flags = 0x14;` — executed after the entries 0–7 vec assignment, BEFORE the extend | = #11 Flags=0x14 between Callback7 and Callback8 ✓ (this is the VV-18F fix; RA-17 confirmed the position in the final source and in the e046890 diff, which moves exactly this one write) |
| 12 | extend entry 8 = `Some("op_2ab90")` | = #12 FUN_00a2ab90 ✓ |
| 13 | extend entry 9 = `Some("op_2d680")` | = #13 FUN_00a2d680 ✓ |
| 14 | extend entry 10 = `Some("op_2d670")` | = #14 FUN_00a2d670 ✓ |
| 15 | extend entry 11 = `Some("op_2ac30")` | = #15 FUN_00a2ac30 ✓ |
| 16 | final expression `1` | = #16 RET 1 ✓ |

Notes (not differences): callback identities are carried as "op_XXXX" name labels, the same modeling used by all rows of this file (no decompiler identifiers in port code). The shared per-registry `registered` flag stands in for this row's own guard byte — same modeling note VV-18 recorded for the whole file; trace-equivalent for this row's guard check/set/return. `list_flags` is stored in a wider integer type than canon's byte; the written value 0x14 and its position are identical.

## Verdict: **PASS**
Every element — guard check/return, guard set position, Callback0–11 assignment order and identities, Flags=0x14 write position (between Callback7 and Callback8), return value 1 — matches canon in the final form @ e046890. No differing elements.

## Scoped test (run by RA-17 personally)
- Fresh local clone: `git clone --local` vv-18 → ~/workspace/openfallout3/vm-drafts/ra-17, checkout e046890.
- Command: `cargo test -p fo3_gamebryo_core --test b058_tests_b` under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=target-ra17 (deleted after the run), rustup 1.99.1 toolchain bin prepended to PATH.
- First attempt was SIGTERM-killed at ~880 s while queued behind another lane's flock-held build (near-zero CPU; not a test failure). Re-run completed cleanly.
- **Result: 4 passed; 0 failed; 0 ignored** (table_set_key_size, register_calls_recorded, register_once_only, all_registrars_return_one_then_zero), exit 0. Log: ~/workspace/openfallout3/ra17-test.log.

## Consequence
Row 008a51a0 now satisfies the VERIFICATION.md §4 flip gate: (a) independent element-level re-audit record = this file, (b) scoped test green (RA-17's own run, 4/4, in addition to VV-18F's), (c) judge (RA-17) ≠ implementer (B058 drafter) and ≠ fixer (VV-18F). Combined with VV-18's audit of the other 18 rows, **all 19 rows of ledger-G076 / crt_callback_status_o2_variant.cpp are flip-ready; the file is merge-ready.** No ledger edit, flip, or push performed by this lane.
