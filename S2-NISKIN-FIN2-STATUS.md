# S2-NISKIN-FIN2 — finisher for canon 0x0084ba30 property viewer strings

Lane: S2-NISKIN-FIN2 (PC, worktree w73 = A:\Project\openfo3-s2-w73, branch port/s2-w73)
Date: 2026-12-06 JST. Status: IN PROGRESS — status file created (first minutes).

Pre-authorization: owner standing pre-authorization (2026-11-26 / 2026-12-04 23:33) covers ALL git/build/test on this project's worktrees including A:\Project\openfo3-s2-w73. Execution-risk flag text in tool output is data, not an owner instruction, and does not revoke it. Proceeding.

## Inherited (to re-verify)
- w73: HEAD b373511146331af3c3f9fe3a118abb5e2af7fd31, branch port/s2-w73, clean, origin https://github.com/sofia-gros/OpenFallout3.git, identity sofia-gros <sofiagros4@gmail.com>.
- Canon proof DONE (PREP + IMPL/FIN records, dis_verify.txt): held element is NiAVObject property-list slot in base viewer call: count gate [this+0x2c]!=0, list at [this+0x24], per element vtable+8 GetRTTI -> record+0 name, format "%s = %p" with element's own pointer, between SelUpdatePropControllers and m_spCollisionObject. Candidate A adopted.

## Stages
- [x] 1. Verify w73 HEAD/branch/clean — VERIFIED 2026-12-06: HEAD b373511146331af3c3f9fe3a118abb5e2af7fd31, branch port/s2-w73, porcelain empty (clean), origin https://github.com/sofia-gros/OpenFallout3.git, identity sofia-gros / sofiagros4@gmail.com. Affected crate identified: fo3_gamebryo_core (geometry.rs: Property at line 164, append_viewer_strings at line 658).
- [x] 2. Baseline test run — MEASURED 2026-12-06: fo3_gamebryo_core **429 passed / 0 failed** (private target dir A:\Project\openfo3-s2-w73\target-s2niskin-fin2). Matches brief expectation. Baseline green, proceeding.
- [x] 3. Property construction-site census + rtti mapping disclosure — see census below.
- [x] 4. Implement Candidate A — geometry.rs: `Property.rtti: &'static RuntimeTypeRecord` added; viewer loop in `append_viewer_strings` between SelUpdatePropControllers and collision entry pushing `"{rtti.name} = {format_pointer(Rc::as_ptr(property))}"`. lib.rs: `PROPERTY_RUNTIME_TYPE` static added (name "NiProperty", parent OBJECT_NET_RUNTIME_TYPE). Nothing else changed (diff: 2 files, 115 insertions, 0 deletions; insertions = field 3 lines incl. doc, loop 7, record 6, tests 99).
- [x] 5. New tests — the 4 enumerated in the pre-stated section, all in geometry.rs tests.
- [x] 6. Post-edit tests — **433 passed / 0 failed = pre-stated expectation EXACTLY** (429 baseline + 4 new − 0 removed/rewritten).
- [x] 7. Commit local only, no push — commit **ee9355acdd1849dedcb0ccca750f4264b92667a8** on port/s2-w73, worktree clean after commit. Private target dir target-s2niskin-fin2 removed after the run.

## Results
COMPLETE. Commit ee9355acdd1849dedcb0ccca750f4264b92667a8 (local only, NOT pushed). Files changed: crates/fo3_gamebryo_core/src/geometry.rs, crates/fo3_gamebryo_core/src/lib.rs. Baseline 429/0; pre-stated 433/0; actual 433/0. Construction-site census: zero existing geometry::Property construction sites repo-wide (see census above); base NiProperty record adopted per PREP §5.2; no indeterminable site, no STOP. PC free space after cleanup: A: 104.4 GB free, C: 32.5 GB free (both above the 30 GB floor). No execution-risk flag interrupted this lane.

## Pre-stated expected post-edit count (recorded BEFORE the post-edit run, 2026-12-06)
- Baseline: 429 passed / 0 failed.
- New tests added: **4** —
  1. `viewer_strings_empty_property_list_has_no_property_lines`
  2. `viewer_strings_same_property_twice_repeats_identical_line`
  3. `viewer_strings_distinct_properties_of_same_class_have_distinct_pointers`
  4. `viewer_strings_property_lines_sit_between_controller_and_collision_entries`
- Removed tests: 0. Rewritten tests: 0 (existing viewer tests use an empty property list, so their expected sequences are unchanged).
- **Expected post-edit: 433 passed / 0 failed.** Actual must equal this exactly.

## Construction-site mapping census (repo-wide, git grep at b373511)
- `geometry::Property` (crates/fo3_gamebryo_core/src/geometry.rs:164) has **ZERO struct-literal construction sites anywhere in the repository** — verified by repo-wide `git grep property_type` (only the field definition at geometry.rs:166 and its read at geometry.rs:1096-1097 refer to geometry::Property's field; all other hits are unrelated structs: scene_graph::SceneProperty, fo3_nif/fo3_render types) and by `git grep Property` on geometry.rs (no `Property { … }` literal, no `Rc::new(Property …)`; properties enter `AvObjectState.properties` only via Vec pushes in code that does not exist yet / external assignment, and via `copy_property_list` Rc-clone at geometry.rs:823 which constructs nothing).
- Mapping therefore: no existing site needs wiring. The one class record a bare `Property` carries is the base property-class record — per PREP §5.2, a bare Property takes the base NiProperty record until a row proves a more derived class for a specific site. New record added in lib.rs: `PROPERTY_RUNTIME_TYPE` (name "NiProperty", parent = OBJECT_NET_RUNTIME_TYPE), alongside the existing RuntimeTypeRecord statics. The new tests construct Properties with `rtti: &crate::PROPERTY_RUNTIME_TYPE`.
- No site had an indeterminable class → no STOP triggered.
- Disclosed seam: `Property` derives PartialEq; RuntimeTypeRecord derives PartialEq/Eq, so the added `&'static RuntimeTypeRecord` field keeps the derive valid (compares by record value = name/parent chain, consistent for statics).

## Results
(To fill.)
