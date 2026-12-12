# S2-VV-24F STATUS — verification finisher lane VV-24F

File: src/f3staging/f3blk_00aa0000_o2_2.cpp — ledger-G032, 16 rows
Started: 2026-12-07 16:13 JST. Succeeds VV-24 (trace verification complete;
stopped by execution-risk notice before fixes/tests/commit). Owner
pre-authorization 2026-12-07 14:57 JST covers git/edit/build/test in this
project's clones.

## Clone state (verified by VV-24F, 16:13 JST)

~/workspace/openfallout3/vm-drafts/vv-24 exists, HEAD d6fec7d "B051 draft:
staging misc, twins small, hkpEntity, inertia computer, key insert (77 rows)",
clean tree, identity sofia-gros <sofiagros4@gmail.com>. Usable as-is; no
re-clone needed.

## Canon re-verification by VV-24F (before editing)

- unpack_color callee (hkawaveletcompressedanimation.cpp FUN_0061dbe0 body):
  out1 = value>>24, out2 = (value>>16)&0xff, out3 = (value>>8)&0xff,
  out4 = value&0xff, bound (r,g,b,a). → type 7 value 0x00030201 gives
  "0,3,2"; type 8 value 0x04030201 gives "4,3,2,1". VV-24 spec CONFIRMED.
- 00aa7510 body: opened=(handle==0); if(opened) Open(true); if(handle){
  type-normalize → section-extract → key-extract → switch write };
  if(opened) Close(). Switch reads the union member named by the case
  (1/3 integer, 5 real, 7/8 unsignedValue, default unsignedValue, 6 text).
  VV-24 spec CONFIRMED.
- 00aab350 body: early-out !obj||!name; ext fetched; Find only if(ext);
  Create whenever create flag set. VV-24 spec CONFIRMED.
- 00ab46c0 body: search loop GetNext advances pos before break check, so
  pos==null both when absent and when found at the LAST element; append +
  second-list purge run exactly then. VV-24 spec CONFIRMED.
- 00ab48d0 body: contains-scan, then array insert helper call (helper fills
  first empty slot before appending, per VV-24's element record). Spec
  accepted.
- 00aaabd0 body: old != new && old != 0 → refcount decrement, Destroy iff
  count reaches 0. Release semantics, not unconditional destroy. Doc-fix
  spec CONFIRMED.
- 00c3e690 body (FUN_00aa2860): v==0 → set value, true. v<3 → CAS to 2,
  prepare-call, set value, CAS 2→0 notifies only on success, returns TRUE
  regardless. VV-24 spec CONFIRMED.

## Progress

- [x] Fixes applied (misc.rs: unpack_color, format_setting_value union
  alignment, write_profile_setting handle/section/key seams, find_or_create
  gates, register_unique tail quirk, add_if_absent empty-slot fill,
  destroy_old → release_old doc/rename; misc2.rs: request_try_set)
- [x] Tests updated/added
- [x] Scoped tests run — see below
- [x] Local commit — see below

## Test record (2026-12-07, VV-24F)

Command (VM discipline: flock -w 1800 ~/workspace/.cargo-build.lock,
CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=<clone>/target-vv24, cargo from
/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin):

    cargo test -p fo3_gamebryo_core b051_staging_misc

Result: **21 passed; 0 failed; 1022 filtered out** (15 tests in
b051_staging_misc, 6 in b051_staging_misc2 — the filter matched both
modules). Private target deleted after the run. Pre-existing warnings in
stdcall_noops.rs (function-pointer comparison lint) are unrelated to this
file's scope.

## Commit

- Local commit **07c72de** "VV-24F: f3blk_00aa0000_o2_2 fixes (G032)" on
  branch nextwave-b051-draft, on top of d6fec7d. 4 files changed
  (b051_staging_misc.rs, b051_staging_misc2.rs, and their test files).
  NOT pushed.

## Per-row final classes (16 rows)

### (a) Flip-ready — matched as drafted, now with test leg (9 rows)

VV-24's element-v1 trace records stand (see S2-VV-24-STATUS.md); the scoped
test run above is green and covers these rows' modules, supplying gate
condition (b) of VERIFICATION.md §4. Rows: 00aa1540 box_contains,
00aa3df0 scan_next, 00aaabd0 / 00ab87c0 / 00abd4e0 stub_assign_core
(computed elements; the doc-only release-semantics correction was applied
with the (b) batch and changes no computed value), 00aac810 ear_is_valid,
00ab3f40 remove_from_owner_list, 00ab49c0 flush_spawned,
00ab4a40 construct_portal_graph, 00ab7930 construct_master_particle,
00ab8cc0 collect_objects. (That is 11 VAs across the 9 verdict groups in
VV-24's record; the ledger holds 16 rows total for this file.)

### (b) Fixed by VV-24F — NOT flip-ready (5 rows + 1 doc-only)

Independent re-audit by a separate lane is required before any flip:
1. 00aa7510 write_profile_setting + unpack_color — byte order corrected
   (r = bits 24–31); draft test expectation corrected ("0,3,2" / "4,3,2,1");
   post-open handle check added (open seam returns post-open handle state;
   write only if handle present; close iff opened); section/key seams added
   and called in canon order (normalize → section → key → format → write);
   format_setting_value fallback arms aligned to canon union reads via bit
   reinterpretation (Text-in-numeric-case and non-Text-in-case-6 remain
   unrepresentable pointer reads, documented as a model limitation in the
   doc comment).
2. 00aab350 find_or_create — gates split: has_obj/has_name early-out,
   has_extra gates only the find call; Create runs whenever the create
   flag is set.
3. 00ab46c0 register_unique — tail-found quirk implemented (append +
   second-list purge also run when the target is found only at the last
   element; nothing runs when found earlier).
4. 00ab48d0 add_if_absent — fills the first empty (0) slot before
   appending.
5. 00c3e690 request_try_set — returns true after the successful first
   transition regardless of the second transition; notify only when the
   state returns 2 → 0.
6. Doc-only (rows stay (a) on computed elements): StubAssignOutcome field
   destroy_old renamed to release_old and re-documented as release
   semantics (refcount decrement; destruction iff the count reaches 0).

### (c) Holds

None.
