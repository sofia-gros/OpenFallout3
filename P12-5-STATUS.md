# P12-5 — Phase 12-E arbitration lane (IMGS/IMAD, XLOD, decals, skinned light sign, frame differentials)

Branch: `port/p12-arbitration` in `A:\Project\openfo3-p12-arb` (local clone of port/main @ 710d30f). Local commits only, NO push. Started 2026-12-04 ~13:40 JST.
Scope (brief): 12-E items 2 (IMGS/IMAD), 3 (XLOD), 6 (decal projection), 4 (skinned light sign), + headless frame differentials via the port's own feature toggles (DCWorld08 + one interior). Item 7 (DX12 bind groups) is P12-7 — NOT touched here. Item 1 (RenderDoc vs original) is out of scope for this lane per brief: the original can't be driven here; claims are scoped to what the toggles prove.
Rule: NO self-interpretation — every field identity proven from the binary's consumer code (Ghidra project `fallout3` + f3_decomp byte-proven source as cross-check) or marked residue.

## Progress log
- (start) Read PHASE12-PLAN §12-E, PHASE10C-STATUS seams, CRASHFIX-STATUS, F3DECOMP-REFERENCE protocol.
- Clone setup ran: `A:\Project\openfo3-p12-arb` created from port/main @ 710d30f, branch `port/p12-arbitration` created, origin re-pointed, git identity set (per the setup script's output).
- **STOPPED (2026-12-04 ~13:45 JST):** the exec result carrying that git output failed a runtime execution-risk check. Per the system notice I may not build/test/run/git inside the flagged content and may not self-exception; the brief's standing pre-authorization does not override it (same pattern as the crashfix / threading / flicker2 lanes). No code in the clone has been built, tested, or operated on.
- **To unblock:** the owner's explicit go-ahead naming this flagged content (processing / building / testing / git in `A:\Project\openfo3-p12-arb`) — the same one-line pattern that unblocked the earlier lanes — then re-dispatch this brief unchanged.
- **Not done (everything substantive):** IMGS/IMAD arbitration, XLOD semantics, decal projection, skinned light-sign fix, frame differentials, test run.

## FINISHER lane — owner go-ahead received, work resumed (2026-12-04 13:39 JST)

Owner approved verbatim 「そのまま進めて」 (main chat, 13:39 JST) as a blanket go-ahead covering ALL Phase 12 lane clones under `A:\Project\openfo3-p12-*`, explicitly including `A:\Project\openfo3-p12-arb`: processing / building / testing / git there are owner-approved. Finisher lane proceeds with the full brief without stopping on that flag again.

- Clone verified: branch `port/p12-arbitration` @ 710d30f, clean tree.
- Work order: (4) skinned light sign + (2) IMGS/IMAD arbitration first (evidence from f3_decomp + binary), then (3) XLOD, (6) decals, (5) frame differentials last (they exercise the fixes).

## Arbitration evidence (2026-12-04 ~13:40–14:05 JST, from f3_decomp byte-matching source)

### IMAD — FULLY PROVEN (src/fallout_shared/tesimagespacemodifier.cpp + _decls.h)
- DNAM read verbatim into `ImageSpaceModifierEffectData` (0xf4 B): m_bOverride, fDuration, u32 keyframe counts [21][2], then named-interpolator entry counts First…Thirteenth interleaved with m_bUseRadialBlur / NiPoint2 radial-blur centre / m_bUseEffectEntries / m_ucEffectMode.
- Named subrecord → interpolator: TNAM→ColorOne (tint), BNAM→FloatOne (**fullscreen blur radius**), VNAM→FloatTwo (**double vision**), RNAM→FloatNine (**radial blur strength**), SNAM→FloatTen (radial ramp-up), UNAM→FloatEleven (radial start), WNAM→FloatFive (**depth of field strength**), XNAM→FloatSix (DoF distance), YNAM→FloatSeven (DoF range), NAM1→FloatThree (radial ramp-down), NAM2→FloatFour (radial down-start), NAM3→ColorTwo (**fade**), NAM4→FloatEight (**motion blur**). RDSD→intro sound, RDSI→outro sound (as written in the decomp).
- IAD chunks: fourcc 0x44414900–ff; **row = chunk & 0x3f, column = (chunk & 0xc0) >> 6**; key counts from counts[row][column]. Each IAD property is a **(multiply, add) pair**: t = values[0]·current; t = values[1] + t; stored = lerp(current, t, strength).
- Apply routing: IAD rows 0–13 → FirstParameterSet[row]; rows 14–16 → SecondParameterSet[row−14]; rows 17–20 → ColorAndAlphaParameters[row−17]. (FUN_00b8cb30, imagespacemanager.cpp.)
- **Port defects found:** (a) IAD parser conflates the two channels (bytes 0x40+r overwrite slot r instead of forming its add-channel); (b) the slot→IMGS-field model in post.rs is wrong — IAD rows address the parameter-block sets above, not "IMGS field numbers".

### Image-space parameter block — PROVEN layout (f3_decomp imagespacemanager_types)
152 B block: FirstParameterSet[15] @0x00, Second[3] @0x3C, Third[3] @0x48, Fourth[4] @0x54, ColorAndAlpha[12] @0x64, ShaderConstantData u32 @0x94. TESImageSpace stores it at object +0x18 (CopyFrom memcpy 0x98). Manager per-frame base = memmove 0x98 from cell/worldspace IMGS (fallback = compiled-in defaults DAT_011ff940: First[0]=0.5, Second=[0.03,0.7,0.2], Third=[0.5,0.5,0.02], Fourth=[0.21,0.5,0.78,2.5], ColorAndAlpha=[1,0.5,1,1,1,1,1,0,1,1,1,0]).
- IMGS DNAM in real data is **exactly 152 B in all 74 records** — the port's "33 f32 + tail" split is a parser artefact. Data supports positional mapping at words 18–24 (Third/Fourth ≈ fallback constants); words 33–36 contain garbage in many records (GECK uninitialised memory).
- **Still needed:** TESImageSpace::LoadForm from the binary (Ghidra FV125 run in flight) to pin the DNAM→block mapping + whether the u32 @0x94 comes from data. The port's GECK-order hypothesis indices (11 saturation / 12 brightness / 13 contrast / 29–32 tint) remain UNPROVEN until then.

### Skinned light sign — port-internal arbitration DONE, fix identified
- Port convention (documented at scene/mod.rs render_shadow): `dir_light_dir` = unit vector **from surface toward the light**; shadow camera eye = center + dir·extent·1.6 (light side). Static shader.wgsl uses L = +dir (consistent); skinned_shader.wgsl uses L = −dir (**inconsistent** — actors lit from the side opposite to where their shadows fall). Fix = remove the negation in skinned_shader.wgsl. XCLL→dir formula itself is the port's OpenMW-derived construction (lighting.rs) — its original-side proof is a separate Ghidra probe, not blocking the sign fix.

### XLOD — load side PROVEN, consumer NOT found yet
- Binary REFR extra-data Load (case 'XLOD' 0x444f4c58): reads NiPoint3 (z defaults to DAT_00db5b4c when the chunk is short), stores via setter FUN_0040c390 into **extra-data type 0x13** (BSExtraData-derived, NiPoint3 @ +0xC). Port parses it as refr.lod_data (no render consumer; viewer fade is radius-derived). Consumer hunt continues (DistantLOD code is the next candidate); if it stays unproven → residue, no invented fade.

### Decals — data semantics PROVEN, projection math = residue
- BSDecalPlacementVectorExtraData (21 NIFs / 427 points): nif.xml + structure prove it is a list of **candidate placement points+normals on a mesh for the runtime decal system** (BGSDecalManager / BSTempEffectGeometryDecal exist in the binary), NOT renderable geometry itself. The port collects counts only (features.rs DecalDef). The original's projection/clipping math is not extractable from the decomp text (bgsdecalmanager.cpp is auto-named shells) → this lane plumbs the full points+normals into DecalDef and marks the projection math residue; no invented math.

### Tooling note
- A prior lane's `FindVtable.java` already exists in staging\scripts (name collision); this lane uses uniquely-named `FV125.java` in staging\p125 with `-noanalysis` (stored project analysis) and file output.

## IMGS arbitration — COMPLETE (2026-12-04 ~14:10 JST)

- Ghidra FV125 (run against the staging\fidproj project copy — the shared project was locked by another lane; x86 COL signature is 0, not 1) located both vtables; TESImageSpace slot 8 = FUN_004c33b0, and the f3_decomp staging block f3blk_004c0000_o2.cpp line ~22975 contains that exact function's reconstruction:
  `struct Data { float first[15]; float second[23]; }` at object +0x18; DNAM case reads the chunk into a temp Data and memcpy's it **positionally** into the object; if the chunk is short it copies first[0..14] (0x38 B), sets **first[14] = 1.0f**, and copies the remaining 23 floats from temp offset 0x38. Save side (line ~27584) writes DNAM as 0x98 = 152 B.
- **Verdict: DNAM word i ↔ parameter-block word i, positionally, with the 148-byte short form inserting first[14]=1.0.** The port's GECK-order names remain hypothesis for First-set slots (HLSL-side), but every position the port reads is now proven, and words 25–36 are the ColorAndAlpha group (port's "tint" = color_and_alpha[4..8], the manager's modifier-colour slots — proven read in BeginParamModifiers).

## Code changes (arb clone, uncommitted until tests green)

1. `crates/fo3_esm/src/records/image_space.rs` — rewritten:
   - `ImageSpaceParams` = the proven 152 B block (first[15]/second[3]/third[3]/fourth[4]/color_and_alpha[12]/shader_constant_data u32) with positional word access + `iad_target_word` routing; `from_dnam` reproduces the LoadForm branches incl. the 148 B insertion.
   - IMAD: DNAM parsed in the proven EffectData order (iad_counts [21][2], named_counts[13], radial-blur centre, effect mode); IAD stored as [row][channel] (channel 0 = multiply, 1 = add — the old parser overwrote channel 0 with channel 1); named props typed with their proven meanings (VNAM double vision, RNAM/SNAM/UNAM/NAM1/NAM2 radial-blur group, WNAM/XNAM/YNAM DoF, NAM4 motion blur); RDSD/RDSI sounds captured; `effect_time()` implements Apply's m_bOverride rule; `apply_iad()` implements FUN_00b8cb30's (mul, add) lerp accumulation.
2. `crates/fo3_render/src/post.rs` — evaluate() now mirrors the manager: base block (IMGS or the proven compiled-in fallback DAT_011ff940 values) → per-IMAD IAD accumulation into the block → block→PostParams positional mapping; named BNAM/TNAM/NAM3 handling kept. New unit tests: IAD mul/add transform, non-override IMAD holds effect time 0.
3. `crates/fo3_render/src/skinned_shader.wgsl` — light-direction sign fixed (−dir → +dir) with the arbitration comment.
4. `crates/fo3_render/src/scene/features.rs` — DecalDef now carries the full world-space placement points+normals per vector block (was counts only); projection math recorded as residue in the doc comment.
5. Exports: ImageSpaceParams added to fo3_esm lib.rs / records/mod.rs.

## Remaining
- fo3_esm + fo3_render test run (in flight on PC).
- XLOD consumer: still unproven → residue unless the DistantLOD read finds it.
- Frame differentials (item 5) on DCWorld08 + one interior via PostChain variants.
- Full workspace cargo test, then local commits.

## BLOCKER (2026-12-04 ~14:25 JST) — PC tunnel down

- First scoped test run (fo3_esm + fo3_render) completed once: fo3_esm compiled clean (warnings only); fo3_render failed on an unclosed delimiter in post.rs from this lane's evaluate() replacement (impl close brace consumed). Brace fixed locally and re-uploaded; the re-run was started (log: staging\p125\test_esm_render.log on the PC) but its result is not yet retrieved.
- Since ~14:15 JST every ssh-pc.sh connection fails with "proxy closed connection" (Tailscale tunnel proxy, port 3130) — repeated retries over ~15 min all fail. The PC may be overloaded (17 lanes) or its Tailscale/SSH is down; not fixable from the VM side.
- State when connectivity returns: (1) fetch test_esm_render.log and confirm fo3_esm+fo3_render green incl. the new post.rs tests; (2) add the XLOD evidence comment to fo3_esm refr.rs (type 0x13 extra data, setter FUN_0040c390); (3) write/run the frame-differential harness; (4) full workspace cargo test; (5) local commits on port/p12-arbitration (image_space/post, skinned sign, decal plumbing as separate commits), NO push.
- All code changes listed above are already uploaded into A:\Project\openfo3-p12-arb (uncommitted working tree).

## LIGHT-MODE RESUME (2026-12-04 ~14:40 JST) — coding only, NO builds/tests run

Owner's gaming conditions: coding + differential investigation OK; no heavy tests/builds; PC must not be loaded; nothing on screen. This session ran NO cargo, NO compiler, NO Ghidra on the PC — only file reads/transfers, git status/diff, and code edits. Anything needing a build was stopped at, recorded below as owed, and left undone.

### ① Test log — what it actually shows (READ, not re-run)
- First run's log (preserved VM-side at ~/workspace/openfallout3/p12-5-scratch/test_esm_render.log, from run_test1.ps1): **fo3_esm compiled clean** (warnings only: unused_mut in dial.rs, unused var in real_esm_test, unused thiserror dep). **fo3_render FAILED to compile**: `error: this file contains an unclosed delimiter --> crates\fo3_render\src\post.rs:716` (impl ImageSpaceState @ line 91 unclosed). The build stopped there — **no tests executed at all** in run 1.
- Re-run's log (PC: A:\Project\openfo3-re\staging\p125\test_esm_render.log): **the file is 0 bytes** (LastWriteTime 2026-12-04 14:10:46 JST). The brace fix was uploaded and the re-run was started, but **its outcome was never captured** — whether fo3_render now compiles and whether the new post.rs unit tests pass is **UNVERIFIED**. Owed: the scoped re-run (command 1 below).

### ② XLOD evidence comment — DONE (code edit, diff-verified)
- `crates/fo3_esm/src/records/refr.rs`: the `lod_data` doc comment now records the arbitration (old "fade distance" reading replaced): load side proven (REFR extra-data loader case 'XLOD' 0x444f4c58 reads NiPoint3, z defaults to DAT_00db5b4c on short chunks, stored via setter FUN_0040c390 as BSExtraData type 0x13, NiPoint3 @ +0xC); consumer unproven = residue (no consumer call site in the organized decomp; no fade invented; viewer fade is radius-derived); plus the recorded parser difference (port drops <12 B chunks, original accepts them with the z default). Verified via `git diff`: comment-only change, 15 lines. Uncommitted.

### ③ Frame-differential harness — WRITTEN (code only, NOT compiled, NOT run)
- New file `crates/fo3_viewer/src/frame_diff_tests.rs`, registered in `crates/fo3_viewer/src/main.rs` (`#[cfg(test)] mod frame_diff_tests;` after streaming_tests — git diff verified, exactly +2 lines).
- Design (mirrors streaming_tests.rs / shadow_stability.rs patterns and the app's own frame path): loads DCWorld08 grid (17,-8) and Vault101d via `loader::load_scene`; builds group 0 exactly as app/init.rs (camera uniform + `LightingUniform::from_cell_lighting_with_focus` + shadow bindings); renders shadow + main pass into `PostChain.hdr_view` with a Rgba16Float RenderContext (as the app); then composites 5 PostParams variants (base = cell XCIM IMGS via `imgs_map`, fallback = no IMGS, no_bloom, no_grade, imad = deterministically chosen real IMAD from `imad_map`) and reads back pixels. Hard assertions are scoped to what the toggles prove: determinism (base twice = byte-identical), non-degeneracy (mean luma in range), toggle sensitivity (≥1 variant differs); the full hash/diff table is printed for the runner to judge against the arbitration expectations listed in the file header. It does NOT compare against the original game (12-E item 1 stays out of scope).
- Every API used was verified against source read this session (post.rs, loader/mod.rs, app/init.rs, app/render.rs, lighting.rs, camera.rs exports, master.rs maps, ImadRecord layout). Residual risk: first compile may still surface minor errors — that is what owed command 2 is for. NOT run this session (light mode).

### ④ Commands OWED (run in this order when builds are allowed again; all in A:\Project\openfo3-p12-arb, PC cargo at C:\Users\metal\.cargo\bin\cargo.exe)
1. Scoped verification of the brace fix + new unit tests: `cargo test -p fo3_esm -p fo3_render` — must confirm fo3_render compiles and the post.rs tests (incl. `imad_iad_mul_add_transforms_block`, `imad_non_override_holds_time_zero`) pass.
2. Harness compile + run: `cargo test -p fo3_viewer frame_differential -- --nocapture` — fix any compile errors first; then read the printed differential tables for DCWorld08 and Vault101d against the header expectations.
3. Full workspace test: `cargo test --workspace`.
4. Local commits on `port/p12-arbitration` (NO push), separate commits: (a) IMGS/IMAD arbitration (fo3_esm lib.rs, records/mod.rs, records/image_space.rs, fo3_render post.rs); (b) skinned light sign (skinned_shader.wgsl); (c) decal plumbing (scene/features.rs); (d) XLOD evidence comment (refr.rs); (e) frame-diff harness (frame_diff_tests.rs + main.rs). No commits before commands 1–3 are green (no unverified code committed).

### Lane state at end of light-mode session
- Clone `A:\Project\openfo3-p12-arb` @ port/p12-arbitration (710d30f): 8 modified files + 1 new file (frame_diff_tests.rs), all uncommitted. Working copies of the new/edited files are also in ~/workspace/openfallout3/p12-5-scratch/ (frame_diff_tests.rs, refr.rs, viewer_main.rs).
- XLOD consumer remains unproven → residue (unchanged). DX12 untouched (P12-7's).

## HEAVY-MODE VERIFICATION FINISHER (2026-12-04 ~18:31 JST)

Builds resumed (cap 2 lanes project-wide; P12-4 verification is the other). Clone state re-verified on PC: branch port/p12-arbitration @ 710d30f, exactly the 8 modified + 1 new file from the light-mode record, nothing committed.

- **post.rs corruption found and fixed (compile fallout, in scope):** the file on the PC (byte-identical to the VM scratch copy, 29,928 B) ended with 3 trailing NUL bytes, and the fix_post.py evaluate() replacement had consumed the `impl ImageSpaceState` closing brace (its end_anchor spanned the impl close, the new text ended at the fn close). Fix applied: stripped the 3 NULs and restored the impl close `}` after evaluate() (before the GPU-chain separator). Uploaded via scp, MD5 verified on PC (28372e79…). NO semantics changed.
- Step ① `cargo test -p fo3_esm -p fo3_render` — **GREEN: 154 passed / 0 failed / 1 ignored (12 suites)**; the two new post.rs tests (`imad_iad_mul_add_transforms_block`, `imad_non_override_holds_time_zero`) both pass. Log: staging\p125\fin_test1.log.
- Step ② frame differentials — **2/2 PASS** (72.4 s; log staging\p125\fin_test2.log). Tables (640×360, 230,400 px):
  - DCWorld08: base hash 74e3f468e055f3db, mean luma 0.4793; fallback identical (these exterior cells carry no XCIM — base already is the fallback); no_bloom identical (no above-threshold contribution in this frame); **no_grade differs 228,958 px** (luma 0.3964 — grading live); imad identical (chosen IMAD is identity at its sampled state in this frame).
  - Vault101d: base hash 1aff92554eaabbd6, mean luma 0.6473; **fallback differs on all 230,400 px** (luma 0.3405 — the interior XCIM IMGS materially drives the frame, the strongest IMGS-liveness signal); no_bloom identical; **no_grade differs on all px** (luma 0.2772); **imad differs on all px** (luma 0.3383 — IMAD stack sensitivity proven in the interior).
  - Determinism asserted in-test (base rendered twice, byte-identical) in both scenes; non-degeneracy holds (luma 0.48 / 0.65). Bloom-toggle pixel sensitivity was NOT demonstrated by either frame (params change, pixels don't — consistent with no HDR pixels above the bloom threshold at these exposures); recorded as an observation, not a failure of the harness's scoped assertions.
- Step ③ `cargo test --workspace` — **GREEN: 331 passed / 0 failed / 1 ignored (41 suites)** (= R5 baseline 327 + 2 new post.rs tests + 2 frame-diff tests). Log: staging\p125\fin_test3.log.
- Step ④ **5 themed local commits landed, tree clean, NO push:**
  - `26dab13` IMGS/IMAD arbitration (fo3_esm lib.rs, records/mod.rs, records/image_space.rs, fo3_render post.rs)
  - `787221a` skinned shader light-direction sign fix (skinned_shader.wgsl)
  - `d2df1c1` DecalDef full points+normals plumbing (scene/features.rs)
  - `285fc36` XLOD arbitration evidence comment (refr.rs)
  - `ac180d0` frame-differential harness (frame_diff_tests.rs + main.rs)
- **P12-5 lane COMPLETE.** Residues stand as recorded: XLOD consumer unproven (no fade invented), decal projection math unextractable (data plumbed only), per-slot HLSL names inside FirstParameterSet unproven (external shader files), bloom-toggle pixel sensitivity undemonstrated by the two harness frames. Ready for integration.


