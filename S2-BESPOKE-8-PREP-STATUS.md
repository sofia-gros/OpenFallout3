# S2-BESPOKE-8-PREP — get-or-create family remainder accounting (ledger-S001)

Lane: S2-BESPOKE-8-PREP (VM prep, READ-ONLY, no code/ledger edits)
Date: 2026-12-05
Sources: S2-BESPOKE-6-PREP.md (read fully), ledger-S001.tsv current state (every family row re-read this lane, field 5 + NF), S2-BESPOKE-6-IMPL-STATUS.md, S2-BATCH-BESPOKE-6-STATUS.md, S2-BATCH-BESPOKE-6-2-STATUS.md (+ S2-BESPOKE-6-FIX-STATUS.md), S2-BESPOKE-7-IMPL-STATUS.md, S2-BESPOKE-7-FIN-STATUS.md, S2-BATCH-BESPOKE-7-STATUS.md, S2-BATCH-L264-FLIP-STATUS.md, RA records skimmed for held-row reasons.
Binary: not re-disassembled this lane — no classification was in doubt beyond what the impl/FIN/RA binary records already arbitrate (noted per row where prep was superseded).

## 0. HEADLINE RECONCILIATION (exact, ledger-verified this lane)

**84 = 55 FLIPPED + 4 SLICE-HELD + 25 REMAINDER (never sliced)**

- The brief's arithmetic (54 flipped + 4 held + ~26) is off by one on both ends, for a named reason: **L264 0x40a320 (class H, the add helper itself) was flipped by its own repoint batch** (S2-BATCH-L264-FLIP: RA-L264-REPOINT PASS, test slice @ bc76ca0, snapshot 330/0, S001 488→489) — it is NOT in the BESPOKE-6 / 6-2 / 7 flip lists. So flipped = 22 (B6) + 2 (B6-2: L381, L447) + 30 (B7) + 1 (L264) = **55**.
- Unflipped total in the current ledger = **29**, all field-5 = 関数がない未実装, all NF=8: the 4 slice-held (L492, L414, L627, L628) + the 25 remainder below.
- Ledger context recount this lane (raw field-5 count, header row excluded): S001 = 543 合格 / 221 関数がない未実装 / 79 現代化層 (843 data rows). This matches B7's post-flip S001 543.
- No duplicate lines or VAs in the 84 (84 unique lines, 84 unique VAs, script-checked).

## 1. RECONCILIATION TABLE — all 84 family rows

FLIPPED attribution: B6 = S2-BATCH-BESPOKE-6 (22), B6-2 = S2-BATCH-BESPOKE-6-2 (2), B7 = S2-BATCH-BESPOKE-7 (30), RP = S2-BATCH-L264-FLIP (1).

