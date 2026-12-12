# S2-GEN-S001-BESPOKE-3-FIX — STATUS

Scope: fix the ONE failing row of BESPOKE-3 (L345, VA 0x40baf0, entry-absent branch) in
A:\Project\openfo3-s2-w27 (branch port/s2-w27, base HEAD da5c94a15991ea7c27b8cc890641c813c0fa8e6d).
File: crates/fo3_gamebryo_core/src/flag_predicates.rs. Nothing else changes; the other 24
BESPOKE-3 rows are flipped by a parallel batch on da5c94a and must not change under it.

RA fail summary (S2-RA-GEN-S001-BESPOKE-3-STATUS.md): entry-PRESENT path correct (mask vs
payload byte at [entry+0xC]); entry-ABSENT branch wrong — port returns false on None, canon
returns (mask & 1) != 0. The lane's own test pins the wrong value (empty list, mask 0xFF → false).

## Own binary verification (done, this lane)
- Exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED (matches brief).
- Own capstone disassembly (scratch disasm.py) of 0x40baf0..0x40bb18:
  - push 0xe; call getter; test eax,eax; je 0x40bb09 (absent)
  - present: movzx eax, byte [eax+0xC]; test [esp+4], eax; setne al; ret 4 → (mask & payload byte) != 0
  - absent tail 0x40bb09: mov eax, 1; test [esp+4], eax; setne al; ret 4 → (mask & 1) != 0
  - raw head bytes match RA: 85 c0 74 0e 0f b6 40 0c 85 44 24 04 0f 95 c0 c2 04 00
- VERDICT: RA fail CONFIRMED from the binary. Fix: absent branch → (mask & 1) != 0; correct the
  empty-list test assertion (0xFF → true) and pin both parities (mask=1 → true, even mask → false).

## Stages
- [x] RA status read; binary verified independently.
- [x] PC: w27 HEAD da5c94a15991ea7c27b8cc890641c813c0fa8e6d, branch port/s2-w27, clean tree VERIFIED.
- [x] Edit done. NOTE: the function actually lives in crates/fo3_gamebryo_core/src/extra_data.rs
  (line 3482; test at line 6463), not flag_predicates.rs as the brief stated — RA's row listing
  also groups L345 under extra_data. git diff = exactly 1 file, +9/−3:
  - fn mask_matches_type_14_payload_byte: None arm `false` → `mask & 1 != 0`; doc comment corrected.
  - test mask_matches_type_14_payload_byte_tests_the_stored_byte: empty-list 0xFF assertion flipped
    to true; added mask=1 → true, 0xFE → false, 0 → false (both parities pinned, same test, no new tests).
- [x] Scoped suite: cargo test -p fo3_gamebryo_core (CARGO_BUILD_JOBS=3, private target
  A:\tmp\s2t-w27) → **245 passed / 0 failed** (same total as expected; assertion corrected in
  place, parity cases added inside the same test, no new tests).
- [x] Pre-commit re-verify: HEAD still da5c94a, only extra_data.rs modified; the only cargo on
  the PC was another lane's `cargo test -p fo3_esm` (PID 29772) — no cargo/rustc against w27.

## COMMIT (recorded immediately after committing, Improvement #19)
- **Commit: cd751222272107a6ba0991eb54b8e52f7a3a563f** on port/s2-w27, stacked on da5c94a.
  Message: "S001 BESPOKE-3 FIX: type-14 mask predicate absent-entry branch returns (mask & 1) != 0"
- Exact diff scope: 1 file, +9/−3 — crates/fo3_gamebryo_core/src/extra_data.rs only:
  - hunk @@ -3478,11 +3478,12 @@: doc comment (2 lines) + `None => false` → `None => mask & 1 != 0`
    in fn mask_matches_type_14_payload_byte.
  - hunk @@ -6462,7 +6463,12 @@: in test mask_matches_type_14_payload_byte_tests_the_stored_byte —
    empty-list assertion `!...(0xFF)` replaced by comment (2 lines) + 0xFF → true, 1 → true,
    0xFE → false, 0 → false.
- Post-commit tree clean. No other rows touched; no ledger edits; no push.
- DONE.
