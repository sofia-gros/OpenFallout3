# S2-RA-GEN-F005 — Independent re-audit status

Lane: S2-RA-GEN-F005 (VM-side, read-only; no code changes, no ledger edits).
Subject: commit 98cc8021daaec7b7d6299777bfd0647fd05c851e on branch port/s2-w27 (PC worktree A:\Project\openfo3-s2-w27).
Files: crates/fo3_gamebryo_core/src/reserved_noops.rs (new, 54 lines) + crates/fo3_gamebryo_core/src/lib.rs (+1 line).
Scope: 219 f005_0 empty-body rows, ledger-G036.
Evidence basis: VM exe ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 verified cca1519163124089e768cfe336c416a5 = brief), ledger-G036.tsv, committed blobs fetched via git show over ssh-pc.sh. Impl lane claims NOT used as evidence.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-f005/ (audit.py, classify.py, sweep.json, dword_hits.json, rel_refs.json, audit_out.txt).

## Stages
- [x] Status created; exe MD5 verified.
- [x] Committed-file identity: git blob hashes of my fetched copies match PC `git rev-parse 98cc802:<path>` exactly — reserved_noops.rs blob 5ce309315494f8a7199b49e0ee9e76b531d1127a (SHA-256 of LF content ef11af2d864e0be6dd1fd7c5b1e227f33890705a1177e40e0a481b9ee090e18e), lib.rs blob 7b2c17d527ec1b832516004bc7544bedbe68b8dc. Diff scope (git diff-tree): exactly the 2 named files; lib.rs diff = exactly +1 line `pub mod reserved_noops;`. Note: impl record's stated lib.rs SHA-256 (4a6733b9…) matches neither LF nor CRLF form of the committed blob; blob-hash identity against the PC commit is authoritative and exact, so this is an impl-record bookkeeping discrepancy only, not a content divergence.
- [x] Own capstone sweep (audit.py, capstone 5.0.7, all 219 VAs from ledger-G036 f005_0 rows): **219/219 bodies are exactly one plain `ret` (byte 0xC3, size 1, no operands — no `ret imm16` (0xC2) on any row, no calls, no stack adjustment). Zero bad rows.**
- [x] Row set: ledger f005_0 rows = 219; impl row list = 219; sets identical (no missing, no extra). Ledger lines 2–211, 212, 399–406 as listed.
- [x] Signatures: 219/219 canon symbols are `?FUN_<va>@@YAXXZ` and every ledger SIG is `__declspec(noinline) void FUN_<va>()` — all unit-returning, zero value-returning rows. No row fails on signature.
- [x] Registry shape / identity-observability (see below).
- [x] Tests canon-derivation (see below).
- [x] Naming grep + diff scope (see below).

## Registry shape — identity-observability investigation
Port shape: one `#[inline(never)] pub fn reserved_noop() {}`, `RESERVED_NOOPS: [fn(); 219]` all slots = that fn, `RESERVED_NOOP_COUNT = 219`. Canon per-row trace = single `ret`, no args, no return value, no effects (independently re-proven above for all 219).

Method: exhaustive scan of the whole exe image for every encoding of each of the 219 VAs —
(a) all little-endian dword occurrences of each VA in the raw file (2,186 hits over 191 VAs; 28 VAs have no dword occurrence at all);
(b) all direct relative call/jmp (E8/E9 rel32) targets in executable sections (604 refs covering only 11 VAs — ordinary call-through use; behaviour = return, no effects);
(c) every dword hit inside .text (112) classified by backward capstone disassembly to the instruction whose immediate/memory-displacement operand is the VA.

Findings:
- **Pointer comparisons: NONE.** Of the 112 .text hits, 0 are `cmp`/`test` or any comparison operand. Classification: 77 `push <VA>` (all for VA 0x00c24b70 — passed as a callback argument to registrar-style call sites, e.g. at 0x004c4fbb: push 0xc24b70; push <name ptr>; push 2; …), 34 `mov dword ptr [reg+off], <VA>` (stores into object callback fields, e.g. 0x00985183 mov [esi+0x16b4], 0x009850a0), 1 unclassified = VA 0x00a2e9b0 at 0x005f6593, whose bytes span a `jb`/`jmp rel32` encoding boundary — a coincidental byte overlap, not a reference.
- All remaining hits are stored pointer values in .data/.rdata tables: vtable slots (e.g. 0x00901df0/0x00901e00 adjacent after an RTTI pointer in .data), dense code-pointer tables in .rdata (VA 0x00c24b70 alone appears 1,892 times as a slot value among other real function addresses — the canonical empty virtual used across hundreds of tables), and .data callback tables (158 VAs appear only as .data stored pointers). These slots are **called through**; the value is never read as data. A comparison against a specific stub VA would require the VA encoded as an immediate in code — the exhaustive scan found every such encoding and none is a comparison.
- VA 0x00c24b70 additionally has 579 direct calls and VA 0x00c159eb (ledger line 211, unaligned VA) is a genuine single-`ret` body stored twice in a .rdata code-address table — call-through only, same conclusion.
- Conclusion: no canon function's distinct identity is observable anywhere in the exe; every use is call-through (direct call, indirect via stored slot, or registration of the pointer for later call-through), and every call's total behaviour is "return immediately, no effects". The shared-function + 219-slot registry reproduces every element of every row. **Shape passes for all 219 rows.**

## Tests
Committed tests in reserved_noops.rs: (1) registry length and count constant == 219 — the canon census number, independently re-derived here from ledger-G036 (219 f005_0 rows) and the binary sweep; (2) every slot == the shared empty fn — the direct consequence of all 219 canon bodies being the same single `ret`; (3) calling every slot leaves a sentinel Cell unchanged — the no-effect property of the canon empty bodies. Expectations derive from canon, not from implementation output.

## Naming / diff scope
Grep over committed reserved_noops.rs: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses or hex VAs in code/comments/tests (only the count 219). lib.rs change is the single added line `pub mod reserved_noops;` (two FormID hex literals elsewhere in lib.rs are pre-existing content outside this commit's diff). Diff = exactly the 2 files, 55 insertions, 0 deletions.

## VERDICT: PASS — all 219 rows fully proven under the registry shape. No rows named as failing; no `ret imm16`, no value-returning row, no identity-observable row found.
