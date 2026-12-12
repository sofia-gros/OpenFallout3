# S2-RA-GEN-S001-GB — Independent re-audit of GEN-S001-GB (36 ledger-S001 G-B rows)

Lane: S2-RA-GEN-S001-GB. VM-side, READ-ONLY (no code changes, no ledger edits, no PC builds).

## Scope
- Subject: commit 291d55f on branch port/s2-w27 (parent 333da37), one file:
  crates/fo3_gamebryo_core/src/extra_data.rs (+379).
- 36 ledger-S001 G-B rows: claimed all `push <type imm>; call <callee>; ret`
  (call-and-return, not tail-jump). Two shapes:
  - 12 lookup thunks -> slice-1 `get_extra_data` (callee 0x0040a4c0, contract proven in
    S2-RA-GEN-S001-GA-STATUS.md; verify thunks call THAT callee, result passed through).
  - 24 remove thunks -> new `remove_extra_data` primitive modelling a sibling remove callee.

## Method
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 verified
  cca1519163124089e768cfe336c416a5 (matches brief). The binary arbitrates.
- Disassemble each of the 36 bodies + the remove callee in full from the exe myself.
- Fetch extra_data.rs at 291d55f from PC worktree w27 via ssh-pc.sh; prove identity by
  LF-normalized content hash + git blob SHA-1 cross-check (blob SHA-1 is arbiter).
- Per-row PASS/FAIL; any unproven element = FAIL with element named.
- Naming grep, remove-callee model verdict, test review (8 new tests).

## Progress
- [x] Status file created; exe MD5 verified.
- [x] Read impl status (VA/line list) + GA audit status.
- [x] Fetch code + blob SHA-1.
- [x] Disassembly audit (36 bodies + remove callee).
- [x] Naming / tests / verdicts.

## Identity evidence
- Exe MD5 cca1519163124089e768cfe336c416a5 — matches brief.
- PC w27 HEAD = 291d55f, parent 333da37 (verified via ssh-pc.sh).
- Diff scope of 291d55f: exactly ONE file, extra_data.rs (parent blob
  23acad4d… = the GA-audited slice-1 blob, new blob below).
- **extra_data.rs blob SHA-1 at 291d55f: 9b15fd0fc271bd6ded01328e29c1d95f42986f30**
  — fetched via `git cat-file` + scp; locally recomputed git blob SHA-1 over the
  received bytes == PC blob exactly (45,508 bytes, LF, 941 lines).
  SHA-256 (LF bytes): 52d41389de14d7d6711ad56c4dd8b260ca29290bcf4ac724bd974e19db8581af.
- Ledger: all 36 VAs sit at the impl record's stated lines in ledger-S001.tsv
  (checked against the pre-flip copy), every row's verdict 関数がない未実装.

## Audit 1 — the 36 thunk bodies (own capstone sweep, scratch sweep-thunks.txt/json)
**36/36 byte-exact**: every body is exactly 8 bytes `6a <imm8> ; e8 <rel32> ; c3`
= `push <type>; call <callee>; ret` (plain ret, NOT ret-imm, NOT a tail jump),
followed by int3 padding. Push imm == the row's claimed type on all 36.
Callee split reproduced independently:
- 12 lookup thunks call **0x40a4c0** (the slice-1 lookup callee) — lines
  272, 289, 465, 467, 486, 491, 494, 496, 497, 500, 504, 505.
- 24 remove thunks call **0x40a3f0** — lines 323, 324, 325, 326, 327, 328, 329,
  330, 331, 332, 333, 334, 336, 338, 350, 437, 464, 469, 473, 477, 483, 485,
  487, 490.
Port cross-check (programmatic): exactly 12 `entry_for_type_*` wrappers calling
`get_extra_data(<same type>)` and 24 `remove_entry_for_type_*` wrappers calling
`remove_extra_data(<same type>)`; per-row (type, primitive) == exe (type, callee)
on all 36 rows, 0 mismatches, no extra/missing wrappers. Type 85 correctly has
BOTH a lookup wrapper (line 486) and a remove wrapper (line 487).

