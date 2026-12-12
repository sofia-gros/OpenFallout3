# S2-NEXTWAVE-APPEND-FIX — STATUS: DONE (fixed tree all-green)

Started 2026-12-06 12:40 JST, finished 13:1x JST. VM only, no PC work.
Owner authorization (2026-12-06 11:48 JST) covers git commits in VM draft
trees and scoped cargo check/test under flock.

EXECUTION-RISK NOTE: an exec listing of step2-scratch-ra-append/ (the RA
clone) returned an execution-risk notice on the project's own output.
Recorded here per brief; work continued under the owner's
pre-authorization, and that flagged RA clone was NOT used — all work was
done in this lane's own fresh local clone from vm-drafts/BASE
(step2-scratch-append-fix/clone, branch fix/append-copy-format).
Transient VM faults during builds (disk-quota os error 122 bursts,
linker SIGBUS, one runtime SIGTERM) were retried until clean runs
completed; they affected no results.

## Working tree
- step2-scratch-append-fix/clone (local clone of vm-drafts/BASE @ da77641,
  branch fix/append-copy-format), tree CLEAN, committed.
- Commits:
  - b0a82c6 Install APPEND draft landing files (pre-fix state, RA-audited)
    — landing hashes re-verified on install: viewer_string_appends.rs
    1b2bcf42…, lib.rs 0ebfc785… (match IMPL-FIN / RA records).
  - f385235 APPEND tests: expect formatted stored text --- <name> ---
    (independent literals)
  - 291de2c APPEND fix: copy_viewer_string stores --- <name> --- via
    vsnprintf semantics (size len+9, forced NUL at size-1)

## 1. Fix (copy_viewer_string only; no body/descriptor/SetSize/SetAt change)
Canon trace modelled exactly: strlen(source) -> size = len+9 -> alloc
size -> wrapper writes format `--- %s ---` with that size through the
vsnprintf family -> NUL forced at dest[size-1].
- Stored text is now `--- {source} ---` (len+8 chars), allocation_size
  stays source.len()+9.
- vsnprintf semantics modelled in code: the formatted byte string is
  truncated to size-1 bytes before storage, and the model's text is the
  bytes before the forced NUL at index size-1. For this helper the
  formatted length is always len+8 = size-1, so truncation never
  actually triggers — but the semantics are implemented, not assumed.
- Doc comments on CopiedViewerString / copy_viewer_string updated to
  state the formatting (they previously claimed verbatim copy).

## 2. Tests updated + pre-fix failure verification
- Updated expectations, all as INDEPENDENT LITERALS in the file (the
  format was applied by a transform script in this lane's scratch,
  transform_tests.py; the committed file contains only literal
  strings/byte arrays, never a call to the fixed function):
  - 616 `Some("…")` stored-text literals (all 59 rows' content tests,
    grow/no-grow variants where they assert texts, the 3 chain tests,
    plus SetSize/SetAt substrate tests whose preloads/values are stored
    through the same copy helper, and lead/preload entries
    ExistingOne/ExistingTwo/BaseLeadName/ChainRootBase).
  - 59 appended-text byte-array literals (hex), each prefixed
    0x2d,0x2d,0x2d,0x20 (`--- `) and suffixed 0x20,0x2d,0x2d,0x2d (` ---`).
  - 4 copy-foundation tests: "" -> `---  ---`, "N" -> `--- N ---`,
    "NiPSysEmitterLifeSpanCtlr" -> `--- NiPSysEmitterLifeSpanCtlr ---`
    (byte literals), "NiNode" -> `--- NiNode ---`.
  - Allocation-size assertions unchanged (len+9 was already correct).
- PRE-FIX FAILURE VERIFICATION: method = the test-expectation commit
  (f385235) was made while the implementation was still the pre-fix
  verbatim copy, and the module suite was run in that exact state
  (flock, JOBS=2, private target; log prefix_run.log):
  **195 failed / 7 passed** of 202 module tests (1013 filtered out).
  The 7 passing are the tests that assert no stored text (allocation /
  count / descriptor only). After the fix commit: all pass (below).

## 3. Test results (fixed tree)
- `cargo test -p fo3_gamebryo_core` (flock -w 1800, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR step2-scratch-append-fix/target):
  **1215 passed / 0 failed** (= RA baseline 1013 + 202 module tests),
  exit 0. Log: step2-scratch-append-fix/fixed_run.log.
