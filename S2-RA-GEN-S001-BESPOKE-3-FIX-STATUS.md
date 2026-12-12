# S2-RA-GEN-S001-BESPOKE-3-FIX — STATUS (independent re-audit of L345 fix)

Scope: ONE element — commit cd751222272107a6ba0991eb54b8e52f7a3a563f on port/s2-w27 (parent da5c94a), L345 VA 0x40baf0 entry-absent branch fix in crates/fo3_gamebryo_core/src/extra_data.rs. Scratch: step2-scratch-ra-gen-s001-bespoke-3-fix/ (disasm.py, disasm.txt, commit.diff, added.txt). No code/ledger edits; PC access read-only via git show/diff.

## 1. Own binary verification — BOTH branches reproduced element-for-element
- Exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED by me this lane.
- My own capstone disassembly of 0x40baf0..0x40bb18 (raw: `6a 0e e8 c9 e9 ff ff 85 c0 74 0e 0f b6 40 0c 85 44 24 04 0f 95 c0 c2 04 00 b8 01 00 00 00 85 44 24 04 0f 95 c0 c2 04 00`):
  - `push 0xe; call 0x40a4c0; test eax,eax; je 0x40bb09` (absent branch).
  - Present: `movzx eax, byte [eax+0xC]; test [esp+4], eax; setne al; ret 4` → (mask & payload byte at +0xC) != 0.
  - Absent tail 0x40bb09: `mov eax, 1; test [esp+4], eax; setne al; ret 4` → (mask & 1) != 0.
- Fixed port (from the commit diff): `Some(entry) => mask & entry.payload_byte(0xc) as u32 != 0` (unchanged) and `None => mask & 1 != 0` (the fix). Both branches now match canon element-for-element. CONFIRMED.

## 2. Diff scope — exactly as claimed
PC `git show cd75122`: 1 file changed, 9 insertions(+), 3 deletions(-), extra_data.rs only, exactly two hunks: (a) doc comment (2 lines) + `None => false` → `None => mask & 1 != 0` in fn mask_matches_type_14_payload_byte; (b) the one test hunk. `git diff --name-only da5c94a cd75122` lists only extra_data.rs; flag_predicates.rs diff is empty. Therefore the other 24 BESPOKE-3 rows' code is byte-identical to da5c94a. CONFIRMED.

## 3. Corrected test pins canon and discriminates the pre-fix code
- Empty list: 0xFF → true, 1 → true (odd parity), 0xFE → false, 0 → false (even parity) — exactly canon's (mask & 1) != 0.
- Present-path assertions unchanged (after add_entry type 14 payload 0x12: mask 0x02 → true, 0xED → false).
- DISCRIMINATION, stated explicitly: the pre-fix test asserted the OPPOSITE (`assert!(!list.mask_matches_type_14_payload_byte(0xFF))` on an empty list), and the pre-fix code (`None => false`) would FAIL the corrected test's 0xFF and 1 assertions. The corrected test therefore fails against the pre-fix code and passes only on canon behaviour.

## 4. Gates
- Naming grep on all added lines: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses (0x40…/40baf0/40bb09) in code/comments. CLEAN.
- Marker gate: grep (unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / not isolated) on the changed lines AND on the fix record S2-GEN-S001-BESPOKE-3-FIX-STATUS.md: no hits — the fix introduces no modelled/disclosed items; every element of the changed branch is binary-proven above. The fix record's brief header named flag_predicates.rs, but the record itself corrects this (function at extra_data.rs line 3482), and the commit confirms extra_data.rs. Non-blocking documentation note only.

## VERDICT: PASS
L345 may flip on the cd75122 basis, fold-forward on da5c94a. The entry-absent branch now returns (mask & 1) != 0 exactly as canon's merged tail at 0x40bb09, the present path is untouched and correct, the test pins both parities and discriminates the pre-fix code, and no other BESPOKE-3 row changed.
