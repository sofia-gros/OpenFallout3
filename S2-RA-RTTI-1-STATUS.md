# S2-RA-RTTI-1 STATUS — NiRTTI re-audit, FIRST HALF (entries 1-215 of RTTI_OBJECTS)

Lane: VM re-audit only. No PC builds/tests, no ledger flips. DONE.
Scope commit: 0b403055b45ca15bd34ff4e5ee115c0b4fc24f3c (A:\Project\openfo3-s2-w27, port/s2-w27), file crates/fo3_gamebryo_core/src/rtti_objects.rs
Evidence: VM exe ~/workspace/openfallout3/playercam-work/Fallout3.exe; ctor arbitration VA 0x007bb010.

## Method
- Port file obtained via PC `git archive` of 0b40305 (single tar, scp one file, inline quoted options), SHA-256 verified: PC 79C5412D87107C9A2FBDEF405EAF656C9432DE27978CF30266D9AF49DEF5AB9E == VM 79c5412d87107c9a2fbdef405eaf656c9432de27978cf30266d9af49def5ab9e. Extracted under ~/workspace/openfallout3/step2-scratch-ra-rtti-1/src/.
- Independent scripted re-extraction (capstone 5.0.7, script step2-scratch-ra-rtti-1/audit_rtti.py, results audit_first_half.json): for every row, decode the initializer at its init VA from exe bytes (push operands, mov ecx = object VA, call target, ret, init size), read the name string at the name pointer, resolve base object VA -> base name via an obj->name map built from ALL 432 exe extractions (429 table rows + 3 recovered). Compare exe vs parameter table vs port static (name, base name, init VA, object VA; plus name VA, base VA, init size exe-vs-table).
- Push-order validated against the ctor body itself (see below), not assumed: first push = base (-> +0x04), second push = name (-> +0x00); corroborated by all 432 name pointers decoding to readable ASCII class names.
- Manual raw-byte spot-checks (entries 1 and 8) match the capstone parse byte-for-byte.

## Ctor arbitration re-confirmed
- 0x007bb010 disassembly: `mov edx,[esp+8]; mov eax,ecx; mov ecx,[esp+4]; mov [eax],ecx; mov [eax+4],edx; ret 8` — name (+0) / base (+4) store ctor, exactly as arbitration settled.
- Ledger-stated 0x00a7b610 bytes `08020000d994240c...` decode as data garbage (`or byte ptr [edx],al` ...), not code.
- All 432 extracted initializers call 0x007bb010 (no exceptions).

## Result: FIRST HALF = 215 PASS / 0 NOT-PASS
- Positions 1-215 of RTTI_OBJECTS (slice is ascending by init VA, 429 entries, all unique), init VA range 0x00c8da80 (pos 1, BSSplatterExtraData, obj 0x0106fd00) .. 0x00d01ba0 (pos 215, NiBSplineBasisData, obj 0x0109287c). Every row: exe == table == port on name, base name, init VA, object VA (and exe == table on name VA, base VA, init size).
- Boundary: pos 216 = NI_BOOL_TIMELINE_INTERPOLATOR_RTTI (init 0x00d01bc0) is the sibling lane's half — not audited here.
- All 215 init VAs are present as ledger-S052 row VAs.

## FLIP-READY LIST (this half)
All 215 rows, positions 1-215, init VAs 0x00c8da80-0x00d01ba0 in slice order (full per-row list with init VA / object VA / name in step2-scratch-ra-rtti-1/audit_first_half.json). No NOT-PASS rows, no exclusions.

## Supporting statics (outside the 429) — all OK
Exactly 3 statics are not in RTTI_OBJECTS: NI_GPU_PROGRAM_RTTI, BS_SHADER_LIGHTING_PROPERTY_RTTI, BS_SHADER_PROPERTY_RTTI. Each independently re-extracted from the exe and matches BOTH the recovered parameter-table rows named in the IMPL record AND the port static:
- NiGPUProgram: init 0x00d865e0, obj 0x0117a610, base None.
- BSShaderLightingProperty: init 0x00d83f20, obj 0x011702e0, base BSShaderProperty.
- BSShaderProperty: init 0x00d84690, obj 0x011761e4, base NiShadeProperty.
Slice length is 429, so they are NOT counted in the 429. Port statics total 432 = 429 + 3.

## Census tests & naming
- The module's tests assert ONLY counts/uniqueness: `rtti_object_count_matches_extracted_census` (RTTI_OBJECTS.len() == 429) and `rtti_names_are_unique` (pairwise name inequality). No value assertions derived from port output.
- Naming grep on the committed file: FUN_ / DAT_ / Cls_ / GlobalObjectO2 = 0 hits.

## Counts
- Audited (this half): 215 — PASS 215, NOT-PASS 0.
- Supporting statics checked: 3/3 OK. Exe extractions total: 432/432 successful.
