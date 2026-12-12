# S2-F4-N6E-IMPL STATUS — COMPLETE
Slice N6-E: 6 Combat/package destructor rows, element-exact vs canon binary dumps
(step2-scratch-f4-n5-prep/disasm/). VM editing + PC (DESKTOP-RF3JTNI) build/test, windowless.

## Result
- Worktree: A:\Project\openfo3-s2-w113 (LOCAL clone from A:\Project\openfo3-s2-w109,
  whose HEAD was verified == base before cloning), branch port/s2-w113.
- Base: 4ea0db81237f8fb7d592e41b12661e3a60a50a28 (N6-B tip). tes_small_form_dtors.rs
  verified present at crates/fo3_gamebryo_core/src/tes_small_form_dtors.rs.
- **Commit: fed70c0eb317712a25868279412894b6a52a28ab** on port/s2-w113 (parent 4ea0db8).
  2 files changed, 1581 insertions: new module
  crates/fo3_gamebryo_core/src/combat_package_dtors.rs + lib.rs mod line at EOF.
  No existing module modified. Not pushed. Ledger rows NOT flipped. STEP2-STATUS NOT edited.
- Tests (PC, cargo test -p fo3_gamebryo_core, private CARGO_TARGET_DIR=target-w113):
  **902 passed, 0 failed** = 878 pre-existing (843+35 at N6-B tip, as briefed) + **24 new**
  (SPEC estimate ≈+23; actual +24: Planner 3, Goal 4, Action 5, CoverMap 5, TargetMap 4,
  Spectator 3).

## Rows implemented (all 6)
- E-1 ledger-S019.tsv, 309, 00799bd0 CombatPlanner — vt 0xe1a008; hook(this);
  hook(this+0x20c8); critsec(this+0x20b8); vt 0xe19ff8 (base word, mid-body store);
  critsec(this+0x04). No conditionals.
- E-2 ledger-S019.tsv, 356, 0079d110 CombatGoal — vt 0xe1a538; embedded-list walks on
  heads +0x04 then +0x0c; final list-head teardowns +0x0c then +0x04.
- E-3 ledger-S019.tsv, 186, 007961d0 CombatAction — vt 0xe19ccc; walks in order
  +0x14, +0x04, +0x0c, +0x1c; final teardowns in order +0x1c, +0x14, +0x0c, +0x04.
- E-4 ledger-S019.tsv, 348, 0079c890 CombatCoverMap — vt 0xe1a280; bucket scan +
  iterator drain (element dtor + free per non-null yield); NiTMap base 0x6bd950;
  ref member +0x10 (inner call via +0x18 vtable+0xe8 when inner non-null; checked
  decref at +4, release on zero; slot NEVER cleared); tail hook (this).
- E-5 ledger-S020.tsv, 303, 007b5e70 CombatTargetMap — vt 0xe1b018; same scan/drain;
  NiTMap base 0x6bd950; tail hook (this). No ref member.
- E-6 ledger-G022.tsv, 247, 007f2b00 SpectatorPackage — vt 0xe1f924; ref member +0xb0
  TWO passes (pass 1: inner call via +0x18 when non-null, checked decref at +4,
  release on zero, then slot cleared; pass 2: reload, checked decref + release on
  zero, NO clear); member hook (this+0xa0); TESPackage base called last.

## Binary-over-SPEC disagreements recorded (binary implemented)
- SpectatorPackage: SPEC §5 summarised "checked release + base"; the body actually
  runs the checked decref TWICE (pass 1 with inner call + clear, pass 2 without
  clear). Implemented as dumped.
- CombatCoverMap: SPEC listed the call set unordered; body order is drain →
  0x6bd950 → ref-member steps → tail hook, and the ref member slot is not cleared.
- Map iterator: the drain's loop condition is the iterator state word AFTER each
  call (do-while), value slot zeroed before each call; initial state = first
  non-null bucket entry (scan fall-through = null). Modelled exactly.

## BLAST-RADIUS (shared helpers, verified per call site against dumps)
- destroy_embedded_list (shared by E-2 ×2 sites, E-3 ×4 sites): instruction pattern
  identical at all 6 sites (79d152, 79d1a0, 796218, 796270, 7962c0, 796310):
  free(head value) first; if next node: splice node value/next into head, zero node
  next, list-teardown(node), free(node); else zero head value. Loop on head value.
- drain_combat_map (shared by E-4, E-5): scan + iterator loop instruction-identical
  at both sites modulo the element-dtor address (79c520 vs 7b5c50) and SEH state.
- TESPackage base call from SpectatorPackage (shared-base site): binary at 7f2bb5
  sets ecx = esi (this, offset 0, unchanged) and calls the TESPackage body; port
  calls destroy_tes_package on the base sub-object at offset 0 with the caller-
  supplied globals/hooks, as-is (tes_small_form_dtors.rs unmodified). Pinned in
  tests: every package-base hook event carries the spectator object's own base
  pointer, and the base sequence runs last, after member-a0.
- Checked decref (member+0x04) sites: E-4 ×1, E-6 ×2 — all decrement the word at
  member offset 4, release = member's table entry at +4 modelled as ref_release hook.

## TEST-PIN gate
Every conditional exercised in a non-no-op observable state:
- List walks: value-null-with-next-present (no-op pin), single-node (zeroing branch),
  multi-node (splice branch), per-head order pins.
- Map scan: null buckets skipped, first-non-null entry = initial iterator state,
  zero hash size (no scan), null yielded value (skip destroy/free, loop continues),
  state-word termination.
- Ref members: inner null vs non-null; decref nonzero (no release) vs zero
  (release); CoverMap slot-not-cleared pin; Spectator slot-cleared + second-pass
  observes null (exactly one decrement) pin.
- Planner: no conditionals exist; all four calls + both table words pinned in order.
No in-principle-impossibility cases.

## Modelling note
Goal/Action list heads are held as state fields (base-tree idiom, cf. TES region):
on the 64-bit host the original 8-byte-spaced embedded pairs would overlap as
16-byte nodes under raw offsets, and an 8-byte vtable store would clobber the
+0x04 head — field modelling keeps the trace (walk/final order, per-step order)
exact. Planner/map/spectator table-word stores are 4-byte stores at offset 0,
matching the binary, so neighbouring member bytes are never touched.
