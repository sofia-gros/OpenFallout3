# S2-RA-GEN-S001-GE — STATUS (independent re-audit, read-only) — COMPLETE

Lane: S2-RA-GEN-S001-GE. VM-side, READ-ONLY (no code changes, no ledger edits, no PC builds).
Subject: commit d25330d on branch port/s2-w27 (PC worktree A:\Project\openfo3-s2-w27), stacked on 1479609.
Scope: 10 rows of ledger-S001 — lines 384 (type 55), 396 (3), 398 (59), 401 (81), 433 (60), 443 (11), 449 (68), 451 (116), 453 (103), 455 (99).
Evidence basis: real exe VAs, VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — verified.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-s001-ge/ (sweep.py, sweep-setters.txt/json, analyze.py, callees.py/txt, diff_raw.txt)

## Stages
- [x] Early status written; impl status + RA GA/GB/GC/GD contracts read; ledger lines verified (all 10 VAs at stated lines, verdict 関数がない未実装)
- [x] Committed file identity proven; diff confinement verified
- [x] Own disassembly sweep: 10 setter bodies + list-add callee 0x40a320 (incl. switch tables) + type-55 ctor 0x41dd00 + remove callee head re-check
- [x] Port element-by-element comparison
- [x] 6 new tests vs canon; naming grep
- [x] Verdicts recorded

## Identity / diff confinement
- PC git log: d25330d on top of 1479609 ✓. `git diff-tree -r d25330d` = exactly ONE file, crates/fo3_gamebryo_core/src/extra_data.rs.
- Blob SHA-1 of extra_data.rs at d25330d = 6afed7e7cf7368ab34c29b055f5a11e4def68ba6 (PC rev-parse); the audited copy (impl lane scratch extra_data.rs) recomputes to the identical blob SHA-1 over LF bytes — identity proven.
- Diff 1479609→d25330d (fetched via PC SSH git diff): **+239 / −0, one file** — claimed +239 exact.

## Audit 1 — the 10 setter bodies (own capstone sweep, no sampling)
**10/10 identical shape, 67 instructions each, 0 deviations.** Per body, from the exe:
1. SEH prologue + stack cookie (vehicle; see Audit 4).
2. `mov edi, [esp+0x1c]` (the dword value arg); **`test edi,edi` FIRST**; `push <type imm>`; `je` → the remove call. The type immediate is pushed before the branch, so it serves both callees. Per-row type immediates extracted from the exe: L384=0x37(55), L396=3, L398=0x3b(59), L401=0x51(81), L433=0x3c(60), L443=0xb(11), L449=0x44(68), L451=0x74(116), L453=0x67(103), L455=0x63(99) — all == claimed == port wrapper types.
3. Zero branch: `call 0x40a3f0` with ecx = the list (entry ecx, untouched on this path) and the type as the stack arg — the RA-GB-proven remove callee, argument order (thiscall this + pushed type, callee `ret 4`) exactly as GB proved. The port calls `remove_extra_data(data_type)` unconditionally on value==0 ✓ (Audit 3).
4. Nonzero: `call 0x40a4c0` (RA-GA-proven lookup); `test eax,eax`; found → `mov [eax+0xc], edi` (store at +0xC) and return. Port: `get_extra_data_mut` (GD-proven textually identical gates/order) → `payload_dword_mut(0xC) = value` ✓.
5. Miss: allocator call 0x86b930 with ecx = heap singleton 0x1090a78 and pushed size — **0x14 for type 55 only, 0x10 for the other nine** ✓; then the per-type ctor (ecx = allocation), then `mov [eax+0xc], edi`, then `push eax; ecx=list; call 0x40a320` (list-add). Order ctor → store → list-add == port `construct(); store; add_entry_at_tail(entry)` ✓.
6. Ctor targets per row, all == the RA-GC-audited no-arg `new_for_type_<T>` for that type (GC per-row list): 3→0x409420 (GC L226), 59→0x41dd60 (L745), 81→0x41ddc0 (L747), 60→0x41de40 (L750), 11→0x409550 (L232), 68→0x41e120 (L761), 116→0x41dbb0 (L737), 103→0x41e180 (L763), 99→0x41e1e0 (L765). The port wrappers pass exactly `BsExtraData::new_for_type_<same T>` ✓ (grep-verified all 9 exist and are the ones referenced).
7. Type 55 ctor 0x41dd00 disassembled in full by me: `mov eax,ecx; xor ecx,ecx; [eax+4]=0x37; [eax+8]=0; [eax]=0xdb7050 (vtable); [eax+0xc]=0; byte [eax+0x10]=0; ret`. Port `construct_entry_for_type_55` = `BsExtraData::new(55, vec![0,0])`: type 55 ✓, next None ✓, payload dword 0 = 0 ✓, payload dword 1 = 0 — which zeroes the +0x10 byte ✓ and additionally zeroes the upper 3 bytes of dword 1, where canon leaves uninitialised heap (no defined value). Every defined element matches; the extra zeroing touches only bytes canon leaves undefined. The slice does NOT claim type 55's standalone ctor row ✓ (no `new_for_type_55` exists in the file; grep confirms). Alloc 0x14 = header 0xC + 2 dwords, consistent with the port's 2-dword payload.

