# S2-NEXTWAVE-B008-DRAFT — STATUS

Lane: VM draft, bundle B008 (40 files, 80 rows). Branch `nextwave-b008-draft` in
`~/workspace/openfallout3/vm-drafts/b008`, base da77641. Scratch:
`~/workspace/openfallout3/step2-scratch-nextwave-b008/` (rows.tsv = extracted queue rows).
Setup note: BASE has no GitHub origin in its config; origin set to the BASE local path,
matching sibling lane B009's clone. Git identity set (sofia-gros).

## Plan (file list = B008 in queue.tsv; 2 rows each)
Gamebryo nianimation: nirotkey, nitextkeyextradata_noehsc_variant, nitransformcontroller_o2_nood_variant
Gamebryo nicollision: niboundingvolume, nibox, niboxcapsuleintersector, niboxsphereintersector,
  nicapsulecapsuleintersector, nicapsulesphereintersector, nicapsuletriintersector, niunionbv_o2_ob1_noo1_variant
Gamebryo nimain: bspackedadditionalgeometrydata, niglobalstringtable, nimaterial, nipoint3, nirtti,
  nishader (holds: 2 — expected named holds, not drafted), nispecularproperty, nitexturetransform,
  nitribasedgeom_iso_variant, nitribasedgeomdata
Gamebryo niparticle: nipsysairfieldinheritvelocityctlr, nipsysemitterlifespanctlr,
  nipsysemitterplanaranglevarctlr, nipsysfieldattenuationctlr, nipsysinitialrotspeedctlr,
  nipsysmodifierboolctlr_o2_variant
Gamebryo nisystem: nisearchpath
Havok animation: hkaskeletonmapper, hkaskeletonmapperutils, hkaragdollinstance,
  hkaragdollinstance_gs_ehsc_nogs_noehsc_variant, hkadetectragdollpenetration, hkaragdollutils,
  hkaragdollutils_gs_nogs_variant
Havok common: hkrotation, hktransform, hkswepttransformutil, hkmathtypes, hkclassenum

Row accounting: 80 = 78 draftable (77 missing + 1 divergent) + 2 named holds (nishader).
Per-file outcomes, commits and test results appended below as work lands.

## Commits (branch nextwave-b008-draft, base da77641)
- 6fd5f28 animation + collision modules
- 43ed048 main + particle/system modules
- 88b99c7 Havok math + animation modules

## Test status — BLOCKED by environment disk quota
Scoped cargo test under flock attempted 4 times; every attempt failed with
"Disk quota exceeded (os error 122)" writing cargo fingerprint files, before any
B008 code compiled. Verified: dd 5 MiB writes fail with EDQUOT across $HOME while
df shows 44 GB free — a filesystem-level per-user/project quota (openfallout3 tree
is 177 GB across parallel lanes), not this lane's code. RA follow-up: re-run
`cargo test -p fo3_gamebryo_core -p fo3_physics nw_b008` under flock with
CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-nextwave-b008/target once
quota frees, and fix any compile errors in the nw_b008_* modules. Warnings on
touched files: not measurable until a build runs (flagged for RA).

## Per-file outcomes (drafted 2026-12-06)
Implemented (full trace): hkmathtypes.cpp (2), nipoint3.cpp (2), nirtti.cpp ctor row,
  nisearchpath.cpp SetPath row, nipsysemitterlifespanctlr / planaranglevarctlr setter rows,
  nipsysairfieldinheritvelocityctlr SetModValue row, hkaskeletonmapper.cpp ClampAsin row.
Partial-with-explicit-seam (body trace written, unmodelled callees as closures):
  nirotkey.cpp (2), nitransformcontroller (2), nitextkeyextradata (2), niboundingvolume (2),
  nibox (2 via shared color-set save), nicapsulesphere (2), nicapsulecapsule (2),
  niboxcapsule evaluate row, niboxsphere (2), nicapsuletri (2), niglobalstringtable AddString,
  bspackedadditionalgeometrydata (2), nimaterial (2), nirtti construct row,
  nitexturetransform (2), nitribasedgeomdata (2), nispecularproperty (2),
  nitribasedgeom_iso_variant (2), nipsysmodifierboolctlr clone row,
  nipsysfieldattenuationctlr (2), all StrArr GetViewerStrings rows (airfield/lifespan/
  planarangle/initialrotspeed incl. AppendString row + 2 global-address rows),
  nisearchpath ResolveSearchPath row, hkaskeletonmapper check row,
  hkaskeletonmapperutils (2), hkaragdollinstance (2), gs-variant pose-append row,
  hkadetectragdollpenetration (2), hkaragdollutils (2), gs-variant utils (2),
  hkrotation (2), hktransform (2), hkswepttransformutil (2), hkclassenum (2).
Named holds:
  - nishader.cpp (2 rows): pre-named holds per SPEC §4 (SHORT/DELDTOR hold reasons).
  - niunionbv_o2_ob1_noo1_variant.cpp (2 rows): bodies are allocator+ctor chains and a
    texture-attach pipeline over unmodelled types; no faithful element-level draft possible.
  - niglobalstringtable.cpp FindString row (1): Bink playback flow; trace itself is
    garbled/truncated (duplicated nested branch, no return path for all arms).
  - nipsysmodifierboolctlr_o2_variant.cpp Update row (1): ledger trace ends mid-branch
    (no closing ENDIF/RET), body cannot be completed faithfully.
  - hkaragdollinstance_gs variant FUN_00cb26e0 row (1): trace carries only an unrelated
    Dot3 helper fragment; the function body is absent from the ledger.
  - niboxcapsuleintersector.cpp FUN_00eb3a00 row (1): trace references undefined locals
    (s0, k0..k2, in->a/b/c/d) with no definitions; not faithfully writable.
Totals: implemented 10 rows, partial-with-explicit-seam 60 rows, named holds 10 rows
  (incl. nishader 2) = 80.
Modules: fo3_gamebryo_core::{nw_b008_animation, nw_b008_collision, nw_b008_main,
  nw_b008_particle}; fo3_physics::{nw_b008_havok_math, nw_b008_havok_anim}.
