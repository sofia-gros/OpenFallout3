# S2-F4-M5-PREP — family #4 slice M5: five NIF-runtime containing-object destructors (READ-ONLY prep)

Lane: S2-F4-M5-PREP, VM-side, read-only (no code edits, no ledger edits). Started 2026-12-06 02:28 JST.
Evidence: Fallout3.exe MD5 **cca1519163124089e768cfe336c416a5 verified twice** — on the PC original
(`A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe`, certutil via ssh-pc.sh) and on the local
copy `~/workspace/openfallout3/p12-3-scratch/Fallout3.exe` used for disassembly. All bodies below were
disassembled instruction-by-instruction from that exe (objdump dumps in
`step2-scratch-f4-m5-prep/disasm/`); class identity is proven from the binary's own MSVC RTTI
(type descriptor → complete-object-locator → vtable; script `step2-scratch-f4-m5-prep/rtti_vtables2.py`).
f3_decomp was used only to locate candidate wrappers; the binary governs everywhere.

---

## 0. HEADLINE FINDING — the brief's five rows do not point at the named destructors (coordinator action needed)

Every one of the brief's five (ledger line, VA, class label) triples fails against the binary and against
the ledgers on disk. Verified per row:

| brief row | brief VA | what is actually at that VA in the binary | audit ledger line actually contains |
|---|---|---|---|
| G022:42 "NiNode" | 0x0072b3f0 | Mid-body of a large game-side Actor member function (f3staging 0x72xxxx region; uses vtable slots +0x208/+0x228/+0x238, fields to +0x420). No prologue, no vtable reset, not a destructor. | G022 line 42 = 0x007e3130 (DetailedActorPathHandler-area mover fn) |
| G022:74 "NiTriStrips" | 0x0072d470 | Mid-body of another large game-side Actor function (vtable slots +0x50c/+0x1f4, stack frame >0x100). Not a destructor. | G022 line 74 = 0x007e8dd0 (mover vector setter) |
| G067:369 "NiTriShape" | 0x00845b10 | No function starts here: the bytes are the tail of the preceding function (`… pop esi; ret 4`) followed by int3 padding. The next function, 0x845b20, is **NiExtraData's** deleting destructor (RTTI: NiExtraData vtable 0xe23324, slot 0 = 0x845b20). | G067 line 369 = 0x00827410 (NiAVObject Copy) |
| G067:376 "NiTriStrips" | 0x00845c20 | Mid-body of the function at 0x845bc0 = NiExtraData::LoadBinary (ledger-G067 line 50). Stream-load code, not a destructor. | G067 line 376 = 0x0084b080 (NiGeometry ctor) |
| G067:394 "NiTriShape" | 0x00846310 | Mid-body (mid-instruction at the exact byte) of the NiTriShapeData stream-load function at 0x8460e0. Not a destructor. | G067 line 394 = 0x00830da0 (NiGeometryData NBT-method fn) |

Two further mismatches in the brief's references:
- `S2-F4-MODEL-PREP-STATUS.md` sections A2/A3 are **G014 CellOwner** and **G348 NavMeshPtr** — they contain
  no NiNode/NiTriShape/NiTriStrips designs. There is no existing A2/A3 design record for these classes.
- `step2-scratch-f4-model-prep/slice_table.tsv` slice "M5" lists five *different* rows
  (G072:222 BSStripPSysData, G345:160 NiTimeController, G059:2 NiSkinInstance, G349:318 bhkConvexListShape,
  G027:189 bhkMoppBvTreeShape — the MODEL-PREP §E rows). The brief's M5 is not the slice table's M5.

**Resolution adopted by this prep (flagged for coordinator confirmation):** the brief's *purpose* is
unambiguous — designs for the five NIF-runtime containing-object destructors of the NiNode / NiTriShape /
NiTriStrips family. The binary contains exactly five such destructors matching the brief's labels, with the
two duplicated labels resolving to the geometry classes and their data classes:

| design | class (RTTI-proven) | deleting-dtor wrapper | dtor body | object size |
|---|---|---|---|---|
| D1 | NiNode | 0x82eae0 | **0x82e4f0** | 0xac |
| D2 | NiTriShape | 0x83f5a0 (shared, see D3) | **0x8553d0** (shared, see D3) | 0xc4 |
| D3 | NiTriStrips | 0x83f5a0 (shared) | **0x8553d0** (shared) | 0xc4 |
| D4 | NiTriShapeData | — (body is the deleting dtor) | **0x846060** | 0x58 |
| D5 | NiTriStripsData | 0x840770 | **0x840610** | 0x50 |