## Audit 2 — the tail-link seam (list-add callee 0x40a320, disassembled in full + tables decoded)
- Entry: lock acquire 0x409a80 on 0x106c980 (same unmodelled coherence seam as GA/GB); arg entry = [esp+0xc]; type = byte [entry+4].
- Switch: `eax = type − 0xC; cmp eax, 0x1f; ja 0x40a3a4`. Byte table at 0x40a3c8 + jump table at 0x40a3c0 decoded by me: only two real targets. **Head-insert block 0x40a351 is selected exactly for types {12, 13, 14, 21, 43} = {0x0C, 0x0D, 0x0E, 0x15, 0x2B} — identical to the RA-GA-proven prepend set.** All other in-range types (15–20, 22–42) and every out-of-range type take the tail block 0x40a3a4.
- **None of the 10 slice types (55, 3, 59, 81, 60, 11, 68, 116, 103, 99) is in 12..43 at all** (11 and 3 underflow the unsigned compare; the rest exceed 43), so all 10 take the tail block — the lane's claim holds, and the stronger statement also holds: no slice type could head-insert under any reading of the table.
- Tail block 0x40a3a4: head = [list+4]; null head → jump to 0x40a35b (store entry as head); else walk `while [entry+8] != 0: entry = [entry+8]`, then `[last+8] = new entry`. **The new entry's own next link is never written on this branch** (the head-insert block does write it; the tail block does not). Port `add_entry_at_tail`: None→head; else walk `while last.next.is_some()` and set `last.next = Some(boxed)`; the boxed entry's own next (None from the ctors) untouched ✓ element-for-element.
- Presence-bit set: tail block falls into the shared block at 0x40a35e — AFTER the link: `ecx = type; eax = type>>3; cmp eax, 0x12; jae skip; or byte [list+8+eax], 1 << (type & 7)` (signed-%8 fixup, equal to &7 for byte inputs). Port: after linking, `if flag_byte < LOOKUP_FLAG_BYTE_LIMIT { present_flags[flag_byte] |= 1 << (data_type & 7) }` ✓ same position (post-link), same gate (< 0x12). All 10 slice types have flag_byte ≤ 14 < 0x12, so the bit is set on every create ✓ (canon and port agree).
- Lock release at the tail (refcount [0x106c984]) — internal, non-observable, same seam class as GA.
**Tail-link seam verdict: PASS.** `add_entry_at_tail` expresses exactly the branch these 10 types take; it is correctly distinct from the head-link construction helper `add_entry`.

## Audit 3 — remove-on-zero path
The setter's zero branch calls 0x40a3f0 directly (no gate in the setter; ecx=list, type pushed before the `je`). RA-GB proved that callee: no presence-flag gate, first-match walk, unlink + deleting destructor, presence-bit clear on BOTH found and not-found paths under the (type>>3) < 0x12 gate. Port `set_or_create_value`: `if value == 0 { self.remove_extra_data(data_type); return; }` — unconditional call of the GB-proven model ✓.

