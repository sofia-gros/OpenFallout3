# S2-RA-GEN-S001-SL6 — STATUS / DELIVERABLE (independent element re-audit)

Lane: S2-RA-GEN-S001-SL6 (VM-side, read-only). NO code changes, NO ledger edits, NO flips.
Target: GEN-S001-SL6-IMPL, commit **a865b3e** on A:\Project\openfo3-s2-w27 (stacked on 78f77cd), +459 in crates/fo3_gamebryo_core/src/extra_data.rs.
Exe verified: `playercam-work/Fallout3.exe` MD5 `cca1519163124089e768cfe336c416a5` ✓ (matches required).
Fetch: `git archive` tar of a865b3e via PC, SHA-256 `31a85472801e3cc1064749915941873d750510cafed381b1ee7718664590ab07` — PC certutil hash == VM sha256sum ✓; content identical to the impl lane's scratch copy modulo CRLF; `git diff --stat 78f77cd a865b3e` = 1 file, 459 insertions, 0 deletions ✓. All disassembly below is my own capstone pass over the VM exe copy (scratch: `step2-scratch-ra-gen-s001-sl6/dis_ra.txt`, `calls.py`, `sites.py`).

## Per-row verdict table

| ledger line | VA | row | verdict | modelled items (explicit) |
|---|---|---|---|---|
| 623 | 0x00414150 | R9 type 102, bit 1, returns item | **PASS** | D-SL6-1 (pair representation), D-SL6-2 (return as flags) — both NON-BLOCKING, below |
| 624 | 0x00414220 | R9 type 102, bit 2, returns item | **PASS** | same as L623 |
| 625 | 0x004142f0 | R9 type 101, bit 1, returns item | **PASS** | same as L623 |
| 626 | 0x004143c0 | R9 type 101, bit 2, void return | **PASS** | D-SL6-1; return discarded per the binary's declared void signature (body computes the same eax as L625 — see evidence) |
| 339 | 0x0040b9b0 | R47 type 15 get, window dwords 3/4/5 | **PASS** | D-SL6-3 (create-path birth dwords) — NON-BLOCKING, below |
| 340 | 0x0040b9f0 | R47 type 15 get, window dwords 0/1/2 | **PASS** | D-SL6-3 |
| 341 | 0x0040ba30 | R48 type 15 set+get, window dwords 3/4/5 | **PASS** | D-SL6-3 |
| 342 | 0x0040ba70 | R48 type 15 set+get, window dwords 0/1/2 | **PASS** | D-SL6-3 |