## Audit 2 — REMOVE callee 0x40a3f0, disassembled in full myself
(scratch callee-remove-40a3f0.txt; 0x40a3f0–0x40a4ba, `ret 4`)
Element-by-element vs the lane's model — **all confirmed**:
1. **No presence-flag gate**: the only flag-byte access in the whole body is the
   clear at 0x40a498, AFTER the walk. Entry: lock acquire (0x409a80 on global
   0x106c980, same helper as the lookup), then head = [this+4] and the walk
   starts immediately. Type byte read from the stack arg ([esp+0xc] after two
   pushes).
2. **Walk / first match**: loop compares byte [entry+4] vs type, advances
   [entry+8], tracks predecessor in eax; first match wins; chain end (or null
   head) jumps straight to the flag-clear block at 0x40a478.
3. **Unlink**: match with predecessor → [prev+8] = [entry+8]; match at head →
   [this+4] = [entry+8]. Exactly the port's link-pointer unlink.
4. **Destroy**: after unlink — epoch bump `add [0x106c964],1`, TLS cache-counter
   bump and, only if the cached list == this list and type <= 0x8c, zeroing of
   that type's cache slot (cache coherence only, same unmodelled seam class as
   slice 1, GA-proven non-observable); then `mov edx,[entry]; mov eax,[edx];
   push 1; call eax` with ecx = entry — the vtable slot-0 deleting destructor
   with delete flag 1. Port models this as `drop(removed)` after taking `next`
   out (only the removed node is dropped). See non-blocking seam (a).
5. **Presence-bit clear**: block at 0x40a478 is reached from BOTH the found path
   (fall-through after destroy) and the not-found paths (je/jmp) — i.e. the
   clear runs whether or not an entry was found, AFTER the walk/destroy.
   Condition: `shr eax,3; cmp eax,0x12; jae skip` → clear only if
   (type>>3) < 0x12; bit = ~(1 << (type&7)) ANDed into byte [this+8+(type>>3)].
   Port identical (`flag_byte < LOOKUP_FLAG_BYTE_LIMIT`, after the unlink).
   Duplicate case follows from the instruction order: one removal clears the
   bit even when a second same-type entry remains — port models exactly this.
6. **Type >= gate bound** (type>>3 >= 0x12): the WALK and DESTROY still run
   (they precede the gate, which guards only the clear); only the flag clear is
   skipped. Port identical. (No row's type reaches the bound anyway: remove
   types <= 91, lookup types <= 117.)
7. Lock release (refcount [0x106c984], release via import when it hits 0) —
   internal, non-observable, as in slice 1.
**Remove-callee model verdict: PASS.** Every element the lane claimed is present
in the bytes, in the claimed order, with the claimed conditions.

## Audit 3 — the 12 lookup thunks / lines 497 & 505
Each lookup thunk is `push imm; call 0x40a4c0; ret` with NO instruction between
call and ret — eax passes through untouched. The lookup callee returns the entry
pointer (or null) in eax (its tail moves the result into eax and ends `ret 4`;
GA audit). Therefore:
- Line 497 (0x0040e580, type 96): true return element = **entry pointer / null in
  eax**. The ledger trace's bool rendering (HasFlagM) is a decompiler
  interpretation; the binary has no test/conversion. Port (Option<&BsExtraData>)
  follows the binary. CORRECT.
