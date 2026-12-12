# S2-RA-GEN-S001-GD — STATUS (independent re-audit, read-only)

Lane: S2-RA-GEN-S001-GD (OpenFallout3 STEP 2)
Subject: commit 1479609 on branch port/s2-w27 (PC worktree A:\Project\openfo3-s2-w27), stacked on 7319068 — 10 rows of ledger-S001, cluster G-D (GetByType→field-address).
Scope lines: 277, 390, 402, 405, 410, 413, 415, 416, 417, 418. Types: 104, 56, 82, 83, 84, 87, 101, 102, 132, 133.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-s001-gd/ (sweep.py, sweep-results.json, diff.txt, grep.txt)
Evidence basis: real exe VAs, VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — verified at start.
No code changes, no ledger edits.

## Stages
- [x] Inputs / exe MD5 / ledger lines read
- [x] Committed file fetched via PC SSH, blob hash verified; diff confinement
- [x] Own sweep: 10 bodies disassembled instruction-by-instruction
- [x] Mutable seam vs RA-proven contract; aliasing judgement
- [x] 5 new tests vs canon contract
- [x] Naming grep
- [x] Verdicts recorded

## Identity / baseline evidence
- PC repo (via ssh-pc.sh): HEAD 1479609, parent 7319068 (matches brief).
- Diff scope: `git diff-tree -r 1479609` = exactly 1 file, `crates/fo3_gamebryo_core/src/extra_data.rs`, +195 insertions, 0 deletions — claimed +195 exact.
- Blob SHA-1 of extra_data.rs at 1479609 = f48c6e62e59e397d6da58876a08636791894a618 (git rev-parse; matches the diff index line e34b7b7..f48c6e6). Full diff captured to scratch/diff.txt and audited line by line.
- Ledger: all 10 VAs sit at the stated lines in ledger-S001.tsv, every row's verdict is 関数がない未実装, and every ledger trace agrees with the binary (type arg, +0xc, null return).

## Audit 1 — the 10 bodies (own sweep, capstone, from the real exe)
Result: **10/10 exactly the claimed skeleton, 0 deviations.** Every body is 8 instructions:
`push <type>`; `call 0x40a4c0`; `test eax,eax`; `je` → the xor instruction (target verified per row = VA+0xF for imm8 rows, VA+0x12 for imm32 rows); `add eax, 0xc`; `ret` (plain c3); `xor eax,eax`; `ret` (plain c3). Only int3 padding follows.
Per-row pushed immediates extracted from the exe: line 277 (0x40aa10) = 104 (6a 68), 390 (0x40c5b0) = 56, 402 (0x40c9e0) = 82, 405 (0x40caa0) = 83, 410 (0x40cbe0) = 84, 413 (0x40cc40) = 87, 415 (0x40cd00) = 101, 416 (0x40cd20) = 102 — all imm8 (6a); 417 (0x40cd40) = 132 and 418 (0x40cd60) = 133 encode as imm32 (68 84/85 00 00 00) — same computation, as the impl record stated. Call target is 0x40a4c0 on all 10 (relative offset verified). Displacement is 0xc on all 10. Port side: 10 wrappers `field_ref_for_type_<T>_at_dword_0` each call `field_ref_or_none(<T>, 0xc)` with T equal to the exe immediate and to the wrapper's name — 0 mismatches; FIELD_REF_TABLE's 10 types equal the exe-derived set.

