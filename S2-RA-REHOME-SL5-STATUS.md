# S2-RA-REHOME-SL5 — STATUS / DELIVERABLE (independent element re-audit)

Lane: S2-RA-REHOME-SL5 (STEP 2, VM-side, read-only — no code changes, no ledger edits, no flips)
Target: REHOME-SL5-IMPL commit **84f17a28bc632e82e5ef876115087e5de18e663d** (w40, branch port/s2-w40, base int6 @ ba5800b6788139501347c110f84dfc5fdc4688bd), crates/fo3_gamebryo_core/src/extra_data.rs +205/−0.
Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 ✓ (re-verified this lane).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-sl5/ (disasm_ra.py + dis_ra.txt/dis_clean.txt — this lane's own capstone listings; ra-sl5.diff; extra_84f17a2.rs; extra_ba5800b.rs; added_lines.txt).

## Fetch / identity verification
- PC `git log` on w40: HEAD = 84f17a2, parent ba5800b ✓; `git show --stat` = 1 file, 205 insertions(+), 0 deletions ✓ (matches the impl claim exactly).
- Files fetched via PC cmd-form `git show` → scp (inline quoted options, explicit file paths). SHA-256 equal on both sides: diff 040b6dc1b252612b3fcb102cb65605dd08208032bb160bc4482c6c41fa8ba010; commit file f3c5fd2e14d59f74feb0069953e97ce041ea24c0da45c15d7ac01920677466d5 (== the impl lane's recorded transferred-file hash ✓); base file 064b554e63f5d94f840b7744f5b614e0fdde3be83055d1fcfca99f222e7d1ff6 (== the analysis lane's recorded int6 @ ba5800b hash ✓).
- Local CRLF-normalised diff base→commit: exactly 205 added lines, 0 removed — purely additive; no existing body, arm, struct, or test modified ✓.

## VERDICT TABLE — all 7 rows PASS

| ledger line | VA | type (dec/hex) | verdict | basis |
|---|---|---|---|---|
| L804 | 0x0041ed40 | 29 / 0x1D | **PASS** | D-SL5-1 re-judged fresh for the empty-Vec form — PASS, §3 |
| L811 | 0x0041f030 | 53 / 0x35 | **PASS** | D-SL5-1 preserved identically (pointer-as-0) |
| L813 | 0x0041f120 | 27 / 0x1B | **PASS** | D-SL5-1 re-judged fresh — PASS, §3 |
| L830 | 0x0041f8f0 | 94 / 0x5E | **PASS** | D-SL5-1 preserved identically |
| L834 | 0x0041fa20 | 115 / 0x73 | **PASS** | D-SL5-1 re-judged fresh — PASS, §3 |
| L825 | 0x0041f6c0 | 120 / 0x78 | **PASS** | D-SL5-2 preserved identically, §4 |
| L826 | 0x0041f740 | 121 / 0x79 | **PASS** | D-SL5-2 preserved identically, §4 |

No FAIL rows, no blockers.

## 1. Independent disassembly (this lane's own capstone run, dis_ra.txt)

R4 group (all 5 bodies re-disassembled; instruction-identical except type byte + vtable immediate):
- Type byte from the ctor store `mov byte ptr [esi+4], imm`: t29 0x1d · t53 0x35 · t27 0x1b · t94 0x5e · t115 0x73 ✓. Next link `[esi+8]=0` ✓. Vtables t29 0xdb71d4 · t53 0xdb71e0 · t27 0xdb71ec · t94 0xdb724c · t115 0xdb7258 (substrate, module convention).
- `push 8; mov ecx,0x1090a78; call 0x86b930` = alloc(**8**) in all five ✓ — the ONLY call in each body (no member ctor call).
- Success branch: `mov [eax],0; mov [eax+4],0` — both member dwords zeroed ✓. Failure branch: `xor eax,eax`. Single payload store `mov [esi+0xc], eax` — pointer-or-null at payload+0 ✓. Returns `this`, plain `ret` ✓.

R58 group (both bodies): type bytes 0x78=120 / 0x79=121 from the ctor store ✓; `[esi+8]=0`; vtables 0xdb7234 / 0xdb7240; `mov [esi+0xc], ebx` with ebx=0 — payload dword 0 = 0 ✓; dead walk re-proven in §4.

## 2. Ctor bodies + type-byte keying (S1 traps) — all correct

Added ctors (extra_84f17a2.rs :3408–3447), each checked against the `type_id()` arm of the variant it builds (arms re-read in the audited file):
- `new_for_type_29` → `ExtraFollower::new(vec![])`; arm `ExtraFollower(_) => 0x1D` = 29 ✓ — NOT `ExtraDataValue29` (type 41) ✓
- `new_for_type_53` → `ExtraDataValue35::new(0)`; arm `=> 0x35` = 53 ✓ — NOT `new_for_type_35`/`ExtraIntValue23` ✓
- `new_for_type_27` → `ExtraRunOncePacks::new(vec![])`; arm `=> 0x1B` = 27 ✓
- `new_for_type_94` → `ExtraDataValue5E::new(0)`; arm `=> 0x5E` = 94 ✓
- `new_for_type_115` → `ExtraSayTopicInfoOnceADay::new(vec![])`; arm `=> 0x73` = 115 ✓
- `new_for_type_120` → `ExtraDataValue78::new(0)`; arm `=> 0x78` = 120 ✓ — NOT `new_for_type_78`/`ExtraByteData` ✓
- `new_for_type_121` → `ExtraRoom::new(0)`; arm `=> 0x79` = 121 ✓

Structural confirmations: `payload_dword_at` @0xC arms exist ONLY for the four dword types (ExtraDataValue35, ExtraDataValue5E, ExtraDataValue78, ExtraRoom) — NO arm for 29/27/115 ✓; no `set_payload_dword_at` arm for the list types ✓; the only `payload_dword_at` mentions in the 205 added lines are test assertions. No new variant/helper/projection was added (added fns = exactly the 7 ctors + 5 tests).

## 3. D-SL5-1 RE-JUDGEMENT for types 29/27/115 — **PASS** (fresh judgement; RA-SL5's verdict NOT inherited)

Question charged: canon stores, at payload+0, a pointer to an alloc(8) member whose two dwords are both zeroed (or null on alloc failure). int6 holds no pointer slot for these types at all: the member is an inline `Vec`, and the ctor builds it empty (`vec![]`). Is the empty-Vec representation element-exact for the canon ctor trace?

Judgement: **PASS — element-exact for every observable element of the trace**, on the following binary-grounded reasoning:

1. **The member's contents are exactly reproduced.** Canon's member at ctor exit is 8 bytes, both dwords 0 — i.e. a list object in its empty state (null head / zero count in either field order; both fields are 0, so the interpretation does not matter). Every reader-observable property of that member is "contains no items": iteration yields nothing, and int6's own landed surfaces for these classes agree — the variant docs state the ctor allocates the follower/pack/pair list and save-size counts its non-null items (0 after this ctor). An empty `Vec` has exactly those properties. The zeroed dword pair ≡ empty list is not an analogy; it is the same state, and the re-home is strictly more faithful than w27 here because the member's *contents* (empty) are now represented instead of only its address slot.
2. **The pointer-or-null store has no observable counterpart to lose.** The stored value in canon is the member's heap address — a run-varying value no reader can check for equality against anything, and on int6 the member's identity is the entry itself (inline), so there is no address-valued element in the model's vocabulary. Crucially, no reader can observe the slot: for these three types `payload_dword_at(0xC)` returns `None` in the audited file (verified §2, and pinned by test 5), so no landed reader observes payload+0 as a scalar or dereferences it — the same reader situation RA-SL5 audited on w27, re-verified here on the int6 surface.
3. **The alloc-failure branch is not distinguishable, and that costs nothing.** Canon failure: payload+0 = 0, no member exists. int6: an empty member always exists. A reader distinguishing these would have to test payload+0 for null — impossible per (2) — and any downstream behaviour that dereferences the absent member is undefined behaviour in canon, which the owner's 2026-12-05 ruling places outside the 100%-matching target. On w27 the same indistinguishability held in reader-observable terms; the form changed, the observable content did not shrink.
4. Therefore the empty-Vec ctor reproduces the canon trace element-for-element on all elements that exist in the model (type byte, unlinked, member empty) and loses no element that any reader can observe. **D-SL5-1 for types 29/27/115: PASS in its new form (NON-BLOCKING).**

For types 53/94, D-SL5-1 is **preserved identically**: the variants hold the single dword, the ctors store 0, and the existing `payload_dword_at` @0xC arms read back `Some(0)` — same representation and same unrepresented success-branch pointer value RA-SL5 judged. Does not re-open.

## 4. D-SL5-2 (dead walk, types 120/121) — PRESERVED IDENTICALLY, confirmed

Re-proven from this lane's own listing (t120 @0x41f6c0; t121 @0x41f740 identical in shape): `xor ebx,ebx` → `mov edi,ebx` (edi := 0, produced locally; no instruction between writes ebx/edi from memory or any global) → `cmp edi,ebx` (0 vs 0, ZF=1 unconditionally) → `je` always taken → the InterlockedDecrement/vtable-call block is unreachable; no back-edge (single conditional block, not a loop). The ctor's only observable elements are type byte + next=0 + payload dword 0 = 0, exactly what `ExtraDataValue78::new(0)` / `ExtraRoom::new(0)` build (the same constructions the landed SL3 cap uses inline for these types). **D-SL5-2: NON-BLOCKING, stands unchanged.**

## 5. Naming grep + test audit

**Naming (on the 205 added lines):** grep for `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, canon VAs and any hex literal ≥4 digits — **NONE FOUND**. Added text is English descriptive prose + the family `new_for_type_<decimal>` names. Clean.

**Tests (module `sl5_rehome_tests` @ :10496; 5 tests, all present):**
1. `member_and_container_ctor_tables_cover_every_row` — table lengths exactly 5 and 2; 7 type bytes pairwise distinct; type 78 explicitly absent (hex/decimal trap guard) ✓
2. `every_member_ctor_builds_single_dword_entry` — split by representation as spec'd: 53/94 assert `type_id()` + `payload_dword_at(0xC)==Some(0)`; 29/27/115 assert `type_id()` + the matched variant's collection `is_empty()` ✓
3. `every_container_ctor_builds_empty_head_entry` — 120/121 `type_id()` + `payload_dword_at(0xC)==Some(0)`, explicit 120 ≠ 121 ✓
4. `member_ctor_names_are_keyed_by_decimal_type_byte` — **discriminates the S1 traps directly**: matches each ctor's entry against its variant AND negative-matches the trap variants (`!ExtraDataValue29` for 29, `!ExtraIntValue23` for 53, `!ExtraByteData` for 120), plus `type_id()` == decimal byte for all 7 ✓
5. `member_alloc_list_entries_hold_no_pointer_dword` — **pins the D-SL5-1 form change**: for 29/27/115 asserts `payload_dword_at(0xC)==None` AND the typed getters (`get_extra_follower` / `get_extra_run_once_packs` / `get_extra_say_topic_info_once_a_day`) return the empty collection; for 53/94 asserts `Some(0)`. A future edit collapsing the two representations fails this test ✓

Weakness (named, non-blocking, inherent to D-SL5-1): the tests cannot discriminate canon's alloc size (8) or the member zeroing as such — those elements rest on the disassembly evidence in §1, as in RA-SL5. Within the model, every modelled element is discriminated. (Test execution itself is the impl lane's recorded PC run, 174/0 = 169 baseline + 5; this read-only lane does not re-run it.)

## Stage log
- [x] Stage 0: early status written (Improvement #22); analysis (spec), impl, and original RA-SL5 records read.
- [x] Stage 1: diff @84f17a2 + commit/base files fetched via PC `git show` → scp; SHA-256 verified equal both sides and against both predecessor lanes' recorded hashes; additive-only (+205/−0) confirmed by stat and by local normalised diff.
- [x] Stage 2: own capstone disassembly of all 7 canon ctor bodies (MD5-verified exe) — alloc(8), zeroed member dwords, pointer-or-null store, R58 dead walk all re-derived; 7 ctor bodies + `type_id()` arms + projection arms audited in the fetched file.
- [x] Stage 3: D-SL5-1 re-judged FRESH for 29/27/115 (§3: PASS); D-SL5-1 (53/94) and D-SL5-2 (120/121) confirmed preserved identically; naming grep clean; 5 tests audited for discrimination.
- [x] Stage 4: DELIVERABLE COMPLETE — 7/7 PASS, no blockers, no code changes, no ledger edits, no flips.
