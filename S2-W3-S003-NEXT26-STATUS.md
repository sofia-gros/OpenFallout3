# S2-W3-S003-NEXT26 lane status

- Lane started 2026-12-05 10:44 JST. Slice NEXT26 of S003 chain (fo3_esm, PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01).
- Baseline VERIFIED: PC HEAD = 41ee789a85925a1255052802c7be29ec86af1018, branch port/s2-w01, tree clean (empty porcelain). Exe MD5 cca1519163124089e768cfe336c416a5 matches brief. Baseline tests per brief/FIX2 record: lib 247, integration 37/0.
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp inline+quoted; scratch under ~/workspace/openfallout3/step2-scratch-next26/ only.
- Archive of 41ee789 obtained from PC (tar SHA-256 d62b69565abb55ebbde0b4b27bd6e5fd5c5e009c472d09875a1958904184590d, PC==VM), extracted with tarfile length checks.

## Candidate table (BEFORE coding; ledger verdict + tree grep at 41ee789)
All 10 candidates: ledger verdict 関数がない未実装 (never 合格/現代化層). Tree grep over the extracted 41ee789 tree (crates/fo3_esm/src): no existing implementation of any candidate (searched by port-name/concept/constant; canon addresses never appear in port code by the naming rule).
- 00448130 — family. Grep: no queue/flush writer items. (form_core's begin_form_record is a DIFFERENT row — form-side header writer with bit-14 gate and conditional mask; checked and not a duplicate of 00448860 either.)
- 00448190 — family. Absent.
- 00448350 — family. Absent. (Its caller 004485f0 is 合格 and already landed — confirms the row is a live method of the file class.)
- 00448860 — family. Absent (mask constant 0x30032fe0 appears only in form_core's different row, see above).
- 00448900 — family. Absent.
- 00448540 — fill (tracker register). Absent.
- 00449080 — fill (attached-list drain). Absent.
- 00448dd0 — fill (file-map destroy-all). Absent.
- 00447110 — fill (file version check). Absent.
- 00450ce0 — fill (flags→priority free function). Absent.
STOPPED pre-code: 0045ba90 (callee is a general string routine; its exact net effect on the field — release vs clear — is not determined by this row alone; same reason as NEXT25), 004483d0 (global tracker map iteration + selective key removal on a global map object — not self-contained as a simple seam), 00448200 (group-list machinery + a diagnostics report call; used only as a call seam by 00448860/00448900), plus all standing exclusions in the brief.

## Binary evidence (own objdump of the VM exe copy, this lane)
- 00448130: arg null → ret. Else call add-record row (the landed 004479f0) with the arg; stream = [this+0x10], null → ret (no counter). head = [this+0x290]; stream notify slot +0x14 with (0, global d8 value — image value 2); position = [stream+0x38] != -1 ? it : [stream+0x150]; store position at [head+0x18] BEFORE the counted write of (head, 0x18); write result discarded; counter [this+0x3e0] += 1 unconditionally after.
- 00448190: head = [this+0x290], null → ret (NO pop). Stream null → tail-jump to the pop row only. Else notify (0, d8=2); position as above; [head+4] = position - [head+0x18] (wrapping); second notify (start=[head+0x18], global d0 value — image value 0); counted write (head, 0x18) discarded; tail-jump pop.
- 00448350: loop while head item present: re-read the global flag byte each iteration; set → call 00448190; clear → manual pop of the head (following node supplies item/link, node cleanup+free; no node → item=0) then free the old item. (This is the drain already modelled for the pop row, plus the flag gate; the flag is an explicit closure parameter.)
- 00448860: call the group-prepare row FIRST (seam; that row is stopped, see above). record[2] = params dword@+8 & 0x30032fe0; record[0] = type-table first dword indexed by params byte@+4 (table entries are 12 bytes, first dword is 0 across all valid entries read from the image — modelled as a supplied table slice so the indexing stays in-row); record[3] = params dword@+0xc; record[5] = 0x0000000f (word 15 at +0x284, word 0 at +0x286); record[4] = 0; record[1] = 0 — all stores before the notify. Stream dereferenced UNCONDITIONALLY (no null check): notify (0, d8=2); position as above; slot_argument [+0x288] = position; current_value [+0x28c] = 0; counted write of the 24 record bytes, result discarded.
- 00448900: group-prepare call first (seam). Stream dereferenced unconditionally: notify (0, d8=2). Counted write of (global buffer ptr, global length) — modelled as Option<&[u8]>; result kept. Counter += 1 only when ptr != 0 AND length != 0 (short-circuit, ptr first). Then the context finish call (seam). Return the write result.
- 00448540: lazy tracker creation FIRST: global tracker ptr null → allocate + construct with argument 1001, store. Then tracker insert (key, record). Then record flags dword at +0x3e8: bit 0x20 set → done; clear → set it and global marked counter += 1. (Tracker + counter modelled as one explicit state parameter.)
- 00449080: list argument; emptiness query first — empty → ret. Do-while: item present → item destroy call (seam; the item destructor row is unimplemented, the call is carried as a closure) + free; advance via following node (node cleanup+free) or clear item; re-query emptiness. Net: every item destroyed then freed in list order.
- 00448dd0: map field at +8 null → nothing. Else iterate entries: each present file → destroy call (seam, as above) + free; then the map's own cleanup call, map deleted, field zeroed.
- 00447110: result = f32 field at +0x3dc (widened exactly) > f64 constant 0.9399999976158142 (read from the image). Only when true: interlocked decrement of the global guard counter, clamp to 0 if negative; format call with the name string at +0x20 (seam; the formatted buffer is a discarded stack local in the binary — the seam carries the name argument only); interlocked increment, clamp to 0 if negative; return true.
- 00450ce0: byte argument & 8 → 5, else 0. No calls, no state.

## Seams / modelling notes (for RA)
1. The stream member of the queued rows (00448130/00448190/00448350) is Option in the port because those rows branch on its absence; the landed RecordWriter holds it directly because its rows dereference unconditionally. Two owner models of the same class coexist, as in earlier slices (file_state's SeekStream vs tagged_holders' RecordStream).
2. Queued records are [u32; 7]: six data dwords plus the start dword at +0x18, which 00448130 writes and 00448190 reads. file_state's RecordListOwner models [u32; 6] because its rows (add/pop) never touch +0x18 — the add row copies exactly six dwords; the seventh is neither the list link (the link lives in the node at owner+0x294) nor read by those rows.
3. The counted write inside the queued writer replicates the landed counted-write trace (same stream trait, same error dword behaviour) — it is the same callee the binary calls from all these rows.
4. Globals as explicit parameters (RA-NEXT24 precedent): d8 value (image: 2) and d0 value (image: 0) are parameters; the 00448350 flag byte is a closure re-read per iteration; the 00448540 tracker + marked counter are one state parameter; the 00447110 guard counter is an i32 parameter with the binary's decrement/clamp/increment/clamp sequence in-row.
5. 00448860's type table: supplied as a &[u32] of first-dwords, indexed in-row by the params byte. All valid entries' first dword read from the image is 0.

## Stages
- [x] Verify HEAD/clean, exe MD5, archive transfer + extraction
- [x] Candidate table (verdicts + tree grep) before coding
- [x] Per-row binary disassembly (scratch dis_*.txt)
- [x] Implement in tagged_holders.rs (+10 tests expected: lib 247 -> 257, integration 37/0)
- [x] VM test of the finished tree (content byte-identical to the commit, SHA-256 verified on the PC)
- [x] PC transfer, SHA-256 verify, process check, local commit, record hash at once

## COMMIT (recorded immediately after committing, per Improvement #19)
- **Commit: 125d77d35c1b14f9706995abf136de45f8eb9f8e** on port/s2-w01 (parent 41ee789a85925a1255052802c7be29ec86af1018, local only, no push). 1 file changed, 697 insertions, 0 deletions: crates/fo3_esm/src/tagged_holders.rs. PC tree clean after commit.
- Rows in this commit (10): 00448130, 00448190, 00448350, 00448860, 00448900, 00448540, 00449080, 00448dd0, 00447110, 00450ce0.
- Transferred file SHA-256 c6795c31213780a74fa2d5dcfc974f4cbc2f521941ebc2b6395498d2629aa1e5 — PC copy identical to the VM-tested file.
- Process check immediately before committing: no cargo.exe/rustc.exe processes on the PC at all — no conflict.

## Test results (VM, finished tree = the 41ee789 archive + the one edited file)
Expectations recorded BEFORE the run (above): lib 257 passed / 0 failed, integration 37 passed / 0 failed.
Run: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in this lane's scratch, cargo/rustc 1.99.1, full cargo test -p fo3_esm:
- lib: **257 passed / 0 failed** (247 baseline + 10 new, all in tagged_holders.rs) — matches.
- integration: 9+1+6+8+5+6+2 = **37 passed / 0 failed** — matches.
- doc-tests: 0. Total 294 passed / 0 failed.
- One compile fix during the run: an Eq derive on the f32-carrying version struct was dropped (f32 has no Eq) — no behaviour change. Warnings: only the pre-existing lib warnings in other modules; none in the changed code.
- Naming check: grep of the changed file for decompiler identifiers and canon addresses = zero matches.

## Rows implemented (10 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 00448130 | QueuedRecordWriter::queue_and_stamp (absent source: nothing; queue at head; absent stream: stop; notify (0, origin); position stored at head+0x18 before the counted write; counter incremented unconditionally after) |
| 00448190 | QueuedRecordWriter::flush_current (no head: nothing, no pop; absent stream: pop only; else notify (0, origin), size = position - start stored at +4, notify (start, shared), counted write, tail pop) |
| 00448350 | QueuedRecordWriter::flush_all (per-iteration flag re-read: set → flush_current, clear → direct pop+free; direct-pop records returned in release order) |
| 00448860 | RecordWriter::begin_group_record (prepare seam first; record assembly [tag, 0, masked flags, value, 0, 15]; notify (0, origin); slot argument = stream position; current value zeroed; counted write discarded) |
| 00448900 | RecordWriter::write_pending_block (prepare seam; notify (0, origin); counted write of the supplied block; counter only when present AND non-empty; finish seam last; write result returned) |
| 00448540 | register_tracked_record (lazy tracker creation with argument 1001; insert; marked bit 0x20 set + counter only when previously clear) |
| 00449080 | drain_attached_items (empty query first; per item destroy seam then free, in list order) |
| 00448dd0 | FileMapOwner::destroy_all_files (no map: nothing; per file destroy seam + free; map cleared) |
| 00447110 | VersionedFile::exceeds_supported_version (f32 widened exactly > 0.9399999976158142; guard counter decrement/clamp, format seam with the name, increment/clamp) |
| 00450ce0 | priority_for_flags (byte & 8 → 5, else 0) |

## STOPPED/SKIPPED this slice
- 0045ba90 — the string-release callee is a general string routine; its exact net effect on the field (release vs clear) is not determined by this row alone (same reason as NEXT25).
- 004483d0 — global tracker map iteration with selective key removal on a global map object; not self-contained as a simple seam.
- 00448200 — group-list machinery plus a diagnostics report call; carried only as the prepare seam of 00448860/00448900.
- Plus all standing exclusions from the brief (sink bodies + dependents, spell-list family, global scratch family, TESFile stream bodies 00448b50/00448f60/004490f0, 00448da0, 00442b60, 00449c50, 00449cb0, globals 00455a70/00455ef0/00456040).

## Binding notes for the RA lane
1. RecordStream gained two getters (position field at +0x38, length field at +0x150) and the rows compute the sentinel fallback in a shared helper — the fallback is part of each row's trace and is exercised by tests (sentinel case covered in queue_and_stamp).
2. Queued records are [u32; 7] here vs [u32; 6] in file_state's RecordListOwner: the +0x18 start dword is written by 00448130 and read by 00448190; the add/pop rows never touch it (see seam note 2 above).
3. The queued writer's counted write replicates the landed counted-write trace on its own error dword (the binary calls the same callee from these rows; the queued rows branch on the stream's absence, the landed writer's rows dereference it unconditionally — hence the Option).
4. Globals as parameters, with image values: origin (d8) = 2, shared (d0) = 0 — tests pass exactly those values. 00448860's type table is a supplied &[u32] of first-dwords; every valid entry's first dword in the image is 0.
5. 00447110's formatted buffer is a discarded stack local in the binary; the seam carries only the name argument. The guard counter sequence (decrement, clamp at 0, increment, clamp at 0) is in-row and tested (a zero counter ends at 1).
6. 00449080/00448dd0 carry the unimplemented item/file destructor as a destroy closure — the call itself, its order (destroy before free, list order), and the frees are in-row; no destructor body was invented.
7. No ledger flips by this lane (RA + CK + batch follow).
