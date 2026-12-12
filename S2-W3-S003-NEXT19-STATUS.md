# S2-W3-S003-NEXT19 lane status

- Lane started 2026-12-05. Slice NEXT19 of the S003 chain (fo3_esm, worktree w01, branch port/s2-w01).
- OWNER PRE-AUTHORIZATION: git, builds and tests on this project's own worktrees via the PC SSH helper are pre-authorized, including reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. Key material off-limits; scp options inline and quoted. (No tool result flagged so far.)
- STACKING: base = NEXT17-FIX lane's commit on top of 3d9753b (NEXT18). At lane start PC HEAD = 3d9753b, clean tree; FIX status file had not yet recorded a hash. Polling; will NOT stack on 3d9753b underneath the FIX.

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing; landed tree also checked)
Canon file for all: src/f3staging/f3blk_00440000_o2.cpp. Frontier per NEXT18: 00452470 / 00452730 onward and the 00453570+ cluster. NOTE: most of 00452730–00453510 and 00453fe0–00454390 are already 合格 in the current ledger, and 00453510 is 現代化層 — the still-open frontier is much thinner than ~25 rows.
- 00452470 — 関数がない未実装 — candidate (free function: cast seam -> field at +4 of the cast result, else 0)
- 00452710 — 関数がない未実装 in ledger BUT ALREADY IMPLEMENTED in the landed tree (NEXT18 TwinDwordBlock::new in actor_base_accessors.rs) — flagged for coordinator/RA, NOT re-implemented
- 00453570 — 関数がない未実装 — candidate (both non-null: dst dword at +4 = src dword at +0x264 per binary)
- 00453590 — 関数がない未実装 — STOP (writes through the global scratch text object DAT_0106dcf8 — global singleton family)
- 00453630 — 関数がない未実装 — STOP (global registry lookup + global text lengths — global host chain)
- 00453760 — 関数がない未実装 — STOP (frees/resets the global scratch buffer DAT_0106dcf4 — global state)
- 004537a0 — 関数がない未実装 — STOP (tail-calls 00453590, the stopped global-scratch row)
- 004537b0 — 関数がない未実装 — STOP (assigns into the global scratch text DAT_0106dcf8)
- 00453800 — 関数がない未実装 — STOP (global scratch owner/text DAT_0106dcf4/dcf8 + file-scan chain)
- 00453960 — 関数がない未実装 — STOP (global blocked flag + global scratch text + calls stopped 00453800)
- 004539b0 — 関数がない未実装 — candidate (reset: dword +4 = 0, WORD +8 = 0 per binary, dword +0x0c = 4)
- 004539d0 — 関数がない未実装 — candidate (save: item at +4 -> chunk-write seam (tag 0x4d544945, item id at +0x0c); word count at +8 non-zero -> chunk-write seam (tag 0x544d4145, count))
- 00453bb0 — 関数がない未実装 — candidate (constructor: vtable install is type identity; dword +4 = 0, WORD +8 = 0 per binary, dword +0x0c = 4)
- 00453dd0 — 関数がない未実装 — candidate (flag bit 14 of dword +8 -> false; else self slot +0x2c call as seam, then owner check seam == 0)
- 00453e00 — 関数がない未実装 — STOP (global record buffer DAT_0106dd20 + zlib host-runtime compression — global/host-runtime sets)
- 00453fa0 — 関数がない未実装 — candidate (flag bit 14 of dword +8 -> false; bit 5 -> owner activate+refresh seams, true; else fallback virtual slot +0x28 as seam)
- 00454480 — 関数がない未実装 — candidate (snapshot-build seam from each side, then merge seam — binary: temp ctor 0044ed00 + init 0044ed20 per side, merge call 0044ec70)
- 00454550 — 関数がない未実装 — candidate (other null -> true; snapshot-build seam per side, equality seam — binary: 0044ed00/0044ed20 per side, compare call 0044ecb0)
- 00455a70 / 00455ef0 — 関数がない未実装 — STOP (destructor with global counters/singletons; factory via global type registry — global sets)
- Standing exclusions re-affirmed: intrusive node-surgery family, diagnostics-sink rows + dependents, spell-list family, host-runtime/save-stream/hash-map sets, global singleton/player-chain rows, 00450980, 00450b40/b70/ba0, 00450ce0–00450e10 stream set.

