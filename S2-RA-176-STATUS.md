# S2-RA-176 STATUS (f3blk_00420000_o2.cpp independent re-audit, match rows 1-148 of 295)

- Started 2026-12-08 12:53 JST. Judgment only; no code edits, no ledger flips, no PC access.
- Canon: f3_decomp/src/f3staging/f3blk_00420000_o2.cpp (46,800 lines) — confirmed present.
- Binary: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 — verified by md5sum, matches task value.
- Primary audit treated as claims only: vv-163/verdicts.tsv, S2-VV-163-STATUS.md.
- Scope: classification=match rows sorted by VA ascending, items 1-148 (RA-177 covers 149-295).

## Target VAs (148, in order)

1:00420030 2:004201f0 3:00420250 4:004202e0 5:00420820 6:00420960
7:004209c0 8:00420ac0 9:00420c00 10:00420d70 11:00420f40 12:00421010
13:00421100 14:004211e0 15:00421330 16:00421500 17:00421810 18:00421d90
19:00421fb0 20:00422080 21:004221d0 22:004223a0 23:00422700 24:004227d0
25:00422820 26:00422840 27:00422850 28:00422870 29:00422890 30:00422920
31:00422970 32:004229a0 33:004229d0 34:004229f0 35:00422a10 36:00422a90
37:00422b50 38:00422b80 39:004236a0 40:00423800 41:00423820 42:00423840
43:00423850 44:00423880 45:00423890 46:00423b90 47:00423c30 48:00423c80
49:00423cb0 50:00423d00 51:00423d80 52:00423dd0 53:00423e00 54:00423ec0
55:00423f10 56:00423f80 57:00423fd0 58:00424110 59:00424120 60:00424150
61:004241e0 62:00424200 63:004242a0 64:004242d0 65:00424300 66:004243d0
67:00424410 68:00424420 69:004244c0 70:004245b0 71:00424600 72:00424760
73:00424850 74:00424870 75:00424890 76:00424c00 77:00424c60 78:00424c80
79:00424d20 80:00424d50 81:00424e10 82:00424ee0 83:00424fe0 84:004250d0
85:00425190 86:00425870 87:004258e0 88:00425a10 89:00425c20 90:00425c80
91:00425cc0 92:00425e60 93:00425ec0 94:00425f80 95:00426010 96:00426050
97:004260f0 98:00426150 99:00426260 100:00426290 101:004262f0 102:00426340
103:00426440 104:00426480 105:004266b0 106:00426730 107:00426930 108:00426b40
109:00426c60 110:00426d80 111:00427050 112:00427160 113:00427280 114:00427930
115:00428060 116:004280c0 117:004280f0 118:004281d0 119:00428330 120:00428c10
121:00428e90 122:00429410 123:00429640 124:004296b0 125:00429eb0 126:0042a040
127:0042a100 128:0042a1c0 129:0042a530 130:0042acd0 131:0042b500 132:0042b5e0
133:0042b600 134:0042b6a0 135:0042b6e0 136:0042b9f0 137:0042bbb0 138:0042bd10
139:0042bdf0 140:0042c3c0 141:0042c500 142:0042c7f0 143:0042ca20 144:0042cb60
145:0042cc00 146:0042cc90 147:0042cff0 148:0042db50

## Progress
- 148/148 judged. COMPLETE. See final summary below.
- Binary-verified class: smart-pointer assignment refcount dec/inc inlined in the row body but dropped by plain-store drafts (004250d0, 00426480, 004266b0 confirmed in binary; 004258e0 from in-segment operator= definition).
- Binary spot-verification done: 004242d0 float->i64 conversion helper 0xc006c6 (fst DWORD + fistp) confirms f32 semantics.

## Final summary (COMPLETE 2026-12-08)
- Judged: 148 / 148 target rows (match items 1-148 of 295, VA ascending) — closure verified mechanically against the target VA list (set and order identical).
- PASS: 139
- MISMATCH: 9 (6.1% of the primary audit's match claims in this half)
- HOLD: 0
- Per-row verdicts: ra-176/verdicts.tsv (va, verdict, location, basis).

### MISMATCH type aggregation
- A. Smart-pointer assignment refcount side effects dropped by plain-store drafts (6): 004250d0 (NiPointer, binary-verified in-body InterlockedIncrement at 0x425167), 004258e0 (SmartPtr operator= defined in canon segment), 00426480 (Ptr operator=; binary: dec calls 0x426506/0x42653d, inc 0x426524), 004266b0 (RefPointer; binary: store 0x426702 + inc 0x42670b + DeleteThis path), 00426d80 (SmartPtr, same operator as 004258e0), 00427050 (NiPointer x2). In each, canon increments (and where applicable decrements/deletes) via the assignment; the draft stores a plain id. Balanced local RAII pairs (inc+dec inside one call, e.g. 004281d0, 004296b0, 0042a530) were judged PASS — only persistent/unbalanced member-assignment effects were flagged.
- B. Free call dropped via an explicitly no-op seam argument (1): 00421d90 — save_list_remove called with &mut |_| {} so FUN_00421610's internal node free never fires (canon: 2 frees, draft: 1).
- C. Loop retry dropped at index 0 (1): 00421010 — canon's unsigned i-- wraps and re-examines index 0; the draft's i==0 branch plus i+=1 skips it.
- D. Pattern match replaced by literal string equality (1): 00425190 — DAT_00db7a04 = "Bip[0-9][0-9]" (decoded from .rdata file offset 0x9b6404) matched by FUN_00bc84f0 vs draft `name == match_name_const`; counterexample "Bip01". Secondary: Notify guard is a pointer-null test in canon, an empty-string test in the draft.

### Binary / .rdata verifications performed independently
- Fallout3.exe md5 cca1519163124089e768cfe336c416a5 (matches task).
- 004242d0: fld/fmul + conversion helper 0xc006c6 (fst DWORD + fistp) proves f32 conversion semantics — VV-163's match claim upheld.
- 004250d0 / 00426480 / 004266b0: InterlockedIncrement/Decrement import calls ([0xd9b068]/[0xd9b064]) inlined in the row bodies — VV-163's match claims overturned.
- Strings decoded at file offsets: DAT_00db7a14 0x9b6414 "Meshes\\Marker_Error.NIF", DAT_00db7a04 0x9b6404 "Bip[0-9][0-9]", DAT_00db79b0 0x9b63b0, DAT_00db7960 0x9b6360, DAT_00db7b48 0x9b6548 "_e.dd", DAT_00db7af8 0x9b64f8, DAT_00db7ac8 0x9b64c8, DAT_00db3438 0x9b1e38 "" (empty).
- No tests were run (judgment is by canon/binary trace reading); no code edited; no ledger flips; PC untouched.
