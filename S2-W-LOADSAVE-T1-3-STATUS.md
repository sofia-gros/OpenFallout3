# S2-W-LOADSAVE-T1-3 — status

## COMMIT (recorded immediately after committing, Improvement #19)
**ecc88e82b7911aa9c08fef95c1bc798731f59a83** on port/s2-w13 (parent 884e1d7, verified before coding; tree clean after commit). Local only, no push. No ledger flips. 008cf0d0 entries untouched.
Rows implemented in this commit (7): NiTransform LoadBinary (008515e0, G069), NiPSysVolumeEmitter LoadBinary (00ac6210, G073), NiPSysCylinderEmitter LoadBinary (00abf740, G072), NiPSysBoxEmitter LoadBinary (00abfea0, G072), NiPSysPlanarCollider LoadBinary (00ac9be0, G072), NiPSysDragModifier LoadBinary (00acc8e0, G072), NiPSysEmitterCtlr LoadBinary (00abbc00, G349 — real-exe body shape; ledger attribution flagged for arbitration, deviation D5).

Lane: NiObject Load/SaveBinary Tier-1 slice 3 (FINAL, remaining 7 rows; fo3_nif, worktree w13, branch port/s2-w13).
Worktree HEAD verified on PC: 884e1d70f2087bd207ba9d1ae8cd2e1edc448705, clean tree, branch port/s2-w13. OK (matches brief).
Landed-tree check: none of the 7 candidate VAs/classes is present in stream_load_save.rs at 884e1d7 (grep verified) — no re-implementation risk.

## Candidate rows + CURRENT ledger verdicts (checked 2026-12-05 in audit/chunks/ledger-*.tsv directly)

| # | VA | Class / side | Ledger | Current verdict |
|---|----|--------------|--------|-----------------|
| 1 | 008515e0 | NiTransform LoadBinary | G069 | 関数がない未実装 |
| 2 | 00abf740 | NiPSysCylinderEmitter LoadBinary | G072 | 関数あるが中身が違う |
| 3 | 00abfea0 | NiPSysBoxEmitter LoadBinary | G072 | 関数あるが中身が違う |
| 4 | 00ac9be0 | NiPSysPlanarCollider LoadBinary | G072 | 関数あるが中身が違う |
| 5 | 00acc8e0 | NiPSysDragModifier LoadBinary | G072 | 関数あるが中身が違う |
| 6 | 00ac6210 | NiPSysVolumeEmitter LoadBinary | G073 | 関数がない未実装 |
| 7 | 00abbc00 | LoadBinary (ledger claim: NiExtraData-derived staging class — see deviation D5) | G349 | 関数がない未実装 |

All 7 still open — none skipped as 合格/現代化層.

## Verification method
Every row disassembled from the REAL Fallout3.exe (capstone, imagebase-corrected; scratch disasm.py/dis*.txt in step2-scratch-loadsave-t1-3/) and cross-checked against the f3_decomp canon sources + ledger traces. Helper identities proven from the binary: 0x823d00 = orientation-matrix load (3 rows x 3 sequential 4-byte reads = 9 floats), 0x823eb0 = point-3 load (3 sequential 4-byte reads), 0x82b560 = stream ResetStreamState epilogue (itself consumes one 4-byte underlying-stream read internally — supplied as the caller epilogue callback, as in slices 1-2).

