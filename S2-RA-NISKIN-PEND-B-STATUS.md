# S2-RA-NISKIN-PEND-B STATUS — fresh FULL re-audit, SECOND HALF of NISKIN UNPROVEN rows (VM, read-only) — COMPLETE

Lane: S2-RA-NISKIN-PEND-B. No commits, no ledger edits, no builds/tests.
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5
cca1519163124089e768cfe336c416a5 (verified this lane), capstone 5.0.7,
PE sections mapped from the image itself (.text VA 0x401000,
.rdata 0xd9b000, .data 0xf46000 vsz 0x23579c / raw end VA 0x106c800).
Port audited: fo3_gamebryo_core/src/geometry.rs — the RA-NISKIN-FULL
scratch copy (w29 @ 7d2e099) cross-checked against the newest lane
copy step2-scratch-ra-niskin-fix3/geometry.rs (w29 @ 2dbba22,
SHA-256 1f6f3e3c…83): all four of my rows' function bodies are
substantively IDENTICAL in both (FIX2/FIX3 touched other rows only).
Canon: f3_decomp nigeometry.cpp bodies + ledger traces G067.

## Scope enumeration (stated before auditing, unchanged)

S2-RA-NISKIN-FULL-STATUS.md §(c) lists the 8 UNPROVEN rows in order:
1.00840280 2.00851500 3.0084dcb0 4.0084f370 5.006ce510 6.0083a420
7.0084b5c0 8.0084ba30. Sibling PEND-A takes rows 1–4. Mine (5–8),
all ledger-G067.tsv / nigeometry.cpp:
5. **006ce510** line 368, VA 0x006ce510 — NiObjectNET_stub::FUN_00a7fdc0 (forward_name_handle)
6. **0083a420** line 370, VA 0x0083a420 — FUN_00a80530_shell::FUN_00a80530 (rtti_name)
7. **0084b5c0** line 385, VA 0x0084b5c0 — NiGeometry::ProcessClone
8. **0084ba30** line 389, VA 0x0084ba30 — ViewerGeometry::FUN_00a80e70 (get_viewer_strings)

## Verdict counts (my 4 rows): PASS 0 / MISMATCH 2 / UNPROVEN 2

---

## Row 5 — 006ce510 forward_name_handle: **UNPROVEN** (stays pending)

Elements:
- Decomp body (nigeometry.cpp:1436, read verbatim): the whole body is
  `FUN_00a5c6a0(a1);` — one call forwarding the int argument. The
  int-taking FUN_00a5c6a0 is NOT the niobjectnet.cpp NiStream&
  overload (name collision, confirmed at niobjectnet.cpp:1015/1026).
- Binary at the ledger VA: 0x006ce510 is a 5-byte thunk
  `jmp 0x6e1480` (int3 padding after; no vtable/data references to
  0x6ce510 anywhere in the image; direct callers at 0xc6a836 etc.
  tail-jump with ecx = address of a local subobject, NO int argument
  pushed).
- Thunk target 0x6e1480 (full body, binary): `eax = [ecx+4];
  [ecx] = 0xe10b04; push eax; ecx = 0x1090a78; call 0x86ba60; ret`
  (plain ret — no stack argument consumed). Callee 0x86ba60 is a
  handle-manager release: thiscall on the global manager object
  0x1090a78, one int stack arg (ret 4), bucket walk by arg>>24 over
  the table at 0x1090be0 when the manager's +0x100 word is set.
  So the binary chain forwards ONE dword — but it is the dword stored
  at [this+4] of a handle-holding object, preceded by a head-dword
  reset to 0xe10b04 (a 3-slot table of 0x00887da0 stubs in .rdata).
- Port: `forward_name_handle(value) { self.set_name_handle(value) }`
  — stores the argument into ObjectNetState.name_handle; no release,
  no head reset.
- UNPROVEN element (named): the identity of the forwarded value.
  The decomp stub's parameter-forward, the binary thunk's
  [this+4]-handle release, and the port's name_handle store cannot
  be proven to be the same operation: the binary entry consumes no
  int argument and stores nothing, the decomp stub does nothing but
  forward an int, and no canon evidence available here maps either
  onto `name_handle = value`. Neither PASS nor a clean MISMATCH of
  the port row can be certified — the row's canon counterpart
  semantics itself is the unproven element.

