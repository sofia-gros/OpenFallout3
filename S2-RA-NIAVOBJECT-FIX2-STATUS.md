# S2-RA-NIAVOBJECT-FIX2 status — scoped independent re-audit of the 2 FIX2 rows + the 0082ebc0 side effect

- Lane: S2-RA-NIAVOBJECT-FIX2 (VM re-audit only, NO builds/tests, no flips, no code changes).
- Target: A:\Project\openfo3-s2-w16 @ **d19e91c** (base f6a3315), commit verified read-only via PC git (`git log`/`git show` over the SSH helper); the one changed file, crates/fo3_gamebryo_core/src/scene_graph.rs, was fetched at that exact commit (2541 lines, SHA-256 6a0654bc956186fb4fce410c2712dddf7d3aea48b528da55650a5a5cb159c754) into ~/workspace/openfallout3/step2-scratch-ra-niavobject-fix2/ and audited there.
- Scope: ONLY rows 00826550 and 0082e990 (the 2 MISMATCH rows of S2-RA-NIAVOBJECT-FULL), plus the disclosed side effect on PASS row 0082ebc0.
- Canon sources: f3_decomp C++ (niavobject.cpp / ninode.cpp), ledger traces ledger-G067.tsv / ledger-G068.tsv, and the original binary (~/workspace/openfallout3/playercam-work/Fallout3.exe, objdump) as arbiter.
- **Verdicts: 00826550 PASS / 0082e990 PASS / 0082ebc0 side effect CORRECT (no regression).**

## Row 00826550 — update_held_scene_object — **PASS**

Canon (all three sources agree):
- f3_decomp niavobject.cpp, FNV twin 0x00a59cf0: body is the single unconditional statement `m_pkNode->UpdateSceneObject();` — no null check, no branch.
- Ledger-G067 trace: `CALL m_pkNode->UpdateSceneObject()`, nothing else.
- Binary @ 0x00826550 (arbitration): `mov ecx,[ecx+0x18]; mov eax,[ecx]; mov edx,[eax+0xfc]; jmp edx` — loads the held node from +0x18 and tail-jumps through its vtable slot +0xfc with NO test of any kind. A null held node faults immediately (read of address 0). Canon therefore has exactly two outcomes: held node present → update runs; held node absent → hard fault. A silent no-op outcome does not exist in canon.

Port @ d19e91c (scene_graph.rs:798):
```rust
pub fn update_held_scene_object(&mut self, held: &HeldSceneObject) {
    let object = held.object.unwrap();
    self.update_scene_object(object);
}
```

Element verdict:
- Held node present: port calls update_scene_object(object) — the same single forwarding call as canon. Match.
- Held node absent: canon hard-faults; port panics on unwrap(). Both are hard failures; neither silently succeeds. The predecessor's MISMATCH was precisely the old port-only `if let Some` guard, which introduced a third outcome (silent skip) that canon does not have. That outcome is now eliminated.

Reachability judgement (the question this lane was asked to decide): **unwrap() is the faithful translation.**
1. In the current port, the panic is not reachable at all: `git grep update_held_scene_object d19e91c` returns only the definition — no caller passes any HeldSceneObject to this function yet, so no execution path can hit the unwrap on an empty holder.
2. Hypothetically, if a caller is added: canon succeeds iff m_pkNode is non-null, and the port succeeds iff the holder is Some — the success conditions coincide. The only case where the port panics is the case where canon faults (null dereference). There is no reachable case in which canon proceeds normally and the port panics, as long as holders are populated the way canon populates m_pkNode (the holder exists precisely to hold the node this function forwards to).
3. Panic-vs-access-violation is a failure-mode rendering difference inside the port's ownership model, of the same accepted class as the refcount/DeleteThis → drop modelling in already-PASS rows: in safe Rust an Option must be resolved somehow, and unwrap() is the resolution that preserves canon's "never a silent skip" semantics without introducing undefined behaviour. The alternative resolutions (guard/skip, or a default no-op) are exactly the divergence that was convicted.

## Row 0082e990 — child_array_insert_at — **PASS**

