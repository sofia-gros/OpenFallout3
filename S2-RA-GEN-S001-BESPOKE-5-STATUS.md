# S2-RA-GEN-S001-BESPOKE-5 — STATUS (independent re-audit)

Lane: S2-RA-GEN-S001-BESPOKE-5 (VM-side independent element re-audit)
Target: commit f63768e3739ee691222f06687017e0d4b77add51 on port/s2-w27 (parent a5219ef, BESPOKE-4-FIX) — HEAD, parent and clean tree verified read-only on the PC.
Files fetched read-only per-file via `git show` at f63768e, CRLF-normalised in scratch: extra_data.rs, flag_predicates.rs (diff = +40 / +698 lines, matches lane claim).
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 — VERIFIED.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-bespoke5/ (disx.py, disasm.txt, diff.txt, fetched .rs files)
Method: every row body disassembled with capstone from the binary, including every conditional-jump target, merged tails past the first `ret`, and callees (0x40a4c0 seam, 0x40a130, 0x4022f0, 0x402330, 0x4021b0, 0x402a10, 0x41d330, 0x40a320). Constants read from exe bytes myself. Ledger traces in ledger-S001.tsv used as the check; the binary arbitrated.

## RESULT: 8 PASS / 2 FAIL — do NOT flip L312 or L88

## Per-row verdicts

### L312 extra_data 0x0040b160 — FAIL (blocking)
- Present branch matches: call 0x40a4c0(0x25); if non-null, `fstp dword [eax+0xC]` stores the f32 argument at payload dword 0 (0x40b18f–0x40b193). The model's `set_field_dword(37, PAYLOAD_OFFSET=0xC, value.to_bits())` is exact there.
- DIVERGENT ELEMENT — the absent branch is missing entirely. Binary 0x40b1a9–0x40b1db: on lookup-miss it pushes 0x10 and calls the allocator 0x86b930 (ecx = allocator object 0x1090a78); if the allocation is non-null it calls ctor 0x41d330 with the float argument; then it calls add 0x40a320 with the constructed entry (or null). Ctor 0x41d330 verified instruction by instruction: `[obj]=0xdb5880` (vtable), `byte [obj+4]=0x25` (type 37), `[obj+8]=0` (next), `[obj+0xC]=float arg`. So canon CREATES a type-37 entry holding the value and links it into the list when absent.
- The implementation does nothing when absent (`set_field_dword` is present-only), and its new test `set_float_for_type_37_stores_only_when_present` pins the wrong behaviour (asserts no entry exists after the call on an empty list — canon would have created one).
- This row is a member of the get-or-create family the lane itself excluded elsewhere (its immediate neighbour 0x40b0c0, identical shape, was excluded — spot-checked below). The lane's candidate-table wording "only if present" is not a disclosure: no disclosure mentions the allocator/ctor/add branch. Not covered by disclosure (a).

### L590 extra_data 0x00412360 — PASS
Binary (0x412360, complete body): push 0x71 (113); call 0x40a4c0; if non-null return `[eax+0xC]`; else return 0. Model `field_dword_or_zero(113, 0xC)` is element-exact (present → payload dword 0; absent → 0). Inherits seam disclosure (a), non-blocking.

### L149 flag_predicates 0x00405750 — PASS (merged tail verified explicitly)
Whole body: `cmp byte [esp+4],0; jne 0x40575e; or byte [ecx+0x28],1; ret 4` / merged tail past the first ret at 0x40575e: `and byte [ecx+0x28],0xFE; ret 4`. The else-branch is exactly the AND 0xFE block sitting after the first `ret` — no other tail exists (int3 padding follows). Model: value==0 → `byte |= 1`, else `byte &= !1`, other bits preserved, u8 argument matching the byte compare. Exact.

