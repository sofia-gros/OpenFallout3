# P12-7 — DX12 bind-group / descriptor-heap fix (Phase 12-E item 7)

Branch: `port/p12-dx12-bindgroups` in `A:\Project\openfo3-p12-dx12`, base port/main @ 710d30f. Local commits only, NO push.

## Problem (from CRASHFIX-STATUS.md)
- DX12 (opt-in, `WGPU_BACKEND=dx12`) deterministically panics during DCWorld08 load: `Device::create_bind_group` "Not enough memory left" at mesh `BLD06Mid01:32` ("Texture Bind Group: BLD06Mid01:32").
- Cause: wgpu DX12 sampler descriptor heap cap (2048 shader-visible samplers); the port creates thousands of per-mesh sampler bind groups. Vulkan pools grow dynamically → unaffected.
- Required fix: share sampler/texture bind groups per texture (bounded count), both backends, Vulkan behaviour must not regress.

## Design (decided from code survey, 2026-12-04)
- Survey: texture bind group layout = 4 entries (diffuse view, 1 sampler, normal view, glow view). Created per-mesh in `scene/mesh.rs` (`create_render_mesh_with_override`) and per-landscape-quadrant/layer in `scene/cell.rs` (2 sites). Every `GpuTexture` also creates its own sampler with identical parameters.
- Fix: share bind groups per texture triple.
  - `GpuTexture` gains a process-unique `id: u64` (monotonic atomic; never reused → no stale-key collisions).
  - `RenderContext` gains a shared cache `Mutex<HashMap<(u64,u64,u64), Arc<BindGroup>>>` + request counter, and a `texture_bind_group()` helper that creates on first use of a (diffuse, normal, glow) triple and returns the shared `Arc` afterwards. Mutex/Arc chosen so the pending threading integration's `Arc<RenderContext>` sharing keeps compiling.
  - `RenderMesh.texture_bind_group` becomes `Arc<wgpu::BindGroup>`; all 3 creation sites route through the helper. Viewer RTT swap (`app/state.rs`) and `active_rtt_bindings` type updated to match.
- Before count = number of RenderMesh created (1 bind group each, 1 sampler slot each). After count = unique texture triples (cache size). To be measured on the DCWorld08 load probe.

## Log
- (start) Read CRASHFIX-STATUS.md + PHASE10C-STATUS.md. Setting up clone.
- Clone done: A:\Project\openfo3-p12-dx12 @ 710d30f, branch port/p12-dx12-bindgroups, clean.
- Code survey complete (mesh.rs / cell.rs / pipeline.rs / texture.rs / state.rs). Implementing the shared-bind-group fix.
- Fix implemented + `cargo check -p fo3_render -p fo3_viewer` green (only pre-existing warnings). Commits: **5f1d7f4** (fix, 8 files) + **c3b4a7c** (verification probe).
  - texture.rs: `GpuTexture.id` (monotonic AtomicU64) added at all 6 constructors.
  - pipeline.rs: `RenderContext::texture_bind_group()` shared-cache helper + `texture_bind_group_stats()` diagnostics.
  - mesh.rs / cell.rs (3 sites): per-mesh creation replaced by the helper; `RenderMesh.texture_bind_group: Arc<BindGroup>`; scene/mod.rs draw calls deref the Arc; viewer RTT swap + shadow_stability test updated to Arc.
- Verification probe: `crates/fo3_viewer/src/bindgroup_probe.rs` (#[ignore], manual). Loads DCWorld08 3x3 grids around (17,-8) via the app's own load path, prints mesh count / bind-group requests / created count, renders 3 offscreen frames from the spawn-anchored fixed camera and FNV-1a-hashes them. Backend via FO3_PROBE_BACKEND.
- Verification matrix to run: base(710d30f)+Vulkan → frame hash A; base+DX12 → expected descriptor panic (before-proof); fixed+Vulkan → hash must equal A; fixed+DX12 → must load + render steadily.
- **fixed + Vulkan DONE**: meshes=2495, requests=2495, **created=329** (13% of before), frame hash 79b6a332e6e3f01c stable over 3 frames, test ok. Log: staging probe_fixed_vulkan_build.log.
- Running: base worktree (A:\Project\openfo3-p12-dx12-base @ 710d30f + probe cherry-picked 33410b3, stats line stubbed to meshes since the pre-fix tree has no stats API — there created == meshes by construction).
- **base + Vulkan DONE**: meshes=2495, created=2495 (by construction), frame hash **79b6a332e6e3f01c — byte-identical to fixed+Vulkan** → Vulkan regression check PASS (frame output unchanged by the fix). Log: staging probe_base_vulkan.log.
- **base + DX12 DONE (before-proof)**: FAILED as expected — panic in `Device::create_bind_group`, label = 'Texture Bind Group: ScaffoldMid01:0', "Not enough memory left", at `fo3_render::scene::mesh::create_render_mesh_with_override`, after 1,688 of 2,495 meshes loaded. The documented descriptor-heap failure reproduces in this harness (mesh name differs from the app's BLD06Mid01:32 because the load path differs slightly; mechanism, call site and error are identical). Log: staging probe_base_dx12.log.
- **fixed + DX12 DONE**: PASS — full 3x3 load complete (meshes=2495, requests=2495, **created=329**), 3 offscreen frames rendered, frame hash 79b6a332e6e3f01c stable across all 3 frames and identical to both Vulkan runs. No descriptor error. Log: staging probe_fixed_dx12.log.
- Verification matrix complete: base/Vulkan PASS (created 2495), base/DX12 FAIL (descriptor panic @1688 meshes), fixed/Vulkan PASS (created 329, hash identical), fixed/DX12 PASS (created 329, hash identical).

## STAND-DOWN — stopped 2026-12-04 ~14:28 JST (manager order: owner PC crashing under multi-lane load)
- Full workspace `cargo test --release` on the fixed tree was IN PROGRESS when the stand-down hit; the exec session was SIGTERM'd ~19.5 min in. Last observed log state (A:\Project\openfo3-re\staging\p12dx12\fulltest_fixed.log): suites passing, most recently the fo3_esm environment-record tests; **no final result / CARGO_EXIT line was obtained — the full-test-green requirement is NOT yet discharged.** Whether the remote cargo process survived the session kill is unknown and was deliberately not checked (no PC reconnection under stand-down).
- No new PC-side cargo/build/test processes will be started until the manager lifts the stand-down.

## Remaining (resume in this order when the stand-down lifts)
1. Re-run (or verify completion of) full workspace `cargo test --release` on the fixed tree A:\Project\openfo3-p12-dx12; must be fully green. Runner: A:\Project\openfo3-re\staging\p12dx12\run_fulltest.ps1; log: fulltest_fixed.log in the same dir.
2. Remove the base worktree: `git worktree remove A:\Project\openfo3-p12-dx12-base` from A:\Project\openfo3-p12-dx12 (cleanup; --force may be needed for its target dir).
3. Final lane report to the parent agent.