## Draft deviations found (real exe arbitrates)
- D1 (008515e0 NiTransform): no base call at all (standalone value type, not an NiObject). Orientation sub-object is a 9-float matrix load (helper 0x823d00, offsets +0x00..+0x24), translation a 3-float point load at +0x24, scale a single 4-byte read at +0x30. Parameter table sequence (SUB orientation >> SUB translation >> PRIM scale) confirmed; the "no base call" fact is absent from the table (it lists no BASE token — consistent, but the slice 1-2 convention that every row starts with BaseCall does NOT hold here; spec-test filter extended).
- D2 (00ac9be0 NiPSysPlanarCollider): the ResetStreamState epilogue sits BETWEEN the base call and the class's own fields (exe order: call 0xad20a0 NiPSysCollider base -> call 0x82b560 -> originX @+0x30 -> originZ @+0x34 -> first vector @+0x38 -> second vector @+0x44), not after the fields. Canon trace token order already reflects this; a reader assuming "epilogue = last" (the slice-2 NiCollisionObject/NiPSysMeshUpdateModifier shape) would mis-order it. Also: canon/trace cast the two vectors to NiColor* for the sub-load, but the helper actually called (0x823eb0) is the point-3 loader (3 sequential 4-byte reads) — byte layout identical (12 bytes), represented as a 3-float sub-object.
- D3 (00acc8e0 NiPSysDragModifier): same epilogue placement deviation as D2 (exe: call 0xac5fa0 NiPSysModifier base -> 0x82b560 -> drag direction @+0x1c via point-3 loader 0x823eb0 (canon casts to NiColor*, same 12-byte layout) -> drag strength @+0x28 -> first light parameter @+0x2c -> second light parameter @+0x30).
- D4 (00abf740 / 00abfea0): the base call is a DIRECT call to NiPSysVolumeEmitter::LoadBinary at 0xac6210 (this slice's own row 6), not a virtual/indirect base call; the port functions chain through load_psys_volume_emitter (slice-1 Comp* chaining precedent). Field offsets: cylinder radius +0x58 / height +0x5c; box width +0x58 / height +0x5c / depth +0x60, each a 4-byte underlying-stream read.
- D5 (00abbc00, G349) — MAJOR, VA-trace mismap of the 008cf0d0 kind: the ledger trace (NiExtraData::LoadBinary base + stream.ReadUnsignedInteger()) matches NO element of the real body at 0xabbc00. Real body: call 0x8d0e00 (controller base: NiSingleInterpController::LoadBinary 0x8b2710 + version-gated target-name string at +0x38; canon twin @fnv 0x00a571a0 in niextradatacontroller.cpp) then call 0x82b560 (ResetStreamState), ret 4 — i.e. BaseCall + StreamCall, no own fields. RTTI (this lane, vtfind.py): 0xabbc00 is the LoadBinary slot (+0x4c) of THREE vtables — NiPSysEmitterCtlr (00e8c224), NiExtraDataController (00e313e4), NiPSysModifierCtlr (00e8d364) — an identical-code-folded shared body. The one canon-named function with exactly this body shape is NiPSysEmitterCtlr::LoadBinary (nipsysemitterctlr.cpp @fnv 0x00c1bdf0: NiPSysModifierCtlr::LoadBinary + ResetStreamState). Corroboration: ledger-S021 row 00ab5120 (BSPSysMultiTargetEmitterCtlr) records FUN_00abbc00 as its base call — a controller-family base, not an extra-data base. Implemented under the NiPSysEmitterCtlr name with the real body shape; **flagged for coordinator/RA arbitration** (class attribution + trace supersession are the coordinator's call, exactly as with 008cf0d0). The twin staging body (NiExtraData + ReadUnsignedInteger, blk_00cc0000_o2.cpp FUN_00cc1970) presumably lives at a different real VA; not guessed.

Canon sources cited: nimain/nitransform.cpp (@fnv 0x00a86c80), niparticle/nipsyscylinderemitter.cpp, nipsysboxemitter.cpp, nipsysvolumeemitter.cpp, nipsysplanarcollider.cpp, nipsysdragmodifier.cpp, nipsysemitterctlr.cpp (@fnv 0x00c1bdf0), nianimation/niextradatacontroller.cpp (@fnv 0x00a571a0, the 0x8d0e00 base body).

## Rows implemented (7, all in crates/fo3_nif/src/stream_load_save.rs; spec table now 31 rows)
| VA | Class | Side | Function | Shape (real-exe verified) |
|----|-------|------|----------|---------------------------|
| 008515e0 | NiTransform | LoadBinary | load_transform | no base; orientation [f32;9] sub-object, translation [f32;3] sub-object, scale f32 |
| 00ac6210 | NiPSysVolumeEmitter | LoadBinary | load_psys_volume_emitter | BaseCall (NiPSysEmitter), StreamCall epilogue; no own fields |
| 00abf740 | NiPSysCylinderEmitter | LoadBinary | load_psys_cylinder_emitter | chains load_psys_volume_emitter; cylinder_radius, cylinder_height |
| 00abfea0 | NiPSysBoxEmitter | LoadBinary | load_psys_box_emitter | chains load_psys_volume_emitter; width, height, depth |
| 00ac9be0 | NiPSysPlanarCollider | LoadBinary | load_psys_planar_collider | BaseCall, StreamCall, origin_x, origin_z, first_vector [f32;3], second_plane_vector [f32;3] |
| 00acc8e0 | NiPSysDragModifier | LoadBinary | load_psys_drag_modifier | BaseCall, StreamCall, drag_direction [f32;3], drag_strength, first_light_parameter, second_light_parameter |
| 00abbc00 | NiPSysEmitterCtlr (RTTI-shared body; see D5) | LoadBinary | load_psys_emitter_ctlr | BaseCall, StreamCall; no own fields |

Rows stopped: none. Row 00abbc00 is implemented with the real-exe body shape but its ledger class attribution/trace is flagged for coordinator/RA arbitration (D5) — do NOT flip it on this lane's evidence alone without the arbitration disposition.

## Tests — VM full fo3_nif suite (git-archive route, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1)
- Pre-commit (HEAD tree + this slice's file overlaid): **32 passed / 0 failed**; doc-tests 0/0.
- Post-commit (git archive of ecc88e8, SHA-256 8e5b3f2a7fea4a038bedd0837df2135c0dd722dc8c3e89aaf058076b006906fa; committed file identical to the tested file modulo CRLF): **32 passed / 0 failed**; doc-tests 0/0.
- Baseline at 884e1d7: 25 passed / 0 failed → this slice adds **7 tests**, all passing (spec_table_covers_thirty_one_rows_with_unique_vas updated 24→31).
- Naming grep for FUN_ / DAT_ / Cls_ / GlobalObjectO2 over the committed stream_load_save.rs: **zero matches**.
- PC process hardening: cargo/rustc process list checked immediately before committing — a cargo test -p fo3_esm (other lane) was running earlier in the lane and had finished by commit time; final pre-commit check reported NO_CARGO_RUNNING. No PC builds run by this lane.

## Tier-1 family completion state
Parameter table = 31 Tier-1 rows. Slice 1: 12 (71793f8), slice 2: 12 (884e1d7), slice 3: 7 (ecc88e8) → **31/31 Tier-1 rows implemented** in stream_load_save.rs (LOAD_SAVE_SPECS len 31, unique VAs). Caveats carried forward: 008cf0d0 (slice 2, as-coded NiBlendColorInterpolator Load) remains under coordinator arbitration (untouched by this slice, per brief); 00abbc00 (this slice) is newly flagged for the same kind of arbitration (D5). No ledger flips by this lane.
