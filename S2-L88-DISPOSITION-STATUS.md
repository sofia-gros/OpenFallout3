# S2-L88-DISPOSITION — Status / Deliverable

Lane: S2-L88-DISPOSITION (read-only disposition, VM-side; NO code or ledger changes)
Subject: Ledger-S001 line 88, VA 0x00403360, `EffectChain::total_for` (effect-chain gated total)
Current standing: 合格 on the w27-lineage BESPOKE-5-FIX evidence (fix commit b1db4de + RA-FIX PASS + batch snapshot 274/0; ledger-S001 486 → 488).

## DISPOSITION: NOT ON int6 — REAL IMPL SLICE REQUIRED (pure additive carry, +1 test)

The L312 disposition's §6 flag is CONFIRMED independently, in full: L88 was NOT
re-homed by RHB5-XD/INT-27, and — unlike L312 — its body does NOT exist on int6 in
any form. The owners it rides on (`EffectItemFields`/`EffectHolder`, L59/L64) ARE
present on int6, byte-identical to w27, so the re-home is a pure additive carry of
the w27 @ b1db4de `EffectChain` block (71 lines) + its test (100 lines) into int6's
flag_predicates.rs — no re-expression, no seam adaptation, no body changes anywhere
else. Then the standard chain: scoped RA → CK → record-only re-point batch.
Expected test-count delta: **+1** (315/0 → 316/0 if this slice lands first; see §5
sequencing note vs the L312 slice).

## §1 Evidence base (all verified this lane, read-only)

- int6 HEAD verified on PC: `e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b`, branch
  port/int-20261205, tree clean (porcelain 0).
- int6 flag_predicates.rs @ HEAD: git blob `e59da1f4763209b1a22aeef619da0d4bb0a7daa5`
  (PC `git rev-parse` + locally computed git-blob SHA-1 over the byte-exact
  `git show` fetch BOTH match). This is exactly the RHB5-FP cap blob (9229aab,
  INT-27 merge 3) — the file has not changed since INT-27.
- w27 verified on PC: HEAD 55852b7, ancestry 55852b7 → 9cc1541 → **b1db4de** →
  f63768e. flag_predicates.rs blob @ b1db4de = `a7522a62bda1dccd03c3a08a4961cc7ffeec80a4`,
  @ f63768e = `24d656c95a0314ef77a7b841c27bca3c2e3d2e69`; extra_data.rs blob
  @ b1db4de = `7b1fb33fcd499e1f33e22b50ac920eb8ffdc64c9` — all three locally
  reproduced from fetched bytes, all matching S2-RA-GEN-S001-BESPOKE-5-FIX-STATUS.md.
  `git show --stat b1db4de` = 2 files, 61 insertions / 28 deletions — matches RA-FIX.
- Ledger: read directly this lane (read-only awk on
  ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv): line 88 = 0x00403360,
  NF=8, field 5 = 合格 — consistent with the L312 disposition lane's read and
  with the batch flip record (below). (Ledger field-6 trace independently matches
  the RA-FIX mapping: gate condition written as
  `associatedActorValue==0x49 || !(table[archetype].bit1) || setting->associatedActorValue==associatedActorValue`,
  then `range==3 || item->range==range` — associated gate first.)
- Scratch (byte-exact fetches + extracted slice blocks):
  ~/workspace/openfallout3/step2-scratch-l88-disposition/{int6-flag.txt,
  w27-b1db-flag.txt, w27-f637-flag.txt, diff-f637-b1db.txt, effectchain-block.txt,
  effectchain-test.txt}.

## §2 Verified negative — the L88 body does NOT exist on int6 (content search)

Searched by CONTENT (the RA-FIX proven trace), not by name alone:

| Probe (int6 @ e4ba0ba) | Result |
|---|---|
| `git grep EffectChain / total_for / effect_chain` over the whole tree (all crates) | **zero hits** |
| `EffectChain` / `total_for` / `effect_chain_total_adds_and_subtracts_gated_items` in flag_predicates.rs | **absent** — no struct, no impl, no test |
| Literal `0x49` (the arg3 bypass value) anywhere in flag_predicates.rs | **zero hits** — the gate cannot be present in re-expressed form in this file |
| `wrapping_mul` (the contribution product) in flag_predicates.rs | **zero hits** |
| Gate shape `associated != 0x49 … (first >> 1) & 1 … holder.range_value` / `range != 3 … item.presence` | **absent** — no carrier, no plausible re-expression |

