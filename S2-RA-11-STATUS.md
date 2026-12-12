# S2-RA-11 STATUS — independent re-audit lane (judge ≠ implementer)

Scope: ONLY row **00e36870** (host record notify), class-(b) fix by VV-23.
Canon file: src/havok/physics/vehicle/wheelcollide/linearcast/hkpvehiclelinearcastwheelcollide.cpp (ledger-G342).
Port under audit: vm-drafts/vv-23 @ commit **9c89932** (base d1c18ec), `crates/fo3_physics/src/b058_linear_cast.rs::notify_host_records` + regression test in `crates/fo3_physics/tests/b058_tests_b.rs`. Read-only in vv-23; own test run in fresh local clone vm-drafts/ra-11 @ 9c89932. Never pushed.

## Canon element trace — derived independently by RA-11

Sources: ledger-G342.tsv line 11 canon_trace AND canon body f3_decomp/.../hkpvehiclelinearcastwheelcollide.cpp lines 126–142 (unit line 126). Both agree.

1. `count = *(int*)(this + 0x14)` — signed int, read ONCE before the loop, from the independent field at +0x14. NOT derived from the records array.
2. `IF (count > 0)` — whole loop guarded; count ≤ 0 ⇒ no calls, no other side effects.
3. `FOR (int i = 0; i < count; ++i)` — ascending, exactly count iterations.
4. Per iteration: `records = *(unsigned int**)(this + 0x10)` (pointer reloaded inside the loop); `value = (void*)records[i * 0x18]`.
   - Stride derivation (my own): `records` is `unsigned int*`, so `records[i * 0x18]` scales the index by sizeof(unsigned int)=4 ⇒ element stride = 0x18 u32 elements = 0x60 bytes between successive records' first dwords. The value taken is each record's FIRST dword.
5. `CALL apHost->FUN_00c936a0(value)` — once per iteration, in iteration order. No return value, no other assignments/calls.

## Port element trace (final form @ 9c89932)

`pub fn notify_host_records(records: &[u32], count: i32, notify: &mut dyn FnMut(u32))`
- `count: i32` is an explicit independent parameter (the +0x14 field supplied by the caller seam); the slice length is never consulted. ✔ element 1
- `if count > 0 { … }` guard, identical condition and position. ✔ element 2
- `for i in 0..count as usize` — ascending, exactly count iterations (cast safe: guarded count > 0). ✔ element 3
- `notify(records[i * 0x18])` — stride 0x18 in u32 elements, first dword of each record, one notify call per iteration in order. ✔ elements 4 (index/value) & 5
- No other side effects; no return. ✔

Seam notes (not trace differences):
- Canon reloads the records pointer from this+0x10 on every iteration; the port holds the caller's immutable `&[u32]` slice for the whole call. The notify seam receives only the u32 value and has no access to the records storage or its pointer source, so a mid-loop pointer change is unobservable through this seam — same seam treatment as the rest of this file's rows.
- Canon widens the dword to `void*`; the port passes the u32 itself to the notify seam (the dword value is identical; pointer widening is the host seam's concern).

Pre-fix draft (for the record, confirmed via `git show 9c89932`): `count = records.len()/6`, stride `i*6`, no `count>0` guard — all three were genuine mismatches; the fix at 9c89932 corrects exactly those three elements and nothing else (diff: b058_linear_cast.rs 14 lines, test file +18).

Naming check: port function/parameters carry no decompiler-derived identifiers; doc comment is Japanese per repo AGENTS.md. ✔

## Own scoped test run (RA-11, independent)

- Fresh local clone: `git clone --local` vv-23 → vm-drafts/ra-11 @ 9c89932 (no network clone).
- Discipline: `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=clone/.ra11-target (deleted after the run), toolchain 1.99.1 (rustup toolchain bin dir; first attempt failed only because cargo was not on PATH under flock — rerun with the toolchain bin on PATH, no code change).
- Command: `cargo test -p fo3_physics --test b058_tests_b`
- Result: **ok — 8 passed, 0 failed, 0 ignored** (build_commands_counts, capsule_shape_values, notify_host_records_stride_and_count, cast_wheel_hit_flag, nearest_hit_rules, ray_cast_no_hit_output, update_all_wheels_flow, total_hits_sum). fo3_physics lib: 5 pre-existing warnings, unrelated.
- The regression test itself exercises the audited elements: markers at u32 indices 0 / 0x18 / 0x30; count=2 → [11, 22]; count=0 → []; count=3 → [11, 22, 33] — stride and independent-count behaviour both pinned.

## Verdict

**00e36870 = PASS** — element-level computation trace matches canon on count source (+0x14 independent field → explicit i32 parameter), guard (count > 0), iteration count/order, element stride (0x18 u32 elements = 0x60 bytes), value (record's first dword), and call order/count. VV-23's class-(b) fix is confirmed by an independent judge; the row is flip-ready subject to the file-level gate (the file still has the 00e36b80 keying-defect hold, which is outside RA-11's scope).

Lane RA-11 remains active, awaiting next assignment.