| line | VA | prep class | current field-5 | disposition |
|---|---|---|---|---|
| 264 | 0x0040a320 | H (helper itself) | 合格 | FLIPPED (RP) |
| 278 | 0x0040aa30 | A | 合格 | FLIPPED (B7) |
| 282 | 0x0040ab20 | B | 合格 | FLIPPED (B7) |
| 308 | 0x0040af40 | A | 合格 | FLIPPED (B6) |
| 309 | 0x0040afc0 | A | 合格 | FLIPPED (B6) |
| 311 | 0x0040b0c0 | A | 合格 | FLIPPED (B6) |
| 314 | 0x0040b290 | A | 合格 | FLIPPED (B6) |
| 319 | 0x0040b530 | A | 合格 | FLIPPED (B6) |
| 320 | 0x0040b5e0 | A | 合格 | FLIPPED (B6) |
| 321 | 0x0040b6f0 | A | 関数がない未実装 | REMAINDER R1 |
| 322 | 0x0040b7a0 | A | 合格 | FLIPPED (B6) |
| 349 | 0x0040bb70 | A | 合格 | FLIPPED (B6) |
| 359 | 0x0040bca0 | A | 合格 | FLIPPED (B6) |
| 370 | 0x0040beb0 | A | 合格 | FLIPPED (B6) |
| 376 | 0x0040c1c0 | A | 合格 | FLIPPED (B6) |
| 381 | 0x0040c300 | A | 合格 | FLIPPED (B6-2) |
| 382 | 0x0040c390 | A | 合格 | FLIPPED (B7) |
| 392 | 0x0040c5f0 | A | 合格 | FLIPPED (B6) |
| 404 | 0x0040ca20 | A | 合格 | FLIPPED (B6) |
| 409 | 0x0040cb30 | A | 関数がない未実装 | REMAINDER R2 |
| 414 | 0x0040cc60 | A | 関数がない未実装 | HELD-H1 (record-list storage) |
| 419 | 0x0040cd80 | B | 合格 | FLIPPED (B7) |
| 428 | 0x0040cef0 | A | 合格 | FLIPPED (B6) |
| 430 | 0x0040cf70 | A | 関数がない未実装 | REMAINDER R3 |
| 435 | 0x0040d150 | A | 合格 | FLIPPED (B6) |
| 441 | 0x0040d310 | A | 合格 | FLIPPED (B6) |
| 445 | 0x0040d4c0 | A | 合格 | FLIPPED (B6) |
| 447 | 0x0040d5d0 | A | 合格 | FLIPPED (B6-2) |
| 457 | 0x0040da90 | A | 合格 | FLIPPED (B6) |
| 462 | 0x0040dcc0 | A | 関数がない未実装 | REMAINDER R4 |
| 481 | 0x0040e1b0 | A | 合格 | FLIPPED (B6) |
| 484 | 0x0040e290 | A | 合格 | FLIPPED (B6) |
| 488 | 0x0040e370 | A | 合格 | FLIPPED (B6) |
| 492 | 0x0040e420 | A | 関数がない未実装 | HELD-H2 (variant extension, type 90) |
| 493 | 0x0040e480 | A | 合格 | FLIPPED (B6) |
| 499 | 0x0040e5b0 | A | 合格 | FLIPPED (B7) |
| 501 | 0x0040e630 | A | 合格 | FLIPPED (B7) |
| 525 | 0x0040fd00 | A | 合格 | FLIPPED (B7) |
| 526 | 0x0040fda0 | A | 合格 | FLIPPED (B7) |
| 527 | 0x0040fe60 | A | 合格 | FLIPPED (B7) |
| 530 | 0x004100b0 | A | 合格 | FLIPPED (B7) |
| 531 | 0x00410170 | A | 合格 | FLIPPED (B7) |
| 532 | 0x00410250 | A | 合格 | FLIPPED (B7) |
| 533 | 0x00410310 | A | 合格 | FLIPPED (B7) |
| 540 | 0x00410980 | A | 合格 | FLIPPED (B7) |
| 541 | 0x00410a50 | A | 合格 | FLIPPED (B7) |
| 547 | 0x00410cc0 | A | 合格 | FLIPPED (B7) |
| 548 | 0x00410d30 | A | 関数がない未実装 | REMAINDER R5 |
| 549 | 0x00410e20 | A | 関数がない未実装 | REMAINDER R6 |
| 551 | 0x00410f60 | A | 関数がない未実装 | REMAINDER R7 |
| 554 | 0x00411250 | A | 関数がない未実装 | REMAINDER R8 |
| 555 | 0x004112d0 | A | 合格 | FLIPPED (B7) |
| 559 | 0x004115e0 | A | 合格 | FLIPPED (B7) |
| 560 | 0x004116c0 | A | 関数がない未実装 | REMAINDER R9 |
| 572 | 0x00411bd0 | A | 合格 | FLIPPED (B7) |
| 575 | 0x00411d80 | T | 関数がない未実装 | REMAINDER R10 |
| 592 | 0x00412490 | A | 合格 | FLIPPED (B7) |
| 593 | 0x00412540 | B | 合格 | FLIPPED (B7) |
| 597 | 0x004130d0 | B | 関数がない未実装 | REMAINDER R11 |
| 600 | 0x004131a0 | A | 合格 | FLIPPED (B7) |
| 602 | 0x00413270 | A | 関数がない未実装 | REMAINDER R12 |
| 603 | 0x00413330 | A | 関数がない未実装 | REMAINDER R13 |
| 606 | 0x004134a0 | A | 合格 | FLIPPED (B7) |
| 607 | 0x00413560 | A | 合格 | FLIPPED (B7) |
| 613 | 0x00413920 | A | 合格 | FLIPPED (B7) |
| 614 | 0x004139e0 | A | 関数がない未実装 | REMAINDER R14 |
| 615 | 0x00413b40 | A | 関数がない未実装 | REMAINDER R15 |
| 620 | 0x00413e70 | A | 関数がない未実装 | REMAINDER R16 |
| 621 | 0x00413f80 | A | 関数がない未実装 | REMAINDER R17 |
| 622 | 0x00414060 | A | 関数がない未実装 | REMAINDER R18 |
| 627 | 0x00414490 | T | 関数がない未実装 | HELD-H3 (RoomData two list heads) |
| 628 | 0x00414520 | T | 関数がない未実装 | HELD-H3 (RoomData two list heads) |
| 629 | 0x004145b0 | A | 合格 | FLIPPED (B7) |
| 633 | 0x00415b80 | A | 合格 | FLIPPED (B7) |
| 634 | 0x00415c40 | A | 合格 | FLIPPED (B7) |
| 641 | 0x00416df0 | A | 合格 | FLIPPED (B7) |
| 644 | 0x00416fa0 | A | 関数がない未実装 | REMAINDER R19 |
| 651 | 0x004172c0 | A | 関数がない未実装 | REMAINDER R20 |
| 652 | 0x00417370 | A | 合格 | FLIPPED (B7) |
| 654 | 0x004174f0 | T | 関数がない未実装 | REMAINDER R21 |
| 659 | 0x00417a10 | C | 関数がない未実装 | REMAINDER R22 |
| 664 | 0x0041a610 | C | 関数がない未実装 | REMAINDER R23 |
| 668 | 0x0041b480 | C | 関数がない未実装 | REMAINDER R24 |
| 669 | 0x0041b640 | C | 関数がない未実装 | REMAINDER R25 |

