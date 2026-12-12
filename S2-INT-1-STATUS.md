# S2-INT-1 Integration Status
Started: 2026-12-05 07:23 JST
Integration tree: A:\Project\openfo3-int6 — VERIFIED: branch port/main, HEAD 2413b32ac513cdb9246e4c3a1eea08acc6cc9bcc, clean (porcelain empty)
Target branch: port/int-20261205

## Source tips recorded (git log -1 per worktree)
- w01 branch port/s2-w01 tip abf6f5d402b35deb00ba43fdf8f43a8177104fcd "S003 NEXT14" — UNVERIFIED per brief; merge ONLY up to 86915888fb0fa559f27ba8341582382bfeeaf7e9
- w05 branch port/s2-w05 tip 113e7781e59804b844baa33f5259bce1fc198db2 "fo3_ui fourth block Setting initializers" — 1 commit beyond verified; merge ONLY up to b4992d7c707afe3a2df775b4d06988ee29d3dc3a (verified: only that 1 commit sits above b499)
- w08 tip 3d05053a38542e47386b02a9362c0ef4f70cc0dd INI census golden regen (in CK-INI-R status)
- w13 tip da8c8fe2b5566fe603ea1114d19223ce4f0f04ff NISTREAM impl (in CK-NISTREAM-IMPL status)
- w14 tip 1b77ea779f152e7da286ac0bef2e2df4ef517dc0 TESCORE fix1
- w15 tip 3bd286ee77fbc5de8ff08e4ddd846ef673bd9350 BSExtraData fix2 (lane's own FIX2 status file)
- w16 tip d19e91caf2b4e5309a98a2da20dffa8465dc6d13 NIAVOBJECT-FIX2 (in CK status)
- w17 tip a9b429e84343d47716c9e8efb5f1389810c4dfec NIOBJECTNET-FIX1
- w18 tip 797d85e68039b10d505bbe4338f7bed7ed3caf52 hkpworld fix2 (in CK status)
- w19 tip 5b668906231f5ad0835dc2675cc758d5c20e4b11 NICONTROLSEQ fix4
- w20 tip 16ae7d7431e1219d8c5937da2b4afa800895e477 imagespacemanager fix (lane IMAGESPACE-FIX1)
- w21 tip 1aedccfd8b876613cbee14960d7fc1684a88ef25 ANIMCTL fix2 (in CK status)
- w22 tip 12e318e6f57f8051a4e88a4b11d14d0c7a6f60cd bhkrigid fix2 (lane BHKRIGID-FIX2)
- w23 tip b835b87677fe28fdea79386f1707973d172a965b TESOBJREFR-FIX2 (lane TESOBJREFR-FIX2 / RA status)
- w24 tip ae878d02e6396c9317b5dfafbec4865c399b81f6 hkgpmesh slice4 (in CK-HKPGPMESH-IMPL4)
- w25 tip 51dd050cfc1da50dfbfec704657913e098949a75 SHADOWSCENE-FIX2 (in CK status)
- w26 tip 6748c185006ac082bf38f3fb7af4b580c86876cc MOPP-FIX5 (in CK status)
- w27 tip a0b3c9786226dbafa81e0c2e32b7e3b68aa89c87 PARTICLE CloneItems fix — matches brief a0b3c97 exactly
- w28 tip 796eb304558be4ea922f71b5a51bdd9cf43d201b NIGEOMETRYDATA-FIX1
- w29 tip 2dbba22936865b2dea4bfab9652f830d7f16ca3a NISKIN-FIX3 (in CK status)
- w30 tip e9cf7ad2231ec81d9f5611c20bd92280b8f0bf9f IMGCONVERT-FIX (CK CHECK-PASS)

All "tip" worktrees: tip subjects match their lane scope/FIX records — no clearly unverified experimental commits seen. Proceeding.

## Merge order
Foundations: w14, w16, w15, w17 (w14 before w15 per brief; w15 before w17 so the known extra_data.rs conflict is resolved during the w17 merge by moving w17's file to extra_data_net.rs). Then w13,w24,w25,w26,w29,w21,w23,w08,w30,w18,w19,w20,w22,w28,w27, then w01, w05 last.

## Resume (S2-INT-1B finisher, 2026-12-05 07:28 JST)
- int6 re-verified: branch port/int-20261205 already exists, HEAD = 2413b32 (port/main tip), clean, NO merges yet — reusing it.
- All 21 worktrees re-verified clean, branches port/s2-wNN, tips match recorded EXCEPT w05 tip moved to ac61b45b4f1a7074ab9c2c549b6c0b5236a12224 (2 commits above merge target b4992d7: 113e778 CA-4 + ac61b45) — merge target unchanged (b4992d7 only).
- w01: exactly 1 commit above merge target 86915888 (the excluded NEXT14 abf6f5d). Merge target unchanged.
- git identity in int6: present.

## Merges landed
- w14 1b77ea779f152e7da286ac0bef2e2df4ef517dc0 -> merge commit 93dd8e1a6ce13839e90b0eb433da54381a30459d (clean)
- w16 d19e91caf2b4e5309a98a2da20dffa8465dc6d13 -> merge commit 0854f92384cde8fb64b636d7715af79c05cd87c4 (clean)
- w15 3bd286ee77fbc5de8ff08e4ddd846ef673bd9350 -> merge commit e005e9461b4709d528e43033502d139907fc1384 (clean; extra_data.rs is w15's)
- w17 a9b429e84343d47716c9e8efb5f1389810c4dfec -> merge commit bfbcda0675d2a786059ab35bb24bf0d25b992319 (KNOWN CONFLICT resolved per brief: add/add on extra_data.rs only; w15 blob 3112734f kept at extra_data.rs, w17 blob d4d7a2b0 placed verbatim at extra_data_net.rs, lib.rs +1 line "pub mod extra_data_net;" — verified w17 module had no other referrers)
- w13 da8c8fe2b5566fe603ea1114d19223ce4f0f04ff -> merge commit 866a3c0aadd7d9e3dd7b7fd48d489924d379315b (clean)
- w24 ae878d02e6396c9317b5dfafbec4865c399b81f6 -> merge commit 636ac5f2a3b9730255de0c70f6432f4d1f182882 (clean)
- w25 51dd050cfc1da50dfbfec704657913e098949a75 -> merge commit d292929171d82747b890908fbf5e39c0862745ba (clean)
- w26 6748c185006ac082bf38f3fb7af4b580c86876cc -> merge commit 501f6a5bc98f62370f1a9a2cf3c321e45c5aa7b9 (conflict only in fo3_physics/src/lib.rs registrations: HEAD geometry_mesh vs w26 mopp — resolved as additive union, both kept)
- w29 2dbba22936865b2dea4bfab9652f830d7f16ca3a -> merge commit dfd771091c52d654ab57bc5dc9bd8456c2a6d742 (conflict only in fo3_gamebryo_core/src/lib.rs registrations: HEAD scene_graph vs w29 geometry+skin_partition — additive union, all kept)
- NOTE: during the w29 conflict the batch loop also invoked merges for w21/w23/w08/w30; git refused them (merge already in progress) — they did NOT merge and are being redone one at a time.
- w21 1aedccfd8b876613cbee14960d7fc1684a88ef25 -> merge commit 24670a6cb4fd46ef4bff7736ede0fba8dbf36b38 (clean, redo)
- w23 b835b87677fe28fdea79386f1707973d172a965b -> merge commit 656df06a0db36f9d2068e0d467756dede657979e (conflict only in fo3_physics/src/lib.rs registrations: HEAD geometry_mesh+mopp vs w23 refr_runtime — additive union, all kept)
- w08 3d05053a38542e47386b02a9362c0ef4f70cc0dd -> merge commit c5783f6d9c1cb6ef8ca894cd46c7ce7902140dab (clean, redo)
- w30 e9cf7ad2231ec81d9f5611c20bd92280b8f0bf9f -> merge commit d909cd874559eda452ea82da718b89948fc1fd0b (clean, redo)
- w18 797d85e68039b10d505bbe4338f7bed7ed3caf52 -> merge commit 4adac3dcb975c78777a776eb9cf50a1a24541c83 (clean)
- w19 5b668906231f5ad0835dc2675cc758d5c20e4b11 -> merge commit 5e266f2eba0b5b0bdc3a553fe3d9bd2c77a8a925 (conflict only in fo3_render/src/lib.rs registrations: HEAD controller_manager vs w19 controller_sequence — additive union)
- w20 16ae7d7431e1219d8c5937da2b4afa800895e477 -> merge commit 3925a05d7e6632c407edcd3960f433c227502f27 (conflict only in fo3_render/src/lib.rs: pub mod image_space_manager auto-merged; pub use blocks shadow_scene (HEAD) vs image_space_manager (w20) shared one closing "};" — resolved as additive union by closing shadow_scene block with its own "};" then keeping w20 block + shared closer; verified both blocks syntactically closed in committed file)
- w22 12e318e6f57f8051a4e88a4b11d14d0c7a6f60cd -> merge commit fbb1fd37b0964f2f3f78d9de62adac3c6456bb7f (clean)
- w28 796eb304558be4ea922f71b5a51bdd9cf43d201b -> merge commit d0703306d1afc30cdb48b19b3f76c8e7dc092cb1 (conflict only in fo3_gamebryo_core/src/lib.rs registrations: HEAD extra_data+extra_data_net vs w28 geometry_data+texturing_property — additive union)
- w27 a0b3c9786226dbafa81e0c2e32b7e3b68aa89c87 -> merge commit 43989e1b86318aa69e5bcfd1734ce3e323546068 (clean)
- w01 86915888fb0fa559f27ba8341582382bfeeaf7e9 (CAPPED — NEXT14 abf6f5d excluded) -> merge commit 085e06f121b124177f5ff15f3730ba8b8ae455e2 (clean; NEXT8 duplication in model_component.rs left as-is per brief)
- w05 b4992d7c707afe3a2df775b4d06988ee29d3dc3a (CAPPED — CA-4 113e778 and later ac61b45 excluded) -> merge commit 1721c3147812892ab2ecc41d78ab6e89045ba692 (conflict only in fo3_ui/src/lib.rs: pub mod token_reader vs setting_collection + pub use blocks sharing one closer — additive union; first resolution attempt misplaced the inserted "};" after the SliceTokenStream line, caught on verification and fixed by amending the merge commit, parents intact; final file verified correct. No golden_gen.py conflict occurred.)

## FINAL RESULT (S2-INT-1B, 2026-12-05)
- Integration branch: port/int-20261205 in A:\Project\openfo3-int6
- FINAL HEAD: 1721c3147812892ab2ecc41d78ab6e89045ba692
- Tree clean. port/main untouched (still 2413b32ac513cdb9246e4c3a1eea08acc6cc9bcc).
- 21/21 sources merged, 0 skipped. 21 merge commits, 125 total commits added vs port/main.
- Verified by git merge-base --is-ancestor: all 21 merge targets ARE ancestors of HEAD; excluded commits abf6f5d (w01 NEXT14), 113e778 (w05 CA-4), ac61b45 (w05 later tip) are NOT ancestors.
- No leftover conflict markers in any .rs file at HEAD.
- Conflicts encountered were ALL lib.rs registration/re-export unions (w17 known extra_data add/add per prescription; w26, w29, w23, w19, w28, w20, w05 lib.rs unions). NO semantic conflicts; nothing stopped.
- No cargo run in this lane (per brief — EXE lane builds next).

## Conflicts / notes
- NEXT8 duplication in w01 model_component.rs: pre-existing, leave as-is (per brief).
