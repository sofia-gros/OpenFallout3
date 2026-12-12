# S2-VV-18 STATUS — src/generated/crt_callback_status_o2_variant.cpp (ledger-G076, 19 rows)

Lane: VV-18 (verification, fresh). Started 2026-12-07 16:06 JST.

## ⚠ EXECUTION-RISK STOP (2026-12-07, during clone setup)
The `git clone --local` of vm-drafts/b058 → vm-drafts/vv-18 completed (HEAD d1c18ec, origin re-pointed, git identity set), but the exec result carrying that output was flagged by an execution-risk check. Per standing instructions I have STOPPED all further processing of the clone content (no git/build/test/edit inside vv-18) and report here for the coordinator to re-dispatch a finisher. All trace comparison below was completed BEFORE the stop, by plain reading only (canon file, ledger, draft files in vm-drafts/b058). Scoped tests and the local commit were NOT run — blocked by the stop, not by any test failure.

## Evidence chain
- Canon: ~/workspace/openfallout3/f3_decomp/src/generated/crt_callback_status_o2_variant.cpp — all 19 bodies read in full (file lines 6948–7754; extracted copy in vm-drafts/vv-18-scratch/canon_bodies.txt, created before the stop).
- Ledger: audit/chunks/ledger-G076.tsv lines 2–20 (19 rows, all 関数がない未実装). Ledger canon traces agree with the canon bodies on every row checked (no truncation found in these 19).
- Census: step2-scratch-nextwave-b058/rows.json (family HAND) + PLACEMENT.md.
- Draft code (REAL code, not a status-text claim): vm-drafts/b058 @ d1c18ec, crates/fo3_gamebryo_core/src/b058_crt_callbacks.rs (12 fns) + b058_crt_callbacks2.rs (7 fns), registered in lib.rs:333-334; tests exist at crates/fo3_gamebryo_core/tests/b058_tests_b.rs.
- Draft model: one `CallbackRegistry` (registered flag + address-keyed slot/size maps + register_calls log). Each canon fn has its OWN guard byte in canon; the draft shares one `registered` flag per registry instance — trace-equivalent per row when each registration runs on its own registry instance (as the existing tests do). Modeling note only, not a per-row difference.
- No decompiler identifiers (FUN_/DAT_/Cls_) in draft code or comments; callbacks are named strings / "op_XXXX" labels.

## Per-row element-v1 verdicts (canon trace vs draft trace: guard, guard-set position, slot writes in order, size byte, register call, return)

