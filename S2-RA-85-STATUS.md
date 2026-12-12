# S2-RA-85 STATUS — independent re-audit of VV-74's 13 fixed rows in f3blk_00540000_o2.cpp

Lane: RA-85 (judge only; no port-code edits, no ledger flips, no push, no PC work).
Date: 2026-12-07 JST.
Canon read directly by this lane: `f3_decomp/src/f3staging/f3blk_00540000_o2.cpp`
(read-only text). Per-function canon extracts saved in `ra-85/canon/<va>.txt`.
Port shape read in the three scratch crates (cparent / adep2 / reatk-b1-540000).
VV-74's conclusions were used as a reference only; every verdict below is from
this lane's own element trace.

## Verdict summary: 13 PASS / 0 MISMATCH / 0 hold

| VA | system | verdict |
|---|---|---|
| 00547130 | cparent | PASS |
| 005471f0 | cparent | PASS |
| 005414b0 | cparent | PASS |
| 0055c7d0 | cparent | PASS |
| 005552e0 | adep2 | PASS |
| 00554dc0 | reatk-b1 | PASS |
| 0055dbc0 | reatk-b1 | PASS |
| 00550950 | reatk-b1 | PASS |
| 00555db0 | reatk-b1 | PASS |
| 00559110 | reatk-b1 | PASS |
| 0055a790 | reatk-b1 | PASS |
| 0055b110 | reatk-b1 | PASS |
| 0055b750 | reatk-b1 | PASS |

## Per-row traces (canon → port)

### cparent

1. **00547130 `dispatch_by_kind`** — Canon: walk list from head; per non-null
   item `unsigned kind = item->kind + 1` (unsigned char + 1 → int promotion;
   255+1=256 matches no unsigned-char arg); `kind == first` → vtable[13],
   else `kind == second` → vtable[12]. Port (f54_a.rs): iterates flattened
   items (null items have no canon side effect, so skipping them is
   equivalent), `kind = (*it as u32) + 1`, compares vs `first as u32` /
   `second as u32`, else-if order preserved, slot13/slot12 in canon order.
   **PASS.**
2. **005471f0 `save_by_category`** — Canon one-liner: `item && item->category+1
   == category && GetKind(item) == 2` → Save, with the same int promotion.
   Port: `(it.0 as u32) + 1 == category as u32 && it.1 == 2`, `&&`
   short-circuit order = canon order (category test before the kind seam).
   **PASS.**
3. **005414b0 `swap_record_14b0`** — Canon is ONE function swapping in order:
   v04 (u32), v08..v16 (8 × u16), v18/v1c/v20 (u32). Port signature now
   `(dwords: &mut [u32; 4], words: &mut [u16; 8])`; body swaps dwords[0],
   all 8 words in order, then dwords[1..4] — the code sequence itself matches
   canon order (the order is not observable in the final state since the
   fields are disjoint, as VV-74 honestly recorded; what is discriminated
   is the pre-fix defect of the words being discarded, and the present code
   also matches canon textually in sequence). The separate
   `swap_record_14b0_words` is gone. **PASS.**
4. **0055c7d0 `find_by_ptr`** — Canon loop: sentinel test (`!next && !item`
   → return 0) before the item test; item with `unk04 == key` → return item;
   a null-item node WITH a successor is skipped and the walk continues;
   null advance → return 0. Port: `items.iter().flatten()` skips None
   entries, returns on first key match, None after the whole list — element
   equivalent under the crate's list model (trailing None = sentinel).
   **PASS.**

   **PC-side receiver note (recorded separately from the verdicts, per
   brief):** these four verdicts are on the scratch-crate shape
   (`step2-scratch-cparent/crate`). The drafts are not yet placed into the
   integration tree: PLACEMENT.md maps the 0054/0055 groups to
   `vm-drafts/BASE/crates/fo3_esm` / `fo3_script`, cross-calls are still
   data-modeled seams, and real wiring is an open FIN item. That placement /
   PC-receiver gap does not change the element verdicts above, but the rows
   cannot be exercised in the integrated tree until placement happens.