**8/8 PASS.** No blockers. Modelled/unproven items are exactly D-SL6-1, D-SL6-2, D-SL6-3 (all disclosed by the impl lane, all judged NON-BLOCKING below) plus the alloc-failure UB paths (owner's UB class, confirmed genuine UB).

## 1. Disassembly evidence (my own pass)

### R9 skeleton (all 4 rows byte-identical except type byte / vtable / bit immediate)
- GBT(type) via 0x40a4c0 (push 0x66 for L623/L624, 0x65 for L625/L626). Walk: node chain starts at the inline head node entry+0xC; loop reads item = [node], stops when item == 0 or node == 0; key compare is `[item] == key` (arg at [esp+0x10]); flags live at [item+4]; next node at [node+4].
- **Found + set: `or dword ptr [eax+4], 1` (L623 @0x4141c3) / `or …, 2` (L624 @0x414293)** with eax = item, then return the item pointer. OR confirmed from the instruction, not from a trace.
- **Found + clear: `and dword ptr [ecx+4], 0xfffffffe` (bit 1) / `0xfffffffd` (bit 2)**; then `mov eax,[node]; cmp dword ptr [eax+4],0; jne return` — flags ≠ 0 returns the item pointer. Flags == 0 → `call 0x421d90` (entry, key), then entry-removal check `cmp [edi+4],0 / cmp [edi],0` (edi = entry+0xC: head next == 0 AND head item == 0) → `call 0x40ecb0` (remove entry, args (entry,1)). Model's `keyed_list_is_empty` (no pairs) is exactly this predicate on the pair sequence. ✓
- **Not found + clear:** falls to the shared epilogue at 0x414185 with eax = whatever the walk left (see D-SL6-2(a)); no state change. Model returns None, no state change. ✓ (state-exact)
- **Not found + set:** entry absent → ALLOC(0x14); on success inline stores: [eax]=vtable (0xdb5e24 type 102 / 0xdb5e18 type 101), byte [eax+4]=type, [eax+8]=0, [eax+0xC]=0, [eax+0x10]=0 (empty head node); ADD (0x40a320); then `call 0x420c00(entry, key, bit)` and its eax is returned. Entry present → straight to the 0x420c00 call. Model: create `BsExtraData::new(type, Vec::new())` at tail + `keyed_append_or_set(key, bit)` returning the bit. ✓
- L626's body is instruction-for-instruction the L625 skeleton (ret 8, eax computed identically on every path); only the declared signature is void. The model discarding the value matches the declared signature; the computation trace is identical. ✓

### Helper 0x420c00 (find-or-append) — OVERWRITE confirmed
- Calls find 0x41f440(entry, key). **Found branch @0x420c56: `mov edx,[esp+0x10]; mov dword ptr [eax+4], edx` — a plain store of the value argument into item flags. OVERWRITE, not OR/AND.** Model's `keyed_append_or_set` found branch stores `flag_value` — exact. ✓
- Not-found branch: ALLOC(8), both item dwords zeroed, [item]=key, link via 0x49fac0, then flags = value arg. Return = item pointer. From the R9 rows the found branch is unreachable (R9 pre-walked the same list with the same key compare — verified: 0x420c00's only call sites in the binary are the 4 R9 rows, @0x414210/0x4142e0/0x4143b0/0x414480), so the overwrite is modelled-but-unreachable seam behaviour; the model reproduces it anyway. ✓
- 0x41f440 itself: same node walk, returns item pointer or 0. ✓

### Helper 0x49fac0 (prepend link) — PREPEND confirmed
- ecx = head node (entry+0xC), arg = pointer to the new-item pointer. If head item ≠ 0: ALLOC(8) node; node.item = old head item; node.next = old head next; head.next = node; head.item = new item. If head item == 0: head.item = new item directly. Observable sequence = new pair first, previous pairs keep their relative order behind it. Model's `keyed_item_prepend` (insert pair at index 0) is observably exact. ✓

### Helper 0x421d90 (removal) — what exactly is removed
- Walks the node chain tracking the previous node (ecx). On key match:
  - **Head case (prev == 0): `call 0x415d70`** (pull-up: the next node's item/next are copied into the head node), then the matched **item is freed** (0x86ba60).
  - **Non-head case: `call 0x421610`** (extract-by-item: unlinks the node), then the matched **item is freed**.
- So: the key's (key, flags) pair leaves the sequence and the item heap object is destroyed; in the head case the head *node* survives as a container (its contents are replaced by the successor's), in the non-head case the node is unlinked too. Node identity is not observable through any of the 8 rows; the observable effect — pair gone, remaining pairs in original order — is exactly the model's `keyed_item_remove`. ✓ Presence-flag effect: none inside the helper; the entry-removal decision is R9's own head-item/head-next zero check after the call. ✓

### R47 / R48 — windows and return provenance
- L339: GBT(15); absent → `call 0x40af40(this, reference)`; copies **[entry+0x18],[entry+0x1C],[entry+0x20]** (= payload dwords 3/4/5) to the out param, returns out (ret 8). L340: same with **[entry+0xC],[entry+0x10],[entry+0x14]** (dwords 0/1/2). Model windows (first_dword 3 / 0) ✓.
- L341: stores the by-value triple into [entry+0x18..0x20], copies the same 3 dwords to out, ret 0x14. L342: window [entry+0xC..0x14]. Model stores then returns the value — the returned triple's provenance in canon is the stored arg (out is a copy of the arg, not a re-read), and the model returns `value` directly. Equivalent, including on a pre-existing entry whose other window is untouched. ✓

### Helper 0x40af40 + ctor 0x41ec50 (type-15 create path)
- 0x40af40: GBT(15); present → return it. Absent → ALLOC(0x24); on success `call 0x41ec50(new, reference)`; ADD(result); return entry. On ALLOC failure esi stays 0 → ADD(null), return null (callers then deref null — UB, below).
- Ctor 0x41ec50: byte [this+4]=0x0F, [this+8]=0, [this]=0xdb71c8. Then `mov eax,[edi]; mov edx,[eax+0x1F4]; call edx` — a **virtual call on the reference object**; the returned pointer's 3 dwords are copied to payload dwords 0/1/2 ([this+0xC/+0x10/+0x14]). Payload dwords 3/4/5 are copied from **[reference+0x20],[reference+0x24],[reference+0x28]**. Entry is 0x24 bytes = 6 payload dwords. Exactly as the impl lane described. ✓

## 2. Disclosure judgements

### D-SL6-1 (pair representation in payload_dwords) — NON-BLOCKING
The canon payload is a heap node chain of separate 8-byte items {key, flags}; the model stores (key, flags) dword pairs in walk order inside `payload_dwords` (landed child-key R24/R25 precedent in the same file). For every state reachable through these 8 rows the representation is observably exact: (i) the only list operations are walk-by-key, flags OR/AND on the found item, the 0x420c00 overwrite, prepend of a not-present key, removal of one pair, and the head-empty predicate — all are functions of the ordered pair sequence alone; (ii) duplicate keys are unreachable (both R9's walk and 0x41f440 find the first match, and append happens only on not-found; 0x420c00 has no other callers in the binary); (iii) the empty-list predicate (head item == 0 AND head next == 0) holds iff the pair sequence is empty. Pointer identity of items/nodes is never exposed by these rows' observable results (see D-SL6-2: no caller reads the returned pointer at all). No reachable state distinguishes the representations.

### D-SL6-2 (return modelled as flags; two pointer quirks unrepresented) — NON-BLOCKING
Canon returns the item pointer; the model returns Option<u32> = flags after the operation (None where canon's pointer is null, removed, or a quirk value). The two unrepresented quirks are real in the binary, verified in my pass:
- (a) Not-found + clear: the walk exits with eax = the **terminal node pointer** (loop fall-through @0x414181–0x414185; if the list is empty, eax = entry+0xC, the head node address; only an absent entry returns a true null). Canon returns a non-null *node* pointer where the model returns None.
- (b) Post-removal: after `call 0x421d90`, eax is that callee's leftover return (its last internal call is the heap free 0x86ba60), and after entry removal eax is 0x40ecb0's return — neither is the removed item in any defined sense; the item itself has been freed, so the pointer dangles.

Neither quirk can produce a caller-observable difference: I scanned every call site of the 4 rows in the binary (L623: 0x41c68c; L624: 0x41c6a7; L625: 0x421c44, 0x4f67a5, 0x4f6e3e, 0x4f6f34; L626: 0x421c55, 0x4f67b3, 0x4f6e4d, 0x4f6f48) and **at all 10 sites the next instruction reloads eax/ecx/esi from memory — no caller reads, tests, or dereferences the returned pointer**. The quirks are confined to a register value no canon caller consumes, and to pointer identity the model never exposes. The flags value the model returns is the only payload a hypothetical flags-reading caller could extract from the item. NON-BLOCKING.

### D-SL6-3 (create-path birth dwords: model zeros vs canon's external copies) — NON-BLOCKING (modelled item, flagged)
Ctor 0x41ec50 copies all 6 payload dwords from the reference object: dwords 0/1/2 from the 3-dword struct returned by a virtual call ([vtable+0x1F4]) on the reference, dwords 3/4/5 from reference+0x20/+0x24/+0x28. The reference is a real, live object in every real execution: the R47 wrapper call sites (0x4e7ff0 / 0x4e8010) pass the **owner object itself** (the struct whose +0x40 is the extra-data list) as the reference, and the R48 caller (0x4edf48) passes the same kind of owner object whose +0x20..+0x28 fields it reads as a meaningful triple immediately afterwards. So canon's created entries are in general born with **non-zero** dwords copied from that object — this is NOT an "always zero in practice" case, and a get-on-absent call can return those copied values in canon where the model returns zeros. The difference is real but confined to (1) the birth values of a model-created type-15 entry, i.e. state whose source lies entirely outside the extra-data model (owner-object fields + a virtual call on it — the port's seam receives only an opaque `reference: u32`, as in every landed seam), and (2) nothing else: get/set on an existing entry is instruction-exact, and the entry's existence, type, position and 6-dword size are exact. This is the SL-5 D-SL5-1 external-member class, disclosed in the module doc and in the create-path test. Judged **NON-BLOCKING** on that precedent, with the modelled status stated plainly: the created entry's initial window values are modelled (zero), not proven equal.

### Alloc-failure paths — confirmed genuine UB (owner's UB class)
- R9 entry ALLOC failure: ADD(null) is called, then 0x420c00 runs with ecx = null entry; its find 0x41f440 computes ecx+0xC and dereferences it — near-null read.
- 0x420c00 item ALLOC failure: edi = 0, then @0x420c36 `mov dword ptr [eax], ebx` with eax = 0 — **write to address 0**.
- 0x49fac0 node ALLOC failure: @0x49fb00–0x49fb05 `xor eax,eax; mov dword ptr [eax+4], edx` — **write to address 0x4**.
- 0x40af40 ALLOC failure: returns null; R47/R48 then read/write [null+0x18] etc.
All are null-pointer dereferences (reads/writes through a null base), i.e. genuinely undefined behaviour in the original, not defined behaviour. The model allocator never failing is the landed convention; the model's fallback returns (None / [0,0,0] / the set value) are reachable only on paths canon leaves undefined. ✓

## 3. Naming grep (on the +459 lines)
Clean. No canon addresses (no VA literals; the only `0x…` matches are test data constants 0xAAAA / 0x1234 and ordinary values), no decompiler identifiers (no `FUN_`/`sub_`/`unk_`/`param_n`/`local_n`/`__thiscall` forms). Public names follow the landed `…_for_type_<t>` / window naming pattern. ✓

## 4. Test audit (9 new tests; in-file `#[test]` count 122 → 131, +9 exactly — consistent with the reported 140 package total vs 131 baseline)
The 9 tests discriminate the claimed elements:
- **Overwrite-vs-accumulate separation**: `keyed_flag_set_ors_bits_and_clear_keeps_item_while_flags_remain` plants flags 0x10 (outside bits 1|2) and asserts set bit1 → 0x11, set bit2 → 0x13. An overwrite-on-found implementation returns 1/2 and fails; an OR implementation passes. This pins the R9 found branch's OR (the row-observable operation). ✓
- **Prepend order**: `keyed_flag_new_keys_prepend_in_walk_order` asserts the second-created key lands first in payload order ([9,2,7,1]); an append implementation fails. ✓
- **Removal at flags 0**: `keyed_flag_clearing_last_bit_removes_item_then_empty_entry` — clearing the last set bit removes the pair while a sibling pair keeps the entry alive, then removing the final pair removes the entry itself (chain_types empty). Discriminates both the removal and the entry-removal predicate. ✓ Clear-with-flags-remaining keeps the item and returns the updated flags (test 2). ✓
- **Window selection**: `triple_window_reads_the_planted_window_of_each_row` plants six distinct values and reads both windows; `triple_window_set_stores_only_its_window_and_returns_the_value` sets each window and asserts the other window is untouched and the return equals the stored value. A swapped-window implementation fails both. ✓
- **Return shapes**: the table test covers the 3 returning R9 rows (type, bit, create-on-absent return = Some(bit)); the void L626 row is exercised state-wise through the returning sibling row in `keyed_flag_bit_2_for_type_101_shares_the_same_elements` (set creates, sibling OR accumulates, clear drops one bit, final clear removes item + entry). ✓
- **Create path**: `triple_window_get_or_create_makes_a_zeroed_type_15_entry` pins entry existence/type/6-dword size and post-create set/get. It pins the *modelled* zeros of D-SL6-3 — by construction it cannot test canon's external copies (the reference state is outside the model); that is the disclosure working as intended, not a hidden gap.

Weaknesses (named, none blocking):
- **W-1**: The 0x420c00 found-branch OVERWRITE (`keyed_append_or_set`'s found arm) is never exercised by any test — it is unreachable from the public rows (R9 pre-walks), so no row-level test can reach it. The seam's overwrite is code-reviewed against @0x420c5b only. Acceptable: zero row-observable consequence.
- **W-2**: No test removes a **non-head** key while other pairs remain (both removal tests remove the head pair, then the head again). The model's remove is position-agnostic and the canon non-head path (0x421610 extract) has the same observable contract, but the middle/tail removal branch is not discriminated by the suite.
- **W-3**: Get-on-create is asserted only for window 0 (window 3's get is asserted only after a set on the created entry). Trivial asymmetry; the shared helper makes a window-specific create defect implausible.

## 5. By-product seam: helper 0x40af40 (ledger line 308)
The lane's private `get_or_create_entry_for_type_15` models 0x40af40 only in the form R47/R48 need: GBT(15) → present returns it; absent → create a 6-dword type-15 entry, add at tail, return it. Against my disassembly of 0x40af40 that contract is element-faithful for the 4 rows that use it, with exactly one divergence — the created entry's birth dwords (D-SL6-3) — plus the alloc-failure null return (UB class). The seam takes `_reference: u32` and does not model the ctor's external reads, so it is **not** a complete implementation of line 308's function and does not affect line 308's ledger verdict (still 未実装). It also does not flip or alter any of the 8 rows' verdicts: the rows call the helper only through the contract above, which is faithful modulo the disclosed D-SL6-3.

## Stage log
- [17:55] Stage 0: early status written; inputs (IMPL status, PAIRS-ANALYSIS SL-6/R9/R47/R48) read; exe MD5 verified.
- [18:00] Stage 1: implementation fetched from a865b3e (git archive, SHA-256 verified PC↔VM); +459 diff read in full.
- [18:05] Stage 2: own capstone disassembly of all 8 bodies + 0x420c00 / 0x49fac0 / 0x421d90 / 0x41f440 / 0x40af40 / ctor 0x41ec50; call-site scan of all 4 R9 rows (10 sites) + R47/R48 wrappers for the disclosure judgements.
- [18:10] Stage 3: naming grep clean; test audit (122→131 in-file, 9 new tests reviewed line by line); verdicts written. DELIVERABLE COMPLETE.
