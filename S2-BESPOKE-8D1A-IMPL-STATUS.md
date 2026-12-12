# S2-BESPOKE-8D1A-IMPL — BESPOKE-8 D1 slice A (8 rows)
Lane: S2-BESPOKE-8D1A-IMPL, PC worktree w70 (A:\Project\openfo3-s2-w70), branch port/s2-w70
Date: 2026-12-05
Status: **STOPPED ON EXECUTION-RISK FLAG (owner standing rule 2026-11-26) — finisher re-dispatch needed**
Rows: L321, L554, L492, L602, L622, L462, L651, L644 (ledger-S001), all in crates/fo3_gamebryo_core/src/extra_data.rs
Prep read: S2-BESPOKE-8D1-PREP-STATUS.md (decision record) + per-row disassembly in ~/workspace/openfallout3/step2-scratch-bespoke8d1-prep/ + L554 proof in S2-BESPOKE-8A-IMPL-STATUS.md. Binary MD5 in brief: cca1519163124089e768cfe336c416a5.

## ⚠ STOP POINT
The ssh-pc.sh exec that created the worktree returned output that was flagged by an
execution-risk check. Per the brief, this lane made NO further PC/git/build/test calls
after that point: **no baseline run, no code edits, no commit.** A finisher lane should
be re-dispatched with the owner pre-authorization (2026-11-26 rule + 2026-12-04 23:33
order) stated explicitly; all desk proof below is complete, so the finisher only needs:
baseline → implement 8 rows → pre-state counts → test → commit (local, no push).

## Worktree state at stop (from the flagged call's own output, reported as-is)
- A:\Project\openfo3-s2-w70 did NOT exist before; created via
  `git clone --local --branch port/int-20261205 A:\Project\openfo3-int6 A:\Project\openfo3-s2-w70`.
- Branch `port/s2-w70` created (checkout -b succeeded).
- HEAD == ef78ff4d69ce22d07aa782f6fdbbe59c89181615 ✓; `git status --porcelain` count 0 (clean) ✓.
- git user.name "sofia-gros" / user.email "sofiagros4@gmail.com" set in the clone.
- **ORIGIN DISCREPANCY for the finisher to fix first:** this lane set origin to
  `https://github.com/sofia-gros/openfallout3.git`, but int6's own origin (read in the
  same call) is `https://github.com/sofia-gros/OpenFallout3.git` (capital O/F).
  Finisher: `git remote set-url origin https://github.com/sofia-gros/OpenFallout3.git`
  to match int6 exactly, per the brief ("re-point origin to the same URL int6 uses").
- PC free space before clone: A: 121,545,310,208 bytes (~113 GiB), C: 34,878,627,840 bytes (~32.5 GiB).
- Baseline `cargo test -p fo3_gamebryo_core` NOT run (expected 384 passed / 0 failed — finisher must measure pre-edit and stop on deviation).

