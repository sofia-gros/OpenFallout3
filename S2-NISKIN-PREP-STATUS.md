# S2-NISKIN-PREP — identity-model decision record for canon 0x0084ba30 (NiGeometry::GetViewerStrings)

Lane: S2-NISKIN-PREP (VM, READ-ONLY decision prep — no code, ledger, or PC-worktree edits)
Date: 2026-12-06. Status: **COMPLETE — decision delivered (§5). The row is NOT blocked on any extra-data model; the held element is the NiAVObject PROPERTY list, and the recommended model is already 90% present in the port.**

## 0. Headline correction (read this first)

The pending element of 0084ba30 was recorded (STEP2-STATUS, S2-RA-NISKIN-FIX-MISMATCH) as *"canon's NiAVObject viewer iterates the extra-data list ([this+0x24], gated on [this+0x2c]); the port's `extra_data: Vec<i32>` lacks per-element name/identity"*. **The list at this+0x24 is not the extra-data list. It is NiAVObject's property list (NiTList of NiProperty elements)** — proven from the binary in §2 by four independent functions. Canon's actual extra-data storage (NiObjectNET array at this+0x10, count word at this+0x14) is **never iterated by any viewer function**: neither 0x827590 (NiAVObject), 0x825710 (NiObjectNET) nor 0x825b40 (NiObject) reads +0x10/+0x14. Consequences:

- No change to any extra-data model (`ObjectNetState.extra_data: Vec<i32>` in geometry.rs, or `NiObjectNet.extra_data: Vec<ExtraData>` in extra_data_net.rs) can flip this row — those models feed other rows, not viewer output.
- The row performs **no identity comparison at all** (§1). Per element it *renders* two values: the element's dynamic RTTI name and the element's own pointer. The "identity model" question therefore reduces to: what per-element name source and what per-element pointer value does the port's property model carry? The port already has the right container (`AvObjectState.properties: Vec<Rc<Property>>`); it lacks only a per-element RTTI record on `Property` (§3, §5).

## 1. Proven trace (this lane, capstone 5.0.7, exe MD5 cca1519163124089e768cfe336c416a5 — verified)

Scratch: `~/workspace/openfallout3/step2-scratch-niskin-prep/` (`capdis.py`, `dis_main.txt`, `dis_extra.txt`, `dis_ctor.txt`, `dis_prop.txt`).

### 1.1 The row itself — 0x0084ba30 NiGeometry::GetViewerStrings(strings)
Re-disassembled in full (0x84ba30–0x84bb53, `ret 4`). Structure (all previously RA-verified, re-confirmed): call base 0x827590 first; then heading `"--- %s ---"` (0xe235b0) over [0x108f4d4] (NiGeometry RTTI name); `"GeomData"` (0xe23b34) via formatter 0x847e20 (`"%s = %p"`, 0xe23604 — string re-read this lane) with the pointer at [this+0xb8], unconditional; `"shader"` (0xe23b2c) via 0x847e70 (`"%s = %s"` / `"%s = NULL"` fallback), gated on [this+0xc0] ≠ 0, value = [shader->GetRTTI()] (vtable+8 call, then record+0); `"skin partitions"` (0xe23b1c) via 0x847d80 (`"%s = %u"`), gated on skin [this+0xbc] ≠ 0 AND [skin+0xc] ≠ 0, value = [[skin+0xc]+8]. Each formatted string is appended to the ViewerStrings array (grow 0x555790 / store 0x5b3880 pattern). **The row's own body contains no extra-data or property code — the held element is entirely inside the base call.**

### 1.2 The held element — base 0x827590 NiAVObject::GetViewerStrings, loop at 0x82793c–0x8279d1
After the SelUpdatePropControllers entry and before the collision entry (`"m_spCollisionObject"` 0xe20c34 via 0x847e20 at 0x8279e9 — string re-read this lane):

```
0x82793c  cmp  dword [edi+0x2c], 0        ; gate: list count != 0 (edi = this)
0x827940  je   0x8279dc                   ; count == 0 -> no entries
0x827947  ebp = [edi+0x24]                ; head node pointer
loop (0x827952):
0x827952  elem = [node+8]                 ; element pointer stored in node
0x827958  eax  = [elem]                   ; element vtable
0x82795a  edx  = [eax+8]                  ; vtable slot +8 = GetRTTI
0x82795d  next = [node+0]                 ; next node (saved before the call)
0x827960  ecx  = elem; call edx           ; elem->GetRTTI() -> record ptr in eax
0x827964  eax  = [eax]                    ; record+0 = name char*
0x827966  push elem                       ; value argument
0x827967  push eax                        ; label argument (the RTTI name)
0x827968  call 0x847e20                   ; format "%s = %p" -> "{RTTI name} = {element pointer}"
          ... append formatted string to ViewerStrings ...
0x8279c9  test next, next; jne loop
```

