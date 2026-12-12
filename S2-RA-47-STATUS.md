# S2-RA-47 STATUS — Independent re-audit of VV-13F3's fix, row 0045ae90 ONLY

Lane: RA-47 (judge ≠ implementer; this lane did NOT write the fix,
fixed nothing, flipped no ledger row, pushed nothing).
Target: commit 72c6cc0 in ~/workspace/openfallout3/vm-drafts/vv-13f3
(HEAD verified first-hand: 72c6cc0e565935cd3177bcdb435dbbb06aaa5484,
on top of 9daa48a). Only file changed by the fix:
crates/fo3_esm/src/spell_list.rs (64 insertions, 12 deletions —
verified by my own `git diff 9daa48a..72c6cc0`).

## VERDICT: PASS — row 0045ae90 (`SpellListOwner::add_form`)

The RA-46 §B mismatch is closed by this fix, element-for-element,
with no other element altered.

## Canon trace (derived first-hand by this lane)

Unit located via f3_decomp/build/units.json → src/f3staging/
f3blk_00440000_o2.cpp. Body read directly at lines 2013–2029
(`SpellListStandIn_45ae90::FUN_0045ae90`); the global state's
`flag5A6` is a bool field at +0x5A6 (struct lines 1634 ff., field
at line 2000). Cross-checked against the ledger-S003.tsv
canon_trace for 0045ae90 — the two agree exactly. Element list:

1. IF the global block flag (flag5A6) is set: CALL the add-spell
   row (0045add0) with the form itself reinterpreted as a spell
   item — C-style cast `(SpellItem*)form` — as a bare statement
   (result DISCARDED); RET true. The two dynamic_casts below do
   NOT run in this branch. The stored entry is therefore the form
   object itself: later rows read its real form id and its flags
   dword at +0x08.
2. spell = dynamic_cast to spell item of form.
3. levSpell = dynamic_cast to leveled spell of form. (Both casts
   run, in this order, before either branch is tested.)
4. IF spell: RET add-spell row(spell) — its result is returned.
5. IF levSpell: RET add-leveled row(levSpell) — result returned.
6. RET false.

## Element-by-element comparison (port @ 72c6cc0)

- E1 blocked condition & placement — MATCH. `add_form` tests
  `env.blocked` (the PlayerEnv seam field documented as the
  global block flag at +0x5a6) FIRST, before the kind match —
  same position as canon's flag test before the casts/branches.
  (In the seam model the two casts are precomputed by the caller
  into `SpellFormKind`; the kind value carries no side effect, so
  the canon "casts do not run in the blocked branch" has no
  observable counterpart — the same seam convention RA-46 already
  passed for the non-blocked path.)
- E1 blocked call argument — MATCH (this was the RA-46 defect).
  The branch now calls `self.add_spell(Some(form.form_item()), env)`.
  `form_item()` returns the carried `SpellItem` for EVERY variant
  (Spell / Leveled / Other all match one arm returning `*item`),
  and `Other` now carries a full `SpellItem` (token, real form_id,
  flags) instead of a bare `usize`. No `from_token` stripping
  remains in this row: the stored entry is the form itself with
  its real form id AND flags for every cast outcome, exactly the
  canon reinterpret cast's observable content.
- E1 return handling — MATCH. The add_spell call is a bare
  statement (result discarded, `;`), followed by `return true;` —
  canon's discard-then-true exactly. No lazy/short-circuit change.
- E2/E3 casts & order — MATCH (seam form). The non-blocked match
  tests Spell before Leveled, preserving canon's cast/branch
  order; the kind itself is the caller's cast result, as before.
- E4 — MATCH. `Spell(item) => self.add_spell(Some(item), env)`
  is the function tail expression: the add-spell result is
  returned unchanged.
- E5 — MATCH. `Leveled(item) => self.add_leveled(Some(item), env)`,
  result returned unchanged.
- E6 — MATCH. `Other(_) => false`.
- Non-blocked path unchanged — VERIFIED by my own diff
  9daa48a..72c6cc0: the match arms E4–E6 are byte-identical to
  the form RA-46 passed; the only code changes are the enum
  payload, `token()`/`form_item()`, the blocked branch, docs,
  and tests.

## Seam-change blast radius (checked by my own grep)

`SpellFormKind` is referenced ONLY inside spell_list.rs
(crate-wide grep over crates/**/*.rs; the `Other(usize)` in
fo3_gamebryo_core/geometry.rs is an unrelated enum). No other
file constructs or matches it, so `Other(usize)` →
`Other(SpellItem)` cannot alter any other row's behaviour.
`token()` is re-expressed as `form_item().token`, the identical
value for every variant (Spell/Leveled previously returned
`item.token`; Other previously returned the stored token, now
carried as the item's token field). Within the blocked branch,
add_spell's own player-add gate (`!env.blocked`) is untouched,
so no double side effect appears in the blocked path.
`SpellItem::from_token` remains as an unused-by-this-row pub
API — inert, not a behaviour change.

## TEST LEG (own run, fresh local clone ra-47 of vv-13f3 @ 72c6cc0)

Command (VM discipline: 1.99.1 toolchain bin prepended to PATH,
`flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=target-ra47, deleted after the run):
`cargo test -p fo3_esm --lib -- chunk_scan:: slot_save:: spell_list:: scratch_text:: singletons::`
Result: **26 passed; 0 failed; 358 filtered out** — the RA-46
baseline of 25 plus VV-13F3's new test, all green in MY clone
(not a reliance on VV-13F3's reported run).

New-test pin audit (`add_form_blocked_stores_the_form_itself`,
read first-hand in the diff): it exercises all three cast
outcomes with items carrying NON-ZERO form ids (0x111/0x222/
0x333) and flags 0x20 (bit 5 set); asserts return true; asserts
the stored node vector equals `vec![Some(form.form_item())]` —
full `SpellItem` equality (token + form_id + flags, derived
PartialEq), not just the token; asserts form_id ≠ 0 and flags
bit 5 == 1; and pins the cross-row consequence (a stored entry
with bit 5 set is not reported by `report_unflagged`, row
0045aa10). The test genuinely pins form id and flags.

## Scope compliance

Exactly one row judged (0045ae90). No code fixed, no ledger rows
flipped, nothing pushed. The ra-47 test clone remains at
~/workspace/openfallout3/vm-drafts/ra-47 with its target dir
deleted. Row 0045ae90 at 72c6cc0 is, by this independent audit,
flip-ready (class (b) re-audit complete: PASS).
