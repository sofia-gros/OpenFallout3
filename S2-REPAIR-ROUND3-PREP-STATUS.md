# S2-REPAIR-ROUND3-PREP — STATUS: COMPLETE (VM, READ-ONLY — nothing applied)

Lane: S2-REPAIR-ROUND3-PREP. Deliverable: the exact, apply-ready edit table for
ledger repair round 3 (Part 1), the slice-table correction (Part 2), and an
evidence-only review of the remaining 15 `??1` 現代化層 rows (Part 3), plus the
round-1-style apply checklist. This lane PREPARED only; the coordinator approves
before any apply lane runs.
Date: 2026-12-06. Exe: p12-3-scratch/Fallout3.exe, MD5
cca1519163124089e768cfe336c416a5 (re-verified this lane).
Ledger field key: 1=va 2=canon_symbol 3=canon_file 4=port_location 5=verdict
6=canon_trace 7=port_trace 8=difference/annotation. Line numbers are file line
numbers (FNR, header = line 1), as in rounds 1–2.
Coordinator ruling (given to this lane): repair round 3 reclassifies G353:28
and G069:217 from 現代化層 to 関数がない未実装 with corrected attribution.
Identity proof: S2-F4-M5-IDENT-STATUS.md Q1/Q2/Q3. Designs:
S2-F4-M5-PREP-STATUS.md D1 (§2) / D5 (§6). This lane re-disassembled both
bodies itself (objdump, intel syntax): step2-scratch-repair-round3-prep/disasm/
(d1_82e4f0.txt, d1_wrap_82eae0.txt, d5_840610.txt, d5_wrap_840770.txt,
d5_holder_830d00.txt) and spot-disassembled 0xa5e930 and 0xa669c0.

---

# PART 1 — Round-3 edit table (G353:28 and G069:217)

## 1A. G353:28 — NiNode destructor (VA 0x0082e4f0)

### Current row (verbatim, all 8 fields, audit/chunks/ledger-G353.tsv FNR 28)
- f1: `0082e4f0`
- f2: `??1FUN_00a5e930@@UAE@XZ`
- f3: `src/unmapped/nitpointerlistbase_o2_variant.cpp`
- f4: `-`
- f5: `現代化層`
- f6: `SIG FUN_00a5e930::~FUN_00a5e930() ; FOR(unsigned int i = 0;i < m_usChildCount;i++) ; VAR pkChild = 0 ; CALL static_cast<A5E930Base*>(this)->GetChildAt(i, pkChild) ; IF(pkChild) ; CALL pkChild->DecRefCount() ; ENDIF ; ENDLOOP`
- f7: `port scene graph uses Rust ownership (fo3_render scene, fo3_nif NiNode tree) ; no Interlocked refcount child-release destructor exists`
- f8: `現代化層: compiler-generated destructor code / refcount substrate inside middleware (NiNode-family destructor releasing child references)`

