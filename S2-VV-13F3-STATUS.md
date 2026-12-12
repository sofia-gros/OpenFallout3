# S2-VV-13F3 STATUS — Fix of RA-46 mismatch row 0045ae90 only

Lane: VV-13F3 (fix lane; implementer of this fix — see the class
statement at the bottom). Scope: EXACTLY ONE row, 0045ae90
(`SpellListOwner::add_form`), canon file
src/f3staging/f3blk_00440000_o2.cpp (ledger chunk S003). Row 00448f60,
the 37 hold rows, and every other file were not touched.
Worktree: fresh local clone `git clone --local` of vv-13f into
~/workspace/openfallout3/vm-drafts/vv-13f3, checked out at 9daa48a,
origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git,
git identity set in the clone. Nothing pushed.

## Canon trace for 0045ae90 (ground truth)

Read directly from the canon body in
f3_decomp/src/f3staging/f3blk_00440000_o2.cpp (unit located via
f3_decomp/build/units.json → `src/f3staging/f3blk_00440000_o2.cpp`;
body at the `SpellListStandIn_45ae90::FUN_0045ae90` definition,
~line 2013 per RA-46), cross-checked element-for-element against the
ledger-S003.tsv canon_trace for row 0045ae90 — the two agree exactly:

1. IF the manager block flag (flag5A6 on the global state) is set:
   CALL the add-spell row (0045add0) with the form itself
   reinterpreted as a spell item — `(SpellItem*)form` — DISCARD that
   call's result; RET true. (The casts below do NOT run in this
   branch; the stored entry is the form object itself, so later rows
   read its real form id and its flags dword at +0x08.)
2. spell = dynamic_cast to spell item of form.
3. levSpell = dynamic_cast to leveled spell of form. (Both casts run
   before either branch, in this order.)
4. IF spell: RET add-spell row(spell).
5. IF levSpell: RET add-leveled row(levSpell).
6. RET false.

## The defect (per RA-46 §B) and the fix

Defect: the port's blocked branch built
`SpellItem::from_token(form.token())` — form_id and flags zeroed —
and added that, discarding the full item the seam already carried
for spell/leveled forms. A blocked-added spell with flags bit 5 set
would be skipped by canon's 0045aa10 but reported by the port
(flags read as 0) with form id 0.

Changes — all in crates/fo3_esm/src/spell_list.rs, the only file
modified (diff: 64 insertions, 12 deletions):

1. `SpellFormKind::Other(usize)` → `Other(SpellItem)`: the variant
   now carries the form's own item value (identity token, real form
   id, flags dword), like the Spell/Leveled variants. This is
   required by canon element 1: the blocked branch reinterprets ANY
   form, including one whose casts both fail, so the form's id/flags
   must be present in the seam for every cast outcome. (The enum is
   used only inside spell_list.rs — verified by crate-wide grep —
   so no other file or row is affected; the non-blocked `Other`
   branch still returns false.)
2. New accessor `SpellFormKind::form_item() -> SpellItem` returning
   the carried item for every variant — the form itself read as a
   spell item. `token()` is re-expressed through it (same value).
3. `add_form` blocked branch is now exactly canon element 1:
   `self.add_spell(Some(form.form_item()), env); return true;` —
   the add-spell call runs first, its result is discarded, then
   true is returned. Call order, early-exit placement and return
   value match canon; no lazy-evaluation, short-circuit or overflow
   semantics changed. The non-blocked path (elements 2–6) is
   untouched.
4. Tests: the one existing construction of `Other(1234)` in
   `add_rows_gates` updated to `Other(item(1234, 0, 0))` (assertions
   unchanged). New test `add_form_blocked_stores_the_form_itself`
   pins the blocked branch for all three cast outcomes: return true,
   and the stored spell-list entry equals the full form item
   (token, non-zero real form id, flags with bit 5 set); it also
   pins the cross-row consequence from RA-46 — a stored entry with
   flags bit 5 set is not reported by `report_unflagged`
   (row 0045aa10's read of the stored flags).

No decompiler identifiers appear in the port code or comments.
`SpellItem::from_token` remains as a pub API (now unused by this
row); removing it was out of scope.

## Test results

Command (VM discipline: 1.99.1 toolchain bin prepended to PATH,
`flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=target-vv13f3, deleted after the run):
`cargo test -p fo3_esm --lib -- chunk_scan:: slot_save:: spell_list:: scratch_text:: singletons::`
Result: **26 passed; 0 failed; 358 filtered out** — the RA-46
baseline of 25/25 plus the 1 new pinning test, all green.

## Commit

72c6cc0 "VV-13F3: fix 0045ae90 blocked branch to store the form
itself as the spell item" — on top of 9daa48a, in the vv-13f3 clone
only, NOT pushed.

## Class statement

This row is class (b): it was fixed by THIS lane (VV-13F3), so it
is **NOT flip-ready**. It becomes flip-ready only after a DIFFERENT
lane independently re-audits the final form at commit 72c6cc0
against the canon trace above. No ledger rows were flipped by this
lane. No holds were encountered: every element of the fix is proven
from the canon body / ledger trace quoted above.