- Warnings: profile IDENTICAL to RA baseline (fo3_gamebryo_core lib 1 /
  lib-test 13, fo3_esm lib 2); **0 warnings reference
  viewer_string_appends.rs**.

## 4. SPILLOVER SCAN (report only — NOT fixed, per brief)
Searches: modelled name `copy_viewer_string` (0 hits in BASE outside
this module — the name exists only in the APPEND module); `len()+9`
allocation models (0 hits); bare class-name storage in viewer-string
contexts across BASE. Every occurrence of the bare-name pattern found:

Same NiStream-style array substrate (SetSize/SetAt/grow_by model in
fo3_render::particle_system::ViewerStrings — the strongest candidates,
their canon bodies append the class name into the same kind of array):
- fo3_render/src/particle_system.rs:637 Interpolator::append_viewer_strings
  — strings.add(name.to_string()) with name in {NiFloatInterpolator,
  NiBoolInterpolator, NiBlendFloatInterpolator, NiBlendBoolInterpolator}
- fo3_render/src/particle_system.rs:1091 get_viewer_strings —
  strings.add("NiParticleSystem".to_string())
- fo3_render/src/particle_system.rs:2583-2584 get_viewer_strings —
  strings.add(modifier_name.to_string()); strings.add("NiPSysEmitterCtlr".to_string())
- fo3_render/src/particle_mesh_emitter.rs:1107 (emitter_name.to_string()
  via add), :1161 base_viewer_strings — strings.add("NiPSysVolumeEmitter".to_string())

Vec<String>-based GetViewerStrings models storing the bare class name:
- fo3_gamebryo_core/src/extra_data_net.rs:713 NiExtraData::viewer_strings
  — self.class_name().to_string() as first entry
- fo3_gamebryo_core/src/extra_data_net.rs:1122 NiObjectNET::viewer_strings
  — Self::class_name().to_string() as first entry
- fo3_gamebryo_core/src/scene_graph.rs:1503 viewer_strings —
  visual_object_class_name().to_string(); and :1582 node_class_name().to_string()
- fo3_gamebryo_core/src/skin_partition.rs:1863 get_viewer_strings —
  "NiSkinPartition".to_string()
- fo3_gamebryo_core/src/geometry_data.rs:1094 get_viewer_strings —
  Self::rtti_name().to_string() as first entry
- fo3_nif/src/blocks/animation.rs:283 NiBSplineBasisData::viewer_strings —
  Self::class_name().to_string()
- fo3_render/src/controller_sequence.rs:2200 append_viewer_strings —
  "NiControllerSequence".to_string() as first entry
- fo3_physics/src/refr_runtime.rs:483 collect_sphere_viewer_strings —
  pushes caller-supplied type_name verbatim (provenance at call sites
  not traced here)

NOT this helper (checked, excluded): geometry.rs append_viewer_strings /
get_viewer_strings already format headings as `--- {} ---` themselves
(a different, already-formatted pattern); bhk_rigid.rs
ViewerStringArray/add_motion_type_name stores motion-type value names,
not class names, in a different container; fo3_script chargen event
pushes are unrelated.
Caveat for the coordinator: whether each listed canon body actually
routes through this same copy helper (334 callers in the binary) needs
per-body binary arbitration — the scan establishes the modelled
pattern, not the canon call path for each row.

Within the APPEND module itself: production storage goes only through
copy_viewer_string (append_viewer_string + the 59 row fns); the
descriptor ctor stores descriptor names verbatim but that is the ctor
foundation row (RA PASS, not this helper) — no other in-module
occurrence.

## 5. SPEC correction sentence (for the coordinator to propagate into
SPEC §3 — exact sentence):
"The extraction's claim that the string-copy helper copies its input
verbatim (with the 9 extra bytes as header/reserve space) is wrong:
the helper formats its input with the format string `--- %s ---`
through a vsnprintf-family wrapper into the len+9 allocation, so the
stored text is `--- <input> ---` (len+8 characters plus the forced NUL
at dest[size-1], exactly filling the allocation)."

## Ready for the light re-audit of the 60 rows (59 APPEND + copy
foundation). Ctor foundation row untouched, as instructed.
