# S2-RA-S003-FLAGGED4 lane status — COMPLETE (VM scoped re-audit, OpenFallout3 STEP 2)

- Lane started 2026-12-05 11:36 JST. Scope: disposition of four ledger-S003 rows FLAGGED by lane S2-W3-S003-NEXT28 as already landed in crates/fo3_esm/src/component_forms.rs (PC worktree A:\Project\openfo3-s2-w01) while their ledger verdicts still read 関数がない未実装:
  - 0044e920 — RepairItemList copy
  - 0044e950 — RepairItemList differs
  - 0044e600 — PairValueComponent copy
  - 0044e640 — PairValueComponent differs
- Baseline: flipped cap = w01 HEAD 6b0d64a334861782648036fd7aa4102465e2b92f (NEXT27). Exe MD5 cca1519163124089e768cfe336c416a5 verified on VM copy (~/workspace/openfallout3/playercam-work/Fallout3.exe) this lane.
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp inline+quoted only. No tool result was flagged during this lane. No ledgers or code edited by this lane.
- PC state at audit time: HEAD = 3fd6cc9 (NEXT28's commit, child of the cap 6b0d64a), tree clean.

## Headline result
All four rows were ALREADY element-audited to PASS by prior lane **S2-RA-S003-NEXT16** against the exact commit that introduced them, and the audited file is **byte-identical** at the flipped cap 6b0d64a. Per Improvement #21 the prior RA PASS is cited, not duplicated. All four rows are **flip-ready**.

## Step 3 (done first): prior-RA search
- Searched all 141 ~/workspace/openfallout3/S2-RA-*-STATUS.md for the four VAs and for component_forms. Only hit: **S2-RA-S003-NEXT16-STATUS.md** (COMPLETE, PASS 27 / NOT-PASS 0, flip-ready: all 27 rows), which audited component_forms.rs at commit 269506f with every row independently disassembled from the VM exe copy. All four flagged rows are in its PASS list (verdicts quoted per row below). No other RA record mentions these rows.

## Step 1: landing commits + ancestor status (PC git, this lane)
- `git log -S RepairItemList` and `git log -S PairValueComponent` on crates/fo3_esm/src/component_forms.rs each return exactly one commit: **269506fed69ffda5a35becb29af75c5953ef3dd3** — "S003 NEXT16: component forms, slot arrays, cast cache, swap helpers" (parent 05dd338). This is the introducing commit for all four implementations AND the exact commit RA NEXT16 audited.
- `git merge-base --is-ancestor 269506f 6b0d64a` → YES: the introducing commit is an ancestor of the flipped cap, i.e. already inside build/test-verified tree states (6b0d64a was the tested baseline of NEXT27 and of NEXT28's full fo3_esm run: lib 276/0, integration 37/0, total 313 at that base).
- Landed items at 6b0d64a (git grep): PairValueComponent struct line 38, copy_from_component line 48, differs_from_component line 58; RepairItemList struct line 135, copy_from_component line 180, differs_from_component line 189.
- Unchanged-inputs proof: blob hash of crates/fo3_esm/src/component_forms.rs = **cbb60013e42b32b4aebb7be0841bd1a40df48768** at 269506f, at 6b0d64a, and at current HEAD 3fd6cc9; `git log 269506f..6b0d64a -- <file>` is empty (no commit touched the file in between). The audited implementations are byte-identical at the cap.

## Step 2: element audit — prior RA PASS cited (no duplication, Improvement #21)
Per-row verdicts from S2-RA-S003-NEXT16-STATUS.md (binary-arbitrated, own objdump of the same exe MD5):
- 0044e600 PASS — cast 0xf4627c; non-null -> copy dwords +4 then +8. (Port: PairValueComponent::copy_from_component.)
- 0044e640 PASS — null cast -> true; either dword differs -> true; both equal -> false. (Port: PairValueComponent::differs_from_component.)
- 0044e920 PASS — cast 0xf49d4c; copy dword +4 only. (Port: RepairItemList::copy_from_component.)
- 0044e950 PASS — same cast; null -> differs true; dword +4 compare. (Port: RepairItemList::differs_from_component.)
- Seam judgement (RA NEXT16 §Seams 1): casts modelled as Option — NON-BLOCKING; the null-cast branches (no-copy / differs-true) are preserved in every cast row.
- Independent corroboration: NEXT28's own binary spot-checks (not implemented by that lane) match the same shapes for 0044e600 (cast; hit copies dwords at +4 and +8) and 0044e920 (cast; hit copies the dword at +4).

## Step 4: naming grep (this lane, at 6b0d64a)
- Precise pattern (FUN_[0-9a-f] | DAT_[0-9a-f] | param_[0-9] | unk_[0-9a-f] | Stub | the four canon VAs) over component_forms.rs at 6b0d64a: **zero matches**.
- A broader pattern's only hits were the substring "unk_" inside the English word "chunk" (write_chunk_value / chunk_swap_...) — ESM chunk terminology, not decompiler identifiers. RA NEXT16's naming grep on the identical blob likewise reported zero matches for decompiler identifiers / canon addresses.

## Per-row disposition
| row | landed item (component_forms.rs @6b0d64a) | landing commit | ancestor of 6b0d64a | audit | recommendation |
|---|---|---|---|---|---|
| 0044e600 | PairValueComponent::copy_from_component (line 48) | 269506f | YES | RA NEXT16 PASS (cited) | **flip-ready** |
| 0044e640 | PairValueComponent::differs_from_component (line 58) | 269506f | YES | RA NEXT16 PASS (cited) | **flip-ready** |
| 0044e920 | RepairItemList::copy_from_component (line 180) | 269506f | YES | RA NEXT16 PASS (cited) | **flip-ready** |
| 0044e950 | RepairItemList::differs_from_component (line 189) | 269506f | YES | RA NEXT16 PASS (cited) | **flip-ready** |

No FAILs, no elements outstanding, no further build evidence needed: the introducing commit sits inside the test-verified ancestry of the cap and the file is unchanged since the audit. Recommended action for the CK/batch lane: flip all four ledger-S003 verdicts from 関数がない未実装 to 合格 citing RA NEXT16 + this disposition.
