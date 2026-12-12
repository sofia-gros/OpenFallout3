# S2-W3-S003-NEXT25 lane status

- Lane started 2026-12-05 10:03 JST. Slice NEXT25 of the S003 chain (fo3_esm, worktree A:\Project\openfo3-s2-w01 PC, branch port/s2-w01).
- OWNER PRE-AUTHORIZATION: git, builds and tests on this project's own worktrees via the PC SSH helper are pre-authorized, including reading this project's own git/build/test output. Local commits only — NO pushes. Key material off-limits; scp options inline and quoted.
- Chain state (verified from PC git log): HEAD = 86d9f92 (NEXT24, full hash to be recorded from git log), parent f18ad65 NEXT22-FIX. This lane stacks on 86d9f92. NEXT24 baseline: lib 240/0, integration 37/0 (total 277).
- Standing exclusions (from NEXT18–NEXT24): spell-list family 0045aa10–0045b6e0 + 0045aab0–0045b4b0 cluster, diagnostics-sink rows + dependents, global scratch owner/text family, global save/load stream set, TESFile stream bodies 00448b50/00448f60/004490f0, 00442b60, 00449c50 (global thread chain), 00449cb0 (global one-shot flag), 00448da0 (collaborator is stopped 00448b50). NOTE: 00447550 was implemented in NEXT24 via a caller-side report seam and its RA judgement is pending — NO new row in this slice builds on that seam. The two writer-list rows below (004479f0/00447a50) do NOT call the counted-write row; they use only the intrusive list push/pop modelling already landed in earlier slices.