## Slice choice (recorded BEFORE writing code)
9 rows: 00452470, 00453570, 004539b0, 004539d0, 00453bb0, 00453dd0, 00453fa0, 00454480, 00454550.
Port target: new module crates/fo3_esm/src/container_snapshots.rs + lib.rs registration (sibling pattern of NEXT17/NEXT18 modules). Slice is smaller than the ~25-row guide because the named frontier is mostly 合格 / global-stopped in the current ledger — recorded here per Improvement #10.

## Binary arbitration (own objdump of VM Fallout3.exe)
- 00452470 CONFIRMED: cast call with the trace's two type descriptors; result non-null -> return dword at result+4; else 0.
- 00453570 CONFIRMED (trace incomplete): dst null or src null -> nothing; else dst dword +4 = src dword at +0x264.
- 004539b0 CONFIRMED with correction: dword +4 = 0; WORD at +8 = 0 (trace's generic value08); dword +0x0c = 4.
- 004539d0 CONFIRMED: item pointer at +4; if present, chunk-write call (00454890) with tag 0x4d544945 and the item's dword at +0x0c; count = WORD at +8 (zero-extended); if non-zero, chunk-write call (00455780) with tag 0x544d4145 and the count.
- 00453bb0 CONFIRMED with correction: vtable dword = 0xdbccd8 (type identity); dword +4 = 0; WORD at +8 = 0; dword +0x0c = 4.
- 00453dd0 CONFIRMED: dword at +8 >> 14 & 1 -> return false; else call own vtable slot +0x2c (no explicit args), then owner call 00448900(this); return (result == 0).
- 00453fa0 CONFIRMED: dword at +8: bit 14 -> false; bit 5 -> owner calls 00448860(this) then 004479b0(), return true; else tail-jump own vtable slot +0x28 with the owner argument.
- 00454480 CONFIRMED structurally: two stack snapshots, each constructed (0044ed00) then initialised from one side (0044ed20 with this / with other — note the binary passes the OTHER side's stored owner pointer as the second snapshot's source), then merge (0044ec70) of the second into the first; snapshots destroyed after.
- 00454550 CONFIRMED structurally: other null -> true (before any snapshot work); snapshots built as in 00454480; result = equality call 0044ecb0(first, &second).

## COMMIT (recorded immediately after committing, per Improvement #19)
- Base: 1e5326ca55e5f505ad8014971f972ec9acf22f94 (NEXT17-FIX, parent 3d9753b NEXT18), verified HEAD + clean tree on PC before coding; no rustc process running on the PC immediately before the commit (one idle cargo.exe shell, no rustc / no test binaries).
- First commit 5fb684f57b9d5e9eaa3da93c65d34fc89c0a83c3; its VM verification caught one borrow error in a test (two &mut closures over one Vec in the activate test) — fixed with a RefCell and the commit was amended in place while still local-only.
- **FINAL commit: adc5dcca5faad530139099d2c02b5f7efeaef471** on port/s2-w01, local only, no push. 2 files, 282 insertions: new crates/fo3_esm/src/entry_state.rs + lib.rs +1 registration line.
- Rows in this commit: 00452470, 00453570, 004539b0, 004539d0, 00453bb0, 00453dd0, 00453fa0, 00454480, 00454550.
- Baseline at base (per FIX lane): lib 173 passed / 0 failed; integration 37; total 210. VM full-suite verification of adc5dcc follows.

## Final report (2026-12-05)
- DONE: final commit adc5dcca5faad530139099d2c02b5f7efeaef471 on port/s2-w01 (parent 1e5326c NEXT17-FIX, local only, no push). New crates/fo3_esm/src/entry_state.rs + lib.rs +1 registration line; 282 insertions, 0 deletions. PC tree clean after commit.
- VM verification (git archive of adc5dcc, SHA-256 92612410...; flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next19/verify-target, cargo/rustc 1.99.1): FULL cargo test -p fo3_esm PASS — lib 180 passed / 0 failed (base 173 + 7 new), integration 9+1+6+8+5+6+2 = 37 passed / 0 failed, doc-tests 0. Total 217 passed / 0 failed, like-for-like vs the FIX lane's base counts. Warnings: the same 2 pre-existing lib warnings; none in the new file. No PC build/test run by this lane.
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches (the two chunk tags are data constants, not identifiers).
- Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (9 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 00452470 | cast_field_value (cast seam -> dword at result +4, else 0) |
| 00453570 | copy_wide_value (both present: target dword = source dword at +0x264) |
| 004539b0 | CountedBlock::reset (dword +4 = 0, word +8 = 0, dword +0x0c = 4) |
| 004539d0 | EntrySaveBlock::save (item -> tag 0x4d544945 with the item id; word count non-zero -> tag 0x544d4145) |
| 00453bb0 | CountedBlock::new (same 0 / 0 / 4 triple; vtable install is type identity) |
| 00453dd0 | FlaggedEntry::passes_owner_check (bit 14 -> false; own slot seam; owner check == 0) |
| 00453fa0 | FlaggedEntry::activate_or_fallback (bit 14 -> false; bit 5 -> owner activate + refresh seams, true; else fallback seam) |
| 00454480 | merge_snapshots (caller-built per-side snapshots; merge seam folds the second into the first) |
| 00454550 | snapshots_equal (missing other -> true; else equality seam over the snapshots) |

## STOPPED/SKIPPED this slice
00452710 (already implemented in tree — NEXT18 TwinDwordBlock::new; flagged for RA), 00453590 / 00453760 / 004537a0 / 004537b0 / 00453800 / 00453960 (global scratch owner/text family), 00453630 (global registry lookup), 00453e00 (global record buffer + zlib host runtime), 00455a70 / 00455ef0 (global destructor / factory), plus all standing exclusions.

## Seams / modelled points (for the re-audit lane)
1. 00452470: the RTTI cast is a single closure returning the result's +4 dword on success.
2. 00453570: the source's field offset (+0x264) is encoded in WideValueSource::wide_value; null-ness of both sides is Option.
3. 004539b0/00453bb0 share CountedBlock because the binary stores the identical layout (dword, word, dword) and values in both.
4. 004539d0: the two chunk-write callees (00454890 / 00455780) are one write seam distinguished by tag; the item is carried as its identifier (read at item +0x0c in the binary).
5. 00453dd0: the own vtable slot +0x2c call is the refresh seam (no explicit arguments in the binary); the owner call result is compared to 0.
6. 00453fa0: owner calls 00448860/004479b0 are the activate/refresh seams; the fallback is the tail-called vtable slot +0x28 as a closure.
7. 00454480/00454550: the snapshot construction (temp ctor + per-side init) and the merge/equality callees are seams; the snapshots are generic caller-built values. In 00454480 the binary initialises the second snapshot from the OTHER side's stored owner pointer — the port leaves snapshot construction to the caller, so this nuance lives at the seam.

## Next frontier
- The 00453570+ cluster's remaining open rows are the stopped global-scratch family (00453590–00453960 chain), 00453630, 00453e00 — they need the global scratch text/owner objects modelled first, or stay excluded.
- Further 未実装 rows in ledger order after this cluster: 00454480/00454550 done here; next are 00455a70 (stopped, global), 00455ef0 (stopped, global), then 00456040, 004567b0, 004571a0, 00457270, 004573b0, 00457430 (verdicts to be re-read per Improvement #10).