Cross-check vs prep §5.3 arithmetic: A 71 = 25 (B6 slice) + 28 (B7 slice A-rows) + 18 held-out; B 4 = 3 (B7) + 1 held-out; T 4 = 2 (B7 slice) + 2 held-out; C 4 held-out; H 1. Slices 58 = 54 flipped + L492/L414/L627/L628 held. Held-out at prep = 26, of which L264 has since flipped → 25 remainder. **84 = 55 + 4 + 25 ✓.**

## 2. HELD rows (4, for completeness — not part of the 25)

- **H1 L414 0x40cc60, A, type 0x57 ExtraDecalRefs** — B7-FIN (binary evidence from the stopped lane, stood): post-call 0x4209c0/0x41f440 maintains a list of 0x1C-byte records; port variant ExtraPair57 (two dwords) cannot store it — L492-class storage extension needed. FIN also records the ledger trace is WRONG on args b/c (both are pointers to 3-dword arrays) — see §5 repair item.
- **H2 L492 0x40e420, A, type 0x5A (90) ExtraNavMeshPortal** — B6-IMPL binary finding superseding prep §4.2's "plausibly fits": the created entry ALSO stores a u16 from source+0x10 at entry+0x10; ExtraNavMeshPortal { portal: u32 } has no storage for that word. Variant-extension decision (standing type-90 item). Existing add_nav_mesh_portal does NOT reproduce this row.
- **H3 L627 0x414490 + L628 0x414520, T, type 0x7B via flipped wrapper 0x411e70** — B7-FIN/RA7 HELD-CONFIRMED: canon payload block carries list heads at BOTH +8 (L627) and +0 (L628); port RoomData models only one Vec, and neither list is provably RoomData.refs. Needs a RoomData two-list layout decision.

## 3. REMAINDER rows (25) — per-row need

