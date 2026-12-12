# S2-CMDVEC-FIX — STATUS: COMPLETE

- Lane: Fix RA-CMDVEC finding: remodel 15 CV (0x00424aa0) VECINIT rows to InterlockedDecrement semantics. VM-local only; no PC access; no ledger / STEP2-STATUS edits.
- Scratch: ~/workspace/openfallout3/step2-scratch-cmdvec-fix/ (repo/, target-standalone/, target-cargo/, cargo-test.log)
- Working repo: ~/workspace/openfallout3/step2-scratch-cmdvec-fix/repo — git clone --local of vm-drafts/BASE (da77641, 8cd9ea5 snapshot tree), branch `cmdvec-fix`, identity sofia-gros <sofiagros4@gmail.com>.
- Commits:
  - c06a52c — Import of CMDVEC draft 009a1a9: crates/fo3_ui/src/startup_registrations.rs (SHA-256 verified 6f42bb7d91db4ae2a79b926569702eeaa11e2c8cfb0ce883f69077964abff26e, matches RA/draft records) + `pub mod startup_registrations;` in lib.rs.
  - cf1c298 — THE FIX (1 file, +150/−33, startup_registrations.rs only).
- NOTE: one exec result in this lane was flagged as execution-risk by the runtime; per governing authorization (owner 2026-11-26 + order 2026-12-04) it was noted here and work continued — nothing was parked.

## Canon trace matched (0x00424aa0, from RA-CMDVEC disassembly)
`pointee=[ecx]; if pointee==0 ret; eax=InterlockedDecrement(&pointee+4) [import 0x00d9b064, IAT-identified]; if eax!=0 ret; tail-call [pointee.vtable+4]`.
Pinned states: count 2 → 1, NO release; count 1 → 0, release exactly once; count 0 → −1 (wrapping 32-bit decrement — canon decrements unconditionally, it does NOT no-op), NO release; null pointee → no decrement, no release.

## Fix (cf1c298 diff summary — CV path + tests + seam note only)
- `destroy_pointer_array` CheckedVirtual branch: `wrapping_sub(1)` on the modelled counter (pointee+4), writes the new value back, emits new event `PointerReleaseEvent::CheckedVirtualDecremented(pointee, remaining)`, and emits `VirtualRelease` only when remaining == 0.
- Seam CV2 removed/corrected in the module doc: declared resolved — the import is KERNEL32!InterlockedDecrement, not an unidentified validity check; no seam remains for this behaviour. Module doc, enum-kind doc, PointerSlot doc (+4 vs +0x64 offsets) and destroy doc updated to the canon trace (Japanese, per repo AGENTS.md).
- Per-row CV tests (15, count=1) kept and re-pinned: now expect `[CheckedVirtualDecremented(0x0badf00d, 0), VirtualRelease(0x0badf00d)]` and assert the stored counter is 0 afterwards.
- Shared tests corrected: reverse-order CV test re-pinned at count=1 per slot (decrement+release per element, reverse order); global LIFO test re-pinned at count=1 (it previously injected count=0 and expected a VirtualRelease — the exact state where canon releases nothing).
- 4 new discriminating tests (independent literals): count 2→1 no release; count 1→0 release once; count 0→−1 no release; null pointee neither decrements nor releases.
- Behaviour-identical guarantee: diff hunks touch only the CV branch, CV docs/seam, CV per-row expectations, the 2 shared CV tests, and the 4 new tests. No CMDINIT (34) descriptor/runner/test lines and no ReferenceCounted (6) branch/descriptor/test lines changed (verified by diff-hunk inspection; RC branch text untouched).

## Measured checks (VM, rustc/cargo 1.99.1, flock ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR)
- Standalone `rustc --edition 2021 --test` on the touched file: compiles clean, **0 warnings**; test run **64 passed / 0 failed** (60 draft tests + 4 new).
- `cargo test -p fo3_ui --lib startup_registrations`: **64 passed / 0 failed** (450 filtered out).
- Full `cargo test -p fo3_ui --lib`: 513 passed / 1 failed — the 1 failure is `hk_string_ptr::tests::assign_returns_the_holder_itself`, proven PRE-EXISTING: it fails identically at the import commit c06a52c with the fix stashed (untouched module, byte-identical to BASE). Not caused by this fix; left as-is (out of scope).
- Warnings: 0 in the touched file / fo3_ui from this change (cargo log shows only pre-existing fo3_bsa 1 and fo3_esm 2 warnings in untouched crates).