### L59 flag_predicates 0x00402350 — PASS
Binary: kind 1 → holder flags `[holder+0x58]` shr 5, tested against kind low byte (= bit 5); kind 2 → shr 6, test bit 0; kind 0 → shr 4, test bit 0; any other kind → return false with no stores and no holder dereference order change. Shared pass tail 0x402399: `fld [0xdb38b8]; mov [ecx+0xC],edx (kind); fstp [ecx+0x18]; al=1`. Constant read from exe bytes myself: bytes at 0xdb38b8 = `00 00 80 BF` = −1.0f. Model `apply_kind` matches bit numbers, store targets (+0xC presence = kind, +0x18 scale = −1.0), and the no-store false paths.

### L64 flag_predicates 0x004027c0 — PASS
Verified element by element against 0x4027c0–0x4028a7:
- `mov [esi+0x14], [edi+0x14]` holder replacement first, then call 0x402350 with source presence `[edi+0xC]` — model order identical (apply_kind therefore reads the NEW holder, as in canon).
- Field +0x0: source value suppressed to 0 by source-holder bit 8; self-side gate = (new) holder bit 8 clear AND value ≥ 0 (signed jl); on pass, −1.0 (fld [0xdb38b8], `fst` non-popping) stored to +0x18 before the value store. Model matches.
- Field +0x4: source value suppressed by source-holder bit 9 OR source presence `[edi+0xC]==0`; self-side gate = holder bit 9 clear AND self presence `[esi+0xC]!=0` read AFTER apply_kind may have overwritten it AND value ≥ 0. Model matches, including reading the post-apply_kind presence.
- Field +0x8: bit 7 suppression/gate on both sides, value ≥ 0, `fstp` on pass. Model matches.
- Field +0x10: index = source holder `[+0x98]`, entry = `[index*16 + 0xf462b8]`, bit 1 of entry dword 0 (shr 1, test bit 0) selects source +0x10, else −1 (`or eax,0xffffffff`). Model `table.entry(...)[0]` bit-1 test matches (stride 16 verified at both call sites).
- Text: `add edi,0x1C; push edi; ecx=esi; call 0x4021b0` — see disclosure (b). Model clone assignment matches observable content.
- Final store UNCONDITIONAL (brief point verified): 0x40289c `fld [0xdb38b8]; fstp [esi+0x18]` runs on every path after the text call. Model sets `scale = -1.0` last, unconditionally. Exact.