What int6 DOES have (the landing pad, all in flag_predicates.rs @ e4ba0ba):
- `EffectHolder` @2594 (fields flags / table_index = holder +0x98 / range_value =
  holder +0x9C) and `EffectItemFields` @2616 (presence = item +0xC, value_at_0,
  value_at_8, holder, …) with `apply_kind` (L59) and `copy_from_source` (L64) —
  carried by RHB5-FP (cap 9229aab, INT-27 merge 3, blob e59da1f4…).
- **Byte-identity proven this lane:** the `EffectHolder`+`EffectItemFields` segment
  (4,378 chars, structs + getters + apply_kind + copy_from_source) extracted from
  int6 @ e4ba0ba and from w27 @ b1db4de is IDENTICAL; the `RecordTypeTable`
  segment (struct + `new` + `entry`, 638 chars) is likewise IDENTICAL. All fields
  are private but `EffectChain` lives in the same module — the w27 body's direct
  field accesses (`item.holder.table_index`, `item.holder.range_value`,
  `item.presence`, `item.value_at_8`, `item.value_at_0`, `item.holder.flags`)
  compile unchanged.
- The L59/L64 tests are present (`effect_item_apply_kind_gates_on_holder_bits`
  @3985, `effect_item_copy_from_source_gates_each_field` @4011); the L88 test is not.
- Test census of the file: int6 flag_predicates has 87 `#[test]`s vs w27's 90.
  The L88-relevant delta is exactly ONE test (`effect_chain_total_…`) and ONE body
  (`total_for`). (The other two missing tests belong to the unrelated
  `floats_approximately_equal` family — a different row, out of scope here.)
