# S2-REHOME-BESPOKE-5-XD — STATUS

Lane: S2-REHOME-BESPOKE-5-XD-IMPL (PC implementation, OpenFallout3 STEP 2)
Scope: ONE row only — ledger-S001 L590 (extra_data, type 113 payload dword 0, or 0 if absent), re-homed from the w27 basis onto the int6 lineage.
Target file ONLY: crates/fo3_gamebryo_core/src/extra_data.rs. No ledger edits. Local commit only — no push, no GitHub writes.
Worktree: A:\Project\openfo3-s2-w54, branch port/s2-w54, base = int6 HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (STOP if different at clone time).

## The trap + chosen route (from S2-REHOME-BESPOKE-5-ANALYSIS §2 / §6.2)
- int6's type 113 is `ExtraOcclusionPlane { plane }` with typed getters (`get_extra_occlusion_plane`) and a setter, but int6's `payload_dword_at` has NO `ExtraOcclusionPlane` arm. Carrying the w27 body `field_dword_or_zero(113, …)` verbatim would silently return 0 for present entries.
- CHOSEN ROUTE (analysis-recommended, class A re-expression): new wrapper `ExtraDataList::field_for_type_113_at_dword_0() -> u32` with body `match self.get_extra_occlusion_plane() { Some(v) => v.plane, None => 0 }`. `plane` is provably the +0xC payload dword via the landed setter (`set_occlusion_plane`).
- The class-B alternative (additive `payload_dword_at` arm + verbatim carry) is NOT taken unless route A proves impossible; any deviation will be recorded prominently here for the RA.

## Baseline / expected
- Baseline @ base: cargo test -p fo3_gamebryo_core = **278 passed / 0 failed** (to be re-verified on this worktree before editing).
- Post-edit expected: **279 passed / 0 failed** (+1 test). Stated here BEFORE the post-edit run.
- The adapted test must pin BOTH: present case (returns the plane dword — the case the verbatim-carry trap would break) and absent case (0).

## Stage log
- [ ] Stage 0: status file written; analysis + GEN-B5 + RA-B5 records read.
- [x] Stage 0: status file written; analysis + GEN-B5 + RA-B5 records read.
- [x] Stage 1: worktree created — `git clone --local` of A:\Project\openfo3-int6, HEAD verified == 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 at clone time, branch port/s2-w54, git identity sofia-gros <sofiagros4@gmail.com> set. Collision re-verify against the actual base file: `field_for_type_113` — ZERO hits on int6 (no wrapper, no test); `get_extra_occlusion_plane` present @4228, setter `set_occlusion_plane` @5154, `ExtraOcclusionPlane::new` present; `payload_dword_at` has no ExtraOcclusionPlane arm (trap confirmed live). w27 originals fetched @ f63768e: wrapper body `field_dword_or_zero(113, PAYLOAD_OFFSET)` (NOT carried — trap), test `field_for_type_113_defaults_to_zero` plants a generic entry with value 0xABCD (adapted plant: typed `ExtraOcclusionPlane` entry).
- [x] Stage 2: baseline test run on w54 (log A:\tmp\s2t-w54-baseline.log): **278 passed / 0 failed** — matches the stated baseline exactly.
- [x] Stage 3: wrapper + adapted test added via route A. PC `git diff` verified: extra_data.rs only, +16/−0, purely additive — new wrapper `field_for_type_113_at_dword_0` (body: `match self.get_extra_occlusion_plane() { Some(v) => v.plane, None => 0 }`, placed after the type-112 wrapper) + new test `field_for_type_113_defaults_to_zero` in `rehome_bespoke_xd_tests` (absent → 0; plant `ExtraData::ExtraOcclusionPlane(ExtraOcclusionPlane::new(0xABCD))` → 0xABCD). No existing body/arm/struct/test modified; no decompiler identifiers or canon addresses in code/comments/tests. The w27 verbatim body was NOT carried (trap avoided); class-B route not needed.
- [x] Stage 4: post-edit test run (log A:\tmp\s2t-w54-post.log): **279 passed / 0 failed** — exactly the expected count; new test `extra_data::rehome_bespoke_xd_tests::field_for_type_113_defaults_to_zero ... ok` confirmed in the log.
- [x] Stage 5: process-list check immediately before committing — running cargo/rustc processes all belong to another lane's target dir A:\tmp\s2t-w53 (fo3_gamebryo_core + fo3_combat); NONE against w54 / A:\tmp\s2t-w54. Committed; tree clean after commit.

## COMMIT (recorded immediately after commit, Improvement #19)
- Commit: **2dd77e6a070cf041de74f89da0e50ab5210eedd3** on port/s2-w54, based on int6 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5. Local only, no push.
- Row re-homed (1): ledger-S001 L590 — extra_data.rs, `ExtraDataList::field_for_type_113_at_dword_0() -> u32`, route A re-expression on the typed getter `get_extra_occlusion_plane()` (`Some(v) => v.plane, None => 0`); `plane` is the +0xC payload dword per the landed setter evidence. The trap was avoided: the w27 body `field_dword_or_zero(113, …)` was NOT carried (int6 `payload_dword_at` has no ExtraOcclusionPlane arm — it would have returned 0 for present entries). Class-B alternative not taken; no deviation for the RA to note beyond the §6.2 route-A check.
- Diff: extra_data.rs only, +16/−0 (1 wrapper + 1 test), no existing body/arm/struct/test modified. No ledger edits.
- Tests: baseline 278/0 (A:\tmp\s2t-w54-baseline.log) → post-edit 279/0 (A:\tmp\s2t-w54-post.log). The adapted test pins both cases: absent → 0, present (typed ExtraOcclusionPlane entry, 0xABCD) → 0xABCD — the present case is exactly what the verbatim-carry trap would have broken.

Flags: none. No tool result was flagged. All PC work windowless via ssh-pc.sh; scp options inline+quoted; no key material touched.
