# S2-RA-INIT4-2 — STATUS (independent delta re-audit of S2-MECH-INIT4-FIX, commit ab814fc)

Updated: 2026-12-06 09:4x JST
State: **DONE — PASS. INIT4 reaches audit 13/13.**
VM only; PC untouched. Exe MD5 verified cca1519163124089e768cfe336c416a5.
Draft clone untouched (HEAD ab814fc, tree clean after audit).

## 1. Fix diff scope (cd1ed58 → ab814fc) — PASS
- `git diff --stat`: exactly 1 file, `crates/fo3_gamebryo_core/src/pointer_array_exit_cleanups.rs`, +28/−26. Nothing else.
- Full diff read line by line. Changes are ONLY: (a) module-doc paragraph on registration, (b) `ExitCleanupRegistration` collapsed from `CrtRegistry`/`AtExit` to the single variant `CrtAtExitWrapper`, (c) the `registration:` field value in all 13 table rows, (d) the 0x00d99820 per-row fn doc line, (e) the outlier test (renamed `outlier_differs_only_in_reference_counted_release`, now asserts uniform registration + release-kind-only distinction).
- Every row's cleanup/array/count/dtor/release-kind values are byte-identical to cd1ed58. `destroy_pointer_array` (CRT reverse-order model) and both dtor seams do not appear in the diff — untouched. All RA PASS items preserved in substance.

## 2. Binary fact re-verified independently — PASS
Own scan (scratch step2-scratch-ra-init4-2/xref_scan.py; own PE parser + raw byte scan, not RA's scripts):
- Each of the 13 cleanup VAs has EXACTLY ONE little-endian reference in the whole exe; every one is `push <va>` (0x68) immediately followed by `call` (0xE8) whose target computes to 0x00c00d1f. Outlier 0x00d99820's sole site: push at VA 0x00d840bb — same shape as the other 12. No registration distinction exists in the binary.
- 0x00c00d1f bytes: `ff 74 24 04` (push [esp+4]) `e8 bb ff ff ff` → call 0x00c00ce3 (_onexit), then `f7 d8 1b c0 f7 d8 59 48 c3` (neg/sbb/neg result→0/−1 conversion, pop ecx, ret). Confirmed: 0x00c00d1f IS the CRT atexit wrapper calling _onexit.

## 3. Descriptor uniformity — PASS
Fixed file: all 13 descriptors carry `ExitCleanupRegistration::CrtAtExitWrapper` (grep: 13 table rows + enum def + test assert; zero `AtExit`/`CrtRegistry` remnants). Row 0x00d99820's ONLY distinction is `PointerReleaseKind::ReferenceCounted` (dtor 0x008865a0, array 0x01173d78, count 759 — unchanged from the RA-PASS values).

## 4. Tests reproduced + mutations — PASS
VM rules observed (flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in own scratch), throwaway copy of the draft clone:
- Scoped `cargo test -p fo3_gamebryo_core pointer_array_exit_cleanups`: **7 passed / 0 failed**.
- Full crate `cargo test -p fo3_gamebryo_core --lib`: **1020 passed / 0 failed** (matches fix lane's claim).
- Mutation 1 (reintroduced a distinct registration variant `AtExitDistinct` assigned only to row 0x00d99820): scoped run **FAILED** — 6 passed / 1 failed (outlier test). ✓ bites.
- Mutation 2 (row 0x00d99820 release kind ReferenceCounted → CheckedVirtual): scoped run **FAILED** — 5 passed / 2 failed (outlier test + per-row-kind test). ✓ bites.
- Throwaway copy and target dir deleted after the runs.

## 5. Warnings — PASS
Full-crate build log: the touched filename appears in NO warning; all warnings are pre-existing in untouched files (bs_simple_array_dtors.rs, geometry.rs, lib.rs, reserved_noops.rs, stdcall_noops.rs). Warnings in touched file = **0**.

## Verdict
**PASS — INIT4 reaches audit 13/13.** The single RA FAIL element (spurious AtExit-vs-CrtRegistry registration distinction on row 0x00d99820) is fixed exactly and only there; no RA PASS element was altered.