All 25: current field-5 = 関数がない未実装 (verified this lane). Prep class + evidence from prep §1.2–§1.5 / §4 unless a later record is cited.

### Blocked on a variant / storage decision (same decision class as H1/H2/H3) — 13 rows
- **R2 L409 0x40cb30, A, type 0x53 (83) ExtraActivateRef** — int6 ExtraObject53 is a UNIT variant; canon entry carries a flag byte at +0x14 (prep §4.2). Standing type-83 storage item. Blocked.
- **R16 L620 0x413e70, A, type 0x53** — same unit-variant collision, plus sub-item alloc 8 + list append in-row (prep §1.2). Blocked on the same type-83 decision as R2/R17 (one decision unblocks 3 rows).
- **R17 L621 0x413f80, A, type 0x53** — same as R16.
- **R12 L602 0x413270, A, type 0x75 (117) ExtraSayToTopicInfo** — DataValue75 { i32 } covers the +0xC topic handle, but post-create 0x41eae0 works on an entry-internal list with no storage (prep §4.2). Standing type-117 item. Blocked. (Contrast L633, same type, flipped in B7 because it stores only +0xC — the RA-confirmed distinction; not a mis-key.)
- **R4 L462 0x40dcc0, A, type 0x45 (69) ExtraFriendHits** — ExtraObject45 is a unit variant; canon carries list members, post calls 0x4225a0/0x422080 (prep §4.3, NEW storage candidate, not on standing list). Blocked.
- **R13 L603 0x413330, A, type 0x7E (126) ExtraWaterZoneMap** — DataValue7E { u32 } vs 20-byte payload + entry method 0x41faa0 (prep §4.3, NEW candidate). Blocked.
- **R18 L622 0x414060, A, type 0x54 (84) ExtraActivateRefChildren** — ExtraFloatValue54 { f32 } vs list payload, alloc 0x18 (prep §4.3, NEW candidate). Blocked.
- **R15 L615 0x413b40, A, type 0x35 (53) ExtraPlayerCrimeList** — DataValue35 { u32 } vs list-head payload; present path appends via the entry's list (prep §4.3). Flippable only if RA accepts modelling the ctor-initialised list as a Vec variant change — that acceptance IS the extension decision. Blocked.
- **R19 L644 0x416fa0, A, type 0x06 ExtraEditorID** — DataValue06 { u32 } vs string sub-object payload, Set via 0x4019c0 on both paths (prep §4.3, NEW candidate; needs a String payload model). Blocked.
- **R20 L651 0x4172c0, A, type 0x84 (132)** — DataValue84 { i32 } vs entry list (append/contains/remove in-row) (prep §4.3, NEW candidate). Blocked. (Contrast L652 type 0x85, flipped — ExtraLitWaterRefs already has a Vec.)
- **R1 L321 0x40b6f0, A, type 0x3E (62) ExtraCannotWear** — REVERSE collision: canon alloc 0x0C = payload-less, but int6 DataValue3E { u32 } gives the modelled entry a payload dword canon does not have (prep §4.3). Needs RA scrutiny of whether any already-flipped row reads the type-0x3E payload; if one does, the two canon shapes conflict and this becomes a variant decision item. Blocked on that audit, not on writing code.
- **R10 L575 0x411d80, T, type 0x76 (118) via flipped wrapper 0x411d10 (L574)** — slots array behind the +0xC handle; the u32 variant cannot be indexed (prep §4.3). Blocked on handle-array storage.
- **R21 L654 0x4174f0, T, types 0x77 (+0x78/0x79 lookups) via flipped wrapper 0x411e00 (L576)** — array store through the +0xC handle; same problem as R10 (prep §4.3). Blocked.