Per element the trace reads exactly two things: **(a)** the element's *dynamic* RTTI name, obtained by a **virtual** GetRTTI call (vtable+0x8) and dereferencing record+0; **(b)** the element's **own object address**, passed by value as the %p argument. It reads nothing else from the element — in particular **not** the element's NiFixedString instance name (the NiObjectNET name handle at element+8 is never touched), and it performs **no comparison** involving the element (no pointer-equality test, no type-id test, no name compare, no list lookup). The only comparisons are the count gate ([this+0x2c] ≠ 0) and the node-null loop test. Position in the composed output: after SelUpdatePropControllers, before m_spCollisionObject — exactly the slot where the port currently appends nothing.

## 2. What the +0x24 list actually is — the property list (four independent binary proofs)

1. **NiAVObject ctor 0x827190** (disassembled this lane): after the NiObjectNET base ctor (0x824e90) and vtable store 0xe20b2c, it zeroes +0x18 (parent), +0x1c (collision), +0x20 (world bound), **+0x24, +0x28, +0x2c as one triple**, and +0x30 (flags) — a 12-byte embedded list header {head +0x24, tail +0x28, count +0x2c}, with nodes {next +0, prev +4, element +8} (the loop reads +0/+8; +4 is the unused-here prev link).
2. **NiAVObject::Copy 0x827410** (ledger G067 trace, re-read this lane): `IF ([this+0x2c]) CALL FUN_00a5abe0(dest, (char*)this + 0x24, process)` — the ledger's own trace labels this **"(copy property list)"**, gated on the same +0x2c count.
3. **NiAVObject::GetProperty 0x826590** (disassembled this lane): walks the **same** list ([ecx+0x24] head, node+0 next, node+8 element) and calls element vtable+0x8c = GetType(), returning the first element whose type equals the argument (arg ≥ 7 → null). Elements therefore have a NiProperty GetType() — they are properties.
4. **NiGeometry::UpdatePropertiesDownwardPass 0x84b3c0** (ledger G067 trace): `node = [this+0x24]; WHILE (node) { property = NiPropertyNode::GetNext(node); IF (property && property->GetType() <= 7) state->m_kProperties[property->GetType()] = property }` — same list, elements named properties.

For contrast, canon's real extra-data model (also disassembled this lane, GetExtraData 0x824a50 / ResizeExtraData 0x824820): NiObjectNET stores extra data as an **array** — array pointer at this+0x10, count word at this+0x14, binary search by interned-name-handle difference (`key.value − data[mid]->GetFilename().value`). No viewer function touches +0x10/+0x14. The brief's premise ("identity of a BSExtraData-derived object attached to skin data") does not match either system: the elements are NiProperty objects attached to the NiAVObject, and BSExtraData (the fo3_esm system in extra_data.rs) is not involved at all.

## 3. Current port state — int6 @ 31ec5b8188b5dd20ceebcb710fdfdaef8437d621 (git grep / git show via ssh-pc.sh, read-only)

- **The container already exists and is already flipped-row load-bearing.** `AvObjectState` (crates/fo3_gamebryo_core/src/geometry.rs) has `pub properties: Vec<Rc<Property>>`. Flipped rows that already depend on this exact representation: NiAVObject::Copy 0x827410 (`copy_to` → `copy_property_list`: `dest.properties = source.properties.clone()`, Rc-sharing), NiGeometry::UpdatePropertiesDownwardPass 0x84b3c0 (`NiGeometry::update_properties_downward_pass` iterates `self.av.properties` and slots by `property_type`), GetProperty-class access in scene_graph. Any identity model must be additive to this Vec<Rc<Property>>, not a replacement container.
- **`Property` is one struct with one field**: `pub struct Property { pub property_type: u32 }` (geometry.rs:164, derives Clone/Debug/PartialEq). It has **no** RTTI record, **no** name, **no** object_id. All canon property subclasses (each with its own RTTI record and its own GetRTTI) are collapsed into this single tagged struct. Repo-wide census: no `Property { … }` struct-literal constructions of geometry::Property exist outside its definition (constructions go through Vec pushes in tests/scene code), so adding a field is compile-cheap.
- **The viewer slot is empty.** `AvObjectState::append_viewer_strings` emits … SelUpdateRigid, SelUpdatePropControllers, then directly the collision entry (`m_spCollisionObject = {Rc::as_ptr}`), No Decals, Fixed Bound. No property iteration — the sole divergence of row 0084ba30.
- **The %p rendering convention of this very function is already settled and RA-passed**: `format_pointer(usize) -> "{:08X}"`; "this" renders `self as *const Self as usize`; GeomData renders `Rc::as_ptr(data)`; collision renders `Rc::as_ptr(collision)`. Canon %p values are compared under this real-address convention (absolute canon addresses can never equal port addresses; identity *equality pattern* is what is reproduced).
- **The RTTI-record model already exists**: `RuntimeTypeRecord { name: &'static str, parent: Option<&'static RuntimeTypeRecord> }` + statics in lib.rs (OBJECT / OBJECT_NET / AV_OBJECT / GEOMETRY / CAMERA / light chain…), introduced by the FIX-MISMATCH lane and RA-passed for rows 00840280/0083a420. `NiGeometry::rtti_name()` returns `&'static RuntimeTypeRecord`. No property-class records exist yet.
- **The two extra-data models are separate and irrelevant to this row** (for the coordinator's ledger hygiene): (i) `ObjectNetState { name: String, name_handle: i32, extra_data: Vec<i32> }` (geometry.rs) — its `extra_data` is only stored and cloned by `copy_member_data_to`; no viewer or lookup code reads it. (ii) `NiObjectNet { name: FixedString, extra_data: Vec<ExtraData>, extra_capacity: u16, controllers }` in extra_data_net.rs — elements are owned values keyed by interned name id (`FixedString(pub u32)`; the module doc states identity = interned-id difference, matching canon's binary search in §2). Both already serve their own flipped G068 rows; neither feeds `append_viewer_strings`.

