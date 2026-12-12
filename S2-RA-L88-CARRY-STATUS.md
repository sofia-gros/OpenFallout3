# S2-RA-L88-CARRY — Status (VM re-audit, READ-ONLY)

Lane: S2-RA-L88-CARRY (scoped carry audit)
Subject: L88 re-home carry, commit 8d5cb91e083676fe32717bc9dd093135b6e7b844 on PC branch port/s2-w61 (worktree A:\Project\openfo3-s2-w61), parent int6 @ e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b. File: crates/fo3_gamebryo_core/src/flag_predicates.rs only.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-l88-carry/ (carry-8d5cb91.txt, base-e4ba0ba.txt, w27-b1db4de.txt, diff-base-carry.txt, block71-*.txt, test100-*.txt, inserted-lines.txt, ledger-line88.tsv)

## VERDICT: PASS

Ledger-S001 line 88 (0x00403360) `EffectChain::total_for` on the int6 lineage at 8d5cb91 is a verbatim carry of the RA-FIX-proven w27 @ b1db4de body and test, standing on owner types byte-identical between int6 @ e4ba0ba and w27 @ b1db4de. Every element of the carried body matches the RA-FIX proven trace and the ledger line-88 field-6 trace (gate order included).

## Stage log
- [x] Stage 0: status file written FIRST; disposition, impl-fin, RA-FIX records and ledger line 88 read.
- [x] Stage 1: textual identity + anchors (below).
- [x] Stage 2: owner-segment identity + element judgement (below).
- [x] Stage 3: carried test verbatim + expectations recomputed (below).
- [x] Stage 4: naming grep + commit scope (below).
- [x] Stage 5: verdict + marker grep on this record (below).

## §1 Fetches and textual identity (own fetches from the PC, per-file git show)

| File @ rev | Lines | Blob SHA-1 computed locally from fetched bytes | PC git ls-tree |
|---|---|---|---|
| flag_predicates.rs @ 8d5cb91 (w61) | 4355 | 55358a79e541fd0c4367a6d8ff09c95bc3df2ea4 | 55358a79… (match, = finisher claim) |
| flag_predicates.rs @ e4ba0ba (w61) | 4184 | e59da1f4763209b1a22aeef619da0d4bb0a7daa5 | e59da1f4… (match) |
| flag_predicates.rs @ b1db4de (fetched from the w27 worktree itself) | 4603 | a7522a62bda1dccd03c3a08a4961cc7ffeec80a4 | a7522a62… (match) |

- Diff base → carry (diff-base-carry.txt): exactly 2 hunks, 171 added lines, 0 deleted lines (the only `-` line in the raw diff is the `---` header). Insertions only.
- Constructive proof: base + block + test inserted at the anchors below reproduces the carry file line-for-line (4355 lines, exact equality in my reconstruction script).
- Block extraction (mine, from both fetched files): carry lines 2875–2945, w27 lines 3046–3116 — 71 lines each, SHA-256 e7a25a166cf30090d52f6968b1aa75ade586fbc9b193f34ba011d5df7b877740 for BOTH (diff: identical). This also equals the finisher's PC-extracted hash and the disposition scratch copy.
- Test extraction (mine): carry lines 4235–4334, w27 lines 4482–4581 — 100 lines each, SHA-256 8d2da6e75f5c3a225e5646f97ca5038d370615dec42df1bc8d3c41bedceedd4b for BOTH (diff: identical; also equals the finisher hash and the disposition scratch copy).
- Anchors, identical in carry and w27: the block sits after the `FormListFields` impl close (the last owner impl before the test module), immediately before `#[cfg(test)]`; the test sits immediately before the `text_record_replace_only_when_different` test, which int6 already carries.

## §2 Owner-segment identity (the carry's foundation, re-verified on fetched bytes)