### L190 flag_predicates 0x00407b10 — PASS
Binary: `cmp eax,5; ja → return 0` (unsigned — negative bit patterns also return 0, equivalent to the model's u32 parameter); jump table at 0x407b48 decoded from exe bytes = [0x407b20, 0x407b26, 0x407b2c, 0x407b32, 0x407b38, 0x407b3e], whose handlers load the six consecutive dwords 0x106c818, 81c, 820, 824, 828, 82c in index order. Model `[i32; 6]`, index ≤ 5 → cell, else 0. Exact. Disclosure (g) applies.

### L110 flag_predicates 0x00404080 — PASS (ungated verified)
Binary swaps, in this exact order, dwords at +0x00, +0x04, +0x44, +0x08, +0x0C, +0x10, then the WORD at +0x14 (16-bit load, byte exchange via dh/dl, 16-bit store — neighbouring bytes +0x16/+0x17 untouched), then dwords at +0x18, +0x1C, +0x20, +0x24, +0x28, +0x2C, +0x30, +0x34, +0x38, +0x3C, +0x40 — 17 dwords + 1 word, NO gating byte or branch anywhere in the body (brief point verified). Model's offset list and word reverse match exactly, including order.

### L843 flag_predicates 0x0041ff20 — PASS
- Callee 0x40a130 disassembled: other==null → return 1; else return `setne` of byte compare `[ecx+4]` vs `[other+4]`. Caller: callee returns 0 (type bytes EQUAL) → return true at once; nonzero (bytes differ) → proceed. Model: same type byte → true immediately, differ → proceed. Exact (the model's internal `base_differs` naming is inverted but the observable logic is canon's).
- Count compare: `[esi+0x14]` vs `[ebp+0x14]`, unequal → true. Model Vec-length compare matches.
- Subset walk: own items in order, each searched over the WHOLE other array from index 0 (inner index eax reset per item; matched items are NOT consumed — verified: no marking/removal in 0x41ff51–0x41ff8e); not found → true; all found → false; own count 0 (unsigned jbe) → false. Model `contains` walk matches, including the duplicate case (own [5,5] vs other [5,6] → false, pinned by the test).
- Absent-other path is UB in canon — disclosure (d).

### L88 flag_predicates 0x00403360 — FAIL (blocking)
- DIVERGENT ELEMENT — the 2nd and 3rd parameters' gates are swapped relative to the binary. Stack-argument mapping verified from the prologue (sub esp,8; push ebp/ebx/esi/edi → arg1 at [esp+0x1C], arg2 at [esp+0x20], arg3 at [esp+0x24]; ret 0xC confirms 3 args):
  - Binary arg2 ([esp+0x20], 0x4033be): bypass value **3**; gate compares item field `[esi+0xC]` against arg2.
  - Binary arg3 ([esp+0x24], 0x40339e): bypass value **0x49**; gate = table entry (index = arg1, dword 0 bit 1) set AND holder field `[ebx+0x9C]` != arg3 → skip.
  - The ledger trace agrees positionally (its "range" is arg2 compared to item+0xC; its "associatedActorValue" is arg3 compared to holder+0x9C).
  - The model `total_for(archetype, range, associated)` applies the 0x49 bypass and the +0x9C compare to its 2nd parameter (`range`) and the 3-bypass and +0xC compare to its 3rd parameter (`associated`) — exactly interchanged. A canon-positional call (a, r, s) and a model call (a, r, s) therefore diverge whenever the two gates discriminate (e.g. canon (2, 7, 1) over the test's own fixture yields 0; the model yields 28).
- Everything else in the row verifies: archetype gate `[holder+0x98] == arg1` first; gate order (arg3 gate before arg2 gate) matches the model's evaluation order; count getter 0x402330 (bit 7 → 0, else `[item+8]`) called TWICE when positive, once otherwise, result ≤ 0 → 1 (lane's double-call disclosure verified in binary at 0x4033ce/0x4033d9 and the getter is pure); base getter 0x4022f0 (bit 8 → 0, else `[item+0]`); `imul` 32-bit signed product, converted once via fild/fstp to f32; holder bit 2 (flags shr 2) selects total−amount vs total+amount; total re-stored as f32 after every item; chain walk order and null-item skip match the Vec model. The single defect is the parameter swap. The new test pins the swapped interpretation (its (2, 7, 1) → 28.0 expectation is the model's, not canon's).

### L132 flag_predicates 0x00404eb0 — PASS
Binary: temp copy of own text built by 0x402a10 (verified: zeroed temp, Set from `[ecx+0x3C]` buffer). New text null → differs iff stored first byte != 0 (83 38 00 is a BYTE compare at 0x404ede), then Set(null, 0) clears. New text non-null → `call 0xc009eb` (C-string compare of stored buffer vs new text); stored buffer null → differs (esi = −1 path). Replace only when compare result != 0, via 0x4019c0 Set(new, 0) on the +0x3C sub-object. Model (None → differs iff stored non-empty, clear; Some → differs iff whole-string unequal, replace) matches on all canon-reachable states. Disclosure (c) covers the only divergence class.

## Disclosure judgements

- (a) extra_data lookup seam (callee 0x40a4c0, ledger L266, itself 未実装) — **NON-BLOCKING** for L590 and for L312's present branch: the standing seam class from prior S001 slices; the observable contract (type-byte lookup, entry-or-null) is what both rows consume. It does **NOT** cover L312's omitted create branch — that omission is undisclosed and is the L312 FAIL above.
- (b) 0x4027c0 string-assign (0x4021b0, 未実装) modelled as String clone assignment — **NON-BLOCKING**. Verified 0x4021b0: this = owner, destination is owner's text sub-object at +0x1C, source is the argument pointer to the other text object, assigned via 0x5ae2d0 (the null-argument branch builds an empty temp — unreachable from L64, whose argument is always &source+0x1C). Content-copy observable equivalence holds; internal string layout is not computation. BESPOKE-3 precedent stands.
- (c) 0x404eb0 whole-String compare vs canon C-string compare — **NON-BLOCKING**. Canon's stored text is only ever built through C-string Set calls (0x4019c0 from `const char*`) and the new text arrives as `const char*`, so interior-NUL content is unreachable on both sides in canon; the divergence exists only for model-only states (a Rust String carrying an interior NUL has no canon counterpart for this row's data).
- (d) 0x41ff20 absent-other returns true where canon dereferences unconditionally — **NON-BLOCKING** under the owner's 2026-12-05 UB ruling. Verified: callee 0x40a130 returns 1 for a null other, the caller then executes `cmp [ebp+0x14], ebx` with ebp = null (0x41ff3d) — no defined canon result exists to match. (The null-item-array-with-nonzero-count state is likewise unrepresentable/broken in canon; the model holding items as a Vec whose length is the count is the landed convention.)
- (e) Holders at owner+0x14 modelled by value — **NON-BLOCKING**. In all three rows (0x402350, 0x4027c0, 0x403360 and getters 0x4022f0/0x402330) canon dereferences the holder pointer unconditionally (`[ecx+0x14]` then `[holder+0x58/+0x98/+0x9C]`); an absent holder has no defined canon result (UB class). The by-value model preserves every defined-state element. Landed convention.
- (f) RecordTypeTable indexed as a Vec (canon unchecked index) — **NON-BLOCKING**. Canon forms `[index*16 + 0xf462b8]` with no bounds check (verified at 0x402879 and 0x4033aa); an out-of-range index is UB in canon, and in-range reads (stride 16, dword 0) are identical in the model.
- (g) 0x407b10 six global cells modelled as a held [i32; 6] — **NON-BLOCKING**. The six cells are consecutive dwords 0x106c818..0x106c82c read by index through the verified jump table; the global addressing that reaches them is not computation, and the held-array model reproduces every defined result including the out-of-range → 0 path.