### adep2

5. **005552e0 `sub_value`** — Canon: if Form() == global->unk1c: pred =
   Form()->FUN_0054a930(); pred==0 → unk709==0 ? lookup(0x0E) : lookup(0x0F);
   pred!=0 → unk709==0 ? lookup(0x10) : lookup(0x11), stored to unk20.
   Then `if (unk20) return unk20;` else table (unke0) indexed by a FRESH
   FUN_0054a930() call; no table → 0. Port (predicate_users.rs): identical
   branch matrix (`flag ? 0x0F : 0x0E` / `flag ? 0x11 : 0x10`), cached!=0
   returned, table path re-calls the predicate closure, raw signed index
   with out-of-range → 0 (canon OOB read is undefined behaviour, excluded
   by rule and documented in the port doc comment). **PASS.**

### reatk-b1

6. **00554dc0 `npc_calc`** — Canon tail: `if (m130) { if (v30()) call(
   Data.unk14, 0); } else call(0,0)`; the else arm is unreachable because
   of the early `if (!m130) return;`. Port (g1a.rs): early return on
   !class_present; tail emits `ai:{unk14}` only when class_present &&
   ai_flag; class present + flag false → NO event; the unreachable
   class-absent `ai:0,0` arm is kept as in canon's shape; dirty call
   (0x20c = 524) follows unconditionally as in canon. **PASS.**
7. **0055dbc0 `quest_load`** — Canon: script-chunk group (SCDA/SLSD/SCRV/
   SCRO/SCHR/SCRV-cases) `if (item) { item->Load; continue; }` — continue
   skips the NextChunk advance; without an item it falls through to
   `if (!file->NextChunk()) break;`. Stage-item chunk: SetIndex(itemIndex)
   then `++itemIndex` on an `unsigned char` (wraps 255→0), then continue
   unconditionally. Port (g1b.rs): `consumed = item` in the script arm (no
   item → advance runs and can break the loop); `QuestLoadState.item_index`
   is u8, event records the pre-increment index, `wrapping_add(1)`;
   stage-item arm sets consumed=true unconditionally. **PASS.**
8. **00550950 `creature_copy`** — Canon: local default creature whose ONLY
   preset is `combatStyle = FUN_004aaeb0()`; selection = seam template,
   overwritten by selectedForm only when formType == 0x2b; the
   `FUN_005b8480() && !FUN_0044f5d0() → CopyFromTemplateForm(0)` reset
   branch sits in the else arm only (never evaluated for the fallback).
   Port (g1f.rs `select_template`, FallbackKind::Creature): fallback emits
   "template:fallback", "fallback:default-creature", "preset:combat-style"
   and NOT "fallback:race-class" / "setflag:1024" / any reset. **PASS.**
9. **00555db0 `equip_all`** — Canon: `bAllowed = true; if (a6 == 0)
   bAllowed = AllowChanges(false);` and the callee body is in the same
   canon file (inline AllowChanges: `old = !(tls.flags & 1)`) — i.e. it
   returns the ACTUAL prior state; closing `if (a6 == 0)
   AllowChanges(bAllowed)` restores it. Port (g1i.rs): `saved_old` inits
   true (canon init), is set from the new input `prior_allowed` when a6 is
   false, and the closing restore emits exactly that value; a6 true → no
   allow events. The modelled field is the real callee's return value
   (producer = the AllowChanges call itself, verified in canon), so it
   counts on the match side under the 00ae2490 producer rule. **PASS.**
10. **00559110 `eye_swap`** — Canon: child scan assigns
    `spLeftEye = pobj->IsGeometry()` on EVERY name match (two independent
    ifs; last match wins, including a clearing non-geometry match); only
    the both-lighting-props path returns early (SetTexture both); the
    new-texturing-property path falls through to the GetObjectByName hide
    section, which also runs when there is no pair or no texture (whenever
    the face node exists). Port (g1h.rs): scan assigns `left = *is_geo` /
    `right = *is_geo` per match; FastPath returns after set-tex; the
    NewProperty path runs hide:left/hide:right before returning; NoTexture
    and NoPair paths also run the hide section. **PASS.**