- NOT-carried statements re-verified in the records: RHB5-FP impl status Stage 3
  ("EffectChain / L88 test NOT carried"), RA-RHB5-FP ("EffectChain / L88 test NOT
  carried (correct — L88 out of scope)"), RHB5-XD carried L590 only (extra_data.rs),
  INT-27's name-list-verified 13 additions contain no effect-chain test, and the
  BESPOKE-5 analysis §5.4/§7 flip statement explicitly excludes L88. No status file
  records an L88 re-point.

## §3 Verified w27 basis — the row's current evidence chain is intact

- Fix: GEN-FIX (S2-GEN-S001-BESPOKE-5-FIX-STATUS.md) → commit
  **b1db4de01d0f32bd1f0661691d4450fcc64604e0** on port/s2-w27 (parent f63768e;
  live-verified this lane, §1) → RA-FIX **PASS** (S2-RA-GEN-S001-BESPOKE-5-FIX-STATUS.md,
  binary re-verified) → CK-FIX PASS (blob identity direct match on the LF tree) →
  BATCH snapshot @ b1db4de **274/0**, both rewritten test names present/ok, flips
  L88 + L312, ledger-S001 486 → 488. Chain complete; L88's 合格 rests on b1db4de
  until the §5 re-point lands.
- The fix itself (my own diff f63768e → b1db4de of the fetched files, scratch
  diff-f637-b1db.txt): flag_predicates.rs changes are ONLY (1) the doc wording of
  the gate mapping, (2) the two gate blocks of `total_for` un-swapped, (3) the
  test rewritten. Everything else in `total_for` is byte-identical to f63768e.
- RA-FIX proven trace (the reference for the carry): `total_for(table, archetype,
  range, associated)` — archetype vs holder +0x98 (`table_index`); **arg3 gate
  FIRST**: `associated != 0x49` → table entry (index = holder +0x98, dword 0)
  bit 1 set AND `holder.range_value` (+0x9C) != associated → skip; **arg2 gate
  SECOND**: `range != 3` → `item.presence` (+0xC) != range → skip. Contribution:
  count = holder bit 7 ? 0 : value_at_8, ≤0 → 1; base = holder bit 8 ? 0 :
  value_at_0; amount = (base wrapping_mul count) as f32 (single rounding);
  holder bit 2 → subtract, else add; per-item f32 store into the running total.

## §4 The impl slice specification (NOT run by this lane)

**Slice: REHOME-BESPOKE-5-FP2 / L88 carry (name for the coordinator to assign).**

1. **Worktree**: fresh LOCAL clone of A:\Project\openfo3-int6 @ then-current HEAD
   (never a network clone; git identity set immediately), new branch port/s2-wNN
   (coordinator assigns). Baseline re-verified at clone time (HEAD + the §5
   tripwire baseline count); STOP if different.
2. **Edit — flag_predicates.rs ONLY, pure insertions, zero modifications/deletions:**
   - (a) Insert the `EffectChain` block VERBATIM from w27 @ b1db4de (blob
     a7522a62…): doc comment + `pub struct EffectChain { items: Vec<EffectItemFields> }`
     + `impl EffectChain { new, total_for }` — **71 lines** (extracted block in this
     lane's scratch, effectchain-block.txt). Insertion point: exactly where w27
     has it — after the `FormListFields` impl, immediately before `#[cfg(test)]`
     (int6's file tail has the identical shape: FormListFields is the last owner
     before the test module).
   - (b) Insert the test VERBATIM from w27 @ b1db4de at the end-position it
     occupies relative to its neighbours (in w27 it sits immediately before
     `text_record_replace_only_when_different`, which int6 already has — insert
     directly before that test): `effect_chain_total_adds_and_subtracts_gated_items`
     — **100 lines**.
   - Expected diff: flag_predicates.rs only, ≈ +171/−0. Any modification or
     deletion of an existing line, or any diff in another file = STOP.
   - Trace fidelity is by construction (verbatim carry of the RA-FIX-PASS body);
     the owners and table it reads are byte-identical on int6 (§2), so NO
     re-expression decision arises — unlike L590's route-A trap, there is no
     seam difference to fall into. Naming grep on the carried text: clean in the
     w27 source (RA-FIX verified); re-run on the slice diff per programme habit.
3. **Test adaptation: NONE needed — verbatim carry.** The w27 test
   `effect_chain_total_adds_and_subtracts_gated_items` (fixture: 6 items —
   add 10×3, subtract 4×2 (holder bit 2), other_type (table_index 1),
   wrong_range (range_value 8), unit_count (count 0 → 1), suppressed (holder
   bits 7+8 → 0); table entry 2 dword 0 = 0b10, bit 1 set) with its 8
   canon-computed assertions:
   - `(2,7,1) → 0.0` — DISCRIMINATING (arg2=7 gates presence 1 for every item;
     the swapped pre-fix model yields 28)
   - `(2,3,0x49) → 128.0` — both gates bypassed
   - `(2,1,7) → 28.0` — presence gate passes at 1, range gate drops range-8 item
   - `(2,3,7) → 28.0` — presence bypassed only
   - `(2,1,0x49) → 128.0` — range bypassed only
   - `(2,2,0x49) → 0.0` — presence mismatch excludes all
   - bit-1-clear table, `(2,1,999) → 128.0` — range gate inert without table bit 1
   - empty chain → 0.0
   All fixture constructors (`EffectItemFields::new`, `EffectHolder::new`,
   `RecordTypeTable::new`) exist on int6 with identical signatures (§2).

## §5 Exact re-point basis + chain (NOT run by this lane)

Basis statement (for the re-point batch to record, on completion of the chain):
"Ledger-S001 line 88 (0x00403360) now stands on the int6 lineage: body
`EffectChain::total_for` in flag_predicates.rs, carried verbatim from w27 fix commit
b1db4de01d0f32bd1f0661691d4450fcc64604e0 (blob a7522a62bda1dccd03c3a08a4961cc7ffeec80a4)
as slice commit <SLICE> on an int6 clone (owners EffectItemFields/EffectHolder and
RecordTypeTable byte-identical on int6 @ e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b,
flag_predicates.rs blob e59da1f4763209b1a22aeef619da0d4bb0a7daa5), with evidence chain
S2-L88-DISPOSITION-STATUS.md + <RA status> (scoped re-audit vs int6 code) + <CK status> +
<batch status> (PC snapshot build/test PASS at the tripwire), superseding commit
b1db4de01d0f32bd1f0661691d4450fcc64604e0 (BESPOKE-5-FIX) on port/s2-w27 as the evidence
basis for this row. Ledger-S001 合格 total unchanged (basis re-point only)."

Chain, in order:
1. **Impl slice** (§4) on PC: baseline → post-edit counts stated BEFORE the run.
2. **Scoped RA lane** (VM-side, read-only): re-audit the carried `total_for`
   against canon 0x00403360 from the exe (arg mapping [esp+0x20]/[esp+0x24],
   gate order arg3-first, bypasses 3 / 0x49, table dword-0 bit 1, +0x9C / +0xC
   fields, contribution arithmetic) — re-judging on the int6 text, not inheriting
   RA-FIX's w27 judgement (same discipline as L312 §5 note (i)). No modelled /
   UB-class element arises in this row.
3. **CK lane** on the slice commit (blob/scope check: flag_predicates.rs only,
   pure insertions).
4. **Re-point batch** (PC snapshot): git-archive snapshot of the slice commit;
   TRIPWIRE = `cargo test -p fo3_gamebryo_core` at the then-current baseline
   **+1 exactly**, with `flag_predicates::tests::effect_chain_total_adds_and_subtracts_gated_items`
   present and ok. Record-only basis move; NO ledger edits (L88 already 合格;
   S001 total unchanged).

**Expected test-count delta: +1.** Baseline at int6 HEAD e4ba0ba = **315 passed /
0 failed** (INT-28 chain-7 smoke @ c8c0b6d = 315/0; every later commit to e4ba0ba
touched fo3_render only — INT-28B status: "no gamebryo_core files involved").
So: L88 slice alone → **316/0**. Sequencing interaction with L312 (§6): if the
L312 adapted-test slice lands first, the L88 baseline is 316 and its tripwire is
**317/0**; vice versa symmetrically. Each batch re-verifies HEAD + baseline
before proceeding; any other total = the re-point does not proceed.

## §6 Interaction with the pending L312 re-point — DISJOINT (confirmed)

- **Files disjoint:** L312's carrier is extra_data.rs (int6 blob e3b10085…,
  unchanged since INT-27); L88's carrier is flag_predicates.rs (blob e59da1f4…).
  The L88 slice (§4) touches flag_predicates.rs only; the L312 slice
  (its §5) touches extra_data.rs only (test-only). Neither diff can conflict
  with or alter the other's body, owners, or tests.
- **Rows/tests disjoint:** different ledger rows (L88 0x00403360 vs L312
  0x0040b160), different test names/modules
  (`flag_predicates::tests::effect_chain_total_…` vs the extra_data
  `set_health_percentage_stores_or_creates_when_absent`).
- **Shared points (coordination only, no technical coupling):** (1) both rows
  currently stand on the same w27 commit b1db4de — each re-point supersedes it
  per-row, independently; (2) both tripwires key on the same
  `fo3_gamebryo_core` total — hence the ±1 sequencing arithmetic in §5; the two
  slices may land in either order or be combined into one integration, provided
  each batch states its baseline before running. No other interaction.

## Stage log
- [x] Stage 0: status file written FIRST; L312 disposition (§6 flag), RA-FIX,
  GEN-FIX, RHB5-FP impl + RA, RHB5-XD, INT-27, BESPOKE-5-FIX batch + CK records read.
- [x] Stage 1: int6 HEAD e4ba0ba + flag blob e59da1f4 verified on PC and locally
  reproduced; w27 b1db4de ancestry + both flag blobs + extra blob reproduced locally.
- [x] Stage 2: content negative verified (§2) — repo-wide name grep zero, file-level
  0x49/wrapping_mul zero; owners + RecordTypeTable byte-identity vs w27 proven by
  segment comparison; NOT-carried statements re-verified in all five records.
- [x] Stage 3: w27 basis chain verified (§3) — GEN-FIX → b1db4de → RA-FIX PASS →
  CK-FIX PASS → batch 274/0, flips to 488; fix diff = gates + doc + test only.
- [x] Stage 4: slice specified (§4: verbatim 71-line block + 100-line test, +171/−0,
  one file) and re-point chain + tripwire specified (§5: +1, 316/0 standalone).
- [x] Stage 5: L312 interaction checked (§6) — disjoint files/rows/tests; only the
  shared tripwire total couples them arithmetically.
- Flags: none. No tool result was flagged. PC access read-only throughout
  (git rev-parse/show/grep via ssh-pc.sh, windowless); no code or ledger edits;
  no pushes.
