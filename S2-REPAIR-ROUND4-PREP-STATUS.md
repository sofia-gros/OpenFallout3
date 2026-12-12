# S2-REPAIR-ROUND4-PREP — STATUS: COMPLETE (VM, READ-ONLY — nothing applied)

Lane: S2-REPAIR-ROUND4-PREP. Deliverable: the apply-ready edit table for the
13 Havok `bhk*` destructor rows the coordinator ruled reclassification
candidates for repair round 4 (round-3 prep Part 3 §3A), the implementation
slice grouping, and the round-1-style apply checklist. This lane PREPARED
only; nothing is applied.
Date: 2026-12-06. Exe: p12-3-scratch/Fallout3.exe, MD5
cca1519163124089e768cfe336c416a5 (re-verified by this lane).
Ledger field key: 1=va 2=canon_symbol 3=canon_file 4=port_location 5=verdict
6=canon_trace 7=port_trace 8=difference/annotation. Line numbers are file
line numbers (FNR, header = line 1).
Coordinator ruling (given to this lane): the 13 rows are reclassified
現代化層 → 関数がない未実装 with corrected attribution in repair round 4 —
object-ownership teardown of collision shapes is in scope (the owner's
modern-engine physics decision governs simulation computation, not
teardown; the §E bhk pair is precedent). The 2 G008 rows stay 現代化層 —
out of scope here.

## Verification summary (all first-hand by this lane)
- Every row's current text re-read from the live ledgers (identical to the
  round-3 prep's part3_rows.txt extraction).
- Every body disassembled by this lane (objdump, intel syntax):
  step2-scratch-repair-round4-prep/disasm/body_<va>.txt (13 bodies + the
  shared helpers 0x8f7ef0 / 0x8ff270).
- Identity re-derived per row from the body's own vtable-reset store →
  vtable−4 COL → TD name (script step2-scratch-repair-round4-prep/
  rtti_wrap.py). **All 13 identities CONFIRM the round-3 prep's claims.
  NO-ACTION section is therefore EMPTY.**
- Common body shape (all 13, byte-verified): SEH prologue → vtable reset
  `[this] = <own class table>` → shared member-teardown call → plain
  decrement (`sub dword [counter], 1`, NOT interlocked) of a per-class
  global instance counter → base-destructor call → SEH epilogue, `ret`.
  The bodies touch NO member fields directly; all member teardown is
  inside the shared helper.