## Audit 2 — the mutable seam (get_extra_data_mut + payload_dword_mut)
- `get_extra_data_mut` (committed lines 393–407) vs the RA-proven `get_extra_data` (lines 340–354): textually identical element-for-element except `as_deref_mut` for `as_deref`. Gate order preserved: (1) `flag_byte = data_type >> 3; if flag_byte >= LOOKUP_FLAG_BYTE_LIMIT (0x12) return None`; (2) presence bit `present_flags[flag_byte] & (1 << (data_type & 7)) == 0 → None`; (3) head-chain walk, `entry.data_type == data_type` first match wins, chain end → None. Mutability alters no gate, no order, no match choice.
- `payload_dword_mut` mirrors `payload_dword` exactly (same assert, same index arithmetic `(byte_offset − 0xC)/4`), returning `&mut` to the same slot. All 10 wrappers pass 0xc → payload dword 0 = binary's entry+0xC.
- Trace-equality of the return model: binary hit → raw pointer entry+0xC; port hit → `Some(&mut u32)` borrowing exactly that dword's storage (write-through verified by test, Audit 3). Binary miss → null; port miss → None. These 10 bodies only compute and return the address; they perform no read or write themselves, so there is no in-row observable difference. **Aliasing judgement: NON-BLOCKING.** Rust's `&mut` exclusivity constrains how callers may hold the result (no two live mutable refs, list exclusively borrowed while held) where the binary's raw pointer permits aliasing — but that is a caller-side modelling discipline, not a behaviour of these 10 rows: for any single call, the returned location and the effect of a write through it are identical, and the null case is identical. No observable trace of the 10 rows changes.
- Container artifact (NON-BLOCKING, same class as the G-A RA note): `payload_dword_mut` panics if a constructed entry holds 0 payload dwords, where canon reads the dword at entry+0xC unconditionally. Unreachable for these rows in the model's construction discipline (entries are built with payloads; every test plants ≥1 dword); the audited computation (lookup → dword-0 address → None fallback) is fully present.

## Audit 3 — the 5 new tests
All expected values are canon-derived constructions, not implementation echoes:
- `field_ref_table_covers_every_row`: table length 10, all types distinct; the table's type set equals my exe-derived set.
- `every_field_ref_points_at_payload_dword_zero`: plants payload [0xC5C5_0001, _0002, _0003] per type, asserts the returned ref reads dword 0, writes 0x5A5A_5A5A through it, then cross-reads via the independent immutable path (`get_extra_data` + `payload_dword(0xc)`) and asserts dwords at 0x10/0x14 are untouched — proves the ref aliases exactly the entry+0xC storage (write-through), not a copy or a neighbouring dword.
- `every_field_ref_returns_none_when_type_absent`: empty list → None for all 10 (canon null path); a list holding only a type-0x7E entry → None for all 10.
- `field_ref_lookup_walks_past_nonmatching_entries`: entries 102/56/133 planted so each lookup walks past non-matching entries; each returns its own planted value — walk + per-type match proven.
- `field_ref_respects_presence_flag_gate`: entry linked into the chain WITHOUT its presence bit asserts None, then with the bit set asserts the planted value — the callee's real gate semantics, would fail against a flag-less model.
- Coverage notes (NON-BLOCKING, do not change any verdict): no new test exercises the flag-byte gate boundary (type ≥144) or first-of-duplicates through the _mut path specifically. Both facets are implemented by code textually identical to the RA-proven immutable lookup (which carries those tests from G-A), and neither is reachable as a distinguishing case through these 10 wrappers (types ≤133 → flag_byte ≤16 < 0x12; duplicate handling is the shared walk). Flagged for the flip lane's awareness only.

## Audit 4 — naming / scope
- Naming grep over the full committed extra_data.rs (PC findstr) and over all added lines in the diff: 0 hits for FUN_, DAT_, Cls_, GlobalObjectO2, 40a4c0, and canon-address patterns (0x0040…). Constants in the added code are structural (0xc offset, type immediates), not addresses.
- Diff confinement: exactly 1 file changed, +195/−0, as claimed. No other file touched.

## VERDICTS
- Rows (ledger lines): 277, 390, 402, 405, 410, 413, 415, 416, 417, 418 — **all PASS**.
- Mutable seam (get_extra_data_mut / payload_dword_mut vs the RA-proven lookup contract): **PASS (non-blocking)** — gate order, presence gate and first-match walk preserved element-for-element; `Option<&mut u32>` vs raw-pointer/null is trace-equal for these address-computing rows; &mut aliasing discipline judged NON-BLOCKING for the reasons in Audit 2.
- Named FAIL rows: none.