11. **0055a790 `npc_copy`** — Canon: pTemplate = seam result
    (FUN_005b8480, gated by !FUN_0044f600), overwritten by pSource only
    when `pSource->ucType == 0x2a`; fallback NPC gets default race, default
    class (unk100), SetFlag(0x400); the reset branch
    (`FUN_005b8480() && !FUN_0044f5d0() → Reset(0)`) is evaluated on the
    SELECTED template in the else arm. Port (g1f.rs): selection resolves
    source (type_ok) > self template > fallback; reset evaluated on the
    selected one — source via its has_data/flag_ok, self template via the
    new `self_flag_ok` input (the port previously discarded the self
    template's flag query); fallback emits race-class + setflag:1024 and
    no reset. **PASS.**
12. **0055b110 `npc_load2`** — Canon: `float fOldHairColor = uiHairColor;`
    (uiHairColor is `unsigned int`), new value read into uiHairColor, and
    the change test compares `fOldHairColor != uiHairColor` — both sides
    in f32. Port (g1g.rs): `(hair_col_old as f32) != (hair_col_new as
    f32)` inside the same || chain order as canon (head-parts, hair ptr,
    eyes ptr, hair length, hair colour) → `changed |= 8`. Rust u32→f32
    `as` conversion is round-to-nearest, same as the C++ conversion.
    **PASS.**
13. **0055b750 `facegen_load`** — Canon: `int b; read(&b, 1); if
    ((sub30.unk04 & 1) != (unsigned char)b) changed = true;` — integer
    compare of a 0/1 bit against the full byte. Port (g1g.rs):
    `(flags_bit1 as u32) != (sex_byte as u32)`; the following
    setflag carries the raw byte, as canon's FUN_0044f750(1, b, 1).
    **PASS.**

## Test evidence (this lane's own runs)

Runs: `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`,
private `CARGO_TARGET_DIR` under `ra-85/` (deleted after the runs).
Logs in `ra-85/test-*.log`; counts read from those logs only:

- cparent crate: **64 passed, 0 failed** (`ra-85/test-cparent.log`)
- adep2 crate: **21 passed, 0 failed** (`ra-85/test-adep2.log`)
- reatk-b1 crate: **40 passed, 0 failed** (`ra-85/test-reatk.log`)

These match VV-74's reported counts exactly.

### Mutation (discriminability), re-performed by this lane (cparent system)

The cparent crate was copied to `ra-85/mutation-cparent`, the four fixes
reverted to pre-fix semantics there (u8 wrapping +1 compares in
dispatch/save, words left unswapped, find_by_ptr stopping at the first
null item), and the suite re-run (log `ra-85/test-mutation-cparent.log`;
copy and target dirs deleted after):

- **60 passed, 4 failed** — exactly t_dispatch_promotion,
  t_save_category_promotion, t_swap_record_14b0, t_find_by_ptr_skips_null.

So for at least the cparent system this lane has itself confirmed that
the discriminating tests fail on the pre-fix shape and pass on the fixed
shape; VV-74's mutation results for adep2/reatk were not re-run by this
lane (its per-row traces above are independent of them).

## Honest qualifications carried over (do not change the verdicts)

- 005414b0: swap ORDER across disjoint fields is not observable in the
  final state; the test discriminates the ignored-words defect. This lane
  additionally verified the port's statement sequence matches canon's
  order textually.
- 00554dc0: the discriminating assertion is the corrected one in
  `calc_special_clamp_and_points` (no "ai:" event when the flag is false);
  the added true-arm test alone is not discriminating. Consistent with
  VV-74's record and with this lane's trace.

No execution-risk stop occurred. No ledger, inventory, STEP2-STATUS or
port code was modified by this lane; no push; no PC work.