- Shared helper 0x8f7ef0 (this lane's disassembly): `IF([this+0x08] != 0)
  CALL this->vtable[+0x8c](0)` (gated virtual release), then
  unconditionally `CALL this->vtable[+0xa4](1)`.
- G058:15's helper 0x8ff270 instead: `CALL FUN_005e3010(member @+0x14)`,
  then tail-jmp 0x8f7ef0 (so the same two virtual releases follow).
- Base-destructor identities (reset vtable → TD, this lane): 0x8f7ff0 =
  bhkSerializable dtor (table 0xdc0444); 0x90c370 = bhkSphereRepShape dtor
  (0xdcdf0c; itself calls 0x8f7ef0 then the bhkShape dtor 0x8f73e0);
  0x90da10 = bhkShapePhantom dtor (0xdce194); 0x8fbad0 = bhkConstraint
  dtor (0xe1c304); 0x900710 = bhkRigidBody dtor (0xdce6ec; also calls
  0x5e3010 and 0x8f7ef0). Two base calls are rows IN this set: 0x8f73e0
  (bhkShape, G051:81) and 0x90c430 (bhkConvexShape, G051:104) — the same
  two VAs the implemented §E bhk pair (G349:318 / G027:189 designs) names
  as its base hooks.
- Correction to the round-3 prep's wording: its "tail jmp 0x8fbff0 /
  0x8f75b0" notes for G051:126 / G051:137 are thunks AFTER the body's
  `ret` (past the int3 padding), not body elements. Every base call in
  this set is a plain `call` inside the body; the traces proposed below
  record them as calls, with no tail-jmp claim.
- Deleting wrappers (scalar deleting dtors) located per row (call body →
  `test flag,1` → flag-gated free via FUN_0089ec10(this, size), the same
  manager-free the round-3 D5 trace records): sizes in the per-row tables.
  Exception: bhkRigidBodyT's wrapper 0x925660 is variable-size — on
  flag&1 (and this != 0) it reads the allocation-size byte at [this−1]
  and frees (this − size) via FUN_0086ba60 with manager DAT_01090a78.

## Census consequence (exact)
This lane's own recount from raw per-item records (all
audit/chunks/ledger-*.tsv, FNR>1, field 5), taken 2026-12-06 AFTER the
round-3 apply + M5 implementation flips: 合格 5,795 / 関数がない未実装
23,073 / 現代化層 51,121 / 関数あるが中身が違う 654 / データ差異 286 /
移植側にのみ存在 238 / SPLIT-FOLDED 226 / PASS 19 / NOT-YET-READ 4 /
(no field 5) 11 / TOTAL 81,427 lines-of-record (81,416 with f5).
After round 4, the ONLY permitted deltas are:
- 現代化層： 51,121 → **51,108 (−13)**
- 関数がない未実装： 23,073 → **23,086 (+13)**
- 合格： 5,795 → 5,795 (**unchanged**); every other class unchanged;
  TOTAL unchanged.
The apply lane proves this against ITS OWN before-census; the invariant is
the deltas (−13 / +13 / 合格 0 / total 0), not the absolute numbers.

## f3 convention (ONE judgment call — flagged for the coordinator)
No per-class BSHavok file exists yet in the ledger's canon tree for these
13 classes: the tree's only BSHavok files are
`src/bshavok/bhkcollisionobject_h_unit_o2_variant.cpp`,
`src/bshavok/bhkrigidbody_h_unit.cpp`,
`src/bshavok/bhkrigidbody_h_unit_od_variant_o2_nood_variant.cpp` and
`src/unmapped/bhkrigidbody.cpp` (checked in FUNCTION-INVENTORY-BY-FILE.tsv
and across all ledgers). The proposals below therefore follow the tree's
own pattern: directory `src/bshavok/` (the ledger's BSHavok directory) +
per-class lowercase filename + the `_o2_variant.cpp` suffix the current
(wrong) f3 and the bhkcollisionobject unit both carry. If the coordinator
prefers a single shared unit file instead, only the f3 column changes;
every other field is unaffected.

## Trace-repair shape for all 13 rows
Every current f6 DIVERGES from the binary in the same ways as round-3's
G069:217: the SIG names a non-existent function at a wrong address, the
shared teardown call is named `FUN_00c876a0` (or abstracted as
`this->unk08()` / `Shutdown()` / `Release()`), the counter globals are
decomp-mapped DAT names that do not match the binary, and the vtable
reset + the concrete base call are omitted. Stated addresses are false →
repair = WHOLE-f6 replacement for all 13 (round-2 E9/E11/E12 + round-3
G069 precedent), f2/f3 replacement, f5 move, f8 APPEND. f7 UNCHANGED on
all 13 (port-absence search record; consistent with 未実装, round-3
precedent). f4: G058:15 keeps `-`; the twelve G051 rows change
`none (modernization layer)` → `-` (the §E pair's convention —
G349:318 / G027:189 both carry `-`; leaving a "modernization layer"
claim on an in-scope row would contradict the reclassification).

---

# THE 13-ROW EDIT TABLE

## R4-01. G051:81 — bhkShape (VA 0x008f73e0)
Current (verbatim): f2 `??1FUN_00c84c50@@UAE@XZ` ; f3
`src/fallout_shared/tesobjectrefr_o2_variant.cpp` ; f4
`none (modernization layer)` ; f5 `現代化層` ; f6
`SIG FUN_00c84c50::~FUN_00c84c50() [virtual destructor, 98-byte deleting-dtor shell] ; CALL FUN_00c876a0() ; ASN --DAT_012680f8 ; implicit base-class destructor chain on exit` ;
f8 `現代化層: CRT/compiler lifecycle — destructor shell of a Havok/Gamebryo stand-in class (release/unregister call + instance-counter decrement only, no game-visible computation)`
Binary check: reset `[this] = 0xdcdbac` → COL → TD `.?AVbhkShape@@`
✓; call 0x8f7ef0; `sub [0x10f3174],1`; base call 0x8f7ff0
(bhkSerializable). Deleting wrapper 0x4e5cb0, free size **0x14**.
Trace divergences: SIG wrong; shared call is FUN_008f7ef0 not
FUN_00c876a0; counter is DAT_010f3174 not DAT_012680f8; reset + base
omitted.
Proposed:
- f2: `??1bhkShape@@UAE@XZ`
- f3: `src/bshavok/bhkshape_o2_variant.cpp`
- f4: `-`
- f5: `関数がない未実装`
- f6: `SIG FUN_008f73e0::~FUN_008f73e0() ; ASN vtable @+0x00 = 0x00dcdbac ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_010f3174-- [plain decrement, not interlocked] ; CALL FUN_008f7ff0() [base teardown: bhkSerializable dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x008f73e0 is bhkShape::~bhkShape: RTTI vtable 0x00dcdbac -> COL -> TD .?AVbhkShape@@; deleting wrapper 0x004e5cb0 frees 0x14 bytes (flag&1-gated FUN_0089ec10). The body resets [this] = 0x00dcdbac, calls the shared Havok member teardown FUN_008f7ef0 (gated virtual release via own-table slot +0x8c on the +0x08 member, then unconditional slot +0xa4 release), plain-decrements the bhkShape instance counter DAT_010f3174, and calls the bhkSerializable base dtor FUN_008f7ff0. The old attribution (TESObjectREFR file, FUN_00c84c50 symbol, FUN_00c876a0 teardown, DAT_012680f8 counter) is decomp-mapped and matches nothing in the binary. The 現代化層 rationale above is SUPERSEDED: this body performs object-ownership teardown of a collision shape — which member resources are released, in what order, is data-ownership computation over collision data (owner collision 100%-match rule; coordinator ruling, repair round 4, 2026-12-06). This dtor is also the base hook of G051:98/120/137 in this set.]`

## R4-02. G051:98 — bhkTransformShape (VA 0x008fd900)
Current: f2 `??1FUN_00c8bed0_cls@@UAE@XZ` ; f3 tesobjectrefr (as R4-01) ;
f4 `none (modernization layer)` ; f5 `現代化層` ; f6
`SIG FUN_00c8bed0_cls::~FUN_00c8bed0_cls() [virtual destructor, 98-byte deleting-dtor shell] ; CALL this->unk08() ; ASN DAT_012681b0-- ; implicit base-class destructor chain on exit` ;
f8 as R4-01.
Binary check: reset 0xdfcfd4 → TD `.?AVbhkTransformShape@@` ✓; call
0x8f7ef0; `sub [0x10f3210],1`; base call 0x8f73e0 (bhkShape, R4-01).
Wrapper 0x59fa60, free size **0x14**.
Proposed:
- f2: `??1bhkTransformShape@@UAE@XZ`
- f3: `src/bshavok/bhktransformshape_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_008fd900::~FUN_008fd900() ; ASN vtable @+0x00 = 0x00dfcfd4 ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_010f3210-- [plain decrement, not interlocked] ; CALL FUN_008f73e0() [base teardown: bhkShape dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x008fd900 is bhkTransformShape::~bhkTransformShape: RTTI vtable 0x00dfcfd4 -> COL -> TD .?AVbhkTransformShape@@; deleting wrapper 0x0059fa60 frees 0x14 bytes. The body resets [this] = 0x00dfcfd4, calls the shared Havok member teardown FUN_008f7ef0, plain-decrements the bhkTransformShape instance counter DAT_010f3210, and calls the bhkShape base dtor FUN_008f73e0. The old trace's "CALL this->unk08()" abstracts the FUN_008f7ef0 call and its DAT_012681b0 counter does not exist in the binary. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision shape is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-03. G051:104 — bhkConvexShape (VA 0x0090c430)
Current: f2 `??1FUN_00c9fb00@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00c9fb00::~FUN_00c9fb00() [virtual destructor, 98-byte deleting-dtor shell] ; CALL FUN_00c876a0() ; ASN --DAT_01268250 ; implicit base-class destructor chain on exit`
Binary check: reset 0xdcdfec → TD `.?AVbhkConvexShape@@` ✓; call
0x8f7ef0; `sub [0x10f3264],1`; base call 0x90c370 (bhkSphereRepShape).
Wrapper 0x4e5fd0, free size **0x14**. BASE-HOOK FACT: this VA is the base
hook named by the §E bhk pair designs and by R4-05/09/10/11 below.
Proposed:
- f2: `??1bhkConvexShape@@UAE@XZ`
- f3: `src/bshavok/bhkconvexshape_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_0090c430::~FUN_0090c430() ; ASN vtable @+0x00 = 0x00dcdfec ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_010f3264-- [plain decrement, not interlocked] ; CALL FUN_0090c370() [base teardown: bhkSphereRepShape dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x0090c430 is bhkConvexShape::~bhkConvexShape: RTTI vtable 0x00dcdfec -> COL -> TD .?AVbhkConvexShape@@; deleting wrapper 0x004e5fd0 frees 0x14 bytes. The body resets [this] = 0x00dcdfec, calls the shared Havok member teardown FUN_008f7ef0, plain-decrements the bhkConvexShape instance counter DAT_010f3264, and calls the bhkSphereRepShape base dtor FUN_0090c370. The old attribution (TESObjectREFR file, FUN_00c9fb00, FUN_00c876a0, DAT_01268250) is decomp-mapped. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision shape is in scope (coordinator ruling, repair round 4, 2026-12-06). This VA already serves as the base-destructor hook 0x90c430 for the in-scope §E bhk pair (G349:318 / G027:189) and for G051:116/134/135/136 — an in-scope implementation cannot rest on an out-of-scope base hook.]`

## R4-04. G051:113 — bhkSimpleShapePhantom (VA 0x0090e490)
Current: f2 `??1FUN_00ca0540@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00ca0540::~FUN_00ca0540() [virtual destructor, 98-byte deleting-dtor shell] ; CALL Shutdown() ; ASN --ms_uiInstances ; implicit base-class destructor chain on exit`
Binary check: reset 0xdce334 → TD `.?AVbhkSimpleShapePhantom@@` ✓; call
0x8f7ef0; `sub [0x10f32a0],1`; base call 0x90da10 (bhkShapePhantom).
Wrapper 0x4e6560, free size **0x18**.
Proposed:
- f2: `??1bhkSimpleShapePhantom@@UAE@XZ`
- f3: `src/bshavok/bhksimpleshapephantom_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_0090e490::~FUN_0090e490() ; ASN vtable @+0x00 = 0x00dce334 ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_010f32a0-- [plain decrement, not interlocked] ; CALL FUN_0090da10() [base teardown: bhkShapePhantom dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x0090e490 is bhkSimpleShapePhantom::~bhkSimpleShapePhantom: RTTI vtable 0x00dce334 -> COL -> TD .?AVbhkSimpleShapePhantom@@; deleting wrapper 0x004e6560 frees 0x18 bytes. The body resets [this] = 0x00dce334, calls the shared Havok member teardown FUN_008f7ef0 (the old trace's "Shutdown()"), plain-decrements the bhkSimpleShapePhantom instance counter DAT_010f32a0 (the old trace's "ms_uiInstances" names no binary global), and calls the bhkShapePhantom base dtor FUN_0090da10. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision phantom is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-05. G051:116 — bhkSphereShape (VA 0x0090e9b0)
Current: f2 `??1FUN_00ca0660@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00ca0660::~FUN_00ca0660() [virtual destructor, 98-byte deleting-dtor shell] ; CALL this->unk08() ; ASN DAT_01268280-- ; implicit base-class destructor chain on exit`
Binary check: reset 0xdce474 → TD `.?AVbhkSphereShape@@` ✓; call
0x8f7ef0; `sub [0x10f32ac],1`; base call 0x90c430 (bhkConvexShape, R4-03).
Wrapper 0x4e95f0, free size **0x14**.
Proposed:
- f2: `??1bhkSphereShape@@UAE@XZ`
- f3: `src/bshavok/bhksphereshape_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_0090e9b0::~FUN_0090e9b0() ; ASN vtable @+0x00 = 0x00dce474 ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_010f32ac-- [plain decrement, not interlocked] ; CALL FUN_0090c430() [base teardown: bhkConvexShape dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x0090e9b0 is bhkSphereShape::~bhkSphereShape: RTTI vtable 0x00dce474 -> COL -> TD .?AVbhkSphereShape@@; deleting wrapper 0x004e95f0 frees 0x14 bytes. The body resets [this] = 0x00dce474, calls the shared Havok member teardown FUN_008f7ef0, plain-decrements the bhkSphereShape instance counter DAT_010f32ac, and calls the bhkConvexShape base dtor FUN_0090c430. The old trace's "CALL this->unk08()" and DAT_01268280 do not match the binary. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision shape is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-06. G051:120 — bhkBvTreeShape (VA 0x00910d50)
Current: f2 `??1FUN_00ca4da0@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00ca4da0::~FUN_00ca4da0() [virtual destructor, 98-byte deleting-dtor shell] ; CALL FUN_00c876a0() ; ASN --DAT_012682cc ; implicit base-class destructor chain on exit`
Binary check: reset 0xde6ebc → TD `.?AVbhkBvTreeShape@@` ✓; call
0x8f7ef0; `sub [0x10f32c0],1`; base call 0x8f73e0 (bhkShape, R4-01).
Wrapper 0x5692c0, free size **0x14**. BASE-HOOK FACT: this VA is the
second base hook named by the §E bhk pair designs.
Proposed:
- f2: `??1bhkBvTreeShape@@UAE@XZ`
- f3: `src/bshavok/bhkbvtreeshape_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_00910d50::~FUN_00910d50() ; ASN vtable @+0x00 = 0x00de6ebc ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_010f32c0-- [plain decrement, not interlocked] ; CALL FUN_008f73e0() [base teardown: bhkShape dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x00910d50 is bhkBvTreeShape::~bhkBvTreeShape: RTTI vtable 0x00de6ebc -> COL -> TD .?AVbhkBvTreeShape@@; deleting wrapper 0x005692c0 frees 0x14 bytes. The body resets [this] = 0x00de6ebc, calls the shared Havok member teardown FUN_008f7ef0, plain-decrements the bhkBvTreeShape instance counter DAT_010f32c0, and calls the bhkShape base dtor FUN_008f73e0. The old attribution (TESObjectREFR file, FUN_00ca4da0, FUN_00c876a0, DAT_012682cc) is decomp-mapped. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision shape is in scope (coordinator ruling, repair round 4, 2026-12-06). This VA already serves as the base-destructor hook 0x910d50 for the in-scope §E bhk pair (G349:318 / G027:189).]`

## R4-07. G051:126 — bhkLimitedHingeConstraint (VA 0x0091c110)
Current: f2 `??1FUN_00caacf0@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00caacf0::~FUN_00caacf0() [virtual destructor, 98-byte deleting-dtor shell] ; CALL Shutdown() ; ASN --ms_uiInstances ; implicit base-class destructor chain on exit`
Binary check: reset 0xe3443c → TD `.?AVbhkLimitedHingeConstraint@@` ✓;
call 0x8f7ef0; `sub [0x10f3340],1`; base call 0x8fbad0 (bhkConstraint).
Wrapper 0x8fa320, free size **0x10**.
Proposed:
- f2: `??1bhkLimitedHingeConstraint@@UAE@XZ`
- f3: `src/bshavok/bhklimitedhingeconstraint_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_0091c110::~FUN_0091c110() ; ASN vtable @+0x00 = 0x00e3443c ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_010f3340-- [plain decrement, not interlocked] ; CALL FUN_008fbad0() [base teardown: bhkConstraint dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x0091c110 is bhkLimitedHingeConstraint::~bhkLimitedHingeConstraint: RTTI vtable 0x00e3443c -> COL -> TD .?AVbhkLimitedHingeConstraint@@; deleting wrapper 0x008fa320 frees 0x10 bytes. The body resets [this] = 0x00e3443c, calls the shared Havok member teardown FUN_008f7ef0 (the old trace's "Shutdown()"), plain-decrements the bhkLimitedHingeConstraint instance counter DAT_010f3340, and calls the bhkConstraint base dtor FUN_008fbad0. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision constraint is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-08. G051:132 — bhkCachingShapePhantom (VA 0x00945800)
Current: f2 `??1FUN_00cc2350@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00cc2350::~FUN_00cc2350() [virtual destructor, 98-byte deleting-dtor shell] ; CALL Release() ; ASN --g_iCC2350Count ; implicit base-class destructor chain on exit`
Binary check: reset 0xe3314c → TD `.?AVbhkCachingShapePhantom@@` ✓; call
0x8f7ef0; `sub [0x1169150],1`; base call 0x90da10 (bhkShapePhantom).
Wrapper 0x8e8b10, free size **0x18**.
Proposed:
- f2: `??1bhkCachingShapePhantom@@UAE@XZ`
- f3: `src/bshavok/bhkcachingshapephantom_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_00945800::~FUN_00945800() ; ASN vtable @+0x00 = 0x00e3314c ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_01169150-- [plain decrement, not interlocked] ; CALL FUN_0090da10() [base teardown: bhkShapePhantom dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x00945800 is bhkCachingShapePhantom::~bhkCachingShapePhantom: RTTI vtable 0x00e3314c -> COL -> TD .?AVbhkCachingShapePhantom@@; deleting wrapper 0x008e8b10 frees 0x18 bytes. The body resets [this] = 0x00e3314c, calls the shared Havok member teardown FUN_008f7ef0 (the old trace's "Release()"), plain-decrements the bhkCachingShapePhantom instance counter DAT_01169150, and calls the bhkShapePhantom base dtor FUN_0090da10. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision phantom is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-09. G051:134 — bhkCylinderShape (VA 0x00950100)
Current: f2 `??1FUN_00ccdbc0@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00ccdbc0::~FUN_00ccdbc0() [virtual destructor, 98-byte deleting-dtor shell] ; CALL FUN_00c876a0() ; ASN --DAT_0126869c ; implicit base-class destructor chain on exit`
Binary check: reset 0xe7b6ec → TD `.?AVbhkCylinderShape@@` ✓; call
0x8f7ef0; `sub [0x116923c],1`; base call 0x90c430 (bhkConvexShape, R4-03).
Wrapper 0x9501d0 (immediately after the body), free size **0x14**.
Proposed:
- f2: `??1bhkCylinderShape@@UAE@XZ`
- f3: `src/bshavok/bhkcylindershape_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_00950100::~FUN_00950100() ; ASN vtable @+0x00 = 0x00e7b6ec ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_0116923c-- [plain decrement, not interlocked] ; CALL FUN_0090c430() [base teardown: bhkConvexShape dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x00950100 is bhkCylinderShape::~bhkCylinderShape: RTTI vtable 0x00e7b6ec -> COL -> TD .?AVbhkCylinderShape@@; deleting wrapper 0x009501d0 frees 0x14 bytes. The body resets [this] = 0x00e7b6ec, calls the shared Havok member teardown FUN_008f7ef0, plain-decrements the bhkCylinderShape instance counter DAT_0116923c, and calls the bhkConvexShape base dtor FUN_0090c430. The old attribution (TESObjectREFR file, FUN_00ccdbc0, FUN_00c876a0, DAT_0126869c) is decomp-mapped. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision shape is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-10. G051:135 — bhkConvexVerticesShape (VA 0x00950910)
Current: f2 `??1FUN_00cce900@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00cce900::~FUN_00cce900() [virtual destructor, 98-byte deleting-dtor shell] ; CALL Release() ; ASN --g_iCCE900Count ; implicit base-class destructor chain on exit`
Binary check: reset 0xe7b7d4 → TD `.?AVbhkConvexVerticesShape@@` ✓; call
0x8f7ef0; `sub [0x1169248],1`; base call 0x90c430 (bhkConvexShape).
Wrapper 0x970d20, free size **0x14**.
Proposed:
- f2: `??1bhkConvexVerticesShape@@UAE@XZ`
- f3: `src/bshavok/bhkconvexverticesshape_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_00950910::~FUN_00950910() ; ASN vtable @+0x00 = 0x00e7b7d4 ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_01169248-- [plain decrement, not interlocked] ; CALL FUN_0090c430() [base teardown: bhkConvexShape dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x00950910 is bhkConvexVerticesShape::~bhkConvexVerticesShape: RTTI vtable 0x00e7b7d4 -> COL -> TD .?AVbhkConvexVerticesShape@@; deleting wrapper 0x00970d20 frees 0x14 bytes. The body resets [this] = 0x00e7b7d4, calls the shared Havok member teardown FUN_008f7ef0 (the old trace's "Release()"), plain-decrements the bhkConvexVerticesShape instance counter DAT_01169248, and calls the bhkConvexShape base dtor FUN_0090c430. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision shape is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-11. G051:136 — bhkConvexTransformShape (VA 0x00951610)
Current: f2 `??1FUN_00ccf740_cls@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00ccf740_cls::~FUN_00ccf740_cls() [virtual destructor, 98-byte deleting-dtor shell] ; CALL FUN_00c876a0() ; ASN --DAT_012686c0 ; implicit base-class destructor chain on exit`
Binary check: reset 0xe7b8b4 → TD `.?AVbhkConvexTransformShape@@` ✓;
call 0x8f7ef0; `sub [0x1169254],1`; base call 0x90c430 (bhkConvexShape).
Wrapper 0x9516e0, free size **0x14**.
Proposed:
- f2: `??1bhkConvexTransformShape@@UAE@XZ`
- f3: `src/bshavok/bhkconvextransformshape_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_00951610::~FUN_00951610() ; ASN vtable @+0x00 = 0x00e7b8b4 ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_01169254-- [plain decrement, not interlocked] ; CALL FUN_0090c430() [base teardown: bhkConvexShape dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x00951610 is bhkConvexTransformShape::~bhkConvexTransformShape: RTTI vtable 0x00e7b8b4 -> COL -> TD .?AVbhkConvexTransformShape@@; deleting wrapper 0x009516e0 frees 0x14 bytes. The body resets [this] = 0x00e7b8b4, calls the shared Havok member teardown FUN_008f7ef0, plain-decrements the bhkConvexTransformShape instance counter DAT_01169254, and calls the bhkConvexShape base dtor FUN_0090c430. The old attribution (TESObjectREFR file, FUN_00ccf740_cls, FUN_00c876a0, DAT_012686c0) is decomp-mapped. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision shape is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-12. G051:137 — bhkShapeCollection (VA 0x0096ab10)
Current: f2 `??1FUN_00cd2de0@@UAE@XZ` ; f3/f4/f5/f8 as R4-01 ; f6
`SIG FUN_00cd2de0::~FUN_00cd2de0() [virtual destructor, 98-byte deleting-dtor shell] ; CALL FUN_00c876a0() ; ASN --DAT_012686d0 ; implicit base-class destructor chain on exit`
Binary check: reset 0xe3348c → TD `.?AVbhkShapeCollection@@` ✓; call
0x8f7ef0; `sub [0x11692b0],1`; base call 0x8f73e0 (bhkShape, R4-01).
Wrapper 0x8e9000, free size **0x14**.
Proposed:
- f2: `??1bhkShapeCollection@@UAE@XZ`
- f3: `src/bshavok/bhkshapecollection_o2_variant.cpp`
- f4: `-` ; f5: `関数がない未実装`
- f6: `SIG FUN_0096ab10::~FUN_0096ab10() ; ASN vtable @+0x00 = 0x00e3348c ; CALL FUN_008f7ef0() [shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_011692b0-- [plain decrement, not interlocked] ; CALL FUN_008f73e0() [base teardown: bhkShape dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x0096ab10 is bhkShapeCollection::~bhkShapeCollection: RTTI vtable 0x00e3348c -> COL -> TD .?AVbhkShapeCollection@@; deleting wrapper 0x008e9000 frees 0x14 bytes. The body resets [this] = 0x00e3348c, calls the shared Havok member teardown FUN_008f7ef0, plain-decrements the bhkShapeCollection instance counter DAT_011692b0, and calls the bhkShape base dtor FUN_008f73e0. The old attribution (TESObjectREFR file, FUN_00cd2de0, FUN_00c876a0, DAT_012686d0) is decomp-mapped. The 現代化層 rationale above is SUPERSEDED: object-ownership teardown of a collision shape collection is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

## R4-13. G058:15 — bhkRigidBodyT (VA 0x009255d0)
Current (verbatim): f2 `??1FUN_00cb78b0@@UAE@XZ` ; f3
`src/fallout_shared/speedtree/bstreenode_o2_variant.cpp` ; f4 `-` ; f5
`現代化層` ; f6
`SIG FUN_00cb78b0::~FUN_00cb78b0() ; CALL FUN_00c876a0() ; ASN --ms_count` ;
f8 `現代化層: CRT/compiler-generated init & destructor code — default-free lifecycle shell (member teardown call FUN_00c876a0 plus ASN --ms_count on a static live-instance counter; installs no game-visible values), per coordinator ruling (b); Rust Drop replaces the layer`
Binary check: reset 0xe36b44 → TD `.?AVbhkRigidBodyT@@` ✓; teardown
call 0x8ff270 (NOT 0x8f7ef0 directly: 0x8ff270 calls FUN_005e3010 on the
member @+0x14, then tail-jmps 0x8f7ef0); `sub [0x10f33b0],1`; base call
0x900710 (bhkRigidBody). Wrapper 0x925660: **variable-size** free
(flag&1 and this != 0: size byte at [this−1], free (this − size) via
FUN_0086ba60, manager DAT_01090a78) — no fixed extent.
Proposed:
- f2: `??1bhkRigidBodyT@@UAE@XZ`
- f3: `src/bshavok/bhkrigidbodyt_o2_variant.cpp`
- f4: `-` — UNCHANGED ; f5: `関数がない未実装`
- f6: `SIG FUN_009255d0::~FUN_009255d0() ; ASN vtable @+0x00 = 0x00e36b44 ; CALL FUN_008ff270() [rigid-body member teardown: CALL FUN_005e3010(member @+0x14) ; tail-jmp FUN_008f7ef0 shared Havok member teardown: IF(ptr @+0x08 != 0) CALL this->vtable[+0x8c](0) ; CALL this->vtable[+0xa4](1) unconditional] ; ASN DAT_010f33b0-- [plain decrement, not interlocked] ; CALL FUN_00900710() [base teardown: bhkRigidBody dtor]`
- f8 APPEND: ` [REPAIR ROUND-4: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x009255d0 is bhkRigidBodyT::~bhkRigidBodyT: RTTI vtable 0x00e36b44 -> COL -> TD .?AVbhkRigidBodyT@@; deleting wrapper 0x00925660 is variable-size (allocation-size byte at [this-0x01], free via FUN_0086ba60 with manager DAT_01090a78, flag&1-gated). The body resets [this] = 0x00e36b44, calls the rigid-body member teardown FUN_008ff270 (FUN_005e3010 on the +0x14 member, then the shared FUN_008f7ef0 teardown), plain-decrements the bhkRigidBodyT instance counter DAT_010f33b0, and calls the bhkRigidBody base dtor FUN_00900710. NOT a SpeedTree/BSTreeNode body in any respect; the old trace's FUN_00c876a0 and "ms_count" match nothing in the binary. The 現代化層 rationale above (incl. coordinator ruling (b) and "Rust Drop") is SUPERSEDED by the repair-round-4 ruling: object-ownership teardown of a rigid body is in scope (coordinator ruling, repair round 4, 2026-12-06).]`

---

# NO-ACTION SECTION
**Empty.** All 13 rows re-verified first-hand (body disassembly + RTTI
COL→TD chain per row, above); every identity the round-3 prep claimed is
confirmed. No row is doubtful; none is carried on second-hand evidence.

# IMPLEMENTATION SLICE GROUPING (for dispatch immediately after the apply)
Placement (MODEL-PREP §E precedent, the §E bhk pair's design): one shared
runtime-state shape for all 13 — a vtable word only, since no body in
this set touches a member field directly (everything member-side is
inside the 0x8f7ef0 / 0x8ff270 hooks) — as NEW runtime structs beside the
NIF parse structs in **fo3_nif `blocks/bhk.rs`** (parse structs
unchanged), with ONE destroy fn parameterised by {own_vtable, counter
hook, base hook} plus the shared member-teardown hook 0x8f7ef0. NOT
fo3_physics: that crate is the rapier simulation layer (the
modernisation layer proper); the teardown bookkeeping follows the §E
runtime-struct precedent, exactly as the §E pair (bhkConvexListShape /
bhkMoppBvTreeShape, base hooks 0x90c430 / 0x910d50 = R4-03 / R4-06) was
designed. Per-class extent = the deleting wrapper's free size (the
runtime struct's canon size); flag&1 scalar-free semantics ride on the
wrapper, as in the §E design.
- **Slice R4-A — base-hook providers (land FIRST; R4-B depends on them):**
  R4-01 bhkShape (0x14; base bhkSerializable hook 0x8f7ff0,
  outside the set), R4-03 bhkConvexShape (0x14; base bhkSphereRepShape
  hook 0x90c370, outside the set), R4-06 bhkBvTreeShape (0x14; base =
  R4-01). Delivers the two base hooks the §E pair and R4-B name.
- **Slice R4-B — derived shapes (base = R4-01 or R4-03):** R4-02
  bhkTransformShape (0x14, base R4-01), R4-05 bhkSphereShape (0x14, base
  R4-03), R4-09 bhkCylinderShape (0x14, base R4-03), R4-10
  bhkConvexVerticesShape (0x14, base R4-03), R4-11
  bhkConvexTransformShape (0x14, base R4-03), R4-12 bhkShapeCollection
  (0x14, base R4-01).
- **Slice R4-C — phantoms (shared base hook 0x90da10 bhkShapePhantom,
  outside the set):** R4-04 bhkSimpleShapePhantom (0x18), R4-08
  bhkCachingShapePhantom (0x18).
- **Slice R4-D — constraint + rigid body (the two shape outliers):**
  R4-07 bhkLimitedHingeConstraint (0x10; base bhkConstraint hook
  0x8fbad0, outside the set), R4-13 bhkRigidBodyT (variable extent —
  allocation-header free, no fixed size; teardown via the 0x8ff270
  variant hook instead of a direct 0x8f7ef0 call).
Test shape per slice (following the §E/M5 pattern): full-order event-log
tests per destroy (reset → gated slot-+0x8c release → slot-+0xa4 release
→ counter decrement → base hook), the [+0x08]==0 gate variant, and the
flag&1 scalar-free size assertion per wrapper (R4-D's rigid body: the
variable-size header-byte variant instead).

# APPLY CHECKLIST (round-1 style, for the round-4 apply lane)
1. **Backup set**: copy ALL ledger TSVs under audit/chunks/ (937 entries
   at this lane's count, incl. subdirectories — recount at apply time)
   to step2-scratch-repair-round4-apply/backup/ BEFORE any edit; write
   backup-sha256.txt (one SHA-256 per file) and verify the count matches
   the live tree count. No slice-table edit is part of round 4.
2. **Edit execution**: scripted, per-edit, keyed by (file, FNR, f1 VA)
   triple — assert all three match this prep before touching a row
   (G051 FNR 81/98/104/113/116/120/126/132/134/135/136/137 with f1
   008f73e0/008fd900/0090c430/0090e490/0090e9b0/00910d50/0091c110/
   00945800/00950100/00950910/00951610/0096ab10; G058 FNR 15 / f1
   009255d0). For every row, assert the current f6 equals the verbatim
   current text in its R4 table entry before the whole-f6 replacement,
   and assert f5 == `現代化層` before the move. f8 edits are APPEND-only
   (assert the current f8 equals the verbatim text quoted before
   appending). f7 is asserted byte-identical before and after (unchanged
   by design on all 13).
3. **Diff audit**: diff every touched file against its backup; every
   changed line must be an item line from this prep (expected touched
   files: ledger-G051.tsv (12 rows), ledger-G058.tsv (1 row)). No row
   outside the table may change in any field; line counts of both
   ledgers unchanged; every changed row keeps exactly 8 fields.
4. **Census proof**: recount the census from raw records (FNR>1,
   field 5) over all ledgers before and after, per the
   ledger_count_integrity method (recount from per-item records, not
   from any sync/aggregation tool). Expected delta = EXACTLY:
   現代化層 −13, 関数がない未実装 +13, 合格 0, all other classes 0,
   TOTAL rows unchanged (this lane's before-census: 現代化層 51,121 /
   関数がない未実装 23,073 / 合格 5,795 / TOTAL 81,427 — the apply lane
   uses its own before-census and the same deltas). Any other delta =
   abort and restore from backup.
5. **Post-edit spot verification**: re-read all 13 edited rows from disk
   and confirm the proposed texts are present character-for-character;
   confirm the 13 f2 values are exactly `??1<Class>@@UAE@XZ` for the
   classes named in the table; confirm G058:15 f4 is byte-identical to
   its backup (unchanged by design) and each G051 row's f4 == `-`.
6. **Record**: apply lane writes its own S2-REPAIR-ROUND4-APPLY-STATUS.md
   with the before/after census table, the diff-audit counts per file,
   and any skipped item with reason (round-1/2/3 format).

## Method / limits
- First-hand by this lane: disassembly of all 13 bodies and both shared
  helpers (0x8f7ef0, 0x8ff270); RTTI TD resolution for all 13 reset
  vtables and all 5 out-of-set base vtables; deleting-wrapper location
  and free-size extraction for all 13 (wrapper call-site scan +
  flag-test/push-size pattern; bhkRigidBodyT's read in full); full-row
  extraction of all 13 rows from the live ledgers; census recount from
  raw records.
- The f3 per-class filenames are a stated judgment call (see the f3
  convention section): the directory and suffix follow the canon tree's
  own BSHavok pattern, but the 13 files do not yet exist in the tree.
- Read-only lane: no ledger, code, slice-table, or PC-tree edits were
  made. Files written: this status file +
  step2-scratch-repair-round4-prep/ (disasm/, rtti_wrap.py, wrap_size.py).