### Trace check vs M5-PREP D1, element by element (this lane's own disassembly of 0x82e4f0)
| Trace element | Binary (0x82e4f0) | Verdict |
|---|---|---|
| `SIG FUN_00a5e930::~FUN_00a5e930()` | Body is 0x82e4f0; 0xa5e930 disassembles mid-instruction (`and al,0xbc` at the exact byte — this lane's spot dump), not a function start | NAME WRONG (address only; the elements below are the 0x82e4f0 body) |
| `FOR(unsigned int i = 0;i < m_usChildCount;i++)` | u16 size @+0xa6; loop counter edi from 0; bound RE-READ from memory every iteration (`movzx eax, word [esi+0xa6]` at 0x82e547) | CORRECT |
| `VAR pkChild = 0 ; CALL …->GetChildAt(i, pkChild)` | Out param zero-stored at [esp+0x18] before the call; call through the object's OWN CURRENT table slot +0xec (`mov edx,[eax+0xec]`, 0x82e512), callee body 0x82e590 | CORRECT (the `static_cast<A5E930Base*>` token is residual decomp naming for "own table"; the callee is slot +0xec) |
| `IF(pkChild) ; CALL pkChild->DecRefCount() ; ENDIF` | `test eax,eax / je`; InterlockedDecrement via [0xd9b064] on child+0x04; on zero, call child->vtable[+0x04]; NO zero store | CORRECT (DecRefCount() is the ledger-dialect name for this pattern) |
| `ENDLOOP` | Loop tail `cmp edi,eax / jb 0x82e510` | CORRECT |
| — (absent) | Vtable reset `[this] = 0xe213cc` at 0x82e4fe, BEFORE the loop (after the initial size cmp) | OMITTED (fam4 general-caveat pattern) |
| — (absent) | After the loop: `[this+0x9c] = 0xdbfcac`, then `call 0x538690` on buffer @+0xa0, UNCONDITIONAL (0x82e557–0x82e568). 0x538690 is the ledger's own G353:32 `DeleteNiNodePointerArray` VA | OMITTED |
| — (absent) | Tail `jmp 0x826b80` (NiAVObject dtor body) at 0x82e577 | OMITTED |

**Conclusion (confirms IDENT): every element the trace STATES is correct for
0x82e4f0; the trace is a lower bound — it omits the vtable reset, the
children-array delete, and the base tail.** Repair = SIG name fix + INSERT +
APPEND (round-2 E1/E13/E14 style), NOT a whole-field replacement.

### Proposed new field values (verbatim)
- f1: `0082e4f0` — UNCHANGED
- f2: `??1NiNode@@UAE@XZ` (the ledger's own ??1 style for a virtual destructor
  with a proven class name, cf. `??1BSAnimNoteReceiver@@UAE@XZ`; this is the
  true MSVC mangling of NiNode::~NiNode)
- f3: `src/gamebryo2.2/corelibs/nimain/ninode.cpp` (all 35 NiNode rows in the
  ledger use this file; the G068 NiNode method rows at VA 0x82d700–0x82e460 —
  the same code block as this body — are all filed under it; RTTI TD
  `.?AVNiNode@@` per IDENT Q1)
- f4: `-` — UNCHANGED
- f5: `関数がない未実装`
- f6: replace the SIG element, INSERT after SIG, APPEND at end. Full proposed f6 verbatim:
  `SIG FUN_0082e4f0::~FUN_0082e4f0() ; ASN vtable @+0x00 = 0x00e213cc ; FOR(unsigned int i = 0;i < m_usChildCount;i++) ; VAR pkChild = 0 ; CALL static_cast<A5E930Base*>(this)->GetChildAt(i, pkChild) ; IF(pkChild) ; CALL pkChild->DecRefCount() ; ENDIF ; ENDLOOP ; ASN vtable @+0x9c = 0x00dbfcac ; CALL FUN_00538690(buffer @+0xa0) [children-array vector-dtor delete[], unconditional] ; CALL FUN_00826b80() [base teardown: NiAVObject dtor, tail jmp]`
- f7: UNCHANGED (it records the port's absence of a counterpart — consistent
  with 未実装； it makes no 現代化層 claim)
- f8: APPEND verbatim:
  ` [REPAIR ROUND-3: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x0082e4f0 is NiNode::~NiNode: RTTI vtable 0x00e213cc -> COL 0x00ed9f8c -> TD .?AVNiNode@@; deleting wrapper 0x0082eae0 frees 0xac bytes. The body resets [this] = 0x00e213cc, releases every child of the embedded NiTArray<NiPointer<NiAVObject>> at +0x9c (buffer @+0xa0, u16 size @+0xa6) via own-table slot +0xec (body 0x0082e590) and the DecRefCount-pattern, deletes the array buffer via FUN_00538690, and tail-jmps to the NiAVObject dtor FUN_00826b80. No NiTPointerListBase exists in this binary (zero TD/string occurrences; the +0x9c container's TD is NiTArray<NiPointer<NiAVObject>>); the old symbol's address 0x00a5e930 is mid-function bytes, not a function start. The 現代化層 rationale above is SUPERSEDED: this body performs game-visible teardown computation (it decides the lifetime of scene-graph child objects via refcount-to-zero deleting calls), the same kind as the in-scope family-#4 destructors (S2-F4-M5-IDENT Q1/Q3; coordinator ruling, repair round 3, 2026-12-06). Port design: S2-F4-M5-PREP-STATUS.md D1.]`

## 1B. G069:217 — NiTriStripsData destructor (VA 0x00840610)

### Current row (verbatim, all 8 fields, audit/chunks/ledger-G069.tsv FNR 217)
- f1: `00840610`
- f2: `??1FUN_00a76040@NiTriStripsDataImpl@@UAE@XZ`
- f3: `src/gamebryo2.2/corelibs/nimain/nitristripsdata_o2_variant.cpp`
- f4: `-`
- f5: `現代化層`
- f6: `SIG FUN_00a76040::~FUN_00a76040() ; IF(FUN_00a669c0()) ; CALL ReleaseShared(FUN_00a669c0()) ; CALL ReleaseShared(FUN_00a669c0()) ; ELSE ; CALL _NiFreeAlias(m_pusStripLengths) ; CALL _NiFreeAlias(m_pusStripLists) ; ENDIF`
- f7: `SEARCHED all 14 crates (fo3_bsa fo3_combat fo3_esm fo3_gamebryo_core fo3_navigation fo3_nif fo3_physics fo3_render fo3_save fo3_script fo3_testbed fo3_ui fo3_vfs fo3_viewer) in port-main for NiTriStripsData: name hits only in fo3_nif,fo3_render,fo3_viewer`
- f8: `現代化層: destructor lifecycle shell — body is only member/base cleanup and refcount release; no game-visible computation; port has no counterpart by design (Rust Drop)`

### Trace check vs M5-PREP D5, element by element (this lane's own disassembly of 0x840610)
| Trace element | Binary (0x840610) | Verdict |
|---|---|---|
| `SIG FUN_00a76040::~FUN_00a76040()` | Body is 0x840610; 0xa76040 is mid-function FP math (IDENT Q2; not re-dumped by this lane) | WRONG function |
| `IF(FUN_00a669c0())` | The holder getter called is **0x830d00** (`mov eax, ds:0x108f280; ret` — this lane's dump d5_holder_830d00.txt). 0xa669c0 disassembles as mid-function FP math (`fstp [esp+0x74]; fld; fmul` — this lane's spot dump), not a getter | WRONG ADDRESS |
| `CALL ReleaseShared(FUN_00a669c0())` ×2 | SHAPE correct (two passes, each re-fetches via 0x830d00), DETAIL abstracted away: each pass is a PLAIN (non-interlocked) `add [holder+0x0c], -1`; on zero: `call 0x854ea0` (= NiFree([holder+0x04])) then `call 0x89ec10(holder, 0x10)`. The SECOND pass performs NO null test on the re-fetched holder (0x84064b–0x84064d dereferences it unconditionally) | PARTIALLY CORRECT — abstraction hides the plain decrement, the conditional release internals, and the missing null test |
| `ELSE ; CALL _NiFreeAlias(m_pusStripLengths) ; CALL _NiFreeAlias(m_pusStripLists)` | No-holder path: `call 0x89e890` (NiFree) on [+0x48] then [+0x4c], BOTH unconditional, in that order (0x84066e–0x840680) | CORRECT (member names match D5's +0x48/+0x4c strip-lengths/strip-points) |
| — (absent) | Vtable reset `[this] = 0xe231b4` is the body's first store (0x840614) | OMITTED |
| — (absent) | Base tail `jmp 0x8557c0` (NiTriBasedGeomData dtor) on BOTH paths (0x840669, 0x840687) | OMITTED |

**Conclusion: the G069:217 trace DIVERGES from the binary** (two wrong
addresses, one over-abstracted element, two omissions) — unlike G353:28 it is
not merely a lower bound in the fam4 sense, because its stated addresses are
false. Repair = WHOLE-f6 replacement (round-2 E9/E11/E12 precedent).

### Proposed new field values (verbatim)
- f1: `00840610` — UNCHANGED
- f2: `??1NiTriStripsData@@UAE@XZ` (true MSVC mangling; "NiTriStripsDataImpl"
  occurs nowhere in the exe — IDENT Q2)
- f3: `src/gamebryo2.2/corelibs/nimain/nitristripsdata_o2_variant.cpp` —
  **UNCHANGED.** The file attribution was already correct: the class's sibling
  rows in G069 (FNR 215, 218, same code block) use exactly this file, and no
  plain `nitristripsdata.cpp` exists anywhere in the ledger's canon tree.
  Only the f2 class attribution ("Impl") was wrong.
- f4: `-` — UNCHANGED
- f5: `関数がない未実装`
- f6: replace WHOLE field with verbatim:
  `SIG FUN_00840610::~FUN_00840610() ; ASN vtable @+0x00 = 0x00e231b4 ; VAR holder ; ASN holder = FUN_00830d00() [shared holder = global DAT_0108f280] ; IF(holder) ; CALL ReleaseShared(FUN_00830d00()) [re-fetch holder; plain decrement of refcount @+0x0c (NOT interlocked); IF(== 0) CALL FUN_00854ea0(holder) [NiFree of holder array @+0x04] ; CALL FUN_0089ec10(holder, 0x10)] ; CALL ReleaseShared(FUN_00830d00()) [second pass, same shape; NO null test on the re-fetched holder] ; ELSE ; CALL NiFree(m_pusStripLengths) [FUN_0089e890, ptr @+0x48, unconditional] ; CALL NiFree(m_pusStripLists) [FUN_0089e890, ptr @+0x4c, unconditional] ; ENDIF ; CALL FUN_008557c0() [base teardown: NiTriBasedGeomData dtor, tail jmp]`
- f7: UNCHANGED (port-absence record; consistent with 未実装）
- f8: APPEND verbatim:
  ` [REPAIR ROUND-3: RECLASSIFIED 現代化層 -> 関数がない未実装 and RE-ATTRIBUTED. The row-VA body 0x00840610 is NiTriStripsData::~NiTriStripsData: RTTI vtable 0x00e231b4 -> COL 0x00eda9e8 -> TD .?AVNiTriStripsData@@; deleting wrapper 0x00840770 frees 0x50 bytes. "NiTriStripsDataImpl" occurs nowhere in the exe (no TD, no RTTI name, no string); the old symbol's address 0x00a76040 is mid-function FP math. The previous trace also named the wrong holder getter (FUN_00a669c0, mid-function FP math): the body calls FUN_00830d00 (returns global DAT_0108f280) three times — test, then two plain-decrement release passes — else NiFrees the strip-lengths @+0x48 and strip-points @+0x4c arrays, and tail-jmps to the NiTriBasedGeomData dtor FUN_008557c0 on both paths. The 現代化層 rationale above (incl. "Rust Drop") is SUPERSEDED: which arrays are released, in what order, and under which holder condition is data-ownership computation over game geometry data, the same kind as the in-scope NiTriShapeData dtor (S2-F4-M5-IDENT Q2/Q3; coordinator ruling, repair round 3, 2026-12-06). Port design: S2-F4-M5-PREP-STATUS.md D5.]`

## 1C. Census consequence (exact)
Baseline census (this lane, recounted from raw per-item records over all
audit/chunks/ledger-*.tsv, FNR>1, field 5 — matches round-2 apply's after-census):
合格 5,793 / 関数がない未実装 23,073 / 現代化層 51,123 / 関数あるが中身が違う 654 /
データ差異 286 / 移植側にのみ存在 238 / SPLIT-FOLDED 226 / PASS 19 /
NOT-YET-READ 4 / (no field 5) 11 / TOTAL 81,427 lines-of-record (81,416 with f5).
After round 3, the ONLY permitted deltas are:
- 現代化層： 51,123 → **51,121 (−2)**
- 関数がない未実装： 23,073 → **23,075 (+2)**
- 合格： 5,793 → 5,793 (**unchanged**); every other class unchanged; TOTAL unchanged.
The apply lane's proof obligation: the before/after census differs by EXACTLY
these two rows' field-5 moves, plus the text edits above (f2/f3/f6/f8 on
G353:28; f2/f6/f8 on G069:217 — G069 f3 is unchanged). Any other delta = abort
and restore from backup.

---

# PART 2 — Slice-table correction (step2-scratch-f4-model-prep/slice_table.tsv)

## Current state (verbatim)
Line 8 of slice_table.tsv is the MODEL-PREP §E row, currently labelled `M5`
(full line verbatim in the file; key fields: slice=`M5`, rows=`5`,
ledger:line=`G072:222 (00ac54f0); G345:160 (00837e80); G059:2 (0084c290);
G349:318 (00952240); G027:189 (0094d410)`). Existing slice labels in the
table: M1, M2, M3, M4a, M4b, M4c, **M5 (§E — the collision)**, M6a, M6b, M6c.
No M7 exists. **Next free label in the table's scheme = `M7`.**

## Edit 2a — renumber the §E slice (exact)
In slice_table.tsv line 8, field 1 (slice): `M5` → `M7`. No other field of
that line changes. (All other rows keep their labels; M6a–M6c are unaffected.)

## Edit 2b — append the true M5 row (exact new TSV line, appended after the
last table row, i.e. after the M6c line)
`M5	4	G353:28 (0082e4f0); G022:370 (008553d0); G022:358 (00846060); G069:217 (00840610)	NEW module ni_runtime_dtors.rs (fo3_gamebryo_core), registered in lib.rs; fo3_nif parse structs unchanged	NiNode runtime (size 0xac): vtable word + children NiTArray header @+0x9c (buffer @+0xa0, u16 size @+0xa6); destroy = reset + child-release loop (own-table slot +0xec accessor, DecRefCount-pattern) + array-buffer delete entry 0x538690 + base hook 0x826b80. NiTriShape + NiTriStrips runtime (size 0xc4, ONE shared body 0x8553d0 / wrapper 0x83f5a0, ICF): reset to NiTriBasedGeom table 0xe24a5c + base hook 0x84b120; per-class own tables 0xe22d8c / 0xe2260c. NiTriShapeData runtime (size 0x58, body IS the deleting dtor 0x846060): reset 0xe233d4; NiFree @+0x48; linked structure @+0x54 (NiFree head data, deleting call 0x845fc0 on @+0x10 sub-object, manager-free head); manager-free @+0x4c unconditional; base hook 0x8557c0; scalar-free (this, 0x58) gated on flag&1. NiTriStripsData runtime (size 0x50): reset 0xe231b4; shared-holder hook 0x830d00 (global 0x108f280) with two plain-decrement release passes, else NiFree @+0x48 then @+0x4c; base hook 0x8557c0	fo3_gamebryo_core +21 tests (est. +18..+24; D1 +5, D2 +3, D3 +3, D4 +5, D5 +5), 471 -> ~492; full-order event-log, null-variant, flag and no-zero-store tests per design	none (D1/D5 reclassified 現代化層 -> 関数がない未実装 by repair round 3, coordinator ruling 2026-12-06)`

## Edit 2c — append IDENT §5's correction block verbatim as trailing note lines
Append at end of file (after the new M5 row), each line prefixed `# ` so the
TSV rows above stay parseable (fallback if the apply lane's tooling rejects
comment lines: place the same block, unprefixed, in
S2-F4-MODEL-PREP-STATUS.md instead and note the substitution in the apply
record). The block, verbatim from S2-F4-M5-IDENT-STATUS.md §5:

> **M5 (Ni-family destructors, per S2-F4-M5-PREP / S2-F4-M5-IDENT):**
> D4 NiTriShapeData = ledger-G022 line 358 (VA 00846060); D2 NiTriShape + D3 NiTriStrips (one shared
> body) = ledger-G022 line 370 (VA 008553d0). Both rows are 関数がない未実装 and are the implemented
> M5 set.
> D1 NiNode = ledger-G353 line 28 (VA 0082e4f0); D5 NiTriStripsData = ledger-G069 line 217
> (VA 00840610). Identities proven NiNode / NiTriStripsData (S2-F4-M5-IDENT); both rows are currently
> classified 現代化層 — **pending coordinator ruling / repair round 3**; they join M5 only if
> reclassified.
> ledger-G022 line 42 (VA 007e3130) and ledger-G022 line 74 (VA 007e8dd0) are **not** M5 rows and
> not destructors (a path-advance Move function and a vector setter); they remain in the general
> 関数がない未実装 queue.
> The slice-table row currently labelled "M5" (G072:222; G345:160; G059:2; G349:318; G027:189 —
> MODEL-PREP §E) is a distinct slice and should be renumbered to remove the M5 collision.

Note for the apply lane: the ruling the block waits for HAS been made
(coordinator ruling given to this lane: reclassify both) — Edits 2a+2b execute
exactly what the block prescribes (renumber §E off "M5"; D1/D5 join M5). The
block's "currently classified / pending" wording is preserved verbatim as the
historical record; do not silently update it.

---

# PART 3 — The remaining 15 `??1` 現代化層 rows (EVIDENCE ONLY — no ledger text proposed)

Method (this lane): every body disassembled from the verified exe (dumps
step2-scratch-repair-round3-prep/disasm/p3_<va>.txt); identity from the body's
own vtable-reset store → vtable−4 COL → TD name (script rtti15.py), the same
chain IDENT used for D1/D5. IDENT's census starting set: G008:115, G008:121,
G051:81/98/104/113/116/120/126/132/134/135/136/137, G058:15 (the 2 D1/D5 rows
and the already-implemented exception G059:2 NiSkinInstance are excluded).
Full current rows extracted to step2-scratch-repair-round3-prep/part3_rows.txt.

## 3A. The twelve G051 rows + G058:15 — all are Havok `bhk*` destructors; the ledger attribution is wrong for every one

Common body shape (all 13, byte-verified): SEH prologue → vtable reset
`[this] = <own class table>` → shared member-teardown call **0x8f7ef0**
(G058:15 uses the sibling helper 0x8ff270 instead — see its row)
(two virtual release calls through the object's own table: slot +0x8c gated
on [+0x08] != 0, then slot +0xa4 — this lane's disassembly of 0x8f7ef0) →
plain decrement of a per-class global instance counter → base-destructor
call. NONE of these bodies is in TESObjectREFR or BSTreeNode code; the ledger
f3 files (`src/fallout_shared/tesobjectrefr_o2_variant.cpp`,
`src/fallout_shared/speedtree/bstreenode_o2_variant.cpp`) and the f2 symbols
(all `??1FUN_00c…@@UAE@XZ` decomp garbage whose embedded addresses do not
match the row VAs) are mis-attributions of exactly the D1/D5 kind.
Additional trace-fidelity flag for whoever rules on these rows: their f6
traces name the shared call `FUN_00c876a0` and counter globals
(`DAT_012680f8`, `DAT_01268250`, …) that do NOT match the binary (shared call
is 0x8f7ef0; e.g. G051:81's counter is [0x10f3174], G051:104's is
[0x10f3264]) — the traces are sibling/decomp-mapped in their names, like
D1/D5's were, though their stated SHAPE (one release call + counter
decrement + implicit base chain) matches the binary.

| Ledger | VA | Current f2 / f3 | REAL class (RTTI TD via body's reset vtable) | Body facts (reset vtable → TD; counter; base call) | Recommendation |
|---|---|---|---|---|---|
| G051:81 | 008f73e0 | `??1FUN_00c84c50@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkShape** (vtable 0xdcdbac → TD `.?AVbhkShape@@`) | counter [0x10f3174]; base call 0x8f7ff0 | RECLASSIFY candidate (see §3C) |
| G051:98 | 008fd900 | `??1FUN_00c8bed0_cls@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkTransformShape** (0xdfcfd4 → `.?AVbhkTransformShape@@`) | counter [0x10f3210]; base call 0x8f73e0 = the G051:81 bhkShape dtor | RECLASSIFY candidate |
| G051:104 | 0090c430 | `??1FUN_00c9fb00@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkConvexShape** (0xdcdfec → `.?AVbhkConvexShape@@`) | counter [0x10f3264]; base call 0x90c370. **BASE-HOOK FACT: this VA already serves as the base-destructor hook (0x90c430) for the implemented §E-slice bhk pair (slice_table M5→M7 row: bhkConvexListShape G349:318 / bhkMoppBvTreeShape G027:189 designs), and is called as base by G051:116/134/135/136 below** | RECLASSIFY candidate — strongest case (in-scope implemented work already depends on it as a hook) |
| G051:113 | 0090e490 | `??1FUN_00ca0540@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkSimpleShapePhantom** (0xdce334 → `.?AVbhkSimpleShapePhantom@@`) | counter [0x10f32a0]; base call 0x90da10 | RECLASSIFY candidate |
| G051:116 | 0090e9b0 | `??1FUN_00ca0660@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkSphereShape** (0xdce474 → `.?AVbhkSphereShape@@`) | counter [0x10f32ac]; base call 0x90c430 (bhkConvexShape) | RECLASSIFY candidate |
| G051:120 | 00910d50 | `??1FUN_00ca4da0@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkBvTreeShape** (0xde6ebc → `.?AVbhkBvTreeShape@@`) | counter [0x10f32c0]; base call 0x8f73e0 (bhkShape). **BASE-HOOK FACT: this VA already serves as the base-destructor hook (0x910d50) for the implemented §E-slice bhk pair (same slice_table row as above)** | RECLASSIFY candidate — strongest case (same as G051:104) |
| G051:126 | 0091c110 | `??1FUN_00caacf0@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkLimitedHingeConstraint** (0xe3443c → `.?AVbhkLimitedHingeConstraint@@`) | counter [0x10f3340]; base call 0x8fbad0, tail jmp 0x8fbff0 | RECLASSIFY candidate |
| G051:132 | 00945800 | `??1FUN_00cc2350@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkCachingShapePhantom** (0xe3314c → `.?AVbhkCachingShapePhantom@@`) | counter [0x1169150]; base call 0x90da10 | RECLASSIFY candidate |
| G051:134 | 00950100 | `??1FUN_00ccdbc0@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkCylinderShape** (0xe7b6ec → `.?AVbhkCylinderShape@@`) | counter [0x116923c]; base call 0x90c430 (bhkConvexShape) | RECLASSIFY candidate |
| G051:135 | 00950910 | `??1FUN_00cce900@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkConvexVerticesShape** (0xe7b7d4 → `.?AVbhkConvexVerticesShape@@`) | counter [0x1169248]; base call 0x90c430 | RECLASSIFY candidate |
| G051:136 | 00951610 | `??1FUN_00ccf740_cls@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkConvexTransformShape** (0xe7b8b4 → `.?AVbhkConvexTransformShape@@`) | counter [0x1169254]; base call 0x90c430 | RECLASSIFY candidate |
| G051:137 | 0096ab10 | `??1FUN_00cd2de0@@UAE@XZ` / tesobjectrefr_o2_variant.cpp | **bhkShapeCollection** (0xe3348c → `.?AVbhkShapeCollection@@`) | counter [0x11692b0]; base call 0x8f73e0 (bhkShape), tail jmp 0x8f75b0 | RECLASSIFY candidate |
| G058:15 | 009255d0 | `??1FUN_00cb78b0@@UAE@XZ` / bstreenode_o2_variant.cpp (speedtree) | **bhkRigidBodyT** (0xe36b44 → `.?AVbhkRigidBodyT@@`) | member-teardown call 0x8ff270 (a sibling helper, not 0x8f7ef0); counter [0x10f33b0]; base call 0x900710. NOT a SpeedTree/BSTreeNode body in any respect | RECLASSIFY candidate |

## 3B. The two G008 rows — identity NOT provable from RTTI; bodies are renderer-internal member teardown only

| Ledger | VA | Current f2 / f3 | Identity check | Body facts | Recommendation |
|---|---|---|---|---|---|
| G008:115 | 00b0d130 | `??1FUN_00ba3030@@QAE@XZ` / src/bsshader/mtrenderingsystem_o2_variant.cpp | **UNPROVEN — no RTTI exists to check**: non-virtual dtor (QAE), no vtable reset store in the body, the VA occurs nowhere as a vtable slot; raw-pointer occurrences are only as an ELEMENT-DTOR argument (see G008:121). f2 names no class at all (pure FUN_ garbage, embedded address 0xba3030 ≠ row VA), so there is no named class to confirm or refute | DecRefCount-pattern (InterlockedDecrement [0xd9b064] + vtable[+0x04] deleting call) on three refcounted members in order +0x14, +0x08, +0x00; nothing else. No D3D call, no game data | KEEP 現代化層 (see §3C) |
| G008:121 | 00b0d730 | `??1FUN_00ba3620@@QAE@XZ` / src/bsshader/mtrenderingsystem_o2_variant.cpp | **UNPROVEN** — same absence of RTTI/vtable evidence; f2 names no class | Two vector-dtor iterator calls (0xc00799): array @+0x3c, 0x18 elements × 0x20, element dtor **0xb0d130 (the G008:115 body)**; then array @+0x18, 3 elements × 0x0c, element dtor 0xb0ce70. So this object is a container of 24 G008:115-class elements plus a 3-element array — an internal mtrenderingsystem container, not a game object | KEEP 現代化層 (see §3C) |

## 3C. Classification reasoning (RULES.md boundary, same test as IDENT Q3)
- **The 13 Havok rows — recommendation: RECLASSIFY to 関数がない未実装
  (coordinator ruling requested).** Decisive evidence: (1) The classes are
  collision/physics classes (shapes, phantoms, a constraint, a rigid body) —
  collision is expressly a 100%-match target in the owner's rules, not
  rendering/bit-width/threading substrate. (2) Each body performs
  data-ownership teardown over the object's member data — the 0x8f7ef0
  member-release virtual calls and the ordered base-destructor chain decide
  which member resources are released and in what order, the same kind of
  computation as D5's conditional array frees (IDENT Q3 test). The instance
  counter decrement is the only substrate-shaped element, and it is 1 of 4.
  (3) Precedent/consistency: the derived bhk destructors of the §E slice
  (G349:318 bhkConvexListShape, G027:189 bhkMoppBvTreeShape) are already
  classified 関数がない未実装 and implemented, and their designs name
  0x90c430 / 0x910d50 as their base hooks — an in-scope implementation
  cannot rest on a base hook that is simultaneously classified out-of-scope
  without contradiction. **Tension the coordinator must rule on
  explicitly**: the owner's physics decision (2026-12-05) says Havok itself
  is not reimplemented — a modern engine carries Havok's parameters/formulas.
  If the coordinator reads that decision as placing Havok *class-runtime
  teardown* in the modernisation layer, these 13 stay 現代化層； the §E
  precedent and the D1/D5 boundary test point the other way. This lane
  recommends RECLASSIFY and flags the tension rather than hiding it.
  Regardless of the classification outcome, the f2/f3 attributions of all 13
  are factually wrong (real classes above) and their f6 trace names are
  decomp-mapped (see §3A flag) — any future round should repair attribution
  the same way round 3 does for D1/D5.
- **The 2 G008 rows — recommendation: KEEP 現代化層.** Decisive evidence:
  the bodies touch only renderer-internal state (refcounted members of an
  unnamed mtrenderingsystem element class; embedded arrays of
  renderer-internal structs). No scene-graph, physics, save, AI or gameplay
  data is released or computed; nothing game-visible changes when they run.
  That is squarely the RULES.md carve-out （描画エンジン内部）. Caveat:
  identity is UNPROVEN (no RTTI) — if a later lane identifies these classes
  as something game-facing, the recommendation must be revisited; on the
  evidence available, the carve-out holds. (Contrast D1: NiNode's children
  are game scene-graph objects whose lifetimes the dtor decides — that is
  what made D1 game-visible. No equivalent fact exists here.)

---

# APPLY CHECKLIST (round-1 style, for the round-3 apply lane)
1. **Backup set**: copy ALL ledger TSVs under audit/chunks/ (435 files at
   round 2; recount at apply time) to
   step2-scratch-repair-round3-apply/backup/ BEFORE any edit; write
   backup-sha256.txt (one SHA-256 per file) and verify the count matches the
   live tree count. Also back up step2-scratch-f4-model-prep/slice_table.tsv
   into the same backup dir (Part 2 edits it).
2. **Edit execution**: scripted, per-edit, keyed by (file, FNR, f1 VA)
   triple — assert all three match this prep before touching a row
   (G353 FNR 28 / f1 `0082e4f0`; G069 FNR 217 / f1 `00840610`). For
   G069:217's whole-f6 replacement, assert the current f6 equals the
   verbatim current text in §1B before replacing. For G353:28, assert the
   current f6 equals the verbatim text in §1A before the SIG/INSERT/APPEND
   edit. Assert f5 == `現代化層` on both rows before the move. For Part 2,
   assert slice_table.tsv line 8 field 1 == `M5` and its rows field ==
   the §E row set before renumbering.
3. **Diff audit**: diff every touched file against its backup; every changed
   line must be an item line from this prep (expected touched files:
   ledger-G353.tsv (1 row), ledger-G069.tsv (1 row), slice_table.tsv
   (line 8 field 1 + 1 appended row + appended note block)). No row outside
   the table may change in any field; line counts of the two ledgers
   unchanged; every changed ledger row keeps exactly 8 fields.
4. **Census proof**: recount the census from raw records (FNR>1, field 5)
   over all ledgers before and after, per the ledger_count_integrity method
   (recount from per-item records, not from any sync/aggregation tool).
   Expected delta = EXACTLY: 現代化層 −2 (51,123 → 51,121),
   関数がない未実装 +2 (23,073 → 23,075), 合格 0 (5,793), all other classes
   0, TOTAL rows unchanged. Any other delta = abort and restore from backup.
5. **Post-edit spot verification**: re-read both edited rows from disk and
   confirm the proposed texts are present character-for-character; confirm
   G353:28 f2 == `??1NiNode@@UAE@XZ` and G069:217 f2 ==
   `??1NiTriStripsData@@UAE@XZ`; confirm G069:217 f3 is byte-identical to
   its backup (unchanged by design); confirm exactly one slice in
   slice_table.tsv is labelled `M5` (the new Ni-family row) and one `M7`
   (the renumbered §E row), and no slice labelled `M5` carries the §E row
   set any more.
6. **Record**: apply lane writes its own S2-REPAIR-ROUND3-APPLY-STATUS.md
   with the before/after census table, the diff-audit counts per file, and
   any skipped item with reason (round-1/round-2 format).

## Method / limits
- First-hand by this lane: disassembly of 0x82e4f0, 0x82eae0, 0x840610,
  0x840770, 0x830d00, 0x8f7ef0, all 15 Part-3 bodies, and spot dumps of
  0xa5e930 / 0xa669c0; RTTI TD resolution for all 13 Havok rows (rtti15.py);
  full-row extraction of G353:28, G069:217 and the 15 Part-3 rows; census
  recount from raw records.
- Second-hand (IDENT's record, flagged where relied on): the 0xa76040
  mid-function characterisation (not re-dumped here); the D1/D5 RTTI chains
  (re-derived in substance by IDENT; this lane verified the bodies and the
  reset vtable values directly against M5-PREP).
- Part 3 proposes NO ledger text for the 15 rows, per the brief; the
  recommendations feed a later coordinator ruling.
- Read-only lane: no ledger, code, slice-table, or PC-tree edits were made.
  Files written: this status file + step2-scratch-repair-round3-prep/
  (disasm/, part3_rows.txt, rtti15.py).