### Missing variant entirely (no int6 variant — new-variant decision, prep §4.1) — 5 rows
- **R3 L430 0x40cf70, A, type 0x7C (124) ExtraGuardedRefData** — 0x10 payload bytes (alloc 0x1C), post 0x4223a0. No variant; type not on the standing list.
- **R5 L548 0x410d30, A, type 0x02 ExtraCell3D** — 4-byte payload (alloc 0x10). No variant.
- **R6 L549 0x410e20, A, type 0x01 ExtraHavok** — 8-byte payload (alloc 0x14), ctor 0x409690 with sub-object init to trace (prep §3 exception list). No variant.
- **R7 L551 0x410f60, A, type 0x01 ExtraHavok** — same ctor/variant gap as R6, plus a post-create holder deref (prep §1.2: UB-if-absent+null, owner-ruling class). One new-variant decision unblocks R5's sibling pair R6+R7 together (different types: R5 is type 2, separate decision item).
- **R9 L560 0x4116c0, A, type 0x0A (10) ExtraCellCanopyShadowMask** — 0x10-byte payload (alloc 0x1C), out-rect written from the entry. No variant.

### Verification / proof first, then possibly a plain slice — 2 rows
- **R8 L554 0x411250, A, type 0x50 (80)** — DataValue50 { field_0d: u8 } fits L555 (flipped) fully; L554 additionally reads a mode byte (==0xFF test) whose OFFSET is unverified (prep §4.2). If the mode byte is the modelled byte (or outside the payload), this is a plain BESPOKE-8 slice row; if it is a second payload byte, it joins the storage-decision class. Needs one binary offset check only.
- **R14 L614 0x4139e0, A, type 0x19 (25) ExtraPackage** — standing type-25 item, but prep §4.2 judges the existing variant's fields (package_data u32, serialized_len u16, field_10, field_14, 3 flag bools) PLAUSIBLY map onto ctor 0x41d9e0's 6 args (package, value, options, 3 flags; alloc 0x1C). The field mapping must be PROVEN against the ctor's stores in the impl lane, not assumed. Prep names it "first candidate once proven" — a proof task, then a plain slice if the proof lands; a variant change only if the proof fails.

### Blocked on a different row's defect (not storage) — 1 row
- **R11 L597 0x4130d0, B, type 0x55 ExtraTalkingActor** — remove-old first, then unconditional create (prep §1.3); the row's own shape is slice-ready, but its ctor 0x41e760 is itself a DESYNC-class row (0x41e760 → 0x41e540 DESYNC + vtable, BESPOKE-5 exclusion, prep §1.3/§1.7). Needs the DESYNC ctor resolved first; then a normal class-B slice.

### Bulk consumers — load/copy programme, NOT BESPOKE-8 slice material (prep §1.5) — 4 rows
- **R22 L659 0x417a10, C, ExtraDataLoader** — loads a list from a buffer, 36 direct add calls. Belongs to the load programme; depends on the per-type create semantics of the family (now mostly landed) plus its own per-tag load audit.
- **R23 L664 0x41a610, C, copy-one-entry dispatcher over ~40 types** — calls most class-A rows + 7 direct create sites. Prep §5.5 item 3: even now that B6/B7 have landed, its 7 direct create sites still need their own audit — it does NOT become flippable automatically. Dependency: its direct sites may touch remainder types (e.g. held/storage types), so a full copy dispatcher may additionally wait on the §3 decision batch.
- **R24 L668 0x41b480, C, copy/move whole list** — 1 direct add call; load/copy programme.
- **R25 L669 0x41b640, C, load list from TESFile (per-tag dispatcher)** — 5 direct add calls; load/copy programme, additionally depends on the TESFile load path.

## 4. BESPOKE-8 SLICE PLAN (grouping of the 25 remainder + the 4 held)

