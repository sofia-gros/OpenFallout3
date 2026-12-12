# S2-RA-GD-2 — narrow re-audit of GD-FIX commit — COMPLETE

- Started: 2026-12-06 07:24 JST
- Fix commit: 9d563450baa2167eb971a8fde6c154924dc498d4 on port/s2-w112 (PC A:\Project\openfo3-s2-w112), parent 9edef1860596b4f35222335945bb5eca5ea70cee
- Scope ONLY: (a) GD-C2 modelled static initial state matches canon file image; (b) fix commit changed nothing else. Other 43 rows + GD-C2 cleanup-trace already passed in RA-GD — not redone.
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-gd2/ (ra_gd2_exe.py, ra-gd2-exe-out.txt, ledger-check.txt)

## VERDICT: PASS
GD-C2 row (ledger line 261) now fully matched. G-D = 44/44 PASS across RA-GD (43) + this re-audit (GD-C2).

## Check 2 — Provenance (my own git runs on PC, windowless ssh)
- `git log --oneline -3` at 9d56345: `9d56345 fix(fo3_ui): GD3_SPECIAL initial vtable is canon base vtable 0x00dbf320` / parent `9edef18` / `6a0fa42` — as claimed.
- `git diff --stat 9edef18..9d56345`: exactly 1 file, `crates/fo3_ui/src/exit_cleanup_thunks.rs | 4 ++--`, 2 insertions / 2 deletions.
- Full diff = exactly the 2 claimed lines, nothing else:
  - hunk @@ -624,7 +624,7 @@ (production static, line 627): `vtable: 0,` → `vtable: GD3_SPECIAL_BASE_VTABLE,` in `static GD3_SPECIAL`
  - hunk @@ -981,7 +981,7 @@ (test `reset_gd_state`, line 984): `vtable: 0,` → `vtable: GD3_SPECIAL_BASE_VTABLE,`
- Full-tree comparison: `git ls-tree -r` for both commits compared on PC — the ONLY differing entry is that one blob: exit_cleanup_thunks.rs d8ecef1e7922e620f4f38896a1c25ae3a876f565 → 17c4cd146849ceda142ff2272e0794b5c8c45a75. No other entry differs.
- lib.rs byte-identical: `git rev-parse <commit>:crates/fo3_ui/src/lib.rs` = c84db6430f65dd4256c572c8d68fc9d5cfabee38 at BOTH commits.

## Check 3 — Element (GD-C2 initial state)
### My own exe evidence (ra_gd2_exe.py, local copy playercam-work/Fallout3.exe, PE parsed by me)
- MD5 = cca1519163124089e768cfe336c416a5 (matches required v1.7.0.3)
- imagebase 0x00400000; .data RVA 0x00b46000, raw ptr 0x00b44200 (from my own section-table parse)
- VA 0x00f4bf78 → file offset 0x00b4a178 (derived by my script, matches brief)
- 16 bytes at 0xb4a178: `20 f3 db 00 00 00 00 00 00 00 00 00 00 00 00 00`
- LE words: +0x00 = 0x00dbf320, +0x04 = 0, +0x08 = 0, +0x0c = 0

### Port state at 9d56345 (from committed blob via git show)
- Constant (line 565): `pub const GD3_SPECIAL_BASE_VTABLE: u32 = 0x00db_f320;` — equals 0x00dbf320. CONFIRMED.
- Struct: `SpecialStringObject { vtable: u32 (+0x00), buffer: Option<u32> (+0x04), word_plus8: u32 (+0x08), word_plus12: u32 (+0x0c) }`
- Initialiser: `static GD3_SPECIAL = SpecialStringObject { vtable: GD3_SPECIAL_BASE_VTABLE, buffer: None, word_plus8: 0, word_plus12: 0 }`
  → initial state (vtable = 0x00dbf320, buffer None = canon 0, +0x08 = 0, +0x0c = 0) — exactly the canon file image. CONFIRMED.
- Test reset_gd_state carries the same corrected initialiser (second diff line), so tests reset to the canon initial state, not to the old wrong zero.

## Check 4 — Ledger
- audit/chunks/ledger-S025.tsv: all 44 G-D rows (the exact 44 line numbers from RA-GD's per-row table: GD-1 ×21, GD-2 ×17, GD-3 ×6 incl. line 261 GD-C2) re-read by me — field 5 == 関数がない未実装 for 44/44, zero mismatches (ledger-check.txt). Nothing flipped, as required.

## Notes
- No port code, ledgers, or STEP2-STATUS.md edited by this lane.
- Execution-risk notes: none. No tool output was flagged; no work parked.
- Tests not re-run by this lane: out of scope (narrow re-audit); the fix lane's fo3_ui 237/0 claim was not contradicted by anything in the diff (the only test-side change is the reset initialiser value, consistent with the already-committed test expectation at line 1317 `(GD3_SPECIAL_BASE_VTABLE, None, 0, 0)`).
