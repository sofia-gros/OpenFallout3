# S2-BL-02 STATUS — BUILD lane (successor of BL-01)

## Role
Swap verified parts into the EXECUTION tree (A:\Project\openfo3-int6) + build-confirm. Owner two-state recording (2026-12-07 16:22):
- **(b) 実行ツリーで動く状態** = verified part is in openfo3-int6 AND build passed → recorded as 差し替え済み＋ビルド通過.
- **(a) 部品として検証済み（main 蓄積のみ）** = no execution-tree counterpart （差し替え先なし）, or swap held （保留＋原因）.

## Method / evidence base — 2026-12-07 16:2x JST
- Ledger rows for the 36 Block-2 canon files: 2,412 rows, verdicts = 合格 2,377 / 現代化層 35, no other verdicts (VM audit/chunks/ledger-*.tsv, field3=file, field4=port_location, field5=verdict).
- Verified port code located via field 4 (port_location); fields 7/8 (port_trace/difference) also scanned for .rs references as a cross-check.
- Blob comparison: `git ls-tree -r main` in A:\Project\openfo3-integrate (main @3088410, clean) vs `git ls-tree -r HEAD` in A:\Project\openfo3-int6 (port/int-20261205 @417d80b, tracked tree clean).
- **Result: every .rs file referenced by any of the 36 files' ledger rows (23 unique files) is blob-identical between main and int6 HEAD.** For the 10 files with a concrete port payload, the execution tree already carries the verified version byte-for-byte, so the swap is satisfied with zero file writes (no draft counterpart differing from the verified version exists).
- Build confirmation (covers all crates containing the Group-(b) payloads): `cargo check -p fo3_esm -p fo3_render -p fo3_ui -p fo3_nif -p fo3_physics` in openfo3-int6, private CARGO_TARGET_DIR=A:\Project\openfo3-int6\scratch-bl02-target (removed after the run, log also removed). **Exit 0, `Finished dev profile` in 35.64s**; only pre-existing warning (fo3_render manifest: unused dependency `pollster`). Execution tree left untouched (git status: only pre-existing untracked int31-*.txt).

## Block 2 results — all 36 files

### (b) 差し替え済み＋ビルド通過 — 10 files
Verified payload (field-4 port_location) present in openfo3-int6, blob-identical to main's verified version; affected crates build-passed (cargo check above).
| # | canon file | verified payload in int6 |
|---|---|---|
| 1 | src/bsshader/imagespacemanager.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_render/src/post.rs, crates/fo3_esm/src/records/image_space.rs (blob = main) |
| 2 | src/f3twins/f004_0.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_ui/src/ini_registry.rs (blob = main) |
| 3 | src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_render/src/animation.rs (blob = main) |
| 4 | src/gamebryo2.2/corelibs/nimain/niddsreader.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_render/src/facegen.rs (blob = main) |
| 5 | src/gamebryo2.2/corelibs/nimain/niobjectnet.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_nif/src/blocks/node.rs (blob = main) |
| 6 | src/gamebryo2.2/corelibs/niparticle/niparticlesystem.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_nif/src/blocks/particles.rs, crates/fo3_render/src/particles.rs, crates/fo3_render/src/scene/features.rs (blob = main) |
| 7 | src/gamebryo2.2/corelibs/niparticle/nipsysmeshemitter.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_nif/src/blocks/particles.rs, crates/fo3_render/src/particles.rs (blob = main) |
| 8 | src/gamebryo2.2/corelibs/nisystem/nibinaryloadsave_h_unit.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_nif/src/types.rs (blob = main) |
| 9 | src/unmapped/bhkrigidbody.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_nif/src/blocks/bhk.rs, crates/fo3_physics/src/rapier/adapter.rs (blob = main) |
| 10 | src/unmapped/nibsplinebasis.cpp | (b) 差し替え済み＋ビルド通過 — crates/fo3_render/src/animation.rs (blob = main) |

Note on the (b) marking: no physical file rewrite was needed — int6's existing copies ARE the verified versions (identical git blobs to main @3088410). Recorded as 差し替え済み because the end state required by (b) — verified part in the execution tree + build passed — is established by direct blob evidence + the cargo check above, not inferred.

