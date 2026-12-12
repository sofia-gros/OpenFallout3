# S2-RA-GEN-S001-GA — STATUS (independent re-audit, read-only)

Lane: S2-RA-GEN-S001-GA (OpenFallout3 STEP 2)
Subject: commit 333da37 on branch port/s2-w27 (parent 98cc802) — 54 GetByType→field
accessor rows of ledger-S001 (cluster G-A), files
`crates/fo3_gamebryo_core/src/extra_data.rs` (new) + `crates/fo3_gamebryo_core/src/lib.rs` (+1 line).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-s001-ga/ (sweep.py, compare.py,
helpers.py, epoch.py, sweep-results.json, listings-54.txt, callee-40a4c0.txt).
No code changes, no ledger edits made by this lane.

## Stages
- [x] Inputs / exe MD5 / ledger / prep read
- [x] Committed files fetched via PC SSH, blob SHA verified
- [x] Own sweep: 54 bodies disassembled instruction-by-instruction
- [x] Row-set equality (sweep == port == impl record)
- [x] Seam: callee 0x0040a4c0 disassembly vs model contract; layout check
- [x] Width check, tests check, naming grep, diff scope, add_entry honesty
- [x] Verdicts recorded

## Identity / baseline evidence
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5
  cca1519163124089e768cfe336c416a5 — matches brief exactly.
- PC repo state (via ssh-pc.sh): HEAD 333da37, parent 98cc802, worktree clean.
- Diff scope: `git diff-tree -r 333da37` = exactly 2 files (extra_data.rs, lib.rs).
- extra_data.rs fetched via `git show`: 562 lines, git blob SHA-1
  23acad4df51740da07555da77581e061cf158490 == PC blob; SHA-256 (LF bytes)
  d842d1fc5b9bb6bd7ea338d959fe4ca4659b4cd12aa473d3ec5b84865996c80f.
- lib.rs fetched via `git show`: blob SHA-1 5c09b5149789dda51e504c6fc9cf388fb18e08a8
  == PC blob at 333da37 (parent blob 7b2c17d527ec1b832516004bc7544bedbe68b8dc);
  `git diff 98cc802 333da37 -- lib.rs` = exactly one added line `pub mod extra_data;`.
- Ledger: all 54 VAs sit at the impl record's stated file lines in ledger-S001.tsv
  (line-number identity verified per row by the sweep) and every row's current
  verdict is 関数がない未実装. Ledger canon traces agree with the derived
  parameters (e.g. line 365 trace `object[5]` = dword at +0x14; line 295
  `unk10` = +0x10).

## Audit 1+4 — the 54 bodies (own sweep, capstone, from the real exe)
Result: **54/54 PASS, 0 deviations.** Every body is exactly 8 instructions:
`push <type imm>`; `call 0x0040a4c0`; `test eax,eax`; `je` → the xor instruction
(exact target verified per row); `mov eax, dword ptr [eax+<disp>]` (operand size
checked == 4 bytes on all 54 — dword load into eax, no sign extension/conversion);
`ret`; `xor eax,eax`; `ret`. Only int3/nop padding follows before the next
ledger VA. Per-row type imm and disp extracted from the exe equal the port's
per-row (type, disp) and the impl record's (line, VA, type, disp) on all 54 rows
(disp census: 0xc ×50, 0x10 ×3, 0x14 ×1 — independently reproduced).
Full per-row listings: scratch listings-54.txt; machine results: sweep-results.json.

## Audit 2 — row-set equality
**Equal.** Multisets of (type, disp): exe sweep == port's 54 accessor methods
(each method's name-encoded type/dword-index also matches its body's
`field_dword_or_zero(type, offset)` arguments — 0 mismatches) == port's test
ACCESSOR_TABLE (54 entries) == impl record's 54 (line, VA, type, disp) tuples.
No missing, no extra.

## Audit 3 — THE SEAM (callee 0x0040a4c0 vs ExtraDataList::get_extra_data)
Callee disassembled in full (76 instructions to boundary 0x40a590; scratch
callee-40a4c0.txt) plus its helpers 0x40a1a0 (cache epoch check/flush),
0x40a1f0 (cache store), 0x409a80 (recursive lock acquire on global 0x106c980).
Callee's actual behaviour:
1. Arg read as a byte (`movzx esi, byte [esp+8]`) — type is u8, as modelled.
2. Gate 1: `shr eax,3; cmp eax,0x12; jae` → return 0. Model identical.
3. Gate 2: flag byte `[list + 8 + (type>>3)]`, bit `1 << (type & 7)` (the
   `and ecx,0x80000007` + sign fixup is signed-%8, equal to &7 for byte inputs
   0..255); bit clear → return 0. Model identical, same order (gate 1, then flag).
