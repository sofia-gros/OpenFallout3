# S2-BATCH-S003-NEXT19 — status: COMPLETE

- Lane: PC batch build/test + ledger flip for S003 NEXT19 slice (9 rows), Improvement #20 snapshot protocol. No tool result was flagged; no pushes, no GitHub writes.

## Snapshot verification (Improvement #20)
- PC via ssh-pc.sh, windowless. cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- In A:\Project\openfo3-s2-w01, `git archive adc5dcca5faad530139099d2c02b5f7efeaef471` → A:\tmp\s2snap-next19.tar → extracted into A:\tmp\s2snap-w01 (cleared first).
- Verification method: (1) tar SHA-256 = 9261241005A64951061360ADFCF09CA56A817B6F04C9248FB7AB9CE837E217CC, matching the implementation record's full-tree archive hash cited in the RA record; (2) extracted tree contains crates/fo3_esm/src/entry_state.rs; (3) git blob hash of the extracted entry_state.rs = ca6b4431581a6bbbf7e26aef8ce7c7a619c800a0, identical to the blob hash of that path in commit adc5dcc.
- Live w01 HEAD observation: HEAD = adc5dcca5faad530139099d2c02b5f7efeaef471 at lane start, mid-run and post-run; clean tree. HEAD did NOT move during this lane's run. (Note: TRIAD-FIX's status records that HEAD had earlier been 5fb684f and was amended to adc5dcc before this lane started.)

## Telemetry
- Before run: RAM used 28.6%, A: free 111.72 GB, C: free 32.38 GB, GPU temp ~36 °C.
- Mid-run: RAM used 30.0%, A: free 111.05 GB, C: free 32.38 GB.
- After run: RAM used 28.3%, A: free 111.01 GB, C: free 32.38 GB, GPU temp ~37 °C.
- No anomaly; run not stopped.

## Build / test in snapshot (A:\tmp\s2snap-w01, target A:\tmp\s2t-snap-w01, CARGO_BUILD_JOBS=3)
- cargo check -p fo3_esm: PASS (CHECK_EXIT=0).
- cargo test -p fo3_esm: TEST_EXIT=0. lib 180 passed / 0 failed. Integration 37 passed / 0 failed (environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2). Total 217/0 — exactly the expected counts for adc5dcc.

## UNPROVEN-MARKER GATE
- Grep of S2-RA-S003-NEXT19-STATUS.md for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named.
- Result: 2 hits, both covered by explicit NON-BLOCKING seam judgements with reasons; no blocking hit; all 9 rows flip-eligible.
  1. "modelled" (004539b0 row): "no observable difference within the modelled state" — covered by Seam 3, judged NON-BLOCKING (binary stores the identical (dword, word, dword) = (0, 0, 4) in both 004539b0/00453bb0).
  2. "unproven" (00454480/00454550 exclusion analysis): "the seam no longer rests on unproven stand-ins" — Seam 7 / exclusion analysis judged NON-BLOCKING on the stated basis that all four collaborators (0044ed00/0044ed20/0044ec70/0044ecb0) are now 合格 in ledger-S003 and were re-verified from the binary by the RA lane.

## RA binding warnings (recorded verbatim; NON-BLOCKING per RA; not acted on by this lane)
1. Seam 4 (004539d0): "NON-BLOCKING WITH A BINDING CONDITION: the callees are NOT the same operation inside. Independently verified: 0x454890 writes a 4-byte value chunk (bswap under the swap flag, then 0x4548c0 with size 4), while 0x455780 writes a chunk header with payload size word = 2 and the value as a WORD at +6 (plus its own swap-flag ushort bswap). The port's single FnMut(u32, i32) preserves the row's elements (conditions, order, tags, values — count zero-extended) and loses no information, because each tag uniquely identifies its callee; but the seam's implementor MUST dispatch on the tag to the two distinct binary callees (4-byte vs 2-byte payload). If a future implementor writes both through one width, the count chunk will be wrong — recorded here so the batch lane binds it correctly."
2. Seam 7 (00454550): "WITH ONE WARNING for 00454550: the binary's 0x44ecb0 is, by its own instructions, a difference predicate — it returns true at the first slot where this-item's vtable +0x0c call returns non-zero, or where this-item is null while the other item is non-null, and returns false only when all 0x26 slots pass. The port's name `snapshots_equal` and its test (an `a == b` closure) invert that intuition. The port code is a verbatim passthrough, so the row is element-exact only if the seam is bound to the real 0x44ecb0 semantics; a caller who binds a conventional equality function would invert the row's meaning. The batch/integration lane must bind the seam to the audited 0x44ecb0 port, not to a generic equality."

## Ledger flip (ledger-S003.tsv)
- At lane start the ledger showed 合格 = 463 (TRIAD-FIX not yet landed). Per brief, this lane waited; TRIAD-FIX then completed (its status: COMPLETE, built/tested at adc5dcc) and the ledger reached 467 before this flip.
- Flip list (exactly 9 rows, verdict → 合格, all 8 fields preserved, only the verdict field changed): 00452470, 00453570, 004539b0, 004539d0, 00453bb0, 00453dd0, 00453fa0, 00454480, 00454550.
- Ledger counts for this flip only (Improvement #13): pre-flip 合格 = 467 → post-flip 合格 = 476. Independently re-verified from disk after the write: 合格 476, flip rows 9/9 now 合格, every row still has exactly 8 fields.