## Exclusion spot-checks (slice-size deviation claim)

Lane claim: ~90 candidate bodies disassembled; remaining small rows are dependency-blocked. Spot-checked 4 excluded bodies across 4 families — all exclusions SOUND as classes:

1. Get-or-create family — 0x40b0c0: verified shape: argument==0 → early return; lookup type 0x15 via 0x40a4c0; present → store `[eax+0xC]`; absent → allocator 0x86b930 (size 0x10), ctor 0x41d0a0, add 0x40a320. Blocker real (allocator + per-row ctor + add). NOTE: this same-shape neighbour corroborates the L312 FAIL — L312 belonged to this family and was included in truncated form instead of excluded or fully implemented, so the lane's "only implementable rows were selected" claim is inaccurate for that one row.
2. CRT helper family — 0x406000: two calls to 0xc0050a with RTTI descriptor arguments (0xf460a8 / 0xf46a30 / 0xf460dc), returning `[result+0xC]` from whichever cast succeeds, else 0. Depends on the CRT cast helper's semantics — exclusion sound.
3. Stream-write family — 0x405790: global-gated bswaps of +0x1C/+0x20/+0x24, a vtable call (`[ecx]` → `[vtable+0x24]`), then call 0x4548c0, then re-swap. Vtable + stream callee unmodelled — exclusion sound.
4. (Bonus) TLS-deferred 0x402b80: single store through the TLS array (`fs:[0x2C]`, index [0x1179af4]) to `[tls_obj+0x298]` — target identity is TLS-dependent; BESPOKE-3 deferral sound.

## 0x40a320 assessment (for the next slice's shape)