Canon (f3_decomp ninode.cpp, FNV twin 0x00a5ebe0; ledger-G068 trace identical; binary @ 0x0082e990 shows the same inlined shift loop with the SetSize/SetAt calls):
```cpp
if (element == NiPointer(0)) return (unsigned int)~0;
uiSize = m_usSize;
for (i = uiSize; i > uiIndex; i--) {
    spElement = m_pBase[i - 1];
    if (i == uiSize) SetAtGrow(i, spElement); else SetAt(i, spElement);
}
SetAtGrow(uiIndex, element);
return uiIndex;
```
SetAtGrow/SetAt semantics (same file, NiTArrayA5E): SetAtGrow grows capacity when needed and calls SetAt; SetAt with uiIndex >= m_usSize sets m_usSize = uiIndex + 1 (newly exposed slots are default NiPointers = null). So for uiIndex beyond the current size the shift loop does not run and the store extends the size to uiIndex+1 with null gap slots.

Port @ d19e91c (scene_graph.rs:2116):
```rust
if element.is_none() { return u32::MAX; }
if index < array.len() {
    array.insert(index, element);
} else {
    while array.len() < index { array.push(None); }
    array.push(element);
}
index as u32
```

Element-by-element:
- Null rejection: canon `element == 0 → return ~0`; port `element.is_none() → return u32::MAX` (= ~0u32), before any mutation. Match.
- In-range (index < len): canon's loop copies base[i-1] → base[i] for i from size down to index+1 (SetAtGrow only for the new tail slot i == size, plain SetAt otherwise — net effect: every entry from index up shifts one slot, size grows by 1), then stores the element at index. Port `Vec::insert(index, element)` does exactly this shift-up-and-store. Match.
- Boundary (index == len): canon loop does not run (i = size is not > uiIndex); SetAtGrow(len, element) appends, size = len+1. Port takes the else branch: the while loop does not run, push appends at exactly index, final length index+1. Match.
- Out-of-range (index > len): canon loop does not run; SetAtGrow grows the size to index+1, gap slots null, element at index. Port pads with None up to index, then pushes the element at exactly index; final length index+1, gap slots None. Match — the old `index.min(array.len())` clamp (element landing at len with final length len+1) is gone.
- Return value: canon returns uiIndex in every non-null case; port returns the unshadowed requested `index as u32` in every non-null case. Match.
- (Model note, not a divergence: canon sizes are unsigned-short fields and the index is a u32; the port's Vec/usize model is the same slot-count model already accepted for the sibling PASS rows 0082e590/0082e8d0/0082ec30.)

## Side effect on PASS row 0082ebc0 — attach_child_at — **CORRECT, no regression**

- 0082ebc0's own canon body (f3_decomp ninode.cpp, FNV twin 0x00a5edc0; ledger-G068 trace concurs): if the child is non-null — IncRef, `apRefObject->SetParent(this)`, then insert via the SAME array insert FUN_00a5ebe0 at the position given by the first argument, then the DecRef pair (NiPointer mechanics). There is no second, clamp-flavoured insert in its canon body: the grow-with-gaps behaviour of FUN_00a5ebe0 IS 0082ebc0's canon behaviour for an out-of-range position.
- Port @ d19e91c (scene_graph.rs, attach_child_at): `if let Some(child_id) = child { set_parent_node_field(child_id, Some(node)); child_array_insert_at(&mut children, index, child); }` — parent-field set first, then the shared helper, unchanged in shape by FIX2; only the helper's out-of-range semantics changed, from clamped-append to canon's grow.
- Therefore the side effect disclosed by the fix lane is a correction on this row too, not a regression: before FIX2, attach_child_at inherited the same latent out-of-range divergence (the predecessor's FULL record already noted the clamp under row 0082e990 while passing 0082ebc0 on its in-range elements). After FIX2, 0082ebc0 matches its canon body on the out-of-range case as well. Its PASS verdict stands, strengthened.

## Naming

- Grep over the full changed file at d19e91c for FUN_ / DAT_ / Cls_ / param_ / unk_ / GlobalObject = **0 matches**.

## Summary for the coordinator

- **00826550 PASS** — unwrap() faithfully translates canon's unconditional dereference (binary-verified: no branch, null faults); the panic is currently unreachable (no callers) and in any hypothetical call coincides exactly with canon's fault case.
- **0082e990 PASS** — null → u32::MAX, in-range shift-up insert, out-of-range grow-to-index+1 with None gaps, return = requested index: every element matches canon fnv_00a5ebe0.
- **0082ebc0 side effect CORRECT** — its canon body inserts through the same FUN_00a5ebe0, so the shared helper's new grow behaviour is its own canon behaviour; no regression, PASS stands.
- Both rows are flip-ready on this record, resting on a build/test pass at d19e91c (coordinator's VM check + batch — none run in this lane). No builds/tests were run, no code was changed, nothing was flipped or pushed. No project output was flagged.

S2-RA-NIAVOBJECT-FIX2 done.