## Audit 4 — alloc failure / SEH
- Alloc-failure: after the allocator returns, `test eax,eax; je` → the null block: `xor eax,eax; push eax; ecx=list; mov [eax+0xc], edi` — a store through address 0xC that faults before the list-add call is even reached. Canon has NO defined outcome on this path (unconditional null dereference, crash class). Port: allocation failure aborts inside the Rust allocator (Vec/Box allocation failure = abort). Same observable class (process death, no defined result, no defined path lost) under the standing crash-equivalence rule. **PASS.**
- SEH frame: the bodies' remaining instructions are the SEH prologue/epilogue, the stack-cookie load/xor, and a frame-state store (`mov [esp+0x14], 0`) on the alloc branch — I enumerated all 67 instructions per body; the handler/scope machinery performs no store to the list, the entry, or any global, and no computation feeding a result. Vehicle only ✓. The lock in the callees is likewise coherence-only (GA/GB).

## Audit 5 — the 6 new tests (read in the diff; expected values canon-derived)
- `set_or_create_table_covers_every_row`: 10 entries, types distinct; the type set == my exe-derived set.
- `every_setter_creates_entry_with_value_when_absent`: empty list, nonzero value → entry found with dword 0 == value, chain == [type] (canon create path).
- `every_setter_appends_created_entry_at_tail`: two planted entries (chain [0x7D, 0x7E] via the head-link helper), setter creates → chain [0x7D, 0x7E, type] — **the distinguishing tail-position case**: a head-link model would produce [type, 0x7D, 0x7E] and fail. Canon-derived from Audit 2.
- `every_setter_overwrites_existing_entry_in_place`: chain order/length unchanged, only dword 0 replaced (canon found-path store).
- `every_setter_with_zero_removes_entry`: planted entry removed and lookup-absent after value 0; value 0 on an absent type creates nothing (canon remove-on-zero, both-paths semantics per GB).
- `type_55_created_entry_has_zeroed_second_dword`: dword at 0x10 == 0 with dword 0 == value (canon ctor55's +0x10 zero byte; the port's whole-dword zeroing is the disclosed model of the undefined remainder).
All 6 assert canon behaviour, not implementation echoes; each would fail against a head-link, a flag-gated remove, or a missing zero-branch.

## Audit 6 — naming / scope
- Naming grep over the full committed file and over all 239 added lines: 0 hits for FUN_, DAT_, Cls_, GlobalObjectO2, and for canon-address patterns (0x0040…, 40a320, 40a3f0, 40a4c0, 41dd00, the SEH scope constant). Hex literals in the new code are structural (0xC offset, 0x12 limit) and test sentinels only.
- Diff confinement: exactly 1 file, +239/−0 ✓ as claimed.

## Non-blocking observations (do not change any verdict)
- The port's `add_entry_at_tail` models only the tail branch of 0x40a320, which is exactly the branch all 10 slice types take; its doc comment states this scope honestly (it does not claim the head-insert cases {12,13,14,21,43}, which belong to other rows). Same documented-partial-seam pattern as earlier slices.
- Type 55: port zeroes all of payload dword 1 where canon zeroes only its low byte and leaves the rest undefined — no defined-behaviour divergence (Audit 1.7).
- The setter bodies push the type immediate before the zero-branch `je`; the port's helper passes the type as an ordinary argument to both callees — argument identity and order at each call are the same; the push placement itself has no observable effect.

## VERDICTS — 10/10 PASS, 0 FAIL
- Line 384 (VA 0x0040c440, type 55) — PASS
- Line 396 (VA 0x0040c710, type 3) — PASS
- Line 398 (VA 0x0040c800, type 59) — PASS
- Line 401 (VA 0x0040c910, type 81) — PASS
- Line 433 (VA 0x0040d040, type 60) — PASS
- Line 443 (VA 0x0040d3d0, type 11) — PASS
- Line 449 (VA 0x0040d6d0, type 68) — PASS
- Line 451 (VA 0x0040d7c0, type 116) — PASS
- Line 453 (VA 0x0040d8b0, type 103) — PASS
- Line 455 (VA 0x0040d9a0, type 99) — PASS
- Tail-link seam (`add_entry_at_tail` model of 0x40a320's tail branch): **PASS (non-blocking)** — switch range, prepend set, link position, next-link untouched, and post-link presence-bit set under the < 0x12 gate all verified from the exe.
- Remove-on-zero seam: **PASS** (unconditional call of the RA-GB-proven remove model).
- Alloc-failure / SEH: **PASS** under crash-equivalence; SEH is a vehicle with no observable computation.
Named FAIL rows: none.