## 4. Candidate identity models — per-candidate verdicts

Evaluation classes: **E0** empty list; **E1** one element; **E2** the same element object attached twice (two nodes, same pointer); **E3** two distinct element objects of the same dynamic class; **E4** two elements of different dynamic classes sharing a GetType() slot / a derived subclass overriding GetRTTI; **E5** an element whose instance name (NiFixedString) differs from its class RTTI name (the normal case — instance names are usually empty or custom).

| # | Candidate | Name source | Pointer source | Verdict |
|---|---|---|---|---|
| A | **Real Rc pointer + per-element `&'static RuntimeTypeRecord`** (extend `Property` with an rtti record field; render `Rc::as_ptr(property)`, name = record.name) | element's record (dynamic class) | actual allocation address, same convention as this/GeomData/collision in the same function | **REPRODUCES ALL CLASSES** — E0: empty Vec → no entries = count-0 gate. E1/E3: distinct Rc allocations → distinct %p, correct names. E2: same Rc twice in the Vec → two identical lines with the same pointer, exactly canon's two nodes pointing at one object. E4: name comes from the element's own record, not its type tag. E5: instance name never read, as in canon. |
| B | Opaque handle/id assigned at attach time (e.g. add `object_id: usize` to `Property`, render the id as %p) | still needs a record (id gives no name) | stored id | **DIVERGES / UNPROVEN.** Canon %p is the object's address; every other %p entry in this same already-passed function renders a real address, so an id breaks the function's own settled convention (an id of 0 — the port's Default for object_id fields — renders `00000000` for a live element, and two elements built with default ids collide). No binary evidence maps any stored id onto this %p. Rejected. |
| C | Name derived from the port's existing key, `property_type` (type id → class-name table) | type tag 0..=7 | (any) | **DIVERGES on E4.** The binary keeps the two queries in different vtable slots — GetRTTI at +0x8 (used here) vs GetType at +0x8c (used by GetProperty) — so the name is a property of the dynamic class, not of the type id. Any two subclasses sharing a type slot, or a derived class overriding GetRTTI, print different canon names for the same type id; a type→name table prints one. Also unprovable in the other direction: the binary nowhere asserts a type↔class bijection. Rejected as the name source (the type tag stays what it is — the GetType model for other rows). |
| D | Element's own name (NiFixedString instance name / a name field on the element) | instance name | (any) | **DIVERGES on E5 (the common case).** The loop never reads element+8's name handle; it pushes [GetRTTI()+0]. An element with an empty or custom instance name still prints its class name in canon; this model prints the instance name (or NULL/empty). Rejected. |
| E | Store-and-compare an interned string id for the name (extra_data_net.rs `FixedString` style) | interned id resolved to text | (any) | **WRONG LAYER, and still incomplete.** Interning reproduces canon's *NiFixedString* identity (pointer-difference of interned handles), which is the extra-data binary-search model — but this loop reads an RTTI record name, not a fixed string; and it supplies no %p value at all. Adopting it changes nothing in `append_viewer_strings`. Rejected for this row (it remains the correct, already-flipped model for the G068 extra-data rows). |

## 5. Recommendation — Candidate A, exact implementation shape

No new container, no new identity system. One additive field on the existing struct, one loop in the existing function, records in the existing statics table.

1. **Where the state lives** — `crates/fo3_gamebryo_core/src/geometry.rs`, on the existing struct:
   ```rust
   pub struct Property {
       pub property_type: u32,
       pub rtti: &'static crate::RuntimeTypeRecord, // NEW: the element's dynamic-class record
   }
   ```
   (`RuntimeTypeRecord` is `&'static`-friendly; `Property`'s existing derives need the record to be PartialEq-comparable by name/parent or by pointer — the impl lane picks: records are statics, so pointer equality on the `&'static` is the exact canon analogue of record-pointer equality. No allocation, no id counter, no registry.)
2. **Records** — one `RuntimeTypeRecord` static per concrete property class the port actually constructs, in lib.rs alongside the existing statics, parent = the NiProperty base record (new static, parent OBJECT_NET_RUNTIME_TYPE — NiProperty derives from NiObjectNET in canon) — added only for classes with a flipped-or-new constructor, exactly as the FIX-MISMATCH lane did for the light/camera chains. A bare `Property` built by existing code takes the base NiProperty record as its default until a row proves a more derived class for that construction site.
3. **The viewer change** — in `AvObjectState::append_viewer_strings`, between the SelUpdatePropControllers push and the collision push, and nowhere else:
   ```rust
   for property in &self.properties {
       strings.push(format!(
           "{} = {}",
           property.rtti.name,
           format_pointer(Rc::as_ptr(property) as *const () as usize),
       ));
   }
   ```
   Signature changes: none (`append_viewer_strings(&self, &mut Vec<String>)` unchanged). State needed: none beyond the new field. Order = Vec order = list order (head→tail), matching the node walk.
4. **Why this flips the row with no further viewer work**: every other element of 0084ba30 (own four entries + the full composed base output) is already RA-proven byte-exact at the FIX-MISMATCH commit; this loop is the single missing element, in the single missing position, with both rendered values sourced exactly as canon sources them (dynamic-class record name; the element allocation's own address under the function's established %p convention).

**Named cares (not blockers):**
- *Copy semantics*: canon Copy (0x827410) clones each property into the destination (new addresses); the port's already-flipped `copy_property_list` shares the Rc (same address). The viewer %p of a copied object therefore follows the copy row's existing, already-PASSed sharing model — re-litigating it belongs to the copy row, not this one. Within any single object's viewer output, the equality pattern (same element ⇒ same %p, distinct elements ⇒ distinct %p) holds under both models.
- *Gate equivalence*: canon gates on the stored count word ([this+0x2c] ≠ 0) then walks nodes; the port iterates the Vec. These agree on every well-formed state (count == node count == Vec length); a corrupt state with count ≠ nodes is outside any flipped row's defined inputs.
- *Ledger hygiene for the coordinator*: the held reason recorded in STEP2-STATUS / RA-NISKIN-FIX-MISMATCH ("extra-data identity model", "Vec<i32> lacks name/identity") misidentifies the list. The fix lane should be briefed as a **property-list** change to geometry.rs `Property`/`append_viewer_strings`; briefing it as an extra-data change (Vec<i32> or extra_data_net.rs) would spend a lane on code this row never reads. (This prep makes no ledger edits.)

## 6. Summary for the coordinator

- **Trace proven**: 0084ba30's only held element is the base NiAVObject viewer's per-element `"{RTTI name} = {element pointer}"` entries over the **property list** at this+0x24/+0x2c — no identity comparison, no extra-data involvement (§1–§2, all disassembled this lane).
- **Port state**: container (`Vec<Rc<Property>>`), %p convention (`format_pointer` + real Rc addresses), and RTTI-record model (`RuntimeTypeRecord` statics) all already exist and are flipped-row load-bearing; `Property` lacks only an rtti field (§3).
- **Decision**: Candidate A — per-element `&'static RuntimeTypeRecord` + `Rc::as_ptr` rendering. Reproduces all input classes E0–E5; candidates B–E each diverge on a named class (§4). Exact shape in §5: one field, one 8-line loop, records added per proven class. **No missing evidence; the row does not stay held — it is implementable as specified, and flips with no change to any extra-data model.**
- Scratch: `~/workspace/openfallout3/step2-scratch-niskin-prep/` (capdis.py, dis_main.txt, dis_extra.txt, dis_ctor.txt, dis_prop.txt). READ-ONLY lane: no code, ledger, or PC-worktree changes (PC access was `git grep`/`git show` at the pinned commit only; note the PC int6 worktree HEAD has since moved to b373511…, the census above is strictly at the brief's 31ec5b8 commit object, which is present in that repo).

## Status: COMPLETE — decision record delivered.