### (a) 部品として検証済み（main 蓄積のみ）— 12 files: no field-4 payload; verification rested on port-main code (all such referenced files are also blob-identical in int6, but there is no separable counterpart part to swap, so per the standing rule these stay (a) 対象外（蓄積のみ）)
| # | canon file | note |
|---|---|---|
| 11 | src/bsshader/shadowscenenode.cpp | (a) 蓄積のみ — 差し替え先なし (field4=none; traces cite fo3_nif/header.rs, fo3_render/scene/{bones,mod}.rs, fo3_ui/ini_registry.rs, fo3_viewer/playercam_probe.rs — all blob = main in int6) |
| 12 | src/f3staging/f3blk_00ca0000_o2.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-; traces cite fo3_ui/ini.rs + ini_registry.rs substitution — both blob = main in int6) |
| 13 | src/f3twins/f005_0.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-; rows are empty-body canon functions with no counterpart; one trace cites fo3_viewer/stream_loader.rs — blob = main in int6) |
| 14 | src/gamebryo2.2/corelibs/nianimation/nicontrollersequence_fpfast_noehsc_variant.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-; trace cites fo3_render/animation.rs — blob = main in int6) |
| 15 | src/gamebryo2.2/corelibs/nianimation/nilookatinterpolator_noehsc_variant.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-; trace cites fo3_render/animation.rs — blob = main in int6) |
| 16 | src/gamebryo2.2/corelibs/nimain/niaccumulator.cpp | (a) 蓄積のみ — 差し替え先なし (field4=none/-; trace cites fo3_render/scene/mod.rs — blob = main in int6) |
| 17 | src/gamebryo2.2/corelibs/nimain/nigeometrydata.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-; trace cites fo3_nif/blocks/geometry.rs — blob = main in int6) |
| 18 | src/gamebryo2.2/corelibs/nimain/nitexturingproperty.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-/none; trace cites fo3_viewer/stream_loader.rs — blob = main in int6) |
| 19 | src/staging/blk_00a20000_o2_decl_variant.cpp | (a) 蓄積のみ — 差し替え先なし (field4=none; traces cite fo3_nif/blocks/animation.rs, fo3_nif/types.rs, fo3_render/animation.rs — all blob = main in int6) |
| 20 | src/staging/blk_00dc0000_o2_decl_variant.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-; traces cite fo3_ui/ini.rs + ini_registry.rs — blob = main in int6) |
| 21 | src/staging/blk_00dc0000_o2_gs_nogs_variant.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-; traces cite fo3_ui/ini.rs + ini_registry.rs — blob = main in int6) |
| 22 | src/staging/blk_00dc0000_o2_tokens.cpp | (a) 蓄積のみ — 差し替え先なし (field4=-/none; trace cites fo3_ui/ini.rs — blob = main in int6) |

### (a) 部品として検証済み（main 蓄積のみ）— 14 files: no payload file recorded anywhere in the ledger rows (verdicts rest on absence / empty canon bodies / substitution); no swap target exists
| # | canon file | result |
|---|---|---|
| 23 | src/f3twins/small_11060551_08.cpp | (a) 蓄積のみ — 差し替え先なし |
| 24 | src/f3twins/small_11060551_16.cpp | (a) 蓄積のみ — 差し替え先なし |
| 25 | src/f3twins/small_11060552_42.cpp | (a) 蓄積のみ — 差し替え先なし |
| 26 | src/f3twins/small_11060552_48.cpp | (a) 蓄積のみ — 差し替え先なし |
| 27 | src/f3twins/small_11060552_49.cpp | (a) 蓄積のみ — 差し替え先なし |
| 28 | src/fallout_shared/tesobjectcell_o2_variant.cpp | (a) 蓄積のみ — 差し替え先なし |
| 29 | src/fallout_shared/tesobjectrefr.cpp | (a) 蓄積のみ — 差し替え先なし |
| 30 | src/fallout_shared/tesobjectrefr_o2_nood_variant.cpp | (a) 蓄積のみ — 差し替え先なし |
| 31 | src/gamebryo2.2/corelibs/nimain/console/nigeometrygroupmanager.cpp | (a) 蓄積のみ — 差し替え先なし |
| 32 | src/gamebryo2.2/corelibs/nimain/nidepthstencilbuffer.cpp | (a) 蓄積のみ — 差し替え先なし |
| 33 | src/gamebryo2.2/corelibs/nimain/nidevimageconverter.cpp | (a) 蓄積のみ — 差し替え先なし |
| 34 | src/gamebryo2.2/corelibs/nimain/nimaterialresource.cpp | (a) 蓄積のみ — 差し替え先なし |
| 35 | src/gamebryo2.2/corelibs/niparticle/nipsysmodifierboolctlr_o2_nood_variant.cpp | (a) 蓄積のみ — 差し替え先なし |
| 36 | src/havok/physics/collide/filter/hkpcollisionfilter.cpp | (a) 蓄積のみ — 差し替え先なし (ledger: substituted by rapier3d in fo3_physics) |

## Summary
- Block 2 complete: 36/36 processed. **(b) = 10 files, (a) = 26 files, swaps held = 0, build failures = 0.**
- No file in the execution tree was modified: every verified payload was already present byte-identical to main, confirmed by git blob hashes (main @3088410 vs int6 HEAD @417d80b) and a passing cargo check of all five affected crates.
- The 31-vs-36 counting-definition gap was not investigated (ledger-repair list, per brief; does not affect any outcome above).
