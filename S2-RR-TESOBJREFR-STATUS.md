# S2-RR-TESOBJREFR — per-row re-review of the TESOBJREFR 38 rows (after RULE VIOLATION #2)

- Done 2026-12-05 JST. Read-only re-review lane (VM): no builds, no tests,
  no code changes, NO flips performed by this lane. The coordinator applies
  re-flips from the certified lists below.
- Scope under review: the 38 TESOBJREFR rows at w23 @ b835b87 (branch
  port/s2-w23), crate fo3_physics, file crates/fo3_physics/src/refr_runtime.rs
  — tesobjectrefr_o2_variant.cpp 33 + tesobjectrefr_o2_nood_variant.cpp 3 +
  tesobjectrefr.cpp 1 + tesobjectcell_o2_variant.cpp 1. Row addresses are the
  ledger-G051 row VAs (37 rows in step2-scratch-tesobjrefr/traces.txt +
  the FIX1 marker row 00c6e390 from ledger-G051 line 162 / coverage-gaps).
- Records read in full:
  - S2-V-TESOBJREFR-STATUS.md — original independent element re-audit of the
    pre-FIX2 shape (stacked HEAD c76da5b): element PASS for all 38 rows;
    build FAIL at that time (6× E0106) was the only non-flip basis.
  - S2-RA-TESOBJREFR-FIX2-STATUS.md — independent re-audit of the FIX2 shape
    @ b835b87: PASS on all 6 FIX2-changed elements; diff-scope check confirms
    the other 32 bodies untouched, so the S2-V element PASS carries over.
  - S2-BATCH-1-STATUS.md — build/test PASS evidence at the exact HEAD
    w23 @ b835b87 (fo3_physics `cargo check` exit 0; `cargo test` exit 0,
    4 passed / 0 failed). This evidence STANDS and is cited as [B1] below.

## Citation keys (used per row below)

- **[V]** = S2-V-TESOBJREFR-STATUS.md, "Independent element re-audit":
  bodies of all 38 rows element-checked against ledger-G051 traces and
  spot-confirmed against f3_decomp bodies — PASS on the elements.
- **[RA-diff]** = S2-RA-TESOBJREFR-FIX2-STATUS.md, "Diff-scope check":
  this row's body is NOT among the 6 FIX2-touched bodies; the staged,
  count-asserted edit scripts cover exactly the 6 signatures + 2 switched
  bodies + doc comments and nothing else, so the [V] element PASS carries
  over to HEAD b835b87 unchanged.
- **[RA-n]** = S2-RA-TESOBJREFR-FIX2-STATUS.md, per-changed-element
  verdict n: this row's FIX2-changed element re-audited element-by-element
  vs ledger-G051 trace + f3_decomp body — PASS.
- **[B1]** = S2-BATCH-1-STATUS.md item 4 (TESOBJREFR): build/test PASS at
  w23 @ b835b87, fo3_physics check exit 0, test 4 passed / 0 failed.

## The 3 carried-over modelled items — which rows they touch

S2-V-TESOBJREFR records exactly three "Modelled items noted for the fix
lane", and S2-RA-TESOBJREFR-FIX2's "Carried-over notes" confirms FIX2 left
all three untouched and unresolved. Each item lives in exactly ONE row's
own body (verified against the port file in
step2-scratch-tesobjrefr/refr_runtime.rs and the ledger-G051 traces):

