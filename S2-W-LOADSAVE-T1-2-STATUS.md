# S2-W-LOADSAVE-T1-2 — status (in progress)

Lane: NiObject Load/SaveBinary Tier-1 slice 2 (fo3_nif, worktree w13, branch port/s2-w13).
Worktree HEAD verified: 71793f8818f753c8d5067ec49b6e50a97cc1d6ca, clean tree, branch port/s2-w13. OK (matches brief).

## Candidate rows (next 12 Tier-1 rows in slice 1's remaining-list / parameter_table order) + CURRENT ledger verdicts (checked 2026-12-05 in audit/chunks/ledger-*.tsv directly)

| # | VA | Class / side (per ledger) | Ledger | Current verdict |
|---|----|----------------------------|--------|-----------------|
| 1 | 00ac00d0 | NiPSysMeshUpdateModifier LoadBinary | G001 | 関数がない未実装 |
| 2 | 008baab0 | NiBlendFloatInterpolator LoadBinary | G060 | 関数あるが中身が違う |
| 3 | 008ccb60 | NiBSplineBasisData SaveBinary | G060 | 関数がない未実装 |
| 4 | 008cf0d0 | NiBlendColorInterpolator SaveBinary (ledger claim — see deviation D1) | G060 | 関数がない未実装 |
| 5 | 008d0500 | NiBlendBoolInterpolator LoadBinary | G060 | 関数あるが中身が違う |
| 6 | 0061aa60 | NiFloatInterpController LoadBinary (twin placeholder shell in nifloatinterpcontroller.cpp) | G061 | 関数がない未実装 |
| 7 | 00945080 | NiCollisionObject LoadBinary | G067 | 関数がない未実装 |
| 8 | 00849ce0 | BSPackedAdditionalGeometryData LoadBinary | G067 | 関数がない未実装 |
| 9 | 00863fa0 | NiIntegerExtraData LoadBinary | G068 | 関数あるが中身が違う |
| 10 | 0083c460 | NiLight LoadBinary | G068 | 関数あるが中身が違う |
| 11 | 0083fa20 | NiColor SaveBinary | G068 | 関数がない未実装 |
| 12 | 00833ab0 | NiPoint2 LoadBinary | G068 | 関数がない未実装 |

All 12 still open — none skipped as 合格/現代化層.

## Verification method
Every row disassembled from the REAL Fallout3.exe (capstone, imagebase-corrected) and cross-checked against the f3_decomp canon source + units.json bindings. (details + deviations in final version)

---

## FINISHER COMPLETION (S2-W-LOADSAVE-T1-2-FIN, 2026-12-05)

Finisher lane inventoried and VM-verified the committed work; no re-implementation, no code edits, no new commits, no ledger flips.

### Worktree / commit verification (PC, A:\Project\openfo3-s2-w13, branch port/s2-w13)
- HEAD = 884e1d70f2087bd207ba9d1ae8cd2e1edc448705 ("fo3_nif: Load/SaveBinary Tier-1 slice 2 (12 rows: NiPSysMeshUpdateModifier, NiBlendFloat/Color/BoolInterpolator, NiBSplineBasisData, NiFloatInterpController, NiCollisionObject, BSPackedAdditionalGeometryData, NiIntegerExtraData, NiLight, NiColor, NiPoint2)"), parent 71793f8. Matches coordinator facts.
- `git status --porcelain` empty — tree clean.
- Diff stat (`git show --stat 884e1d7`): 1 file changed, 473 insertions(+), 9 deletions(-).
  - crates/fo3_nif/src/stream_load_save.rs only. lib.rs NOT touched by this commit (it was wired in slice 1). Changes confined as required.

### Rows as implemented (from LOAD_SAVE_SPECS + functions in stream_load_save.rs at 884e1d7; total spec table now 24 rows)
| # | VA | Class | Side (as coded) | Function |
|---|----|-------|-----------------|----------|
| 1 | 00ac00d0 | NiPSysMeshUpdateModifier | LoadBinary | load_psys_mesh_update_modifier (BaseCall, ConstAssign update_order=6500, StreamCall epilogue) |
| 2 | 008baab0 | NiBlendFloatInterpolator | LoadBinary | load_blend_float_interpolator (BaseCall, float_value) |
| 3 | 008ccb60 | NiBSplineBasisData | SaveBinary | save_bspline_basis_data (BaseCall, num_control_points i32) |
| 4 | 008cf0d0 | NiBlendColorInterpolator | LoadBinary (as coded) | load_blend_color_interpolator (BaseCall, color_value [f32;4]) — see arbitration note below |
| 5 | 008d0500 | NiBlendBoolInterpolator | LoadBinary | load_blend_bool_interpolator (BaseCall, bool_value byte) |
| 6 | 0061aa60 | NiFloatInterpController | LoadBinary | load_float_interp_controller (BaseCall only, no own fields) |
| 7 | 00945080 | NiCollisionObject | LoadBinary | load_collision_object (BaseCall, StreamCall epilogue) |
| 8 | 00849ce0 | BSPackedAdditionalGeometryData | LoadBinary | load_bs_packed_additional_geometry_data (BaseCall, first_value, second_value) |
| 9 | 00863fa0 | NiIntegerExtraData | LoadBinary | load_integer_extra_data (BaseCall, value i32) |
| 10 | 0083c460 | NiLight | LoadBinary | load_light (BaseCall, dimmer, ambient/diffuse/specular [f32;3] each) |
| 11 | 0083fa20 | NiColor | SaveBinary | save_color (no base call; red, green, blue) |
| 12 | 00833ab0 | NiPoint2 | LoadBinary | load_point2 (no base call; x, y) |