## Candidate verdicts (BEFORE coding, from CURRENT ledger-S003; all 関数がない未実装, canon file src/f3staging/f3blk_00440000_o2.cpp)
- 00448af0 — CANDIDATE: state reset — two dwords zeroed, gated stream notify (gate: form field equals the sentinel OR the 0x40000 flag bit is clear), two more dwords zeroed, tail-call to the already-合格 chunk-advance row.
- 00448d10 — CANDIDATE: destination copy — state byte via the inline state helper (lazy header load through two 合格 callees when the data field is empty, then the 合格 lookup), destination flag-bit decides OR 0x4000 into the copied flags, destination value-set slot call, then the 合格 attach row on the destination.
- 004479f0 — CANDIDATE: when the source pointer is present, allocate a 28-byte record, push it on the embedded list, copy the source's first six dwords into it.
- 00447a50 — CANDIDATE: pop the embedded list head — current value freed after the next node (when present) supplies the new current; empty stack clears current.
- 0044a0b0 — CANDIDATE: byte at +4 set to 12.
- 0044a130 — CANDIDATE: constructor of the same byte-holder class — byte at +4 set to 12 (type identity install is the port's own type).
- 0044a0c0 — CANDIDATE: runtime cast (seam); on success copy the target's byte at +4 into own byte at +4.
- 00451640 — CANDIDATE: runtime cast (seam); on success call the target's value slot and store its unsigned-short result into the word at +4.
- 004516e0 — CANDIDATE: byte store at this + index - 1; then, only when the notify flag argument is non-zero, runtime cast (seam) and on success call the notify slot with argument 4.
- 0045be20 — CANDIDATE: dword argument stored at +4 first; then runtime cast of self (seam) and on success tail-call the notify slot with argument 2.
- 0045a840 — CANDIDATE: stored length word at +8; when it is 0xffff return the NUL-scan length of the text pointer at +4, else return the word.
- 00458a30 — CANDIDATE: refcounted pointer swap at +0xa4 — same pointer: nothing; old pointer decremented (release call when the count reaches zero); store; new pointer incremented.
- 00451330 — CANDIDATE: drain the embedded entry list — pop-and-free each entry while the head carries a next node or an item.
STOPPED this slice: 0045ba90 (its only callee is a string-release helper whose exact effect — release vs clear — is not fully determined by this row alone), 00448130/00448190/00448900/00448860 (build on the counted-write / stream seam family whose RA judgement is pending), 00448350 (depends on 00448190 + a global flag), plus all standing exclusions above.

## COMMIT (recorded immediately after committing, per Improvement #19)
- **Commit: 1579cee** on port/s2-w01 (parent 86d9f922fefd7871cafd5496e1e067cf0dca1364 NEXT24, local only, no push). 2 files, 585 insertions: new crates/fo3_esm/src/file_state.rs, lib.rs +1 registration line.
- Rows in this commit (13): 00448af0, 00448d10, 004479f0, 00447a50, 00451330, 0044a0b0, 0044a130, 0044a0c0, 00451640, 004516e0, 0045be20, 0045a840, 00458a30.
- Before editing the PC tree: PC process check found one cargo.exe (PID 1496) whose child test binary runs from A:\tmp\s2t-snap-w01\ — a batch lane's SNAPSHOT tree, not the w01 worktree; no rustc against w01. Not a blocker.
- Transferred files SHA-256-verified on the PC before the commit (file_state.rs 413f59f1..., lib.rs 26333166... — both matched the VM copies).

## Binary arbitration (own objdump of VM Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5; decomp agrees, with the trace refinements noted)
- 00448af0 CONFIRMED: reset pair at +0x268/+0x26c zeroed FIRST; seek target = dword at +0x264 plus 0x18; gate = (dword at +0x240 == the sentinel global) OR (dword at +0x248 & 0x40000) == 0; seek via the stream at +0x10, slot +0x14, second argument = the global dword, which reads 0 in the binary image; then +0x258/+0x25c zeroed; tail-jump to the chunk advance.
- 00448d10 CONFIRMED (trace refined by the binary and the decomp's inline state helper): when the data key at +0x240 is zero, the header-load row runs first — failure returns 0 with the destination untouched — then +0x258/+0x25c are zeroed and the chunk advance runs; the state value is the lookup of the (possibly just-loaded) key; the destination byte at +4 receives the state's low byte; the destination flags at +8 test is bit 0x4000 of the OLD destination flags (shift right 14, test bit 0): set -> destination flags = source flags | 0x4000, clear -> = source flags; then the destination's slot +0x128 is called with (value at +0x24c, 1); then the attach row runs on the destination with the source as argument.
- 004479f0 CONFIRMED: absent source -> nothing; else a 0x1c-byte record is allocated, the list push links it at the head of the list at +0x290 (push semantics verified from the push row's own binary: the new item becomes the head item, the old head item moves into a fresh following node), and the source's dwords at +0x00..+0x14 are copied in order (six dwords; the seventh is the list link).
- 00447a50 CONFIRMED: current = head item at +0x290; absent -> nothing; when a following node exists at +0x294, the head takes that node's item and link, the node is cleaned up and freed, and the old current is freed; with no following node the head item is zeroed and the old current freed. Net list effect: the first item is removed.
- 00451330 CONFIRMED: the same pop runs in a loop while the head carries a following link or an item, freeing each popped item; net effect: every entry released in list order.
- 0044a0b0 CONFIRMED: byte at +4 = 12, nothing else.
- 0044a130 CONFIRMED: constructor — type identity dword at +0 (the port's own type), byte at +4 = 12.
- 0044a0c0 CONFIRMED: runtime cast (descriptor pair, seam); on success the target's byte at +4 is copied to own byte at +4; on failure nothing.
- 00451640 CONFIRMED (trace refined): runtime cast (seam); on success the target's slot +0x10 is called and its unsigned-short result is stored into the WORD at +4 (not a dword).
- 004516e0 CONFIRMED (order refined): the byte store at this + index - 1 happens FIRST and unconditionally; only when the third argument is non-zero does the runtime cast of self run, and on success its slot +0x48 is called with argument 4.
- 0045be20 CONFIRMED (order refined): the dword argument is stored at +4 FIRST; then the runtime cast of self runs and on success tail-calls slot +0x48 with argument 2.
- 0045a840 CONFIRMED: word at +8; equal to 0xffff -> the inline NUL scan length of the pointer at +4; otherwise the word itself, zero-extended.
- 00458a30 CONFIRMED: field at +0xa4; equal pointer -> nothing; old pointer: interlocked decrement of its count at +4, and only when the result is zero its destroy slot (+4 of its vtable) is called; the new pointer is stored BEFORE its interlocked increment.
- Landed-tree check (git archive of 86d9f92, SHA-256 a67ee4ea... of the archive zip — identical to NEXT24's archive): none of the 13 rows exists in the tree. The attach/lookup/load/advance callees of 00448d10 and 00448af0 are 合格 rows whose ports live under other models, so they are seams here (see below).

## Verification plan (stated BEFORE running)
- Parent baseline (NEXT24, commit 86d9f92): lib 240/0, integration 37/0, doc 0 — to be re-measured on the parent archive in this lane's scratch before coding results are claimed.
- Expected delta: +N lib tests from the new module (one test group per implemented row), integration unchanged.
- Route: VM git-archive of the parent commit, edit in VM scratch, `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch> cargo test -p fo3_esm`; transfer changed files to the PC with SHA-256 verification; check PC process list for a live-tree cargo/rustc before editing the PC tree; one local commit on port/s2-w01. NO ledger flips.

## Final report (2026-12-05)
- DONE: final commit **1579cee** on port/s2-w01 (parent 86d9f922fefd7871cafd5496e1e067cf0dca1364 NEXT24, local only, no push). New crates/fo3_esm/src/file_state.rs + lib.rs +1 registration line; diff stat 585 insertions, 0 deletions. PC tree clean after commit.
- Baseline re-measured in this lane on the 86d9f92 archive (flock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next25/verify-target, cargo/rustc 1.99.1): lib 240/0, integration 37/0, doc 0 — matches NEXT24's report.
- Pre-commit VM verification of the new code on the 86d9f92 base: lib 251/0 (240 + 11 new, all in file_state.rs), integration 37/0, doc 0.
- VM verification of the COMMITTED tree (git archive of HEAD 1579cee, SHA-256 c3a61179...; private target dir verify-target2, same flock/env): FULL cargo test -p fo3_esm PASS — lib 251 passed / 0 failed, integration 9+1+6+8+5+6+2 = 37 passed / 0 failed, doc-tests 0. Total 288 passed / 0 failed. The archived file_state.rs is byte-identical to the verified VM file modulo CR line endings (PC git convention). Warnings: the same pre-existing lib warnings; none in the new/changed code. No PC build/test run by this lane (the PC cargo seen was a batch lane's snapshot run).
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.
- Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (13 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 00448af0 | FileChunkState::reset_and_seek (reset pair zeroed first; gated seek to seek_base + 0x18 with the supplied origin; position pair zeroed; chunk advance as tail closure) |
| 00448d10 | FileChunkState::copy_to_destination (lazy header load on a zero key with early zero return; state lookup; state byte, destination-bit-gated flag OR, value slot, attach row) |
| 004479f0 | RecordListOwner::add_record (absent source: nothing; else a six-dword copy pushed at the list head) |
| 00447a50 | RecordListOwner::pop_current (first record removed; empty list: nothing) |
| 00451330 | EntryDrainOwner::drain_entries (all entries released in list order) |
| 0044a0b0 | ClipByteHolder::set_default (byte at +4 = 12) |
| 0044a130 | ClipByteHolder::new (byte at +4 starts at 12) |
| 0044a0c0 | ClipByteHolder::copy_byte_from (cast target's byte at +4; failed cast: untouched) |
| 00451640 | CastWordHolder::load_from_cast (cast value slot's unsigned-short result into the word at +4) |
| 004516e0 | set_byte_at_index (store at index - 1 first; optional cast notify with argument 4 only when the flag is set) |
| 0045be20 | DwordNotifyHolder::set_field (store at +4 first; optional cast notify tail call with argument 2) |
| 0045a840 | StoredText::length (stored word 0xffff -> text byte length; else the word) |
| 00458a30 | RefObjectOwner::set_object (identity gate; old decrement + destroy at zero; store before the new increment; reuses the landed CountedObject model) |

## STOPPED/SKIPPED this slice
0045ba90 (string-release callee's exact effect not fully determined by this row alone), 00448130/00448190/00448900/00448860 (counted-write/stream seam family — RA judgement on the NEXT24 seam pending, per brief), 00448350 (depends on 00448190 + a global flag), 0044a0f0 (already 合格 in the current ledger — not a candidate), plus all standing exclusions listed in the header.

## Seams / modelled points (for the re-audit lane)
1. 00448af0/00448d10: the stream member is held directly (generic S: SeekStream) — the binary dereferences it unconditionally on the seek path. The seek origin is an explicit u32 parameter (the global it is loaded from reads 0 in the binary image). The sentinel the data key is compared against is an explicit parameter. The chunk advance, header load, and state lookup are closures over the same object, matching the binary's tail/member calls to the three 合格 rows; the destination of 00448d10 is a trait carrying exactly the byte/flags the binary reads and writes, its value-set slot, and the attach row.
2. 004479f0/00447a50: the intrusive list at +0x290 is modelled as a Vec of six-dword records in list order. Push semantics were verified from the push row's own binary (new item becomes the head item; the old head item moves into a fresh following node) = insert at index 0; pop = remove index 0. The allocation's seventh dword is the list link and is not modelled as data.
3. 00451330: entries are plain tokens; the drain returns them in release (list) order so the order is testable, and the list is empty afterwards, as in the binary.
4. Cast rows (0044a0c0/00451640/004516e0/0045be20) follow the landed precedent: a failed cast is None; for 00451640/004516e0/0045be20 the cast and the target's slot are modelled together as one optional closure carrying exactly the value/argument the binary passes. Store-before-cast order in 004516e0 and 0045be20 matches the binary instruction order.
5. 0045a840: the text is modelled as a String; its byte length stands for the NUL scan (the string the pointer names has no interior NUL by construction).
6. 00458a30: reuses the landed animation_state CountedObject/RefCountedObject model (identity, count at +4, destroy slot). When the same identity is passed again nothing happens and the passed duplicate is dropped uncounted — the binary compares raw pointers, so a same-pointer pass has no second object; this is the same modelling stance as the landed gated holder.

## Next frontier
- The writer-adjacent list rows and the file-state pair are now landed. The remaining rows around the writer (00448130/00448190/00448900/00448860, 00448350) still wait on the RA ruling for the NEXT24 counted-write seam. Other unexamined small rows in this region: 00447650 (decompression setup — large, stream-bound), 00448540 (tracker call + flag set + a global counter increment — the counter would need an explicit state parameter), 00449ac0 (tail call into the stopped open-file row — stopped-family), 00449d80/00449f30 (diagnostics-report rows — excluded family).
