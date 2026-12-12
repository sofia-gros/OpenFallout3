# S2-SYNTAX-B4-FIX — Fix 8 NiPSys IsEqual rows (SYNTAX-RECHECK class B4)

- Lane: S2-SYNTAX-B4-FIX. Date: 2026-12-05. PC implementation lane via ssh-pc.sh.
- Status: STARTED — read both RA records (B4A rows 1-4, B4B rows 5-8).
- Scope: 8 structs in fo3_nif/src/blocks/particles.rs: GrowFadeModifier, PlanarCollider, ColliderManager, BombModifier, GravityModifier, BoxEmitter, AgeDeathModifier, Collider.
- Plan: verify int6 @0865b66 lineage matches RA shape; baseline fo3_nif tests; add explicit is_equal per row exact canon sequence; route equality through it; tests; commit local only.
- Pre-stated expected delta: TBD after inspecting port signatures (recursive links need resolver pattern — inspect how EmitterCore etc do it).
- FLAG NOTE (2026-12-05): a tool result carrying this project's own git/clone output was flagged by an execution-risk check. Per owner pre-authorization in the brief (standing instruction 2026-11-26), noted here and CONTINUING.
- Lineage CONFIRMED: int6 @ 0865b66c5718b03d8a08e8b45982f57b573be767, crates/fo3_nif/src/blocks/particles.rs is byte-identical to B4A's audited snapshot (sha256 59a3b427...), inherent NiPSysModifier::is_equal at line 341, derived PartialEq on all 8 structs, MeshEmitter resolver-callback pattern present. Worktree: A:\Project\openfo3-s2-w57 created by local clone from openfo3-int6 @0865b66.
- Telemetry start: RAM free ~23.7 GB / 33.5 GB total; GPU 1105 MiB / 8188 MiB, 6%; A: free ~81 GB, C: free ~34.9 GB (both >= 30 GB floors).
- Worktree ready: branch port/s2-w57, git identity sofia-gros <sofiagros4@gmail.com>, origin re-pointed to the same GitHub URL as int6's origin. Local commits only.
- BASELINE (before edits): cargo test -p fo3_nif EXIT=0 — 110 passed / 0 failed (+0 doc-tests).
- PRE-STATED EXPECTED DELTA: +8 new test functions (one per struct) in a new #[cfg(test)] module in particles.rs, each asserting: identical pair equal; differing target still equal (where a modifier base exists); distinct-index-but-resolver-equal linked pair equal; presence mismatch unequal; presence-only link with different present indices equal (BoxEmitter emitter_object, Collider parent/manager); Collider differing collider_object still equal (never compared); a differing scalar unequal. Expected post-edit: 118 passed / 0 failed.
- Design: follow the existing NiPSysMeshEmitter pattern — inherent is_equal; links that need resolved sub-object equality take a &dyn Fn(i32, i32) -> bool resolver; presence = index >= 0 (link -1 is absent, as in NiPSysCylinderEmitter / MeshEmitter). A private linked_is_equal helper implements presence-match + resolver-only-when-both-present. Derived PartialEq is kept, exactly as the existing correct-pattern structs (NiPSysModifier / EmitterCore / Cylinder / Mesh) keep it; the inherent is_equal is the canonical equality route.
- DONE — COMMITTED: 3308d7c on port/s2-w57 (parent 0865b66), 1 file (crates/fo3_nif/src/blocks/particles.rs), +386 insertions, 0 deletions, clean tree after commit. Local only, no push.
- Per-row implementation (canon order per RA record):
  1. GrowFadeModifier: modifier.is_equal (target excluded) -> grow_time -> grow_generation -> fade_time -> base_scale -> fade_generation (canon order, base_scale before fade_generation).
  2. PlanarCollider: collider base (see row 8) -> collider_object presence+resolver -> width -> height -> x_axis -> y_axis.
  3. ColliderManager: modifier.is_equal -> first collider presence+resolver only.
  4. BombModifier: modifier.is_equal -> bomb_object presence+resolver -> bomb_axis -> decay -> delta_v -> decay_type -> symmetry_type.
  5. GravityModifier: modifier.is_equal -> gravity_object presence+resolver -> gravity_axis -> decay -> strength -> force_type -> turbulence -> turbulence_scale -> world_aligned.
  6. BoxEmitter: core.is_equal (target excluded) -> emitter_object PRESENCE ONLY -> width -> height -> depth.
  7. AgeDeathModifier: modifier.is_equal -> spawn_on_death -> spawn_modifier presence+resolver.
  8. Collider: bounce -> spawn_on_collide -> die_on_collide -> spawn_modifier presence+resolver -> parent (manager) PRESENCE ONLY -> next_collider presence+resolver; collider_object NOT compared.
- TESTS: baseline 110 passed / 0 failed; post-edit 118 passed / 0 failed — exactly the pre-stated +8 delta (one new test per struct, all 8 named is_equal tests ok). Warnings identical to baseline (none from particles.rs). rustfmt --check on particles.rs: only the 4 pre-existing blend-section diffs remain (same 4 as baseline, shifted); all added code is rustfmt-clean. Package-level cargo fmt --check fails on pre-existing lib.rs re-export formatting (unchanged by this lane).
- Telemetry end: A: free ~77.8 GB, C: free ~34.9 GB (floors held); RAM free ~23.4 GB mid-run.
- No ledger TSV edited. No element left unimplemented.
