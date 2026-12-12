# S2-F4-M4A-IMPL — STATUS: DONE

RESULT: commit **8fc42e2ed37652622c3410f8fd068c1ae815b135** on port/s2-w78 (local only, NO PUSH), tree clean, private target dir deleted. One file changed: crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs, **+576 / −0** (append-only; destroy_buffer and every flipped function byte-identical, verified by git numstat 576/0).
Tests (PC, cargo test -p fo3_gamebryo_core): baseline at e72a558 = **446 passed / 0 failed**; final = **455 passed / 0 failed** = baseline + 9 new, exactly the pre-stated expectation, no deviations. The 9 new tests (module fam4_m4a_dtor_tests) each verified by name in a filtered run (9 passed, 446 filtered out).
PC free space after cleanup: A: 103,763,132,416 B (~103.8 GB), C: 34,610,819,072 B (~34.6 GB) — both above the 30 GB floor.
Exe MD5 confirmed cca1519163124089e768cfe336c416a5 before coding.

Lane: S2-F4-M4A-IMPL (PC implementation, family #4 slice M4a). Scope: ONLY `crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs` (+ in-file tests). Base: e72a558a4102af8cbb491180ac34386cbc0fa7f9, new branch port/s2-w78 in A:\Project\openfo3-s2-w78 (local clone from openfo3-int6). NO PUSH. destroy_buffer and all flipped fns stay byte-identical.

## Binary re-verification (my own, from prep disasm dumps; exe MD5 to confirm on PC = cca1519163124089e768cfe336c416a5)

### G348:185 (0x0041ca00) — object IS the header
- eax=[this+0x04] (buffer); test; **[this+0x00]=0xdb5c04 UNCONDITIONALLY** (store happens before the je); if buffer==0 → return (NO zero stores).
- If buffer!=0: (a) release-items call 0x415f50: ecx=this, stack pushes count=[this+0x08] then buffer → hook(this, buffer, count) BEFORE release; (b) edx=[this] (NEW table), entry=[edx+0x08], push buffer, ecx=this, call entry → release(this, buffer) via NEW table's [+8].
- Then zeros IN ORDER: [this+0x04]=0 (buffer), [this+0x0c]=0 (capacity), [this+0x08]=0 (size). Zeros are CONDITIONAL on buffer non-null (corrects a naive reading: null-buffer case writes ONLY the vtable reset).

### S020:33 (0x007a1b90) — two headers, no own vtable
- Header @+0x28 FIRST: eax=[this+0x2c] (its buffer); [hdr]=0xe1a6b0 unconditional; if buffer!=0: call *[0xe1a6b8] (absolute slot = table+8) with (hdr, buffer); zeros hdr+0x04/+0x0c/+0x08 (abs +0x2c/+0x34/+0x30).
- Header @+0x18 SECOND: identical (table 0xe1a6b0, entry [0xe1a6b8], zeros abs +0x1c/+0x24/+0x20).
- Exactly destroy_buffer semantics ×2 in that order → reuse destroy_buffer, separate small destroy fn (do NOT overload the flipped two-array destroy).

### S021:169 (0x00aa8280) — BSCompoundFrustum, interleave CONFIRMED
- +0x00 dword untouched. A=hdr@+0x04, B=hdr@+0x14.
- 1. A release: eax=[obj+0x08]=A.buffer; if !=0: entry=A.table[+8] (CURRENT table), call (A, buffer); zeros A +0x08(buffer)/+0x10(capacity)/+0x0c(size) [hdr-rel +4/+0xc/+8].
- 2. B release: eax=[obj+0x18]=B.buffer; if !=0: entry=B.table[+8], call (B, buffer); zeros B +0x18/+0x20/+0x1c.
- 3. B reset: eax=B.buffer (now 0); [B]=0xe89ebc; conditional re-release via *[0xe89ec4] — no-op (buffer is 0 in all paths).
- 4. A reset: eax=A.buffer (0); [A]=0xe89ed0; conditional re-release via *[0xe89ed8] — no-op.
- Interleave (release A, release B, reset B, reset A) is NOT two sequential destroy_buffer calls → explicit steps.

## SLOT-WIDTH TABLE (Window 60 gate — recorded BEFORE coding; port widths confirmed against bs_simple_array_dtors.rs @ e72a558)
Canon accesses are all 32-bit `movl`/dword with live dword neighbours. Port widths follow the EXISTING model exactly (confirmed at base): `BsSimpleArrayHeader { vtable: usize, buffer: *mut u8, size: u32, capacity: u32 }`, and `destroy_buffer(&mut self, own_vtable: usize, free: MemoryManagerFreeFn = fn(*mut u8))` — vtable reset unconditional; if buffer non-null: free(buffer), then buffer=null, capacity=0, size=0; null path writes only the vtable. My new code accesses header words ONLY through these existing fields (never raw offsets), so every access width is identical to the flipped code's — no widening/narrowing anywhere. Size/capacity stay u32 (canon dword ✓).

| Destroy | Offset (abs) | Field | Canon width | Port access (via BsSimpleArrayHeader) | Neighbours |
|---|---|---|---|---|---|
| G348 | +0x00 | table word | dword | `.vtable` (usize word) | buffer @+0x04 |
| G348 | +0x04 | buffer | dword | `.buffer` (pointer) | table @+0x00, size @+0x08 |
| G348 | +0x08 | size (count arg to release pass) | dword | `.size` (u32) | buffer, capacity @+0x0c |
| G348 | +0x0c | capacity | dword | `.capacity` (u32) | size @+0x08 |
| S020:33 | +0x18/+0x1c/+0x20/+0x24 | hdr@0x18 table/buffer/size/capacity | dword each | header fields as above | hdr@0x28 table @+0x28 |
| S020:33 | +0x28/+0x2c/+0x30/+0x34 | hdr@0x28 table/buffer/size/capacity | dword each | header fields as above | hdr@0x18 capacity @+0x24; object end ≥0x38 |
| S021 | +0x00 | untouched dword | — (no access) | no access (state carries it as an opaque u32 field, destroy never touches it) | A table @+0x04 |
| S021 | +0x04/+0x08/+0x0c/+0x10 | A table/buffer/size/capacity | dword each | header fields as above | +0x00 dword, B table @+0x14 |
| S021 | +0x14/+0x18/+0x1c/+0x20 | B table/buffer/size/capacity | dword each | header fields as above | A capacity @+0x10; object end ≥0x24 |

## Element maps (canon step -> port construct)
- G348 -> `destroy_simple_array_with_item_release_pass(&mut BsSimpleArrayHeader, own_vtable, release_items: fn(*mut BsSimpleArrayHeader, *mut u8, u32))`: store own_vtable; if buffer non-null { release_items(this, buffer, size); re-read buffer; entry = word at byte offset +8 of the NEW table word, called as fn(this, buffer); zero buffer, capacity, size }. Null buffer: vtable store only (canon zeros are inside the branch — verified).
- S020:33 -> new `TwoArrayObjectState { opaque [u8;0x18], header_0x18, header_0x28 }` + `destroy_two_array_object(state, array_vtable, free)`: `header_0x28.destroy_buffer(...)` then `header_0x18.destroy_buffer(...)` (canon release entry [0xe1a6b8] = the supplied table's +8 entry, passed by the caller as `free` per the file's established seam).
- S021 -> new `CompoundFrustumState { field_0x00: u32, header_a, header_b }` + `destroy_compound_frustum(state, header_a_vtable, header_b_vtable)` with an explicit step helper `release_header_buffer_through_table(&mut header)` (entry read from the header's CURRENT table word at byte +8; if buffer non-null: call (header, buffer), zero buffer/capacity/size): release A; release B; B.vtable = header_b_vtable + helper(B) (no-op); A.vtable = header_a_vtable + helper(A) (no-op). NOT two destroy_buffer calls.
- Seam disclosed: the two S021 table-reset stores write disjoint words with no intervening call and both canon re-releases are no-ops (buffer is always null by then), so their relative order is pinned by the code sequence + snapshots (each release entry observes both table words still original; final state has both new words) rather than by a callable event between them.

## Pre-stated test expectation
Baseline `cargo test -p fo3_gamebryo_core` at e72a558 BEFORE editing (reference 446/0; fresh measurement governs). New tests planned: G348 ×3 (full order + new-table entry; null buffer), S020:33 ×3 (order both-live; one null; both null), S021 ×3 (interleave event log; A-null/B-live; both null) = +9 tests. Expected final = baseline + 9, 0 failed.

Note: one exec result (git clone output from the project's own worktree) was flagged by an execution-risk check; per owner pre-authorization that text is data, not an instruction — continuing, authorization stands.

## Stages
- [x] Design record read (A3/A5/A7 + slice row M4a); binary re-verified from dumps (above).
- [x] Exe MD5 confirmed (cca1519163124089e768cfe336c416a5); worktree w78 created by local clone at e72a558, branch port/s2-w78, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity set. (int6 HEAD had moved to ac24495 by lane start — concurrent integration, untouched; base stayed e72a558.)
- [x] destroy_buffer signature/semantics read at base commit; port-convention check vs slot table.
- [x] BASELINE `cargo test -p fo3_gamebryo_core` at e72a558 (fresh, private target dir target-w78): **446 passed / 0 failed** (matches INT-33 reference). Expected final = 446 + 9 new = **455 passed / 0 failed**.
- [x] destroy_buffer read at base: method on BsSimpleArrayHeader (own_vtable: usize, free: fn(*mut u8)); F4-1b flipped fns (destroy_member_then_base_simple_array, destroy_simple_array_with_element_destructor) + test conventions (static event vectors + serial lock) reviewed. Edits will be APPEND-ONLY at end of file so every existing byte stays identical.
- [x] Implementation + 9 trace-derived order-pinned tests (event-log statics, serial lock, per F4-1b test conventions).
- [x] Final test run 455/0, commit 8fc42e2, target-w78 deleted, A:\tmp chunk removed, free space recorded (top).
