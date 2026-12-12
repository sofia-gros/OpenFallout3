# S2-W2-PARTICLE lane status
- Started 2026-12-04 23:44 JST. Worktree A:\Project\openfo3-s2-w27 @ 2413b32 (verified).
- Canon: nipsysemitterctlr.cpp (3 div / 34 missing / 2 modernization),
  nipsysmeshemitter.cpp (8 div / 21 missing), niparticlesystem.cpp
  (2 div / 23 missing). Ledger: audit/chunks/ledger-G072.tsv.
- Canon constants verified from decomp: DAT_01015f5c = DAT_010241b0 =
  -3.402823466e+38 (time sentinel); DAT_01029790 = 32767.0; DAT_01011588 = 0.5;
  DAT_01016ff0 = 1.5; DAT_01017718 = 1/3.
  UNPROVEN (Ghidra memory image not mappable from on-disk exe sections):
  DAT_011ae75c per-interval cap, DAT_01017a40 phase-random range,
  DAT_01096324 manager time, controller-ID strings DAT_011ae754/758.
- Step: writing particle_system.rs.
- DONE 2026-12-05 ~00:35 JST: commit b05de92 on port/s2-w27 (local only).
  Files: new fo3_render particle_system.rs + particle_mesh_emitter.rs;
  edited fo3_render particles.rs / scene/features.rs / lib.rs and
  fo3_nif blocks/particles.rs (canon is_equal set).
  VM-side cargo check (standalone harness, flock): new modules +
  particles.rs type-check clean. Full fo3_render check not possible on
  VM (ddsfile not in registry cache) -> verification queue.
  Unproven/blocked: DAT_011ae75c cap value (u16::MAX placeholder),
  DAT_01017a40 phase range (2PI assumed), DAT_01096324 manager time
  (0.0 assumed), controller-ID strings "Birth Rate"/"Emitter Active"
  (from Gamebryo convention; binary memory image not mappable from the
  on-disk exe sections), FUN_00a36250 scaled-time helper reconstructed
  from call-site semantics, EmitterAccessor::SkinVertex partition
  variant shares the free SkinVertex accumulation (no separate trace),
  FUN_004a3760 3-arg form read as add-scaled.