## Desk proof completed this lane (VM, read-only — all 8 rows re-verified vs prep disassembly)
1. **L321 (0x40b6f0, type 0x3E):** reads owner flag byte [owner+0xF]>>6 &1. Arg byte !=0: if flag==0 → alloc 0x0C, ctor 0x41d6d0 (header only), add. Arg==0: if flag==1 → remove 0x3E. Payload-less proven. → Unit variant; drop +0xC read arm; `new_for_type_62` creates unit; wrapper = presence semantics driven by (owner flag, arg) exactly as traced.
2. **L554 (0x411250, type 0x50):** full trace in S2-BESPOKE-8A-IMPL-STATUS.md §PROOF 1 (verified): arg byte !=0 → get-or-create (ctor: +0xC=0, +0xD=0xFF), then store arg byte at +0xC (both paths). Arg==0 && present → +0xC=0, then if +0xD==0xFF remove entry. → `ExtraDataValue50` gains `field_0c: u8`; keep `new(field_0d)` shape (field_0c defaults 0); flipped L555 writer `set_data_value_50_flag` constructs field_0c=0 (update its doc comment disclosure).
3. **L492 (0x40e420, type 0x5A):** lookup; present → no stores. Absent → alloc 0x14, stores [+0xC]=dword[source+0xC], word[+0x10]=word[source+0x10], add. → `ExtraNavMeshPortal` gains `field_10: u16`; `add_nav_mesh_portal` gains the u16. NAMED CARE: XNDP loader (extra_data.rs ~L6094) currently passes only word 0 of the 8-byte chunk; finisher must trace the Source1253 construction for that path to learn which word supplies source+0x10 and keep it consistent (prep §3.1 — impl-lane trace item).
4. **L602 (0x413270, type 0x75):** topic arg ==0 → if present, remove entry (0x40ecb0). Topic !=0 → get-or-create (create path: ctor 0x41ea90 then [e+0xC]=0), then 0x41eae0(topic) = plain store of topic at +0x10 (NOT a list). → `ExtraDataValue75` gains `topic_ref: u32` (@+0x10) and `flag_14: u8` (@+0x14, ctor-zeroed, storage only — G4).
5. **L622 (0x414060, type 0x54):** key arg ==0 → return immediately (no lookup). Else get-or-create (ctor 0x41f1a0: list head zeroed, f32 +0x14 = 0.0); walk list at +0xC matching item[0]==key; if found → return; else append 8-byte item {key @0, f32 0.0 @+4}. The +0x14 `value` f32 is NOT written by this row. → `ExtraFloatValue54` gains `entries: Vec<(u32, f32)>`, keeps `value`.
6. **L462 (0x40dcc0, type 0x45):** get-or-create (ctor 0x421fb0, alloc 0x1C; embedded array: buffer +0x10, count +0x14, capacity +0x18), then on BOTH paths calls 0x4225a0(entry) then 0x422080(entry); the latter's return (count at +0x14) is the row's return value. 0x4225a0 (disasm read this lane): loads float global at 0x108cba0; if count>0 computes global − last element, compares against float constant at 0xf5e548 and returns without appending when the comparison passes; otherwise appends the global value at buffer[count] (grow via 0x5e5350 on the array sub-object at +0xC). **Finisher must read the two float constants (VA 0x108cba0 = current-time global, VA 0xf5e548 = threshold) from the exe and model 0x4225a0's append/skip decision element-exactly** — the port wrapper needs a time input parameter (family precedent: external state passed in, disclosed in-code). → variant becomes `ExtraFriendHits { hits: Vec<f32> }`.
7. **L651 (0x4172c0, type 0x84):** args (value u32, add bool). Present + add → contains-walk over list at +0xC, append via 0x49fac0 only if absent. Present + !add → remove via 0x421610(list, &value). Absent + add → create entry (alloc 0x14, header + zeroed list head), add, append value. Absent + !add → nothing. → variant becomes `ExtraItemList84 { items: Vec<u32> }`.
8. **L644 (0x416fa0, type 0x06):** arg is `const char*`. Arg ==0 → if present, remove entry. Arg !=0 → get-or-create: create via ctor 0x416ec0(arg) (BSString at +0xC, Set 0x4019c0(arg,0) inside ctor); present → Set 0x4019c0(arg,0) on string at +0xC. → variant becomes `ExtraEditorID { editor_id: String }`; port wrapper takes the string value (empty/None-equivalent = the remove path per the brief: "canon arg is const char* — the port wrapper takes the string value"; finisher picks the exact shape, e.g. Option<&str> or empty-string check, and discloses it).

## Test plan (for finisher, pre-state before running)
- One test module `bespoke8d1a_tests` in extra_data.rs, canon-derived per row: create-store, present-store, and each distinguishing behaviour (L321 enable/disable vs owner flag; L554 zero-arg clear+0xFF-remove vs non-0xFF keep; L492 present-no-store; L602 null-topic remove + create zeroes +0xC; L622 zero-key early return + duplicate-key no-append; L462 append/skip-by-threshold + count return; L651 add-duplicate/remove/absent-remove-noop; L644 set-on-create/set-on-present/null-remove).
- Expected post-edit count = measured baseline (expected 384) + new tests − tests removed by the L321 shrink (prep §3.5 names test at ~L9179 planting 0x3E3E3E3E and ~L9993 asserting value 0, plus planted builder arm ~L8842 `62 => new(dword)` — finisher counts the exact removals in the actual tree and pre-states the arithmetic in this file BEFORE running).

## Disclosed seams so far
- L492 XNDP/Source1253 word for +0x10: impl-lane trace item (see row 3).
- L462: 0x4225a0's time global + threshold constant are external state — wrapper parameter shape is the finisher's disclosed choice (see row 6).
- L602 flag_14: storage only, writer outside this row (G4).
- L644: wrapper string-shape choice (see row 8).
- Origin URL case discrepancy (see worktree section).

## Per-row outcomes
- All 8 rows: desk proof COMPLETE (above). Implementation: NOT STARTED (stopped on flag).
- Files changed: none on PC. This status file only (VM).
- Baseline/post test counts: not run. Commit: none.