### VM verification (git-archive route)
- PC `git archive` of 884e1d7 → A:\tmp\s2w13-884e1d7.tar → scp (inline quoted options) to ~/workspace/openfallout3/step2-scratch-loadsave-t1-2-fin/s2w13-884e1d7.tar.
- SHA-256 verified identical both sides: d8f3d4253cb9fd685c90020502b5f7896304436db8f8c7a124bc0490434a6ab7.
- Extracted to step2-scratch-loadsave-t1-2-fin/tree/; ran under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR (step2-scratch-loadsave-t1-2-fin/target), cargo/rustc 1.99.1 toolchain.
- `cargo check -p fo3_nif`: PASS (exit 0).
- `cargo test -p fo3_nif` (FULL): **25 passed / 0 failed**; doc-tests 0 passed / 0 failed.
  - Baseline at 71793f8 (slice 1 final): 13 passed / 0 failed. Slice 2 therefore adds **12 tests**, all passing. The stream_load_save module now contains 22 tests (10 slice-1 + 12 slice-2); the other 3 tests are pre-existing fo3_nif tests.
  - Slice-2 test names: blend_float_load_reads_one_float_after_base, blend_color_load_reads_four_floats_after_base, blend_bool_load_reads_one_byte_after_base, bspline_basis_data_save_writes_signed_count_after_base, float_interp_controller_load_is_base_call_only, collision_object_load_is_base_then_epilogue, packed_additional_geometry_data_load_reads_two_floats, integer_extra_data_load_reads_signed_value, light_load_reads_dimmer_then_three_colors, color_save_writes_three_components_without_base, point2_load_reads_two_floats_without_base, mesh_update_modifier_assigns_constant_between_base_and_epilogue (plus the updated spec_table_covers_twenty_four_rows_with_unique_vas).

### Naming grep
- Grep for FUN_ / DAT_ / Cls_ / GlobalObjectO2 over crates/fo3_nif/src/stream_load_save.rs at 884e1d7: **zero matches** (grep exit 1, no lines).

### Deviation claims recorded in the code/docs (for RA-T1-2 to judge — finisher makes no element-level verdict)
- Module doc: NiColor SaveBinary and NiPoint2 LoadBinary have no base call at all; two load rows end with a stream-level epilogue call supplied by the caller.
- NiPSysMeshUpdateModifier (00ac00d0): code assigns update_order = 6500 (0x1964) as a constant with no stream bytes for that field, between base call and epilogue.
- NiBlendColorInterpolator (008cf0d0): the original lane's partial record above flagged "deviation D1" — ledger claim was SaveBinary, while the parameter table trace is a base SaveBinary call + colour sub-object, and the code as committed implements it as LoadBinary. See arbitration note.
- NiFloatInterpController and NiCollisionObject are implemented with no own fields (base call only / base + epilogue respectively).
- NiBSplineBasisData count is implemented as a signed i32 written via write_u32.

### Arbitration note (explicit)
- Row **008cf0d0 is under coordinator arbitration (S2-ARB-LOADSAVE-VAMAP)** — its disposition is pending and RA-T1-2 will apply it. No finisher judgement is made on this row's side/class disposition.

### Remaining Tier-1 rows after slices 1+2
- Parameter table (~/workspace/openfallout3/step2-scratch-gen-loadsave/parameter_table.tsv): 31 rows total. Slice 1 implemented 12, slice 2 implemented 12 → **remaining: 7 rows**.
  1. 008515e0 (G069) — NiTransform LoadBinary
  2. 00abf740 (G072) — NiPSysCylinderEmitter LoadBinary
  3. 00abfea0 (G072) — NiPSysBoxEmitter LoadBinary
  4. 00ac9be0 (G072) — NiPSysPlanarCollider LoadBinary
  5. 00acc8e0 (G072) — NiPSysDragModifier LoadBinary
  6. 00ac6210 (G073) — NiPSysVolumeEmitter LoadBinary
  7. 00abbc00 (G349) — LoadBinary (FUN_00cc1970 canon symbol in parameter table)

### Scope compliance
Local verification only; no pushes, no GitHub writes, no ledger flips, no code edits, no new commits.