- My extraction of the `EffectHolder` + `EffectItemFields` segment (doc comment through the end of `copy_from_source`, structs + getters + `apply_kind` + `copy_from_source`): 177 lines / 4512 chars, SHA-256 b7c85622b41b46163e1f2203b1df4b9ca029c2d14a33dd569cb658a353bfef3f — IDENTICAL in base @ e4ba0ba, w27 @ b1db4de, and carry @ 8d5cb91. The disposition's byte-identity claim is confirmed (its narrower 4378-char cut is a subset of this segment).
- `RecordTypeTable` segment (struct + `new` + `entry`): likewise identical across the three revs (my cut SHA-256 d863311c436e8f2d421406c9534f9052ffdb6ebd3e37bc82ea1874ea8c034ba2); `entry(index)` returns the entry's 4 DWORDs, so `table.entry(..)[0]` is table dword 0.
- Field meanings on THIS tree, read from the fetched base text: `EffectHolder { flags (+0x58 DWORD), table_index (+0x98), range_value (+0x9C) }`; `EffectItemFields { value_at_0 (+0x0), value_at_8 (+0x8), presence (+0xC), holder, … }` — exactly the fields and offsets the carried body accesses (`item.holder.table_index`, `item.holder.range_value`, `item.presence`, `item.value_at_8`, `item.value_at_0`, `item.holder.flags`). All fields are private and `EffectChain` is in the same module, as on w27.

## §3 Element judgement — carried `total_for` vs RA-FIX proven trace + ledger line-88 trace

Body text is verbatim (§1), so each element below was read in the whole-file context of the carry file and checked against both traces:

| Element | Carried body (carry @ 8d5cb91) | RA-FIX trace / ledger line 88 |
|---|---|---|
| Running total | `let mut total = 0.0f32`, returned at end | total = 0.0f, RET total — match |
| Scan order | `for item in &self.items` in stored order | WHILE cursor chain walk — match |
| Archetype pre-gate | `item.holder.table_index != archetype as u32` → skip | holder +0x98 vs arg1; ledger `setting->archetype==archetype` — match |
| Gate 1 (FIRST) | `associated != 0x49` → `first = table.entry(holder.table_index)[0]`; `(first >> 1) & 1 == 1 && item.holder.range_value != associated` → skip | arg3 gate first: 0x49 bypass, table dword-0 bit 1, holder +0x9C vs arg3; ledger field 6 writes the same condition first (`associatedActorValue==0x49 \|\| !(table[archetype] bit 1) \|\| setting->associatedActorValue==associatedActorValue`) — match |
| Gate 2 (SECOND) | `range != 3 && item.presence != range` → skip, evaluated after gate 1 | arg2 gate second: 3 bypass, item +0xC vs arg2; ledger `range==3 \|\| item->range==range` second — match |
| Count | holder bit 7 set → 0, else `value_at_8`; `<= 0` → 1 | count = bit 7 ? 0 : value_at_8, ≤0 → 1 — match |
| Base | holder bit 8 set → 0, else `value_at_0` | base = bit 8 ? 0 : value_at_0 — match |
| Amount | `base.wrapping_mul(count) as f32` (one rounding) | (base wrapping_mul count) as f32, single rounding — match |
| Sign | holder bit 2 set → `total -= amount`, else `total += amount`; f32 store per item | bit 2 → subtract else add; per-item f32 store — match |

No element differs.

## §4 Carried test

- Text: byte-identical to w27 @ b1db4de's test (§1, SHA-256 8d2da6e7… both) — zero textual difference, gate-order cases included. No alteration to fit an implementation.
- Expectations recomputed by me from the canon trace against the fixture (add 10×3, subtract 4×2 with holder bit 2, other_type table_index 1, wrong_range range_value 8, unit_count count 0→1 giving 6×1, suppressed holder bits 7+8 giving 0; table entry 2 dword 0 = 0b10, bit 1 set): (2,7,1) → 0.0 (discriminating: arg2=7 fails presence 1 for every item; the gate-swapped reading yields 28), (2,3,0x49) → 128.0, (2,1,7) → 28.0, (2,3,7) → 28.0, (2,1,0x49) → 128.0, (2,2,0x49) → 0.0, bit-1-clear table (2,1,999) → 128.0, empty chain → 0.0. All eight assertions in the carried test equal these values — the same eight RA-FIX verified.

## §5 Naming grep + commit scope

- Inserted lines (171, extracted from my own diff): no `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`; no canon addresses. The only hex constants present are 0x49 (the canon bypass value, a data constant) and the field offsets +0x0 / +0x8 in the doc comment.
- Commit scope re-verified on the PC: `git show --name-status 8d5cb91` = exactly one file, `M crates/fo3_gamebryo_core/src/flag_predicates.rs`, parent e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b; `git diff --shortstat` = 1 file changed, 171 insertions(+), 0 deletions; numstat 171 / 0.

## Flags
None. No tool result was flagged. Read-only throughout: per-file `git show` / `git ls-tree` / `git show --name-status` via ssh-pc.sh (windowless); no commits, no code changes, no pushes, no builds/tests (test execution belongs to the CK / batch lanes).
