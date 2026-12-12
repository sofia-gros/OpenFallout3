# S2-IDENT-SHORT-REJ-2 — STATUS (COMPLETE)
VM-side binary analysis only; no implementation, no PC, no ledger edits.
Exe: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (assert-verified in-script).
Scratch: ~/workspace/openfallout3/step2-scratch-ident-short-rej-2/ (rtti.py, ident2.py, verdicts.py, analysis.json, runs.json, func_vt.json, class_bases.json, vtables.json, ident2_table.tsv/.json)
Deliverable: ~/workspace/openfallout3/step2-scratch-ident-short-rej-2/ident2_table.tsv (va, ledger, line, slice, num, pass1_verdict, verdict, owner, evidence)

## Reconciliation — exact, 239/239 accounted
Input = pass-1 PROBABLE 35 + STILL-UNIDENTIFIED 204 = 239 rows (pass 1 not redone).
Output: IDENTIFIED 7 / PROBABLE 70 / UNIDENTIFIED 162. By transition:
- PROBABLE 35 → PROBABLE 35 (0 resolved to a unique binary-proven owner; 7 narrowed to a single canon-consistent candidate, see below)
- STILL 204 → IDENTIFIED 7, PROBABLE 35, UNIDENTIFIED 162

## Infrastructure (new in pass 2, validated against raw bytes)
Authoritative RTTI built from scratch: TypeDescriptors located in .data (pass 1's walk-back scan had implicitly handled this; a first pass-2 attempt that scanned only .rdata found 0 TDs and was caught/fixed), COLs enumerated directly in .rdata with BCD[0]-self validation → 2,913 COLs / 2,913 vtables / 11,190 vtable member functions; CHD base sets per class (transitive, incl. self). Spot-verified vs pass 1's raw-byte checks: 0x0097a2b0 → bhkPositionConstraintMotor vtable 0xe7cebc slot 4 ✓; 0x00518a70 → Script vtable 0xdd3d0c slot 34 ✓. This scan confirms pass 1 exactly: the 204 STILL rows have NO COL-vtable membership, and the 35 PROBABLE candidate sets are unchanged.

## IDENTIFIED 7 (all binary-proven, raw bytes verified)
ScriptFunction table (.data, stride 0x28; entry+8 name ptr, +0x10 opcode, +0x20 func ptr, +0x28 shared execute 0x51af10) — a full-table scan found exactly these 3 scope rows:
- 005224d0 → ScriptFunction:DumpMenuPackingInfo (opcode 0x18b; name string read from binary)
- 0052e4e0 → ScriptFunction:ClearScreenBlood
- 0052e620 → ScriptFunction:CloseAllMenus
Stored-vtable ctor/dtor tails (body is solely `mov [ecx], <vtable VA>; ret` + class init; sole-caller context is that class's construction/destruction path):
- 007f9320 → .?AVBSMsgDialogSystemUtility@@ (vtable 0xe20034; called via singleton-instance thunk `mov ecx, 0x108dd60; jmp 007f9320` in the 0xd981a0 thunk block)
- 007f9940 → .?AVBSSysInfoSystemUtility@@ (vtable 0xe200a8; same thunk block)
- 00849700 → .?AVNiGeometryGroupManager@@ (vtable 0xe237f0; tail-called as base-dtor step from NiD3DGeometryGroupManager dtor 0x88b0c0, which first installs its own vtable 0xe2b024)
- 00bd81d0 → .?AVBSAudioListener@@ (vtable 0xea89c4 + zeroes [ecx+0x44]; sole caller is the EH cleanup funclet at 0xc80700 tail-calling it with the subobject pointer — dtor-side vtable install)
Draft-slice groupings for the IDENTIFIED 7: (a) script-command handlers ×3 (005224d0/0052e4e0/0052e620 — one ScriptFunction slice); (b) BSSystemUtility ctor tails ×2 (007f9320/007f9940); (c) BSAudioListener dtor tail ×1 (00bd81d0); (d) NiGeometryGroupManager dtor tail ×1 (00849700).

## PROBABLE 70
- Pass-1 PROBABLE 35 (ICF folds): CHD partition into unrelated hierarchy groups computed for every row (recorded in evidence). No row has a unique defining owner — candidates span 2–23 unrelated groups (worst: 008257f0 with 597 candidate classes, 00882710 with 212). 7 rows narrowed to ONE canon-consistent candidate (decomp unit filename matches exactly one candidate class; explicitly NOT binary proof): 007e1050→NiBoolInterpolator, 007f9230→NiShaderFactory, 00802330→NiCapsuleBV, 0090e7b0→hkpShapeCollection, 00921b90→hkpPhysicsSystem, 0096bc40→NiHalfSpaceBV, 00b2c580→NiShader. The other 28 keep their full candidate sets as owner.
- Upgraded from STILL 35: unique circumstantial anchor — all E8/E9 callers sit in vtable-member functions of exactly one class (caller-owner), or decomp-unit neighbours are vtable members of exactly one class, with no contradicting anchor. Largest groups: PlayerCharacter ×5 (0076be70/0076cc00/0076cc10/0076d290/0076db40 + 0076d7f0/0076de80 neighbour-only), HighProcess ×1 (007527c0, 22 callers; raw-byte spot check: caller 0x72c520 verified at HighProcess vtable 0xe15a3c), NiCapsuleBV, BGSMoviePlayer, CEnumMediaTypes (007f3a90, 21 callers), TESImageSpaceModifier (004c3910, neighbour-only — thinnest evidence, flagged in its evidence text). All 35 are graded PROBABLE, not IDENTIFIED: caller/neighbour ownership is circumstantial.

## UNIDENTIFIED 162 — what exists and what is missing (per-row in TSV evidence)
- 17 rows are members of no-RTTI (/GR-) vtable runs in .rdata (Gamebryo/BSShader-style; run start, slot, and storing-ctor units recorded per row in evidence, full map in runs.json): 008404e0 (slot 42/43/44 in ~23 BSShaderProperty-family vtables — a shared base-class getter, family-level only), 00b86380 (slot 60/68/69 in ~85 ImageSpaceShader-family vtables), 00ad3ad0, 00ad3d70, 00adeb40, 00adeb50, 00af22c0, 00b22ca0, 00b28170, 00b30c70, 00b35560, 00b35580, 00b35640, 00b38060, 00b50a10, 00b85df0, 00b8e820. These vtables carry no COL and no name string in the binary; the storing ctors' decomp units (bsshader/*shaderproperty.cpp, imagespaceshader*_h_unit.cpp, particleshader.cpp…) are canon-side, not binary proof of a class name — owner stays UNIDENTIFIED.
- 007f8824: pointer occurs in a .data stride-8 pair array (hundreds of entries at 0xf71434+, body reads head element 0xf71430) — table membership proven, table's owning class not named in the binary.
- 008d40b0: single .data occurrence inside a float/struct array region (0xf79488) — not an identifiable owner table.
- Remaining ~143: no vtable, no table entry, callers/neighbours absent, ownerless, or conflicting (conflicts recorded explicitly). Missing anchor for all: any RTTI/table/callsite tie to a named class in the binary.
- SEH/funcinfo: funcinfo records in this binary carry no class-name field, so they cannot name an owner; the one SEH-relevant row (00bd81d0, EH funclet caller) was resolved through that caller instead. No other scope row gained evidence from SEH records.

## Honesty / validation notes
- Classifier validated on samples against raw bytes before aggregates were trusted: stored-vtable bodies re-read as raw hex (c7 01 … c3 patterns match), ScriptFunction entry dwords + name string re-read, caller-owner spot check re-read from the vtable slot, RTTI spot checks matched pass 1. No substring classifier was used for verdicts (canon-match narrowing is filename equality/prefix on the row's own decomp unit, applied only to label a PROBABLE candidate, and its non-proof status is written into each affected row's evidence).
- Nothing was guessed: every IDENTIFIED row cites a binary structure (ScriptFunction entry / stored vtable + sole-caller path); everything short of that is PROBABLE or UNIDENTIFIED with the missing anchor named.
