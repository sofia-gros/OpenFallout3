# S2-RA-RTTI-2 STATUS — NiRTTI re-audit, SECOND HALF (entries 216-429 of RTTI_OBJECTS)

Lane: VM re-audit only. No PC builds/tests, no ledger flips.
Scope commit: 0b403055b45ca15bd34ff4e5ee115c0b4fc24f3c (A:\Project\openfo3-s2-w27, port/s2-w27), file crates/fo3_gamebryo_core/src/rtti_objects.rs
Evidence: VM exe ~/workspace/openfallout3/playercam-work/Fallout3.exe; ctor arbitration VA 0x007bb010 (ledger's 0x00a7b610 holds data).
Sources: rtti_parameter_table.tsv (472 lines), S2-W3-RTTI-IMPL-STATUS.md, ledger-S052.tsv (928 lines).

Progress:
- 07:42 start. Read IMPL record: 429 drafted + 3 supporting statics outside slice; IMPL claims 0 mismatches — NOT trusted, independent re-extraction required.
- Capstone installed (5.0.7, system pip --break-system-packages; --user install landed in non-path dir).
- Next: PC git archive of 0b40305 -> scp -> SHA256 verify -> extract; write capstone extractor; audit rows 216-429 (214 rows).
- PC archive done: HEAD on PC = 0b403055b45ca15bd34ff4e5ee115c0b4fc24f3c, tar SHA-256 F34CA93756AE2894DBB1EF9D1484913945DAB6433597192816B045F78A3DBF31 (PC) == f34ca937... (VM after scp), 112640 bytes. Extracted to step2-scratch-ra-rtti-2/extract/; rtti_objects.rs SHA-256 8521a7a96f5038c9066193728c4267d3667d6454dbce97b2050c7a02ef54400f.
- Committed file vs GEN draft: header rewritten (records ctor 0x007bb010 arbitration) + 3 supporting statics added before slice (NiGPUProgram, BSShaderLightingProperty, BSShaderProperty); slice/statics otherwise same shape (CRLF in committed file).
- Now: capstone extractor script.
- Extractor written: step2-scratch-ra-rtti-2/audit_rtti2.py (capstone 5.0.7). Per row: capstone-disassemble initializer at init VA (push base / push name / mov ecx,obj / call / ret), name cstr at name ptr, base name resolved independently by scanning .text for `mov ecx, base_va; call 0x007bb010` and capstone-parsing that initializer; compare exe vs parameter table vs port (name, base name, init VA, obj VA, name VA, base VA, init size, call target). Ledger cross-check: NiRTTI row exists at each init VA.
- Ctor verification from exe bytes @0x007bb010: `mov edx,[esp+8]; mov eax,ecx; mov ecx,[esp+4]; mov [eax],ecx; mov [eax+4],edx; ret 8` — [esp+4] (2nd/last push = name) -> +0, [esp+8] (1st push = base) -> +4. Confirms push-order assignment. Bytes at ledger-stated 0x00a7b610 = 08020000d994240c... (data, not this body) — arbitration stands.
- RESULT: 214/214 PASS, 0 NOT-PASS (indices 216-429, init VAs 0x00d01bc0..0x00d865a0 monotonic). All call targets = 0x007bb010. 64 distinct base VAs in half, all resolved from exe.
- 18-byte/root rule: exe sizes in half = 18x4 / 21x210. 18-byte rows = indices 312 (bhkPositionConstraintMotor, init 0x00d7dcb0), 313 (bhkVelocityConstraintMotor, 0x00d7dcd0), 314 (bhkSpringDamperConstraintMotor, 0x00d7dcf0), 429 (NiGPUProgramCache, 0x00d865a0) — exactly the port-None set (set equality verified) and exactly the exe base_va==0 set.
- Recovered-base users in half (base name from exe scan of the recovered object's own initializer, agreeing in all 3 sources): 423 DistantLODShaderProperty, 424 TallGrassShaderProperty, 427 BSShaderPPLightingProperty -> BSShaderLightingProperty; 428 WaterShaderProperty -> BSShaderProperty.
- Naming grep on committed file: FUN_ 0, DAT_ 0, Cls_ 0, GlobalObjectO2 0 — clean.
- Independent spot-checks (separate raw capstone dump, not the audit parser): idx 216 init 0x00d01bc0, idx 312 init 0x00d7dcb0 (push 0 form), idx 428 init 0x00d83e60, idx 429 init 0x00d865a0 — all match audit JSON.
- FLIP-READY (my half only): all 214 rows, slice indices 216-429 (init VAs 0x00d01bc0-0x00d865a0). Per-row record: step2-scratch-ra-rtti-2/audit_results.tsv / audit_results.json. No ledger flips made by this lane.
- DONE.
