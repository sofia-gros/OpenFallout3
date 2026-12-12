# S2-BESPOKE-6-PREP — Status

Lane: S2-BESPOKE-6-PREP (read-only preparation, VM-side, NO code changes)
Started: 2026-12-05 21:54 JST — COMPLETE 2026-12-05
Deliverable: ~/workspace/openfallout3/S2-BESPOKE-6-PREP.md
Scratch: ~/workspace/openfallout3/step2-scratch-bespoke6-prep/ (census/bincensus/extract/ctors/table scripts + outputs + extra_data_int6.rs fetched read-only from PC)

## Result summary
- Census (binary-arbitrated, ledger-S001 current: 843 = 488 合格 / 276 未実装 / 79 現代化層):
  the get-or-create family is **84 seam-touching unflipped rows**, not ~36:
  H (helper L264) 1 + A (single-type gated get-or-create) 71 + B (unconditional create) 4
  + T (transitive via flipped wrappers) 4 + C (bulk consumers) 4.
  BESPOKE-5's 36 was a small-row scan by-product: 35 of its items are in this census;
  its 36th (0x403080/0x403100-family) is the GameSettingCollection singleton — no 0x40a320
  call in the binary, a different seam. L312 (family proof case) flipped since.
- Allocator success-path contract (§2 of prep): canon = lookup 0x40a4c0 → alloc 0x86b930
  (ecx=0x1090a78, per-row size 0x0C..0x24) → ctor on non-null → add 0x40a320 (prepend
  {0x0C,0x0D,0x0E,0x15,0x2B} re-decoded from exe bytes this lane; presence bit; no dedup).
  Failure path = null into add = deref at [entry+4] → UB class (owner ruling), out of universe.
  Port contract: variant constructor + existing int6 `add`/`get_by_type` — no allocator model
  needed. Precedents: w27 BESPOKE-5-FIX (RA PASS) and its int6 form
  `set_health_percentage` (extra_data.rs line 4449 @ int6 HEAD e4ba0ba).
- Ctor verification: all 61 out-of-line ctors RTTI-decoded this lane (vtable→COL→TypeDescriptor);
  uniform script plan + named hand cases (L282 ungated — binary-verified always-create;
  L613 type-byte override 0x29→0x40; inlined ctors; sub-allocating ctors).
- Variant flags: NEW types with no int6 variant: 0x7C/124 (L430), 0x01/1 (L549,L551),
  0x02/2 (L548), 0x0A/10 (L560). Standing-class collisions: 0x53 (L409/620/621, unit variant),
  0x75 (L602), 0x5A (L492, check), 0x19 (L614), 0x50 (L554). New storage candidates:
  0x45/0x84/0x7E/0x54/0x35/0x06/0x3E/0x76/0x77 rows listed in prep §4.3.
- Slice plan: int6 lineage (new worktree off int6, NOT w27 — re-home debt argument);
  BESPOKE-6 = 25 core rows, BESPOKE-7 = 33 rows, 21 held in named classes, 4 class-C to
  load/copy programme, L264 = coordinator re-point candidate (int6 already implements `add`).
  RA = per-slice binary re-audit with ctor-script diff; batch tripwire = baseline + slice
  row count stated before the run; ledger recount after flip (488 + N).

## Notes
- Read-only lane: no code changes, no ledger edits, no pushes, no GitHub writes.
- PC access used: read-only `git log` + `git show` of int6 extra_data.rs via ssh-pc.sh.
- No tool result was flagged during this lane.
- Key material not touched.