The link position is NOT the blocker. I disassembled 0x40a320 in full and decoded its tables from exe bytes: jump table at 0x40a3c0 = [0x40a351 (prepend), 0x40a3a4 (append-walk)]; selector byte table at 0x40a3c8 indexed by (type − 0x0C) for types 0x0C..0x2B gives selector 0 (prepend) for exactly types {0x0C, 0x0D, 0x0E, 0x15, 0x2B} and selector 1 (append) for all other types in range; types outside 0x0C..0x2B take the append path directly. Prepend sets entry.next = old head (if any) and head = entry; append walks +8 links to the tail. Both paths then set the presence bit (byte at list+8+(type>>3), bit (type&7)) inside a lock enter/leave pair (0x409a80 / counter at 0x106c984). This matches RA-REHOME-GA's proven int6 `add` behaviour exactly — link position, flag update, and no dedup are all fully determined.
The get-or-create family's real blockers are the OTHER elements: (1) allocator behaviour — 0x86b930 allocating from the global allocator object 0x1090a78 (its failure path passes null into 0x40a320, which dereferences it — UB class, so only the success path needs modelling); (2) per-row ctor elements — each ctor must be disassembled per row (they set the vtable dword, the type byte, zeroed next field, and payload defaults/arguments; e.g. 0x41d330 for type 37 is six instructions and is fully verified in this audit, 0x41d0a0 for type 0x15 has the same shape). A next slice can therefore take get-or-create rows whose ctor it verifies, modelling alloc-success as construct + add_entry — starting with L312 itself, whose create branch is already fully evidenced here.

## Naming grep
Committed diff and both full files grepped: no `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, and no canon addresses (0x0040…/0x0041… forms) in code, comments, or tests. CLEAN.

## Test audit
- Counts verified from the lane's PC logs read-only: baseline 264 passed / 0 failed; post-edit 274 passed / 0 failed = 264 + 10 new. Lane claim TRUE.
- 10 new tests present in the diff (2 extra_data + 8 flag_predicates), matching the 10 rows.
- Quality: L149 (both branches + other-bit preservation), L59 (bits 5/6/4, failing bits, other kinds, no-store on failure), L64 (per-field gates, negative suppression, bit-7 suppression, table bit-1 off → −1, +0x4 presence gate), L190 (indices 0/5/6/u32::MAX), L110 (dword order, word neighbours untouched, double-swap identity), L843 (same-type → true, non-consuming duplicate subset, count difference, missing item, absent other, both empty), L132 (equal/different/None-on-nonempty/None-on-empty/present-on-empty), L590 (absent → 0, present → value) — these pin hand-computed expectations on both branches including absent/not-found, and do not merely mirror the code.
- EXCEPTIONS (mirror the implementation's errors, not the binary): the L312 test pins the missing create branch (asserts absence after the call), and the L88 test pins the swapped parameter gates (expects 28.0 for the positional call (2, 7, 1), where canon yields 0). Both tests must be rewritten with their rows' fixes.

## Gate-marker summary for the batch lane
- PASS (8): L590 0x00412360, L149 0x00405750, L59 0x00402350, L64 0x004027c0, L190 0x00407b10, L110 0x00404080, L843 0x0041ff20, L132 0x00404eb0 — flip permitted.
- FAIL (2): L312 0x0040b160 (create-on-absent branch omitted: allocator 0x86b930 + ctor 0x41d330 + add 0x40a320, all evidenced above) and L88 0x00403360 (arg2/arg3 gates swapped: canon arg2 = 3-bypass presence gate on item+0xC, arg3 = 0x49-bypass range gate on holder+0x9C via table bit 1) — do NOT flip; both need a fix lane plus test rewrites.
- Disclosures: (a)–(g) all NON-BLOCKING as judged above; none of them covers the two FAILs.
- Exclusions: spot-checked 4 bodies / 4 families — sound. 0x40a320 link position is fully proven (prepend {0x0C,0x0D,0x0E,0x15,0x2B}, else append, presence-bit set); the get-or-create family's remaining blockers are allocator success-path modelling and per-row ctor verification, not link position.