## Row 6 — 0083a420 rtti_name: **MISMATCH** (changed from UNPROVEN)

Binary settles what the prior lane could not:
- 0x0083a420: `mov eax, 0x108f40c; ret` — returns the ADDRESS of the
  RTTI record at 0x108f40c (BSS: VA > .data raw end 0x106c800).
- That record belongs NOT to NiGeometry but to the camera class:
  0x108f40c is the GetRTTI result of the class whose vtable is
  0xe22464 — slot +0x8 = 0x83a420 itself, slot +0x0 = dtor 0x83a430
  (object size 0x114), slot +0x60 = viewer function 0x83bd00, which
  formats its own name from [0x108f40c] and then lists the member
  labels m_kViewFrustum / m_kPort / m_kWorldDir / m_kWorldUp /
  m_kWorldRight (.rdata 0xe2258c–0xe225bc — NiCamera members), with
  the string "NiGeometry"'s counterpart "NiCamera" at 0xe225cc in
  the same label cluster. IsKindOf walks at 0x48e170 and 0x8bcf63
  compare GetRTTI() results against 0x108f40c and walk its +4
  parent pointer, confirming it is that class's RTTI record
  (+0 = name char*, +4 = parent RTTI).
- NiGeometry's OWN GetRTTI is a different function: NiGeometry
  vtable 0xe23a2c slot +0x8 = 0x84b0d0, `mov eax, 0x108f4d4; ret`.
- Port: `NiGeometry::rtti_name() -> &'static str { "NiGeometry" }`.
  DIFFERING ELEMENTS: (i) KIND — canon returns a pointer to an RTTI
  record; the port returns a bare name string; (ii) CLASS/NAME —
  the record is the camera class's (NiCamera), not NiGeometry's;
  the port attributes the value "NiGeometry" to a function that is
  not NiGeometry's GetRTTI. (Caveat recorded: the record's bytes are
  runtime-registered BSS and cannot be read from the image; the
  class identification rests on the vtable/viewer/binary evidence
  above, which is conclusive for identity — the kind mismatch alone
  already bars PASS.)

## Row 7 — 0084b5c0 process_clone: **UNPROVEN** (stays pending, narrowed)

Binary (0x84b5c0, full body) now proves every structural element,
matching the port (geometry.rs process_clone, identical in the
current FIX3 copy):
- Base call 0x826720 (NiAVObject::ProcessClone); clone-map GetAt
  (0xbea7b0 on [process]) with local clone initialised 0 → clone.
- Skin (+0xbc) gate: GetAt(skin) hit → smart-assign (0x8e9650) to
  clone+0xbc; miss → Clone via vtable+0x48, assign, then
  ProcessClone via vtable+0x68 on the ORIGINAL — port's
  mapped / clone_via + process_clone order matches.
- Shader (+0xc0) gate: GetRTTI (vtable+0x8) compared == 0x1090708
  (proven NiD3DShaderInterface RTTI: that class's GetRTTI at
  0x85a2e0 returns exactly 0x1090708) = port's is_exact flag.
- Exact branch: alloc 0x14 bytes (0x89eb90), ctor 0x85a290, then
  transfer 1 — getter 0xc24260 returns &(orig+8), setter 0x8245d0
  writes fresh+8 := orig's +8 NiFixedString value (with fixed-string
  refcounting); transfer 2 — getter 0xaa2d00 returns [orig+0xc],
  setter 0x6b8980 writes fresh+0xc := that dword; store fresh →
  clone+0xc0. Port's two assignments (name := file_name,
  selected_magic_item := name) are the author's modelling of these
  two transfers.
- Ctor 0x85a290 defaults (now binary-proven): vtable 0xe24eac,
  +4 = 0, +8 = empty-string singleton [0xe207a8] (pre-setter),
  +0xc = 0 (pre-setter), byte +0x10 = 0. The canon fresh object is
  exactly 20 bytes with exactly TWO value storages (+8, +0xc).
- Non-exact branch: clone+0xc0 := shader pointer (share); Attach
  via vtable+0x50 with the clone; spinlock enter (0x409a80 on
  0x108ede0, sync-only); ApplyPropertyState via clone vtable+0xb0
  with arg this+0x9c; spinlock release. Port matches (share,
  attach(clone_id), apply_property_state(self.property_state)).
