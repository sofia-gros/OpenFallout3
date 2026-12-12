# S2-R4-A-IMPL — STATUS: COMPLETE
Lane: S2-R4-A-IMPL (PC implementation). Scope: R4-A 3 rows — bhkShape dtor (0x008f73e0, G051:81), bhkConvexShape dtor (0x0090c430, G051:104), bhkBvTreeShape dtor (0x00910d50, G051:120) from ledger-G051.tsv (corrected round-4 traces = spec).
Worktree: A:\Project\openfo3-s2-w83, branch port/s2-w83, base b6192dc520523d0f97bf49aeb7d6d9d3e0ddb3ea (VERIFIED: local clone from openfo3-s2-w81, origin re-pointed to github.com/sofia-gros/OpenFallout3, identity sofia-gros <sofiagros4@gmail.com>, tree clean). Local commits only, NO PUSH.
Exe: p12-3-scratch/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (re-verified by this lane).

## Progress
- [x] Status file created (early-status rule)
- [x] Worktree created / base verified
- [x] Binary re-derivation (own objdump, step2-scratch-r4a-impl/disasm/body_{8f73e0,90c430,910d50,8f7ef0}.txt)
- [x] §E precedent located (see Placement)
- [x] Slot-width table (below, BEFORE coding)
- [x] Baseline test count: fo3_nif 118 passed / 0 failed at b6192dc (PC, private CARGO_TARGET_DIR A:\tmp\cargo-s2-w83-target; log A:\tmp\s2w83-baseline.log; doc-tests 0)
- [x] Implementation written (step2-scratch-r4a-impl/bhk_runtime_dtors.rs, shipping to PC)
- [x] Tests: 130 passed / 0 failed = baseline 118 + 12 new, EXACT expected match; all 12 new tests name-verified in the PC log; warnings identical to baseline (all pre-existing, none from the new module)
- [x] Commit (local only, NO PUSH): e52a6b9e29e01511079397c87d6ba204b71a3a2d on port/s2-w83 over b6192dc; 2 files, +606. Tree clean after commit.

## Binary verification verdict (own disassembly, instruction-by-instruction)
All three bodies + shared teardown CONFIRM the prep record and corrected ledger traces exactly. NO deviations.
- bhkShape 0x8f73e0: SEH prologue; [this]=0xdcdbac; call 0x8f7ef0; sub dword [0x10f3174],1 (plain); call 0x8f7ff0 (bhkSerializable base); SEH epilogue; ret.
- bhkConvexShape 0x90c430: [this]=0xdcdfec; call 0x8f7ef0; sub dword [0x10f3264],1; call 0x90c370 (bhkSphereRepShape base); ret.
- bhkBvTreeShape 0x910d50: [this]=0xde6ebc; call 0x8f7ef0; sub dword [0x10f32c0],1; call 0x8f73e0 (bhkShape base = row 1 of this slice); ret.
- Shared teardown 0x8f7ef0: cmp dword [this+0x08],0; if !=0 { eax=[this]; edx=[eax+0x8c]; push 0; call edx (thiscall, this unchanged) }; eax=[this] (re-read); edx=[eax+0xa4]; push 1; ecx=this; call edx; ret. No other reads/writes. The member word at +0x08 is only null-tested, never dereferenced.
- Deleting wrappers (prep, re-used for extent consts): bhkShape 0x4e5cb0 size 0x14; bhkConvexShape 0x4e5fd0 size 0x14; bhkBvTreeShape 0x5692c0 size 0x14.
- UB entry states (outside match target, named not guarded): null this (canon stores through [this] unconditionally); a vtable word not pointing at a real table (canon calls through [vtable+0x8c]/[+0xa4]).

## Placement decision + §E precedent location
AMBIGUITY RECORDED (per brief): the brief states the port "already contains an implemented bhk destructor pair from family #4's §E slice". First-hand inspection at base b6192dc finds NO implemented bhk destroy anywhere in the tree: git grep for 8f7ef0 / bhk+destroy / member-teardown over all crates = zero hits; fo3_nif blocks/bhk.rs (1095 lines) contains parse structs only (no destroy/runtime/teardown/vtable code). The §E pair (bhkConvexListShape G349:318 / bhkMoppBvTreeShape G027:189) exists as a DESIGN in S2-F4-MODEL-PREP-STATUS.md §E4/E5 (one shared vtable-word-only runtime state + one destroy fn parameterised by {own_vtable, base hook} with counter hook + the 0x8f7ef0 hook), and the round-4 prep's slice grouping assigns its placement to fo3_nif blocks/bhk.rs beside the parse structs. The implemented pattern precedent in-tree is family-4 slice M5 (HEAD commit b6192dc): NEW module crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs + 1 lib.rs registration line (state structs at canon field widths, TableWords structs, caller-supplied hook structs, event-log order tests).
DECISION (per brief: choose the same crate the §E pair lives in — its design/prep placement is fo3_nif): NEW module crates/fo3_nif/src/bhk_runtime_dtors.rs + 1 lib.rs registration line, mirroring M5's module/pattern exactly, beside the fo3_nif blocks/bhk.rs parse structs (parse structs untouched). NOT fo3_physics.