- Line 505 (0x0040e700, type 115): true return element = **entry pointer / null
  in eax** (the ledger trace itself reads `RET FUN_0040a4c0(0x73)`; the SIG's
  int is the decompiler's typing). Port follows the binary. CORRECT.
- All other 10 lookup rows: same passthrough; port returns the get_extra_data
  result unchanged. CORRECT.

## Audit 4 — calling conventions / return channels
Both callees are thiscall (this in ecx, forwarded untouched by the thunks) with
one stack argument (the type byte) and end `ret 4` — callee cleans the pushed
argument (verified: remove callee 0x40a4ba `ret 4`; lookup callee 0x40a587
`ret 4`). The thunks themselves take no stack arguments and end with plain
`ret` (0xc3) — consistent: the 4 bytes they push are consumed by the callee's
ret 4. Lookup returns its pointer in eax; the remove callee leaves no defined
return value (eax ends as type>>3 bookkeeping) and the ledger traces type the
remove thunks void — the port's `()` return matches the observable contract.

## Audit 5 — layout / naming
- Naming grep over the committed file: 0 hits for FUN_, DAT_, Cls_,
  GlobalObjectO2, and for canon-address patterns (0x0040…, 40a4c0, 40a3f0).
  Constants are structural (0xC payload offset, 0x12 flag-byte limit).
- `remove_extra_data` sits beside `get_extra_data` in the same impl block, same
  seam-primitive style and doc treatment (observable contract stated, cache/
  epoch/lock explicitly declared unmodelled internals) — consistent with
  slice-1 conventions.

## Audit 6 — the 8 new tests
All 8 read; expected values derive from the exe semantics I verified, not from
the implementation's output:
- ENTRY_TABLE (12 types) and REMOVE_TABLE (24 types) == my exe sweep exactly;
  the two `*_covers_every_row` tests pin the counts and type distinctness.
- `every_entry_accessor_returns_planted_entry` / `..._none_when_type_absent`:
  lookup passthrough + absence, per the callee contract.
- `every_remove_accessor_removes_only_its_type`: plants the target BEHIND
  another entry (interior unlink), asserts the other entry and its flag
  survive, the removed type's flag is cleared and lookup then reports absent.
- `remove_clears_presence_flag_even_when_entry_absent`: flag set, no entry —
  remover still clears it. Exactly the 0x40a478 both-paths reachability.
- `remove_walks_chain_without_presence_flag_gate`: entry linked with flag
  clear — lookup returns None yet remove still removes it. Exactly the
  no-gate walk.
- `remove_first_duplicate_still_clears_presence_flag`: two type-45 entries;
  head-side one removed (payload check confirms WHICH one), flag cleared, the
  survivor is lookup-invisible. Exactly the binary's instruction order.
Each of these would fail against a flag-gated remove or a found-only clear.

## Non-blocking seams (named, do not change any verdict)
(a) Destroy step: canon invokes the entry's dynamic-type deleting destructor
    (flag 1 = also frees storage); the port's `drop` drops the generic
    BsExtraData node (payload Vec included). Derived-entry destructor side
    effects belong to derived entry types that this module does not yet model
    (payload is dwords only) — nothing observable within the module's modelled
    surface is lost. Same seam class as slice 1's unmodelled cache/lock.
(b) Remove callee's cache/epoch/lock bookkeeping (epoch bump, TLS cache-slot
    zeroing bounded by type <= 0x8c, lock acquire/release) is unmodelled;
    GA proved the lookup cache can never return an entry the walk would not,
    and the remove path only invalidates — coherence maintenance, no
    observable difference.
(c) Line 505's ledger mangled name suggests a free-function signature to the
    decompiler, but its body bytes are identical in shape to the other 11
    lookup thunks (ecx forwarded untouched, callee cleans the pushed arg);
    modelling it as a list method matches the computation exactly.

## VERDICTS — 36/36 PASS, 0 FAIL
Lookup rows (12) — PASS: line 272 (VA 0x0040a980, type 45), line 289
(0x0040ac60, 47), line 465 (0x0040dd80, 29), line 467 (0x0040ddb0, 72),
line 486 (0x0040e350, 85), line 491 (0x0040e410, 90), line 494 (0x0040e4f0, 94),
line 496 (0x0040e570, 95), line 497 (0x0040e580, 96), line 500 (0x0040e620, 110),
line 504 (0x0040e6f0, 117), line 505 (0x0040e700, 115).
Remove rows (24) — PASS: line 323 (VA 0x0040b880, type 16), line 324
(0x0040b890, 45), line 325 (0x0040b8a0, 41), line 326 (0x0040b8b0, 64),
line 327 (0x0040b8c0, 42), line 328 (0x0040b8d0, 43), line 329 (0x0040b8e0, 21),
line 330 (0x0040b8f0, 33), line 331 (0x0040b900, 37), line 332 (0x0040b910, 36),
line 333 (0x0040b920, 63), line 334 (0x0040b930, 13), line 336 (0x0040b960, 48),
line 338 (0x0040b9a0, 62), line 350 (0x0040bbd0, 86), line 437 (0x0040d2b0, 78),
line 464 (0x0040dd70, 69), line 469 (0x0040dde0, 65), line 473 (0x0040df20, 66),
line 477 (0x0040e060, 61), line 483 (0x0040e280, 74), line 485 (0x0040e340, 77),
line 487 (0x0040e360, 85), line 490 (0x0040e400, 91).
Remove-callee (0x40a3f0) model as a whole: **PASS**.
Named FAIL rows: none.