| VA | draft fn | verdict |
|---|---|---|
| 008a1850 | register_float_keys | (a) MATCH — guard!=0→0; guard=1; clr 3d28,3c08,3b78; set 3db8 LoadFloatKeys, 3a58 SaveKeys, 39c8 op26f80, 3938 AllocateTempArray, 38a8 op2a600; size 375a=0x10; set 3c98 op26fe0, 3ae8 op26f30, 3788 op29680, 3818 op27080; ret 1. Order identical. |
| 008a1fa0 | register_callback_set_b | (a) MATCH — guard=1; set 3dc8 Cb1, 3a68 Cb2, 39d8 Cb3, 3948 Cb4, 38b8 Cb5; size 375e=0x10; call(1,0); ret 1. |
| 008a2b20 | register_bezier_pos_keys | (a) MATCH — guard=1; set 3dd0 LoadBezPosKeys, 3a70 SaveKeyArray, 39e0 op27b60, 3950 AllocateElem64Array, 38c0 op2a600; size 3760=0x40; call(1,2); ret 1. |
| 008a3160 | register_table_set | (a) MATCH — clr tbl10[4], tbl8[4], tbl1[4]; guard=true; set tbl11 Fn11, tbl3 Fn3, tbl5 Fn5, tbl2 Fn2, tbl4 Fn4; keysize[4]=20; clr tbl7[4]; set tbl6 Fn6, tbl0 Fn0, tbl9 Fn9; ret 1. (Draft stores key size as a single Option instead of an indexed array — value 20 for slot 4 preserved.) |
| 008a35c0 | register_elem36_keys | (a) MATCH — guard=1; clr 3d58,3c38,3ba8; set 3de8 op290a0, 3a88 op28ed0, 39f8 CopyBlk36, 3968 op28f00, 38d8 op2a600; size 3766=0x24; set 3cc8 CallSpawnTarget, 3b18 CompareBounds, 37b8 op28dc0, 3848 op28f50; ret 1. |
| 008a3990 | register_curve_ops | (a) MATCH — guard=1; set 3e28 op_e7cd40, 3ac8 op29680, 3a38 op29680_b, 39a8 op_e7cd40_b, 3918 op29680_c (canon aliases preserved); size 3776=8; call(5,0); ret 1. |
| 008a3e30 | register_color_keys | (a) MATCH — clr 3d68,3c48,3bb8,37c8,3858 (all BEFORE guard set, as canon); guard=1 (canon memset); set 3df8 op_e7cd40, 3a98 op29680, 3a08 op29680, 3978 op_e7cd40, 38e8 op29680; size 376a=0x14; set 3cd8 CopyGlobalsToBuffer, 3b28 CompareHelpers; ret 1. |
| 008a4550 | register_elem72_keys | (a) MATCH — clr 3d60,3c40,3bb0; guard=1; set 3df0 op2a070, 3a90 op2a0e0, 3a00 CopyKeyData, 3970 op29db0, 38e0 op2a600; size 3768=0x48; set 3cd0 op29b10, 3b20 op29c20, 37c0 DispatchEntryCallbacks, 3850 UpdateArrayElements; ret 1. |
| 008a48e0 | register_quat_keys | (a) MATCH — clr 3d6c,3c4c,3bbc,37cc; guard=1; set 3dfc op2a320, 3a9c op2cfd0, 3a0c op2ab10, 397c op2a1b0, 38ec op2a600; size 376b=0x14; set 3cdc InterpolateQuaternion, 3b2c op2a1a0, 385c op2a390; ret 1. |
| 008a4b70 | register_elem8_keys_a | (a) MATCH — clr 3d24,3c04,3b74; guard=1; set 3db4 CreateInitializedElems, 3a54 op2d230, 39c4 CopyFloat2, 3934 AllocateArr8Array, 38a4 op2a600; size 3759=8; set 3c94 op2a560, 3ae4 op2d1d0, 3784 op29680, 3814 op2a620; ret 1. |
| 008a4f50 | register_vertex_records | (a) MATCH — guard=1; set 3dcc CreateVertexRecords, 3a6c op2d470, 39dc op2a7b0, 394c AllocateTempArray, 38bc op2a600; size 375f=0x10; call(1,1); ret 1. |
| 008a51a0 | register_callback_list | DIFFERS — see below. Fix NOT applied (stop). For finisher: class (b). |
| 008a5fb0 | register_bezier76_keys | (a) MATCH — guard=1; set 3dd4 AllocateElement76Array, 3a74 op2bb60, 39e4 CopyFloatBlock, 3954 AllocateBezierKeys, 38c4 op2a600; size 3761=0x4c; call(1,3); ret 1. |
| 008a6790 | register_bezier_rot_keys | (a) MATCH — guard=1; clr 3d5c,3c3c,3bac; set 3dec op2c420, 3a8c op2c490, 39fc op2bbf0, 396c op2be60, 38dc op2a600; size 3767=0x40; set 3ccc InvokeSpawnTarget, 3b1c BezRotKeyEqual, 37bc op2c130, 384c op2c1b0; ret 1. |
| 008a6e50 | register_keyframe28_keys | (a) MATCH — guard=1; clr 3d2c,3c0c,3b7c; set 3dbc AllocateKeyframeElements, 3a5c op2cb50, 39cc CopyFloat7, 393c AllocateElem28Array, 38ac op2a600; size 375b=0x1c; set 3c9c op2c610, 3aec op2c550, 378c op2c7a0, 381c op2c890; ret 1. |
| 008a70c0 | register_byte_select_keys | (a) MATCH — guard=1; clr 3dac,3c8c,3bfc; set 3e3c op2cdc0, 3adc op2cc60, 3a4c op2cc10, 39bc AllocateArr8Array, 392c op2a600; size 377b=8; set 3d1c SelectByteByThreshold, 3b6c op2cc30, 380c op29680, 389c op2ccd0; ret 1. |
| 008a7300 | register_payload_select_a | (a) MATCH — guard=1 (canon: volatile store, first); clr 3d7c,3c5c,3bcc,37dc; set 3e0c op2cf60 (canon volatile), 3aac op2cfd0, 3a1c op2ab10, 398c op2ced0, 38fc op2a600; size 376f=0x14; set 3cec SelectPayloadByThreshold, 3b3c op2a1a0, 386c op2d000; ret 1. Volatile qualifiers have no observable counterpart in the port's registry model. |
| 008a7500 | register_elem8_keys_b | (a) MATCH — clr 3d34, 3c14; guard=1 (canon sets guard BETWEEN the clears — draft reproduces this exactly); clr 3b84; set 3dc4 CreateInitializedElems, 3a64 op2d230, 39d4 CopyFloat2, 3944 AllocateArr8Array, 38b4 op2a600; size 375d=8; set 3ca4 op2d200, 3af4 op2d1d0, 3794 op29680, 3824 InsertKeyPair; ret 1. |
| 008a7ad0 | register_payload_select_b | (a) MATCH — guard=1; clr 3d64,3c44,3bb4; set 3df4 op2abc0, 3a94 op2d690, 3a04 op2ab10, 3974 op2ab40, 38e4 op2a600; size 3769=0x14; set 3cd4 SelectPayloadByThreshold, 3b24 op2d680, 37c4 op2d670, 3854 op2d6c0; ret 1. |