- UNPROVEN element (named): the port's fresh ShaderState carries
  THREE string fields (name, file_name, selected_magic_item) plus
  object_id and rtti_name, set to (file_name, file_name, name,
  orig object_id, orig rtti_name). Canon's fresh object has only
  the two storages +8/+0xc. The port state is consistent ONLY under
  the unproven assumption that two of its fields alias the single
  canon +8 storage (name as SetName's target, file_name as
  GetFilename's source — both offset +8 in the binary) — no port
  code or canon evidence establishes that aliasing (the port treats
  name/file_name as independent fields everywhere else), and
  object_id/rtti_name have no counterpart storage in the 20-byte
  object (canon +4 = 0). Every other element is now proven; this
  one element bars PASS.

## Row 8 — 0084ba30 get_viewer_strings: **MISMATCH** (changed from UNPROVEN)

Call STRUCTURE and gates match the port (binary 0x84ba30 full body;
NiGeometry vtable 0xe23a2c slot +0x60 confirms identity):
base call 0x827590; entry order own-name → GeomData → shader →
skin; shader gate = shader (+0xc0) non-null, value = [GetRTTI()]
(the RTTI name char*); skin gate = skin (+0xbc) non-null AND
[skin+0xc] non-null, value = dword at [skin+0xc]+8 — the port's
partition_count.is_some() / count model matches these gates.
The concrete strings — the prior lane's unproven element — are now
binary-proven, and every one DIFFERS from the port:
1. Own-name entry: canon formatter 0x847b50 applies format
   "--- %s ---" (.rdata 0xe235b0) to [0x108f4d4] (NiGeometry RTTI
   name) → "--- NiGeometry ---". Port pushes plain "NiGeometry".
2. GeomData entry: canon formatter 0x847e20 applies "%s = %p"
   (0xe23604) with label "GeomData" (0xe23b34) and the geometry-data
   POINTER as %p. Port: format!("GeomData: {:?}", Option<object_id>)
   — different separator, different value kind and rendering.
3. Shader entry: canon formatter 0x847e70 applies "%s = %s"
   (0xe23618) with label "shader" (0xe23b2c), falling back to
   "%s = NULL" (0xe2360c) when the name pointer is null.
   Port: format!("shader: {}", rtti_name) — separator differs.
4. Skin entry: canon formatter 0x847d80 applies "%s = %u"
   (0xe235dc) with label "skin partitions" (0xe23b1c).
   Port: format!("skin partitions: {}", count) — separator differs.
5. (Additional, base scope) canon base 0x827590 itself appends
   multiple entries (its own "--- %s ---" of [0x108edc0], flag
   entries via formatter 0x847b90, …); the port's base
   append_viewer_strings appends only the object name — the
   composed output of this row differs through the base as well.
DIFFERING ELEMENTS: the four own entries' format strings /
separators / value renderings above. Fix-lane material: render
"--- {rtti} ---", "GeomData = {pointer}", "shader = {rtti name}"
(with NULL fallback), "skin partitions = {count}".

---

## Summary for the coordinator

- PASS: none of my 4 rows is flip-eligible.
- MISMATCH (fix-lane material, stay pending): **0083a420**
  (port rtti_name claims NiGeometry's name string; canon returns
  the NiCamera RTTI record address 0x108f40c — NiGeometry's own
  GetRTTI is 0x84b0d0 → 0x108f4d4), **0084ba30** (all four viewer
  entry formats proven from .rdata format strings and differ from
  the port's renderings; exact canon formats listed above).
- UNPROVEN (stay pending, reasons narrowed by binary evidence):
  **006ce510** (forwarded-value identity: decomp int-forward vs
  binary thunk to a no-arg handle-release at 0x6e1480 vs port's
  name_handle store — no proven mapping), **0084b5c0** (all
  structural elements + ctor defaults + both setter transfers now
  binary-proven; only the fresh ShaderState's extra carried fields
  vs the canon 20-byte object's two value storages remain
  unproven).
- No totals/ledger files changed. Scratch (capstone scripts +
  this analysis): ~/workspace/openfallout3/step2-scratch-ra-niskin-pend-b/