1. Debug-line label not passed → **row 008f9fc0** only
   (port `collect_world_object_debug_strings`). Canon trace 008f9fc0
   (FUN_00c86190): the shape line is added as
   `arr->Add(MakeDebugLine("Shape", buf))` with buf = `"%s: 0x%8X"`,
   name + address. The port pushes the formatted `"%s: 0x%8X"` buffer
   content directly and never passes canon's `MakeDebugLine("Shape", buf)`
   label. (Row 0090adf0, `collect_extended_debug_strings`, calls the base
   collection only through a closure — its own elements are separately
   proven; the modelled body is 008f9fc0's, not inlined into 0090adf0.)
2. Shared registry entry returns 0 → **row 008fb600** only
   (port `shared_registry_entry() -> u64 { 0 }`). Canon trace 008fb600
   (FUN_00cb3060): `RET &DAT_012683c8` — returns the canon static's
   address. The port returns 0 (substrate identity, no Rust counterpart).
3. Singleton helper returns a zeroed block → **row 009261e0** only
   (port `construct_singleton_helper() -> [u64; 10] { [0; 10] }`).
   Canon trace 009261e0 (FUN_00cb39d0): placement-new of the 0x50-byte
   object in the shared allocator storage (DAT_011f6238), args unused.
   The port returns a zeroed 10-word (0x50-byte) block instead of the
   placement-constructed object.

No other row's body contains any of these three items, and neither record
contains any other item labelled unproven / modelled / not-claimed. The
FIX2-changed rows (0090acd0, 0090ad10, 0090c4f0, 0090e130, 009142c0,
00914320) do not overlap the three modelled rows.

## (a) RE-FLIP list — 35 rows, every element proven

Each row: [V] element PASS for the pre-FIX2 body + [RA-diff] carry-over
(or [RA-n] for the 6 FIX2-changed rows) + [B1] build/test PASS at the
same HEAD b835b87. Rows are grouped by canon file.

### tesobjectrefr_o2_variant.cpp — 30 of 33 rows

| Row | Port function | Proof |
|---|---|---|
| 00571c20 | reset_peer (ForwardingHolder) | [V] + [RA-diff] + [B1] |
| 006ba760 | destroy_guarded_object_if_flagged | [V] + [RA-diff] + [B1] |
| 008f7ef0 | notify_projectile_event | [V] + [RA-diff] + [B1] |
| 008f8280 | delegate_boolean_query | [V] + [RA-diff] + [B1] |
| 008f9c30 | run_two_phase_lookup | [V] — its closures additionally CONFIRMED by [V]'s BIND spot-check 1 (primary lookup = private key-membership scan FUN_008e96a0, export step = entry-array store FUN_00931740; neither is a TESCORE foundation call, closures correctly stay) + [RA-diff] + [B1] |
| 008f9cf0 | load_world_object | [V] — named element-by-element in [V] (Prepare → base load → endian swap → clear → flags swap → version<9 bit 0x20→0x8000 migration → kind 8/0x1d clears 0x4000; order and constants exact; decomp LoadObject body agrees) + [RA-diff] + [B1]. See the examined-disclosure note below. |
| 008f9de0 | save_single_object | [V] — named element-by-element in [V] (mode!=1 gate, kind/fixup/value swap, clear, WriteRef(link ? ref : 0), base serialize, release, in order) + [RA-diff] + [B1] |
| 0090acd0 | load_then_swap_record_word | [V] (swap-family offsets: word at 0x1a, endian byte 0x1e5) + [RA-1] PASS (signature-only change, body untouched, getter consumed once inside the guard) + [B1] |
| 0090ad10 | swap_save_swap_record_word | [V] (swap-family: word 0x1a, endian byte 0x1e4, swap–save–swap) + [RA-2] PASS (FnMut with-accessor form invoked at exactly the two pre-FIX2 call points, same guard, save_body between, presence + in-place write-back preserved) + [B1] |
| 0090adc0 | call_retrieved_target | [V] + [RA-diff] + [B1] |
| 0090adf0 | collect_extended_debug_strings | [V] + [RA-diff] + [B1] (base collection is a closure element of this row; the modelled debug-line body is row 008f9fc0's own — see item 1 above) |
| 0090c300 | update_phantom_in_world | [V] + [RA-diff] + [B1] |
| 0090c4a0 | fill_output_from_source | [V] + [RA-diff] + [B1] |
| 0090c4f0 | save_then_swap_record_dword | [V] (swap-family: dword at +4, endian byte 0x1e5) + [RA-3] PASS (signature-only change, body untouched) + [B1] |
| 0090c5a0 | collect_sphere_viewer_strings | [V] + [RA-diff] + [B1] |
| 0090dfd0 | create_projectile_object | [V] + [RA-diff] + [B1] |
| 0090e070 | create_projectile_with_mode | [V] + [RA-diff] + [B1] |
| 0090e130 | load_then_swap_eight_record_words | [V] (swap-family: eight u32s in canon order 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c) + [RA-4] PASS (signature-only; unconditional getter call, early return on None, guard and offset order kept) + [B1] |
| 0090e1b0 | save_constraint_with_pivot_swaps | [V] — named in [V] (pivot swaps B-then-A bracketing the base save) + [RA-diff] + [B1] |
| 0090e500 | create_controller_object | [V] + [RA-diff] + [B1] |
| 0090e6c0 | dispatch_broad_phase_pairs | [V] — named in [V] (loop counts down from count-1, breaks on exhausted range, type index = first shape type + 13) + [RA-diff] + [B1] |
| 0090ea60 | create_plain_data_object | [V] + [RA-diff] + [B1] |
| 0090ebc0 | build_sphere_geometry | [V] — named in [V] (sphere geometry 10×10, flag 0, name "bhkSphereShape", submit flag 1, early return on create failure) + [RA-diff] + [B1] |
| 0090eca0 | build_shape_from_argument | [V] + [RA-diff] + [B1] |
| 009125b0 | scale_sphere_fields | [V] + [RA-diff] + [B1] |
| 00914160 | create_callback_object | [V] + [RA-diff] + [B1] |
| 009142c0 | save_wrapped_then_swap_four_words | [V] (swap-family: words [4..8] after the wrapped call) + [RA-5] PASS (signature-only change, body untouched) + [B1] |
| 00914320 | swap_save_swap_four_words | [V] (swap-family: words [4..8] before/after the wrapped save) + [RA-6] PASS (FnMut with-accessor form at exactly the two pre-FIX2 call points, same guard, save_wrapped between, presence + in-place write-back preserved) + [B1] |
| 009260d0 | construct_rigid_body_wrapper | [V] + [RA-diff] + [B1] |
| 00931ca0 | initialize_task_record | [V] — named in [V] (word 7 (=0x1c) = 0, helper, word 6 (=0x18) = target, secondary only when target present) + [RA-diff] + [B1] |

### tesobjectrefr_o2_nood_variant.cpp — 3 of 3 rows

| Row | Port function | Proof |
|---|---|---|
| 0090e280 | fill_argument_transform_block | [V] + [RA-diff] + [B1] |
| 00925880 | submit_owner_query | [V] + [RA-diff] + [B1] |
| 00c6e390 | MotionObject::apply_offset_vector | [V] — FIX1 body checked line-by-line against the decomp body in [V] (base = linked ? linked->m_08 : 0, +0xb0 unconditionally; 9-word local block at 0x570; component-wise add; target read after the sum; only when present: guard, apply sum, zero target vector at 0x20, guard — matches exactly); its vector-load closure additionally CONFIRMED by [V]'s BIND spot-check 2 + [RA-diff] + [B1] |

### tesobjectrefr.cpp — 1 of 1 row

| Row | Port function | Proof |
|---|---|---|
| 004471d0 | release_pooled_buffer | [V] + [RA-diff] + [B1] |

### tesobjectcell_o2_variant.cpp — 1 of 1 row

| Row | Port function | Proof |
|---|---|---|
| 00b352e0 | copy_words_clamped | [V] + [RA-diff] + [B1] |

## (b) STAY-PENDING list — 3 rows, each with its named unproven/modelled item

All three are tesobjectrefr_o2_variant.cpp rows. Each stays
関数がない未実装 pending until its modelled element is resolved and
independently re-audited; the [B1] build/test PASS at b835b87 stands for
these rows too, but build/test alone does not cure a modelled element.

| Row | Port function | Named unproven/modelled item |
|---|---|---|
| 008f9fc0 | collect_world_object_debug_strings | **Debug-line label not passed** — port pushes the `"%s: 0x%8X"` buffer content but never passes canon's `MakeDebugLine("Shape", buf)` label. Recorded in [V] "Modelled items noted for the fix lane" and carried unresolved in S2-RA-TESOBJREFR-FIX2 "Carried-over notes" item 1. |
| 008fb600 | shared_registry_entry | **Returns 0 instead of the canon static's address** — canon `RET &DAT_012683c8`; port returns 0 (substrate identity, no Rust counterpart). Recorded in [V] "Modelled items noted" and carried unresolved in S2-RA-TESOBJREFR-FIX2 "Carried-over notes" item 2. |
| 009261e0 | construct_singleton_helper | **Returns a zeroed 10-word block** instead of the placement-constructed 0x50-byte object in the shared allocator storage (canon placement-new, size 0x50, at DAT_011f6238). Recorded in [V] "Modelled items noted" and carried unresolved in S2-RA-TESOBJREFR-FIX2 "Carried-over notes" item 3. |

## Examined disclosure that does NOT hold a row (flagged for the coordinator)

- Row 008f9cf0 (load_world_object): [V] notes, inside its PASS example,
  that the port additionally guards the post-clear steps on data presence
  where canon dereferences unconditionally, with "no observable difference
  on the non-null path". [V] classifies this row PASS and does NOT list
  this note among its "Modelled items noted"; S2-RA-TESOBJREFR-FIX2's
  carried-over notes enumerate exactly the 3 items above and no fourth.
  On the records' own classification this row is therefore on the re-flip
  list — but the disclosure is named here so the coordinator can overrule
  if it judges the null-path guard a modelled element.

## (c) Counts

- **RE-FLIP: 35 rows** (tesobjectrefr_o2_variant 30 + nood_variant 3 +
  tesobjectrefr.cpp 1 + tesobjectcell_o2_variant 1).
- **STAY PENDING: 3 rows** (008f9fc0, 008fb600, 009261e0 — all
  tesobjectrefr_o2_variant).
- Total reviewed: 38 / 38 rows. This lane flipped nothing; the
  coordinator applies the 35 re-flips from list (a).