## Slot-width table (BEFORE coding; port widths follow M5 precedent: table words as usize, pointer slots as host pointers, canon offsets carried in field names/docs)
### Shared runtime state (all 3 classes; canon extent 0x14 each)
| offset | canon width | port field | port width | neighbour / notes |
|---|---|---|---|---|
| +0x00 | u32 table word | vtable | usize | reset to own class word before any other effect; neighbour +0x04 |
| +0x04..+0x08 | u32 unmodelled | reserved_0x04: [u8; 4] | bytes | never read/written by any of the 4 bodies |
| +0x08 | ptr (dword) | member_ptr_0x08 | *mut u8 | gate word of shared teardown: only null-tested, never dereferenced, never written; neighbours +0x04 / +0x0c |
| +0x0c..+0x14 | 8 bytes unmodelled | reserved_0x0c: [u8; 8] | bytes | never read/written |
### Virtual slots read by shared teardown 0x8f7ef0 (from the object's CURRENT table word, re-read before each call)
| slot | canon width | port | arg |
|---|---|---|---|
| table +0x8c | fn ptr (dword) | slots.gated_release: fn(*mut State, u32) | 0, only when member_ptr_0x08 != null |
| table +0xa4 | fn ptr (dword) | slots.final_release: fn(*mut State, u32) | 1, unconditional |
### Per-class globals / bases
| class | own table word | counter global (canon dword) | port counter | base call |
|---|---|---|---|---|
| bhkShape | 0xdcdbac | 0x10f3174 | &mut u32 cell, plain wrapping decrement via counter hook | 0x8f7ff0 bhkSerializable (hook, outside set) |
| bhkConvexShape | 0xdcdfec | 0x10f3264 | &mut u32 cell, plain wrapping decrement via counter hook | 0x90c370 bhkSphereRepShape (hook, outside set) |
| bhkBvTreeShape | 0xde6ebc | 0x10f32c0 | &mut u32 cell, plain wrapping decrement via counter hook | 0x8f73e0 bhkShape (row 1 of this slice; supplied as hook) |
Counters are PLAIN dword decrements (sub dword,1; NOT interlocked) — modelled at u32 width with wrapping_sub(1); the trace element is the decrement itself in position (after shared teardown, before base call).

## Expected test count (stated BEFORE running)
Baseline: fo3_nif scoped suite at b6192dc = 118 passed / 0 failed.
New tests planned: 12 — per class (x3): full-order (reset visible to slots/base via recorded vtable word; gated release arg 0 -> final release arg 1 -> counter -> base; counter 5->4; members untouched), gate-off variant (member null: no gated release, rest identical), empty-state variant (counter 0 -> wraps to 0xFFFF_FFFF; only final release + counter + base fire). Shared teardown direct: gated-on order/args, gated-off. Extent consts: all three == 0x14.
Expected final = 118 + 12 = **130 passed / 0 failed**.

## Deviations prep/ledger vs binary
NONE (see verdict above). One placement ambiguity vs the brief's premise, recorded above (design-only §E pair; implemented pattern precedent is M5 in fo3_gamebryo_core; placement follows brief+prep = fo3_nif).

## Tests
PC run (private CARGO_TARGET_DIR A:\tmp\cargo-s2-w83-target, cargo via C:\Users\metal\.cargo\bin\cargo.exe, cmd /c with redirection; log A:\tmp\s2w83-final.log, deleted after): **130 passed / 0 failed** (lib) + doc-tests 0 — exactly baseline 118 + 12 new as predicted. New tests (all name-verified in the log, all ok): bhk_shape_destroy_runs_full_teardown_in_trace_order, bhk_shape_destroy_with_null_member_skips_only_the_gated_release, bhk_shape_destroy_of_empty_state_wraps_counter_and_still_releases, bhk_convex_shape_destroy_runs_full_teardown_in_trace_order, bhk_convex_shape_destroy_with_null_member_skips_only_the_gated_release, bhk_convex_shape_destroy_of_empty_state_wraps_counter_and_still_releases, bhk_bv_tree_shape_destroy_runs_full_teardown_in_trace_order, bhk_bv_tree_shape_destroy_with_null_member_skips_only_the_gated_release, bhk_bv_tree_shape_destroy_of_empty_state_wraps_counter_and_still_releases, havok_member_teardown_releases_gated_then_final, havok_member_teardown_without_member_runs_only_final_release, bhk_shape_extents_match_the_deleting_wrappers.
Cleanup: private target dir + both PC test logs deleted (verified). PC free space after cleanup: A: 96.6 GB / C: 32.2 GB (both above the 30 GB floor).
Incident note: a first lib.rs edit via PowerShell Get-Content/WriteAllText corrupted the file's Japanese doc text (encoding round-trip); detected by git diff before any build, fixed by restoring from the pristine byte copy and applying the one-line edit byte-safely on the VM side; final committed lib.rs diff is exactly +1 line.