4. Cache: only consulted after both gates, only if the TLS block's cached list
   pointer == this list; helper 0x40a1a0 first flushes the whole cache array
   (0x234 bytes = 141 slots) and clears the cached-list pointer if the global
   epoch [0x106c964] differs from the cached epoch. Cache read is bounded
   `type <= 0x8c`. A hit returns the cached entry directly.
5. Walk (cache miss): lock acquire (0x409a80), head = [list+4], loop compares
   `byte [entry+4]` against the reloaded arg byte, advances `[entry+8]`, first
   match wins; on a find, helper 0x40a1f0 stores that entry into the cache
   (keyed by the entry's own type byte, after flushing if the cached list
   differs); chain end → return 0. Lock released via refcount [0x106c984].
Cache soundness (why a hit can never observably differ from the walk): the
cache only ever holds entries a walk of that same list returned, keyed by their
own type byte; list-switch flushes it (0x40a1f0 / callee list-pointer compare);
epoch mismatch flushes it before any read (0x40a1a0); and the binary's own
mutation paths bump the epoch — verified by exe-wide reference scan of
[0x106c964]: the remove-entry function at 0x40ecb0 does `add [0x106c964],1`
twice (and zeroes the removed type's cache slot + clears its presence bit),
and the dedicated invalidate function at 0x40a150 bumps it and flushes.
Therefore, for every list state reachable through the binary's own operations,
the entry the callee returns is exactly: None if gate 1 or gate 2 fails, else
the first head-chain entry whose type byte matches, else None — the model's
contract, element for element. The lock has no effect on which entry is
returned. **Seam verdict: PASS (non-blocking).** The unmodelled cache/lock are
internals whose observable result is provably the walk's result.
Layout verified against the binary: entry type +0x4 (walk cmp, cache-store
movzx), entry next +0x8 (walk advance), payload from +0xC (accessor loads,
disp >= 0xC), list head +0x4, list flags +0x8 — all match the port. Corroborated
by f3_decomp headers: BSExtraData (type +0x4, next +0x8, sizeof 0xC) and
BaseExtraList (head +0x4, iFlags[21] +0x8 — the port's [u8; 21] matches).

## Audit 5 — tests
- ACCESSOR_TABLE's 54 (type, disp) pairs == my exe-derived table (Audit 2).
- `presence_flag_gates_the_lookup`: links an entry WITHOUT setting its flag and
  asserts None/0, then sets the flag and asserts found — asserts the callee's
  real gate semantics (flag clear → NULL despite chain presence), not an
  implementation echo; it would fail against a flag-less model.
- `type_beyond_lookup_flag_limit_is_absent`: type 144 with flag byte 18 set and
  entry linked asserts None — matches callee gate 1 (144>>3 = 18 >= 0x12).
- Absent-type / empty-list tests assert 0 — matches the bodies' xor-zero path.
- Walk-past-nonmatching test asserts first-match-from-head semantics.

## Audit 6 — naming / scope / add_entry
- Naming grep over committed extra_data.rs: 0 hits for FUN_, DAT_, Cls_,
  GlobalObjectO2, and for canon-address patterns (0x0040…, 40a4c0, 0x40xxxx).
  Constants present are structural (0xC payload offset, 0x12 flag-byte limit),
  not addresses. lib.rs change is the single `pub mod extra_data;` line.
- add_entry: its doc comment explicitly states it is a construction operation
  maintaining the chain↔flag invariant and that the canon add function itself
  (allocation, duplicate handling) is a different function outside this module's
  scope. **Documentation is honest — no silent canon claim; no flag.**

## Non-blocking observations (do not change any verdict)
- add_entry sets presence bits for flag-byte indices 18..20 (types 144..167)
  where the canon mutators guard flag writes at (type>>3) < 0x12; unobservable
  through get_extra_data (gate 1 returns None first) and through all 54
  accessors (types <= 137).
- BsExtraData::payload_dword panics if a constructed entry holds fewer payload
  dwords than an accessor's offset, where canon reads raw memory; a container
  modelling artifact — the audited rows' computation (lookup → dword load at
  disp → 0 fallback) is fully present, and all tests plant 3 dwords covering
  the maximum disp 0x14.

## VERDICTS
- Rows (ledger lines): 273, 274, 275, 276, 279, 280, 281, 283, 284, 285, 293,
  294, 295, 316, 343, 360, 363, 364, 365, 371, 373, 379, 380, 383, 395, 397,
  399, 400, 403, 420, 421, 422, 424, 427, 429, 432, 439, 440, 442, 444, 448,
  450, 452, 454, 456, 468, 471, 475, 489, 498, 579, 582, 584, 588 — **all PASS**.
- Seam (get_extra_data model of callee 0x0040a4c0): **PASS (non-blocking)**.
- Named FAIL rows: none.