**Decision batch first (coordinator/owner-level, one batch — prep §5.5 item 2 already directed these go together with the standing list, not piecemeal):**
- **Slice 8-D1 — storage/variant-extension decision batch (13 remainder + 4 held = 17 rows gated):** type 83 (R2 L409, R16 L620, R17 L621), type 117 (R12 L602), type 69 (R4 L462), type 126 (R13 L603), type 84-dec-0x54 (R18 L622), type 53-dec-0x35 (R15 L615), type 6 (R19 L644), type 132 (R20 L651), type 118 handle-array (R10 L575), type 119 handle-array (R21 L654), type 62 reverse-collision audit (R1 L321); plus held H2 type 90 (L492), H1 type 0x57 record-list (L414), H3 RoomData two-list (L627/L628). Each accepted extension converts its rows into ordinary thin-wrapper slice rows (the seam — get_by_type/add — already exists and is flipped, L264).
- **Slice 8-D2 — new-variant decision batch (5 rows):** types 124 (R3 L430), 2 (R5 L548), 1 (R6 L549 + R7 L551, one decision, two rows), 10 (R9 L560). Additive enum variants; each payload shape is a model decision of the same class as 8-D1 (prep §4.1). After the decision: plain wrappers, with R6/R7's ctor 0x409690 sub-object init traced per prep §3, and R7's holder-deref kept in the owner UB class.

**Ready for a normal slice once their named gate clears (no variant change expected):**
- **Slice 8-A — proof-then-implement (2 rows):** R8 L554 (one binary offset check on the mode byte) and R14 L614 (ctor-store field-mapping proof vs 0x41d9e0). Both gates are desk/binary verification inside the impl lane; if either proof fails, the row moves to 8-D1 and is reported, not forced.
- **Slice 8-B — DESYNC-dependent (1 row):** R11 L597, implementable as a plain class-B wrapper (remove-old + unconditional create) as soon as its ctor chain 0x41e760/0x41e540 DESYNC is resolved by that programme; BESPOKE-8 should not absorb the DESYNC work itself.

**Separate programme (do not put in BESPOKE-8):**
- **Class C (4 rows: R22 L659, R23 L664, R24 L668, R25 L669)** — load/copy programme after the family + decision batch land, per prep §1.5/§5.3. R23 additionally needs its own 7-direct-create-site audit.

**Count check:** 13 (8-D1 remainder: R1,R2,R4,R10,R12,R13,R15,R16,R17,R18,R19,R20,R21 — 11 type-decisions, type 83 covering 3 rows) + 5 (8-D2) + 2 (8-A) + 1 (8-B) + 4 (C) = **25 ✓**. The 4 held (L492, L414, L627, L628) ride on 8-D1's decisions in addition (17 rows gated in total).

## 5. Duplicates / mis-keyed / wrong-family findings (for the repair pass)

1. **No duplicates and no wrong-family rows inside the 84.** 84 unique ledger lines, 84 unique VAs (script-checked this lane). Apparent pairs are distinct canon functions, not duplicates: L549/L551 (two ExtraHavok rows, different VAs and post behaviour), L620/L621 (two ExtraActivateRef rows, different args), L627/L628 (two RoomData accessors hitting different list heads), L602/L633 (same type 0x75, genuinely different bodies — L633 flipped, L602 held, RA-confirmed distinction).
2. **L414 ledger trace is mis-keyed on arguments (repair item, B7-FIN evidence):** the trace's args b/c are wrong — both are pointers to 3-dword arrays. The row's classification (A, type 0x57) is correct; only the trace's arg description needs repair.
3. **Prep's own class note for L492 was wrong, ledger is fine:** prep §4.2 put L492 IN slice 6 on a "plausibly fits" reading; B6-IMPL's binary trace (extra u16 store at entry+0x10) disproved it. No ledger repair needed — the row was correctly left unflipped — but any future prep reuse should treat §4.2's L492 note as superseded by S2-BESPOKE-6-IMPL-STATUS.md.
4. **L264 was never a get-or-create row:** it is the seam helper itself (class H), included in the 84 as the family's seam row; it has since flipped via the repoint route, so the family census going forward is effectively 83 consumer rows + the closed seam row. Not a mis-key — flagged so the repair pass does not "correct" it out of the family table.
5. **Brief-level arithmetic (not a ledger defect):** the "~26 unaccounted" in this lane's brief double-counts the L264 flip (counted neither in the 54 nor netted from the held-out 26). Exact figure is 25 remainder + 4 held = 29 unflipped. Recorded here so downstream briefs use 84 = 55 + 4 + 25.

## Status: COMPLETE — read-only, no code or ledger edits made.
