# S2-RA-GEN-S001-GFG — Independent re-audit (VM-side, READ-ONLY)

Lane: S2-RA-GEN-S001-GFG. No code changes, no ledger edits, no PC builds by this lane.
Subject: commit 231cf08a8049c3616e7cd7b7c3b5f24fb049df6a on branch port/s2-w27 (parent d25330d).
Scope: 16 ledger-S001 rows — G-F 8 (types 14,4,7,129,8,89,140,6) + G-G 8 (types 32,28,25,47,112,90,95,117).
Evidence basis: real exe ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified at lane start; matches brief).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-s001-gfg/ (sweep.py, verify.py, gf/gg-listings.txt, verify-out.txt, callee-40ecb0.txt, extra_data_raw.txt).

## Identity / diff confinement
- PC w27 HEAD = 231cf08 (parent d25330d) via ssh-pc.sh.
- `git diff-tree -r 231cf08`: exactly ONE file, crates/fo3_gamebryo_core/src/extra_data.rs, numstat **266 insertions / 0 deletions** — matches the +266 claim, purely additive.
- extra_data.rs at 231cf08 fetched via `git show` over ssh-pc stdout: 94,539 bytes == PC blob size; locally recomputed git blob SHA-1 **663ce7c0c899dcf594338b4502ab2e91e6081cfe == PC blob** exactly (LF, no CR). File identity proven.
- Ledger: all 16 VAs sit at the impl record's stated lines in ledger-S001.tsv, every row's verdict 関数がない未実装; ledger traces name lookup FUN_0040a4c0 and remove-by-entry FUN_0040ecb0 with delete flag 1 — agrees with the binary on all 16 rows.

## Audit 1 — G-F bodies (own capstone sweep, strict pattern check, scratch verify-out.txt)
**8/8 exact.** Every body: `push <type>`; `call 0x40a4c0` (the RA-GA-proven lookup); `test eax,eax`; `jne` → the load instruction (target verified per row); `ret` (plain — returns the null lookup result in eax, observable value 0); found: `mov eax, dword ptr [eax+disp]`; `ret`. Displacements from the bytes: **0x10 for type 14 (0x0040bb20) ONLY; 0xC for the other seven** (types 4,7,129,8,89,140,6). Types 129/140 use push-imm32 form; same semantics.
Port: each row is `field_for_type_<T>_at_dword_<N>` over `field_dword_or_zero(type, offset)` with (14,0x10) and (others,0xc) — name-encoded index, body argument, and BRANCHED_ACCESSOR_TABLE all agree with the exe on 8/8. `field_dword_or_zero` = lookup → Some: payload dword at offset / None: 0. The binary's observable result on a miss is exactly 0 in eax, **including the entry-exists-but-flag-clear case** (lookup gate returns null; GA-proven) — the helper reproduces it element for element. Type 8's pointer-valued dword 0 is returned as the raw dword, as in the binary's dword load. **G-F seam (field_dword_or_zero over get_extra_data): PASS.**

