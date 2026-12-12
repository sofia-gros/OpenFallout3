# S2-W3-S003-NEXT24 lane status

- Lane started 2026-12-05 09:48 JST. Slice NEXT24 of the S003 chain (fo3_esm, worktree A:\Project\openfo3-s2-w01 PC, branch port/s2-w01).
- OWNER PRE-AUTHORIZATION: git, builds and tests on this project's own worktrees via the PC SSH helper are pre-authorized, including reading this project's own git/build/test output. Local commits only — NO pushes. Key material off-limits; scp options inline and quoted.
- Chain state (verified from PC git log): HEAD = 96e656f156dae3e2d8d3db99bc2051fad693c582 (NEXT23), parent 63596b7 (NEXT21-FIX). No NEXT22-FIX commit present on the branch yet — this lane stacks on 96e656f and records it as parent. NEXT23 baseline: lib 231/0, integration 37/0 (total 268).
- Standing exclusions (from NEXT18–NEXT23 status files): spell-list family 0045aa10–0045b6e0 and the 0045aab0–0045b4b0 cluster, diagnostics-sink rows + dependents, global scratch owner/text family (00453590–00453960, 00453630, 00453e00), global save/load stream set (00450ce0–00450e10), TESFile stream bodies 00448b50/00448f60/004490f0 with OS error formatting, 00442b60, 00455a70/00455ef0, 00456040, plus all earlier NEXT slices' stopped sets (incl. NEXT22's 0045dfc0/0045e890/0045edf0, 0045e360/0045e4c0, 0045f400, 0045fd30/0045feb0, 0045d000).