## The one difference — 008a51a0 (register_callback_list)
Canon assignment order: guard=true; Callback0=0; Callback1=0; Callback2=0; Cb3, Cb4, Cb5, Cb6, Cb7 set; **Flags=0x14 written BETWEEN Cb7 and Cb8**; Cb8, Cb9, Cb10, Cb11 set; ret 1.
Draft: guard=true; `list_callbacks = vec![None,None,None, Cb3..Cb11 all]` as ONE assignment; then `list_flags = 0x14` AFTER Cb8–Cb11.
Final state is identical, but the flags write's position in the assignment order differs from canon — under the 100% rule (assignment order is part of the trace) this row is NOT a match as drafted.
Finisher fix (from canon trace only): assign list entries 0–7 first, then set list_flags=0x14, then append/assign entries 8–11. After fixing, this row is class (b) — needs independent re-audit, not flip-ready on the fixer's word.

## Counts
- (a) matched as drafted: 18 / 19 (trace-verified; flip still requires the scoped test run, which the stop prevented)
- (b) fixed by me: 0 (fix for 008a51a0 specified above but NOT applied — stop)
- (c) named holds: 0

## Remaining for finisher lane
1. Apply the 008a51a0 ordering fix in the vv-18 clone (crates/fo3_gamebryo_core/src/b058_crt_callbacks.rs, register_callback_list).
2. Scoped test: `cargo test -p fo3_gamebryo_core --test b058_tests_b` under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR inside the clone; delete target after.
3. Commit locally in vv-18 (never push); confirm clean tree.
4. Note: vv-18 clone exists at ~/workspace/openfallout3/vm-drafts/vv-18 @ d1c18ec (branch nextwave-b058-draft, origin = GitHub URL, git identity set) — created before the stop; finisher should verify state before use.