## Audit 2 — G-G bodies + remove-by-entry callee 0x40ecb0 (the load-bearing audit)
Bodies **8/8 identical in shape**: `push esi; push <type>; mov esi,ecx; call 0x40a4c0; test eax,eax; je done; push 1; push eax; mov ecx,esi; call 0x40ecb0; done: pop esi; ret`. Type imms from the bytes: 0x20,0x1c,0x19,0x2f,0x70,0x5a,0x5f,0x75 = 32,28,25,47,112,90,95,117 — all match. The lookup gate comes FIRST; the callee is called only on the found path, always with delete flag **1**.
Callee 0x40ecb0 disassembled in full myself (0x40ecb0–0x40ed98, `ret 8`; scratch callee-40ecb0.txt):
1. Entry arg = [esp+8] after push ebp → ebp; `test ebp,ebp; je 0x40ed96` — **null entry returns immediately, before any flag clear** (unreachable from these wrappers, which gate).
2. Lock acquire (0x409a80 on 0x106c980) — unmodelled coherence seam, same class as GA/GB.
3. **Type read from the ENTRY**: `movzx ebx, byte ptr [ebp+4]` — the entry's own type byte, NOT an argument (the callee has no type argument; args are entry + delete flag). ebx feeds both the predecessor search and the flag gate.
4. Predecessor search = helper 0x40a590(type): flag-gated walk returning the predecessor of the FIRST entry whose type byte matches (0 if it is the head). Unlink: predecessor ≠ 0 → `[pred+8] = [entry+8]`; predecessor = 0 → `[list+4] = [entry+8]`. First-match only — duplicates: exactly one entry (the first) is unlinked.
5. Epoch bump `add [0x106c964],1` (twice over the body), TLS cache-counter bump, and cache-slot zeroing only if cached list == this list and type ≤ 0x8c — cache coherence only, GA-proven non-observable seam.
6. Delete flag = byte arg at [esp+0x18]: ≠0 → `mov eax,[ebp]; push 1; mov edx,[eax]; mov ecx,ebp; call edx` — vtable slot-0 deleting destructor with delete flag 1. ==0 → branch at 0x40ed42 zeroes `[ebp+8]` (entry's next) and keeps the entry (see Audit 3).
7. **Presence-flag clear, FOUND PATH ONLY**: `movzx ecx, bl` (entry type); `shr eax,3; cmp eax,0x12; jae skip`; clear bit `1<<(type&7)` in byte `[list+8+(type>>3)]`. Reached only after unlink+destroy of a non-null entry; the null path exits at 0x40ed96 before it. All 8 G-G types pass the gate (type>>3 = 4,3,3,5,14,11,11,14 — all < 0x12). Lock release via refcount [0x106c984].
Contrast with RA-GB remove-by-type (0x40a3f0) — **confirmed opposite on both elements**: that callee walks with NO flag gate and its clear block at 0x40a478 is reached from BOTH found and not-found paths; here the wrapper's flag-gated lookup decides everything — nothing found ⇒ callee never runs ⇒ flag untouched, and an entry hidden behind a cleared presence flag SURVIVES (lookup returns null for it).
Port: `remove_found_entry(data_type)` — returns immediately when `get_extra_data` is None (nothing happens, flag untouched); otherwise walks by type, unlinks the first match via the link pointer (predecessor-or-head, same result as the callee's predecessor write), `drop(removed)` models the deleting destructor, then clears the flag bit iff (type>>3) < 0x12. The port passes the wrapper's data_type where the binary reads the entry's type byte — observably identical, because the entry acted on is exactly the lookup's first match for that type, whose type byte equals it by the lookup's own match condition. 8 wrappers `remove_present_entry_for_type_<T>` call it with the exe's types. **G-G seam (remove_found_entry): PASS.**

## Audit 3 — delete-flag-0 branch
Present in the callee (0x40ed42: zero entry's next, keep entry) but exercised by NO row: all 8 bodies push 1 (verified in the bytes). The port models no delete flag at all — `remove_found_entry` has no flag parameter and always drops; grep for any flag parameter in the committed file: none. **PASS — unmodelled exactly as claimed, and unreachable from these rows.**

## Audit 4 — the 8 new tests (expected values from canon, not implementation output)
- `branched_accessor_table_covers_every_row` / `remove_if_present_table_covers_every_row`: tables == my exe sweep exactly (G-F (type,disp) set incl. (14,0x10); G-G type set), counts and distinctness pinned.
- `every_branched_accessor_returns_planted_field_value`: plants [0x11112222, 0x33334444]; type 14 expects the dword-1 value 0x33334444, the rest dword 0 — matches the exe disps.
- `every_branched_accessor_returns_zero_when_type_absent`: empty list → 0 AND entry-linked-with-flag-cleared → 0 — the binary's null→0 on both miss shapes; would fail against a flag-less lookup model.
- `every_remove_if_present_removes_only_its_type`: target planted behind a type-100 entry; only the target is removed, the other entry and its payload/lookup survive.
- `remove_if_present_does_nothing_when_type_absent` (**distinguishing**): flag bit SET, no entry — chain unchanged and flag bit STILL SET after the remover. A remove-by-type model clears the flag here and would FAIL this test.
- `remove_if_present_respects_presence_flag_gate` (**distinguishing**): entry linked with flag clear — lookup reports None and the entry SURVIVES (chain still holds it). A remove-by-type model (no gate) would remove it and FAIL.
- `remove_if_present_removes_first_duplicate_and_clears_flag`: two same-type entries — the head-side first match is removed (survivor payload proves which), flag cleared, survivor becomes lookup-invisible. Matches the callee's first-match + found-path clear order.
All 8 derive from the exe semantics verified above. (Impl lane reports the scoped suite green on PC: 37 passed; this RA lane is read-only and did not re-run it — verdicts rest on the byte-level and code-level audit.)

## Audit 5 — naming / scope
- Naming grep over the committed file: **0 hits** for FUN_, DAT_, Cls_, GlobalObjectO2; **0 hits** for canon-address patterns (0x00xxxxxx, 40a4c0, 40ecb0, 40a590). Constants present are structural (0xC/0x10 offsets, 0x12 flag-byte limit).
- Diff confinement: extra_data.rs only, +266/−0 (Audit header). No other file touched.

## Non-blocking seams (named, do not change any verdict)
(a) Callee's epoch bumps, TLS cache-slot zeroing (type ≤ 0x8c) and lock acquire/release are unmodelled in `remove_found_entry` — the same coherence-only seam class GA proved non-observable for the lookup cache and GB for remove-by-type; the remove path only invalidates.
(b) Destroy: canon invokes the entry's dynamic-type deleting destructor (flag 1); the port's `drop` drops the generic BsExtraData node (payload Vec included) — derived-entry destructor side effects belong to entry types this module does not yet model; nothing observable within the modelled surface is lost. Same seam class as GB (a).
(c) Callee's predecessor helper 0x40a590 is itself flag-gated and, for an entry not in the chain, would return the last node — unreachable from these wrappers (the lookup just returned that very entry from this list's chain), so the port's by-type first-match walk is observably equivalent on every reachable state.

## VERDICTS — 16/16 PASS, 0 FAIL
G-F rows — PASS: line 346 (VA 0x0040bb20, type 14, disp 0x10), line 351 (0x0040bbe0, 4, 0xC), line 352 (0x0040bbf0, 7, 0xC), line 355 (0x0040bc40, 129, 0xC), line 356 (0x0040bc60, 8, 0xC), line 357 (0x0040bc70, 89, 0xC), line 358 (0x0040bc80, 140, 0xC), line 562 (0x004117d0, 6, 0xC).
G-G rows — PASS: line 524 (VA 0x0040fce0, type 32), line 563 (0x004117e0, 28), line 564 (0x00411800, 25), line 566 (0x00411870, 47), line 587 (0x00412250, 112), line 598 (0x00413160, 90), line 599 (0x00413180, 95), line 601 (0x00413250, 117).
Remove-by-entry callee (0x40ecb0) model as a whole: **PASS**. Delete-flag-0 branch: correctly unmodelled, exercised by no row.
Named FAIL rows: none.