## Candidate verdicts (BEFORE coding, from CURRENT ledger-S003; landed-tree check pending)
- 00449cf0 — 関数がない未実装 — CANDIDATE: if member non-null, call the already-合格 tag-write row (00454890) with a fixed tag and the member's field.
- 00449e50 — 関数がない未実装 — CANDIDATE: same shape, different fixed tag.
- 00449e40 — 関数がない未実装 — CANDIDATE: constructor, member field zeroed (type identity install is the port's own type).
- 00449f10 — 関数がない未実装 — CANDIDATE: same constructor shape, sibling type.
- 00449d10 — 関数がない未実装 — CANDIDATE: runtime cast (seam); on success copy the target's value field into own field.
- 00449e70 — 関数がない未実装 — CANDIDATE: same cast-copy shape, sibling cast descriptor.
- 00449d40 — 関数がない未実装 — CANDIDATE: cast (seam); null -> true; else compare own field at +4 against target's field at +4.
- 00449ea0 — 関数がない未実装 — CANDIDATE: cast (seam); null -> true; else compare target field at +4 against own field at +4.
- 00447550 — 関数がない未実装 — CANDIDATE: counted write wrapper over a member sink (write callee as seam); partial write sets the error field to 10, reports, returns 10; otherwise clears the error field and returns 0.
- 004479b0 — 関数がない未実装 — CANDIDATE (depends on 00447550 landing in this slice): snapshot own value into the embedded record, bump counter, slot call, then the counted write of the record. Full trace/binary proof required; STOP if any element is not provable.
STOP stands: everything in the standing exclusions above, plus 00449c50 (global thread-owner chain), 00449cb0 (global one-shot flag), 00448b50/00448f60/004490f0, 00442b60, 00448da0 (collaborator is the stopped 00448b50).

## COMMIT (recorded immediately after committing, per Improvement #19)
- **Commit: 86d9f92** on port/s2-w01 (parent f18ad65 NEXT22-FIX — that FIX commit landed on top of 96e656f while this lane worked, and this slice stacks on it; the FIX touches only animation_dispatch.rs, no overlap with this slice's files). Local only, no push. 2 files, 376 insertions: new crates/fo3_esm/src/tagged_holders.rs, lib.rs +1 registration line.
- Rows in this commit: 00449cf0, 00449e50, 00449e40, 00449f10, 00449d10, 00449e70, 00449d40, 00449ea0, 00447550, 004479b0.
- Before editing the PC tree: PC process check found one cargo.exe (PID 13540) whose child test binary runs from A:\tmp\s2t-snap-w01\ — a batch lane's SNAPSHOT tree, not the w01 worktree; no rustc against w01. Not a blocker.
- Transferred files SHA-256-verified on the PC before the commit (tagged_holders.rs c4c42a88... (pre-amend draft; corrected file cbf838a4...), lib.rs 4391b0ae... — both matched the VM copies).

## Binary arbitration (own objdump of VM Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5; decomp agrees throughout)
- 00449cf0 CONFIRMED: member at +4; null -> nothing; else the member's dword at +0x0c is written via the already-ported chunk-value writer with tag 0x304d414e.
- 00449e50 CONFIRMED: identical shape, tag 0x4c504942.
- 00449e40 CONFIRMED: constructor — type identity dword at +0 (the port's own type), member dword at +4 = 0.
- 00449f10 CONFIRMED: same constructor shape for the sibling holder type.
- 00449d10 CONFIRMED: runtime cast of the argument (cast = seam, first descriptor pair); null -> no-op; else dword at cast+4 copied to dword at this+4. ret 4.
- 00449e70 CONFIRMED: same copy, second descriptor pair.
- 00449d40 CONFIRMED: cast (first pair); null -> return true; else return (own dword at +4 != target dword at +4), byte result.
- 00449ea0 CONFIRMED: cast (second pair); null -> return true; else return (target dword at +4 != own dword at +4) — the same comparison.
- 00447550 CONFIRMED (ledger trace refined): data pointer null -> error dword at +0 = 0, return 0, stream untouched. Else stream = member at +0x10, dereferenced unconditionally; its write slot (+0x0c) is called with (stream, data, count, pointer to a stack flag the caller sets to 1 and never reads, element size 1) and returns the written count; the count is added to the stream's position dword at stream+4; count < requested (unsigned) -> an errno call whose result is discarded, the diagnostics report (seam) with a fixed message string, error dword = 10, return 10; otherwise error dword = 0, return 0.
- 004479b0 CONFIRMED: value = dword at +0x28c; counter at +0x3e0 incremented; record dword at +0x274 (record base +0x270, second dword) = value; stream member at +0x10 (the same member the counted write uses) receives its notify slot (+0x14) call with (dword at +0x288, the global dword — which reads 0 in the binary image and is modelled as an explicit parameter); then the counted write of the 24-byte record at +0x270 runs with its result discarded (its error-dword side effect stands).
- Landed-tree check (git archive of 96e656f, SHA-256 e7cef8a5... of the archive zip): none of the 10 rows exists in the tree. The chunk-value writer used by 00449cf0/00449e50 is the landed RecordSaveBuffer::write_chunk_value (the ported form of the 合格 callee chain).

## Verification plan (stated BEFORE running)
- Parent baseline (NEXT23, commit 96e656f): lib 231/0, integration 37/0, doc 0 — to be re-measured on the parent archive in this lane's scratch before coding results are claimed.
- Expected delta: +N lib tests from the new module (one test group per implemented row), integration unchanged.
- Route: VM git-archive of the parent commit, edit in VM scratch, `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch> cargo test -p fo3_esm`; transfer changed files to the PC with SHA-256 verification; check PC process list for a live-tree cargo/rustc before editing the PC tree; one local commit on port/s2-w01. NO ledger flips.

## Final report (2026-12-05)
- DONE: final commit **86d9f92** on port/s2-w01 (parent f18ad65 NEXT22-FIX, local only, no push). Amend note: the slice was first committed as 6637b93, then a trace-order correction in RecordWriter::write_record (error-dword store before the diagnostics report, matching the binary) was folded in by a local --amend before this report was finalized; still exactly one NEXT24 commit on the branch. New crates/fo3_esm/src/tagged_holders.rs + lib.rs +1 registration line; diff stat 376 insertions, 0 deletions. PC tree clean after commit.
- Baseline re-measured in this lane on the 96e656f archive (flock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next24/verify-target, cargo/rustc 1.99.1): lib 231/0, integration 37/0, doc 0 — matches NEXT23's report.
- Pre-commit VM verification of the new code on the 96e656f base: lib 239/0 (231 + 8 new, all in tagged_holders.rs), integration 37/0, doc 0.
- VM verification of the COMMITTED tree (git archive of the amended HEAD 86d9f92, SHA-256 a67ee4ea...; private target dir verify-target3, same flock/env): FULL cargo test -p fo3_esm PASS — lib 240 passed / 0 failed (231 + 1 NEXT22-FIX test + 8 new), integration 9+1+6+8+5+6+2 = 37 passed / 0 failed, doc-tests 0. Total 277 passed / 0 failed. The archived tagged_holders.rs is byte-identical to the verified VM file modulo CR line endings (PC git convention). Warnings: the same 2 pre-existing lib warnings; none in the new/changed code. No PC build/test run by this lane (the PC cargo seen was a batch lane's snapshot run).
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.
- Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (10 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 00449cf0 | NameChunkHolder::write_name_chunk (tagged_holders.rs; member at +4, its dword at +0x0c via RecordSaveBuffer::write_chunk_value under the first fixed tag) |
| 00449e50 | BipedChunkHolder::write_biped_chunk (same shape, second fixed tag) |
| 00449e40 | NameChunkHolder::new (member slot starts empty) |
| 00449f10 | BipedChunkHolder::new (member slot starts empty) |
| 00449d10 | CastDwordHolderA::copy_field_from (cast as Option target; dword at target+4 -> dword at +4) |
| 00449e70 | CastDwordHolderB::copy_field_from (second cast family, same copy) |
| 00449d40 | CastDwordHolderA::field_differs_from (failed cast -> true; else field inequality) |
| 00449ea0 | CastDwordHolderB::field_differs_from (second cast family, same comparison) |
| 00447550 | RecordWriter::write_record (absent data clears the error dword; stream write slot as trait seam; position dword advanced by the written count; short write reports, sets error 10, returns 10) |
| 004479b0 | RecordWriter::emit_record (value snapshot into record dword two, counter increment, notify slot with the stored argument and the supplied shared value, then the 24-byte record write with result discarded) |

## STOPPED/SKIPPED this slice
All standing exclusions stand (see the header list). Within this slice's frontier specifically: 00449c50 (walks to a root form then branches on the global thread-owner object — global host chain), 00449cb0 (one-shot global flag around an editor-name call — global state), 00448da0 (its only collaborator is the stopped stream row 00448b50), 00447550's neighbouring stream/global rows were not touched.

## Seams / modelled points (for the re-audit lane)
1. Runtime casts (00449d10/00449e70/00449d40/00449ea0) are supplied as Option targets carrying exactly the dword the binary reads at target+4 after a successful cast; a failed cast is None and every row's null branch matches the binary. The two descriptor pairs map to the two holder classes A and B.
2. 00449cf0/00449e50 call the landed RecordSaveBuffer::write_chunk_value — the real ported collaborator, not a seam — so the swap-bytes behaviour of the chunk chain is the port's own.
3. 00447550: the stream member is held directly (generic S: RecordStream), never Option — the binary dereferences it unconditionally on the data-present path. The write slot's stack out-flag (set to 1, never read by the caller) and the discarded errno result are folded into the write/report seams; the diagnostics report is a FnMut seam invoked exactly once on the short-write path. Order matches the binary instruction for instruction: position add, comparison, error-dword store, report call, return (a first committed draft had the report before the store; corrected and re-verified before this report was finalized — see the final report's amend note).
4. 004479b0: the shared global dword is an explicit u32 parameter (it reads 0 in the binary image); the notify slot and the write slot are the same stream member, as in the binary. The record write's return value is discarded but its error-dword side effect is preserved.

## Next frontier
- The 00449xxx cast/tag cluster and the 00447550/004479b0 writer pair are now exhausted. Remaining earlier-region candidates are mostly the stopped families (stream bodies, global scratch, diagnostics-sink, spell-list) or large bodies; 00448d10 (destination copy through two virtual getters plus a setter and a ported-named callee) and 00448af0 (state reset with a notify gate) remain unexamined against the binary and are the natural next re-read, alongside the 0044bxxx small rows (0044b690/0044b950 global-sink calls — likely stopped-family, to be confirmed).
