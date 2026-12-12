# S2-MECH-INIT4-DRAFT-FIN — STATUS (finisher lane)

Updated: 2026-12-06 09:1x JST
State: **DONE — committed locally on branch init4-draft (cd1ed58), no push**

## Flag record (per owner pre-authorization 2026-11-26)

The predecessor lane parked after an execution-risk flag on this project's
own git/ledger output. Per the owner's standing order restated in this
finisher brief, the flag is recorded here and the work CONTINUES.
No PC use (owner gaming; VM only).

## Verification (all done by this lane, from the binary)

Exe MD5 `cca1519163124089e768cfe336c416a5` ✓ (matches census).
Capstone disassembly of all 13 row bodies: each is exactly
`push dtor; push count; push 4; push array; call 0x00c00799; ret` —
parameters match the predecessor's ledger table for all 13 rows.
CRT 0x00c00799 (vector destructor iterator): starts at
array + 4*count, steps back one element per call — elements are
destroyed in REVERSE order, destructor receives the element address.
Dtor 0x00424aa0: pointee = *slot; null → return; imported validity
check on (pointee+4), nonzero → return; else tail-call vtable slot +4
with the pointee (CMDVEC CheckedVirtual seam, CV2 note applies).
Dtor 0x008865a0 (outlier only): pointee = *slot; null → return;
decrement word at pointee+0x64; if result != 0 → return; else jump to
the delete entry 0x008865a0's target 0x00888c10 (ReferenceCounted).
Sibling registrations (ledger-G041, all 13 checked): 12 rows register
via 0x00c00d1f; ONLY the outlier 0x00d99820 registers via atexit.

## Plan

New module `crates/fo3_gamebryo_core/src/pointer_array_exit_cleanups.rs`
in the work clone (branch init4-draft): 13 descriptors (binary order),
reverse-order destruction machinery mirroring the CMDVEC seam meanings,
the outlier modelled with its own release kind + registration kind,
13 per-row functions, tests with independent literal expectations.
Scoped check/test: `cargo test -p fo3_gamebryo_core pointer_array_exit_cleanups`
under flock, CARGO_BUILD_JOBS=2, private target dir in scratch.

## Per-row outcome

All 13 rows IMPLEMENTED in
`crates/fo3_gamebryo_core/src/pointer_array_exit_cleanups.rs`
(+1 registration line in lib.rs), work clone
`step2-scratch-mech-init4-draft/work`, commit cd1ed58:

| Row VA | Array | Count | Dtor | Outcome |
|---|---|---:|---:|---|
| 0x00d88690 | 0x0106fd18 | 3 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d99670 | 0x0116f338 | 35 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d997b0 | 0x0116fdac | 10 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d997e0 | 0x011737c8 | 208 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d99800 | 0x01173b08 | 156 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d99820 | 0x01173d78 | 759 | 0x008865a0 | implemented SEPARATELY (ReferenceCounted, AtExit) |
| 0x00d99840 | 0x01174958 | 22 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d99860 | 0x011749b0 | 22 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d998b0 | 0x01175220 | 3 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d998d0 | 0x0117522c | 6 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d99c40 | 0x011769e8 | 50 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d99c60 | 0x01176ab0 | 50 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |
| 0x00d99ce0 | 0x01176e64 | 10 | 0x00424aa0 | implemented (CheckedVirtual, CrtRegistry) |

Each row has a descriptor entry plus a per-row
`run_exit_cleanup_at_<va>` function driving the shared reverse-order
destruction machinery. Declared seams in the module doc:
INIT4-POINTEE (concrete pointees are owner-unit territory, same seam
as CMDVEC CV1) and INIT4-VALIDITY (the checked-virtual validity-check
import is unidentified in this slice; modelled pointees pass it, the
call itself is event-recorded — same as CMDVEC CV2). No fake stubs;
no rows held.

Note for integration: BASE does not yet contain CMDVEC's
startup_registrations module (it landed only in the CMDVEC draft
tree, in fo3_ui), so this module is self-contained and mirrors the
CMDVEC seam meanings/names (PointerReleaseKind etc.) rather than
importing them. Reconcile the two state models when both land.

## Tests / warnings

- Scoped: `cargo test -p fo3_gamebryo_core pointer_array_exit_cleanups`
  → 7 passed / 0 failed (table literals, uniqueness + total 1334,
  outlier isolation, reverse-order checked-virtual destruction,
  refcount decrement/release-at-zero, empty array, per-row kind).
  Expected values are independent literals from the binary.
- Full crate: `cargo test -p fo3_gamebryo_core --lib` →
  1020 passed / 0 failed (1013 baseline + 7 new).
- Warnings in touched files: **0** (the crate's 17 pre-existing
  warning lines are in untouched files, e.g. stdcall_noops.rs;
  verified by grep over check output and a stashed baseline).
- VM only; flock + CARGO_BUILD_JOBS=2 + private target dir in
  scratch. PC untouched. No pushes.