Class-label verdicts: the brief's labels are **WRONG for all five VAs as stated** (table above). As class
names for the intended slice they are **RIGHT for NiNode / NiTriShape / NiTriStrips**, and the second
NiTriShape / second NiTriStrips rows are most plausibly **NiTriShapeData / NiTriStripsData** (both live in
the same G067 nigeometrydata code region as the brief's G067 VAs). If the coordinator intended different
rows, the designs below still cover the complete Ni-geometry destructor family; no other Ni-runtime
containing-object destructors exist in this family (NiGeometry / NiTriBasedGeom / NiGeometryData /
NiTriBasedGeomData / NiAVObject / NiObject appear only as base calls, §7).

Shared canon facts used in all five designs:
- `[0xd9b064]` = KERNEL32 InterlockedDecrement, `[0xd9b068]` = InterlockedIncrement (import table verified).
  The NiObject decref pattern in this family is: `if ptr != 0 { if InterlockedDecrement(ptr+0x04) == 0 {
  call ptr->vtable[+0x04](ptr) } }` — refcount at +0x04, deleting call through vtable slot +0x04, and a
  zero store to the member only where the binary shows one.
- `0x89e890` = NiFree (cdecl, 1 arg). `0x89ec10` = the scalar-delete free (cdecl, (ptr, size)).
  `0x86ba60` = memory-manager free (thiscall on the manager singleton 0x1090a78, 1 stack arg).
- Port pattern = family precedent (M4a–M4c): a `#[repr(C)]` state struct + `XxxTableWords` +
  `XxxTeardownHooks` + `destroy_xxx(state, &words, &hooks)`; every external effect is one caller-supplied
  hook at its exact canon position; table words are caller-supplied parameters.

## 1. Port-side survey (int6 @ ac24495, verified via ssh-pc.sh `git show`/`git grep`)

- int6 HEAD = **ac24495** ✓ (matches the brief's pin).
- fo3_nif contains ONLY parse structs for these classes: `NiNode` (blocks/node.rs:297), `NiTriShape`
  (blocks/geometry.rs:133), `NiTriStrips` (geometry.rs:148), `NiTriShapeData` (geometry.rs:260),
  `NiTriStripsData` (geometry.rs:307). No runtime state types, no destroys. Parse structs stay untouched
  (MODEL-PREP §E ruling).
- fo3_gamebryo_core has NO NiNode/NiTriShape/NiTriStrips runtime state types either; its scene graph is an
  arena model (`scene_graph.rs`, SceneObjectId arenas) with no per-class canon-layout states. All five
  classes therefore need NEW runtime state structs (family precedent: sizes/offsets at canon widths).
- **Implementation base: M4c commit e9bd36b HAS landed** — `e9bd36b231d5e58f1bc0a0c6eab7f22c981b1bc6`
  "Port owned-pair, parent-linked and icon-set destructors (family 4 slice M4c)" on branch `port/s2-w80`,
  worktree `A:\Project\openfo3-s2-w80`, base 185d1ec (M4b). Verified directly in that worktree
  (`git log --oneline -2`: e9bd36b over 185d1ec). fo3_gamebryo_core test baseline at that commit:
  **471 passed / 0 failed** (M4C-IMPL record; M4b baseline was 462, M4c added 9 = 3 per object).
- **Target file:** NEW module `crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs`, registered in
  `crates/fo3_gamebryo_core/src/lib.rs`. Rationale: every family-#4 destroy implemented so far lives in
  fo3_gamebryo_core (bs_simple_array_dtors.rs, tes_form.rs, mobile_object.rs); fo3_nif is parse-only.
  Appending to bs_simple_array_dtors.rs (the M4a–M4c habit) is the fallback — those five objects are not
  BSSimpleArray containers, so a sibling module is the cleaner precedent-consistent choice. All five
  destroys go in the one new module (they share the decref/NiFree hook shapes).
- **Expected test delta (estimate, M4c precedent = 3 tests/object, richer branching here):**
  fo3_gamebryo_core **+21 tests (range +18..+24)**, i.e. 471 → ≈492. Per row: D1 +5, D2 +3, D3 +3,
  D4 +5, D5 +5. No other crate changes; fo3_nif untouched (0 delta).

---

## 2. D1 — NiNode destructor (body 0x82e4f0; deleting wrapper 0x82eae0, free size 0xac)

RTTI proof: TD `.?AVNiNode@@` @0xf4938c → COL 0xed9f8c → vtable **0xe213cc**, slot 0 = 0x82eae0.
Wrapper: `call 0x82e4f0; if (flag & 1) free(this, 0xac) via 0x89ec10`. Object size **0xac**.

### State struct (size 0xac)
| offset | width | content | proven by |
|---|---|---|---|
| +0x00 | u32 | vtable word (NiAVObject base subobject occupies +0x00..+0x9c; its teardown is the base hook) | body |
| +0x9c | u32 | children-array vtable word (embedded NiTArray<NiPointer<NiAVObject>> header) | body (reset store) |
| +0xa0 | ptr | children-array buffer | body (read for the delete[] entry) |
| +0xa4 | u16 | children-array capacity — INFERRED from the NiTArray header shape; the dtor never touches it | neighbour map only |
| +0xa6 | u16 | children-array size (loop bound) | body (cmp + movzx reads) |
| +0xa8 | u16 | children-array grow step — INFERRED, untouched | neighbour map only |
| +0xaa | u16 | pad to 0xac | size |

### Ordered destroy steps (binary order, body 0x82e4f0)
1. **Vtable reset:** `[this] = 0xe213cc` (NiNode's own table). Stored BEFORE the loop, unconditionally.
   Port: `state.vtable = words.own_vtable` (caller-supplied, canon 0xe213cc).
2. **Child-release loop**, only if size @+0xa6 > 0, for i in 0..size (forward, u16 counter):
   a. `child = this->vtable[+0xec](this, i, &out)` — virtual call through the object's OWN CURRENT table,
      slot +0xec (body 0x82e590; it increfs the returned child via InterlockedIncrement(child+4) — that
      incref is INSIDE the callee). Port: hook `get_child_at(index) -> usize` with exactly this call shape
      (caller-supplied; canon slot +0xec / body 0x82e590).
   b. If child != 0: **decref pattern** — `if InterlockedDecrement(child+0x04) == 0 {
      call child->vtable[+0x04](child) }`. No zero store (the slot is the array's, not a member).
      Port: hook `decref_child(child)` OR the shared family decref helper if the lane exposes one;
      the decrement entry and the slot-+0x04 deleting call are part of the hook's canon shape.
   (The loop re-reads size @+0xa6 from memory every iteration — `movzx eax, word [esi+0xa6]` at the loop
   tail — so a hook that mutated size would change the trace; tests pin the count by the initial size
   under the normal hook contract.)
3. **Array-buffer release:** `[this+0x9c] = 0xdbfcac` (embedded array's own table reset — AFTER the loop),
   then call **0x538690(buffer @+0xa0)** UNCONDITIONALLY (the entry is internally null-safe: it tests the
   pointer itself). Canon shape of 0x538690: vector-dtor delete[] — reads element count at [buffer-4],
   runs element dtor **0x424aa0** over the elements (stride 4) via the iterator 0xc00799, then frees
   (buffer-4) through the memory manager (0x86ba60). Port: caller-supplied entry parameter
   `array_delete(buffer)` (canon 0x538690); NO zero stores to +0xa0/+0xa4/+0xa6 follow.
4. **Base tail call:** `jmp 0x826b80` = NiAVObject dtor body. Port: hook `base_destroy(this)` in LAST
   position (canon 0x826b80; its own steps are §7, not this row's).

Hooks summary: { get_child_at, decref_child (or shared decref entry), array_delete entry, base_destroy }.
Table words: { own_vtable = 0xe213cc, child_array_vtable = 0xdbfcac }.

### Test plan (trace-derived)
- Full-order event log: reset → get_child_at(0..n) interleaved with decref events → array table reset →
  array_delete → base. Pin loop count = size @+0xa6 (use size 3), forward order.
- size = 0: no get/decref events; array_delete still called once (with the buffer value, incl. null
  buffer variant); base still called.
- Null child in the middle (get returns 0 for i=1): no decref for that index, loop continues.
- Decref-to-zero vs non-zero: hook-level — assert the dtor calls decref exactly once per non-null child
  (the zero/non-zero branch lives inside the decref hook's canon shape; test via the family decref test
  double that records the vtable[+0x04] call only on the zero path).
- No zero stores: after destroy, buffer @+0xa0 and size @+0xa6 retain their pre-destroy values; only
  +0x00 and +0x9c words changed. Assert.

## 3. D2 — NiTriShape destructor (body 0x8553d0; deleting wrapper 0x83f5a0, free size 0xc4)

RTTI proof: TD `.?AVNiTriShape@@` @0xf73188 → COL 0xeda864 → vtable **0xe22d8c**, slot 0 = 0x83f5a0.
Object size **0xc4** (from the shared wrapper's free size).

### State struct (size 0xc4)
NiTriShape adds NO member of its own over NiTriBasedGeom/NiGeometry in the dtor's view: the body touches
only the vtable word. Model as an opaque base region +0x00..+0xc4 with the vtable word named:
| offset | width | content |
|---|---|---|
| +0x00 | u32 | vtable word |
| +0x04..+0xc4 | — | base subobjects (NiGeometry region; teardown entirely inside the base hook) |

### Ordered destroy steps (body 0x8553d0, complete — 2 instructions)
1. **Vtable reset:** `[this] = 0xe24a5c` (NiTriBasedGeom's table — RTTI-proven: NiTriBasedGeom vtable
   0xe24a5c). Port: `state.vtable = words.base_vtable` (canon 0xe24a5c).
2. **Base tail call:** `jmp 0x84b120` = NiGeometry dtor body. Port: hook `base_destroy(this)` (canon
   0x84b120; steps in §7).
No member releases, no frees, no zero stores in this body.

## 4. D3 — NiTriStrips destructor (body 0x8553d0 — the SAME body as D2; deleting wrapper 0x83f5a0 — the SAME wrapper)

RTTI proof: TD `.?AVNiTriStrips@@` @0xf7309c → COL 0xeda66c → vtable **0xe2260c**, slot 0 = **0x83f5a0**
(raw .rdata dump at 0xe22608 confirms: COL ptr 0xeda66c, slot 0 = 0x83f5a0). Object size **0xc4**.

NiTriShape and NiTriStrips have byte-identical destructor bodies and deleting wrappers, so the linker
folded them (ICF): both vtables' slot 0 point at the one wrapper 0x83f5a0, which calls the one body
0x8553d0 and frees 0xc4 bytes. This is a binary fact, not a modelling shortcut.

### Design consequence (single-source, mirroring canon)
- ONE state struct shape and ONE destroy function serve both rows:
  `NiTriBasedGeomRuntimeState` (size 0xc4) + `destroy_tri_based_geom(state, &words, &hooks)` performing
  D2's two steps. NiTriShape and NiTriStrips get distinct thin type aliases / newtype wrappers only if
  the lane wants per-class names; the destroy logic is written once (the consumer-mod single-source rule
  applied at function level).
- Per-row difference is ONLY the own-table word in the slot-width table: a NiTriShape object's pre-destroy
  table is 0xe22d8c, a NiTriStrips object's is 0xe2260c; the reset target is 0xe24a5c for both. (The body
  never reads the old table — the word matters only as the state's initial value in tests.)

### Test plan (D2+D3)
- Full-order: reset event (word = 0xe24a5c) → base hook event; nothing else. Assert no other state word
  changes over a fully-populated 0xc4 state.
- Per-class: construct with own table 0xe22d8c (NiTriShape) / 0xe2260c (NiTriStrips); after destroy both
  hold 0xe24a5c. This pair of tests is what keeps the two ledger rows independently flippable.

---

## 5. D4 — NiTriShapeData destructor (0x846060 — body and deleting dtor are ONE function)

RTTI proof: TD `.?AVNiTriShapeData@@` @0xf73364 → COL 0xedab40 → vtable **0xe233d4**, slot 0 = **0x846060**.
Unlike the other rows, slot 0 points directly at a combined body+deleting-destructor: it performs the
member teardown, calls the base body, and ends with the scalar-delete flag test (`free(this, 0x58)` via
0x89ec10). Object size **0x58**. (A second, sibling copy of the same body exists at 0x845fe0 — an
ICF-variant emission; the vtable names 0x846060, so 0x846060 governs.)

### State struct (size 0x58)
Base NiGeometryData region +0x00..+0x40 (teardown inside the base hook). Own region:
| offset | width | content | proven by |
|---|---|---|---|
| +0x40 | u16 | triangle count word (dtor-untouched) | ctor/setter bodies 0x845d30/0x845dc0 |
| +0x44 | u32 | = 3 × the +0x40 count (dtor-untouched) | same |
| +0x48 | ptr | triangle-points array — NiFree'd in step 2 | body |
| +0x4c | ptr | second owned array — manager-freed in step 4 | body |
| +0x50 | u16 | count word for the +0x54 structure (dtor-untouched) | clone body 0x8460e0 region |
| +0x54 | ptr | linked-node structure head (see step 3) | body |

### Ordered destroy steps (binary order, body 0x846060)
1. **Vtable reset:** `[this] = 0xe233d4` (own table). (Binary loads [+0x48] and tests it BEFORE the store
   retires, but the store precedes every externally visible effect; trace order = reset first.)
   Port: `state.vtable = words.own_vtable` (canon 0xe233d4).
2. **Points array:** if [+0x48] != 0: `NiFree([+0x48])` (0x89e890, cdecl). Conditional. No zero store.
   Port: shared NiFree entry parameter / hook `ni_free(ptr)` gated on non-null.
3. **Linked structure @+0x54:** edi = [+0x54]; if edi != 0:
   a. `NiFree([edi+0x00])` — UNCONDITIONAL inside the branch (no null test on the stored word).
   b. sub = [edi+0x10]; if sub != 0: call **0x845fc0(sub, 1)** — the sub-object's deleting destructor
      (wrapper: body 0x846030 = recursive teardown — NiFree([node+0x00]), recurse on [node+0x10],
      manager-free each node; then if flag&1 manager-free(sub)). Port: hook
      `delete_sub_object(sub)` with canon shape (0x845fc0, arg 1).
   c. **Manager free:** `0x86ba60(manager 0x1090a78, edi)` — frees the head structure itself.
      Port: hook/entry `manager_free(ptr)` (canon 0x86ba60).
   No zero store to +0x54.
4. **Second array:** `0x86ba60(manager, [+0x4c])` — UNCONDITIONAL call (null handled inside the manager
   free; the binary pushes the value whatever it is). Port: `manager_free(state.field_0x4c)` unconditionally.
5. **Base call:** `call 0x8557c0(this)` = NiTriBasedGeomData dtor body (resets [this] = 0xe24c1c, then
   tail-jmps to NiGeometryData body 0x831f90). Port: hook `base_destroy(this)` (canon 0x8557c0).
6. **Scalar-delete tail (part of THIS function in canon):** if (flag & 1): `free(this, 0x58)` via
   0x89ec10. Port: the destroy takes the canon flag and ends with hook `scalar_free(this, 0x58)` gated on
   flag&1 — flagged here because the other four rows keep the wrapper outside the body; this row's body
   IS the wrapper, so the lane must not split it.

Hooks summary: { ni_free entry, delete_sub_object, manager_free entry, base_destroy, scalar_free }.
Table words: { own_vtable = 0xe233d4 }.

### Test plan
- Full-order event log: reset → ni_free(+0x48) → ni_free([head+0]) → delete_sub_object → manager_free(head)
  → manager_free(+0x4c) → base → scalar_free (flag=1). 
- Null variants: +0x48 = 0 (step 2 skipped, rest unchanged); +0x54 = 0 (whole step 3 skipped, step 4
  still fires); head present but [head+0x10] = 0 (3b skipped, 3a/3c fire); +0x4c = 0 (step 4 still called
  with 0 — assert the unconditional call).
- flag = 0: no scalar_free; flag = 1: scalar_free with size 0x58 exactly.
- No zero stores anywhere: all member words retain pre-destroy values after destroy.

## 6. D5 — NiTriStripsData destructor (body 0x840610; deleting wrapper 0x840770, free size 0x50)

RTTI proof: TD `.?AVNiTriStripsData@@` @0xf732dc → COL 0xeda9e8 → vtable **0xe231b4**, slot 0 = 0x840770.
Wrapper: `call 0x840610; if (flag & 1) free(this, 0x50) via 0x89ec10`. Object size **0x50**.

### State struct (size 0x50)
Base NiGeometryData region +0x00..+0x40 (base hook). Own region:
| offset | width | content | proven by |
|---|---|---|---|
| +0x40 | u16 | total-points word = Σ (strip_len − 2) over strips (dtor-untouched) | setter body after the dtor (0x840728) |
| +0x44 | u16 | strip count (dtor-untouched) | same |
| +0x48 | ptr | strip-lengths array — NiFree'd on the no-holder path | body |
| +0x4c | ptr | strip-points array — NiFree'd on the no-holder path | body |

### The shared-holder mechanism (binary-proven shape)
The body does NOT branch on a member. It calls **0x830d00()** three times; 0x830d00 ignores `this` and
returns the GLOBAL pointer `[0x108f280]` — a shared holder object of 0x10 bytes:
{ +0x00 ?, +0x04 ptr (array freed on final release), +0x08 ?, +0x0c i32 refcount }.
Final release of the holder = call **0x854ea0(holder)** (which is exactly `NiFree([holder+0x04])`) then
`free(holder, 0x10)` via 0x89ec10. The two decrements are PLAIN (non-interlocked) `add [holder+0x0c], -1`.

### Ordered destroy steps (binary order, body 0x840610)
1. **Vtable reset:** `[this] = 0xe231b4` (own table). Port: `state.vtable = words.own_vtable`.
2. **Holder test:** h = call 0x830d00() (→ global [0x108f280]). If h == 0 → step 4. Port: hook
   `shared_holder() -> usize` (canon 0x830d00).
3. **Two decref passes over the holder** (both always run when step 2 found a holder):
   - Pass 1: h = shared_holder() again; `[h+0x0c] -= 1` (plain); if result == 0: { call 0x854ea0(h)
     [= NiFree([h+0x04])]; free(h, 0x10) via 0x89ec10 }.
   - Pass 2: h = shared_holder() a third time; `[h+0x0c] -= 1` (plain, NO null test); if result == 0:
     { call 0x854ea0(h); free(h, 0x10) }.
   Port: hook `shared_holder_decref()` performing ONE pass with exactly this shape (re-fetch, plain
   decrement of [h+0x0c], on zero: ni_free([h+0x04]) then free16(h)); destroy calls it twice, in order.
   ⚠ UNPROVEN ELEMENT (named, per brief): if the holder's count is 1 on entry, pass 1 frees it and pass 2
   re-reads the same global and decrements freed memory — the binary proves the trace shape, not the
   runtime invariant that the count is ≥2 whenever a NiTriStripsData dies with the holder set (canon
   presumably guarantees it: the object holds two references, one per strip array). The port models the
   trace literally; a count-1 entry is canon undefined behaviour (owner ruling: UB is outside the 100%
   target). The identity of the global [0x108f280] beyond "the shared holder returned by 0x830d00" is
   likewise not needed by the design — it sits behind the hook.
4. **No-holder path** (only when step 2 returned 0): `NiFree([+0x48])` then `NiFree([+0x4c])` — BOTH
   UNCONDITIONAL calls (values pushed as-is; NiFree's own null handling governs). No zero stores.
   Port: shared `ni_free` entry, called twice in this order.
5. **Base tail call:** `jmp 0x8557c0` = NiTriBasedGeomData dtor body (same base as D4). Port: hook
   `base_destroy(this)` (canon 0x8557c0), last position, on BOTH paths.

Hooks summary: { shared_holder, shared_holder_decref (×2 calls), ni_free entry, base_destroy }.
Table words: { own_vtable = 0xe231b4 }.

### Test plan
- Holder present, count 3: pass1 → 2 (no release events), pass2 → 1 (no release events); NO ni_free of
  +0x48/+0x4c; base called. Event log pins: holder fetched 3 times total, decref called twice.
- Holder present, count 2: pass1 → 1 (no release), pass2 → 0 → release events [ni_free([h+0x04]),
  free16(h)] exactly once, after pass 2.
- Holder absent: ni_free(+0x48) then ni_free(+0x4c) (order pinned), incl. both-null variant (calls still
  fire with 0); base called.
- Vtable word: reset to 0xe231b4 precedes every path; +0x40/+0x44 words and both array pointers unchanged
  after destroy (no zero stores).

## 7. Base bodies (hooks for D1–D5 — recorded so the lane can name them; their own designs belong to their own rows)

- **NiAVObject body 0x826b80** (D1's base): reset [this] = 0xe20b2c (NiAVObject table); if [+0x20] != 0:
  manager-free(0x86ba60, [+0x20]); [+0x30] &= 0xfff7ffff; [+0x20] = 0; call 0xabb340(this+0x24)
  (embedded member teardown); member @+0x1c processing continues beyond the excerpt read. Hook for D1.
- **NiGeometry body 0x84b120** (D2/D3's base): reset [this] = 0xe23a2c (NiGeometry table); decref pattern
  on [+0xb8] (geometry data) then [+0xb8] = 0; decref pattern on [+0xbc] (skin instance), NO zero store;
  decref pattern on [+0xb8] AGAIN (re-read — now 0, no-op; binary fact); call 0x854c00(this+0x9c)
  (embedded member teardown); tail-jmp 0x826b80 (NiAVObject body).
- **NiTriBasedGeomData body 0x8557c0** (D4/D5's base): reset [this] = 0xe24c1c; tail-jmp 0x831f90
  (NiGeometryData body). Two instructions; the lane may inline it as reset + base hook if the coordinator
  prefers, but as a hook it stays one call (canon 0x8557c0).

## 8. Slot-width table (all five rows; table words are caller-supplied parameters per family precedent)

| row | own vtable (state init) | reset target(s) in body | table slots the dtor itself calls | free size (wrapper) |
|---|---|---|---|---|
| D1 NiNode | 0xe213cc | +0x00 → 0xe213cc; +0x9c → 0xdbfcac | own +0xec (child accessor, body 0x82e590); child table +0x04 (deleting call inside decref) | 0xac |
| D2 NiTriShape | 0xe22d8c | +0x00 → 0xe24a5c | — | 0xc4 |
| D3 NiTriStrips | 0xe2260c | +0x00 → 0xe24a5c | — | 0xc4 |
| D4 NiTriShapeData | 0xe233d4 | +0x00 → 0xe233d4 | — (sub-object deleting call is the direct fn 0x845fc0, not a slot) | 0x58 (in-body) |
| D5 NiTriStripsData | 0xe231b4 | +0x00 → 0xe231b4 | — | 0x50 |

## 9. Blockers / unproven elements

- **Brief-row mapping (§0) — coordinator confirmation required.** The five brief triples are disproven by
  the binary; the designs above cover the five real destructors of the named family under the stated
  resolution (duplicated labels = the two data classes). If the coordinator's M5 was meant to be the
  slice table's M5 (§E rows), those designs already exist in S2-F4-MODEL-PREP-STATUS.md §E and this lane's
  D1–D5 are the NiNode/NiTriShape-family slice instead.
- **D5 shared-holder invariant** (§6): trace fully proven; the count-≥2 runtime invariant is not provable
  from the binary and is named as the row's one unproven element (canon UB corner, out of scope per the
  owner's UB ruling). Does NOT block implementation — the hook shape is exact.
- **D1 child accessor 0x82e590** (vtable slot +0xec): its full semantics (incref-on-return plus array-slot
  side effects visible in its body) are internal to the hook; the dtor-side call shape (index in, child
  out, then decref) is fully proven. Does NOT block implementation.
- No other unproven elements: all five designs are closed from the binary.

## 10. Method / limits
- Disassembly: objdump (intel syntax) over the verified exe; dumps in step2-scratch-f4-m5-prep/disasm/
  (fn_*.txt = the brief's five VAs as given; body_*.txt = the five real bodies). RTTI resolution script
  step2-scratch-f4-m5-prep/rtti_vtables2.py (TD → COL → vtable, slots cross-checked against raw .rdata
  dumps for NiTriStrips and NiExtraData).
- Port survey at int6 HEAD ac24495 and at the M4c worktree A:\Project\openfo3-s2-w80 @ e9bd36b, read-only
  (git log / git grep / git show only). No files on the PC were modified; no code or ledger edits anywhere.
