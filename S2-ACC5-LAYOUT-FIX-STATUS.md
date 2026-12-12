# S2-ACC5-LAYOUT-FIX — struct-layout reconciliation on w31 (EARLY REPORT, pre-edit)

- Lane: S2-ACC5-LAYOUT-FIX-IMPL. Tree: A:\Project\openfo3-s2-w31, branch port/s2-w31, HEAD e78ad892f41f25cad2f89d2ae0268291172740f0 (verified on PC, tree clean). Other side: A:\Project\openfo3-int6 @ 23d1ba9abe8be21a817aeba10851441fa323796c (verified). Common base: 2062aec803fe3837475e97f42797c72d52d0bb17.
- Method: full-file diff of `crates/fo3_combat/src/ai_process.rs` (w31 vs int6) + per-struct field extraction for base/w31/int6. No shared field has a type disagreement anywhere (checked programmatically; field_0x13c: i8 in MiddleHigh agrees, ActorState field_0x13c: i32 agrees).

## SCOPE FINDING — three structs differ, not one (brief job 1 result)

1. **MiddleHighProcessState** — the INT-19 blocking struct. Differs in FOUR sub-regions (brief named two; two more found):
   - R1 0x129–0x158 (as briefed).
   - R2 0x19e–0x1ac (NEW): ACC-5 added field_0x1a0: i32, field_0x1a4: i32 inside int6's `_pad_0x19e[14]`. Union = w31 decomposition, fits int6 size.
   - R3 0x1da–0x228 (as briefed, extended): ACC-5 field_0x1da: u8 + int6 fields 0x218/0x21c/0x220: i32, shared 0x224: i32.
   - R4 0x229–0x254 (NEW tail): ACC-5 field_0x234: f32 sits inside int6's `_pad_0x229[15]`; int6 extends the struct past w31's end with fields 0x23c: f32, 0x240: i32, 0x244: i32, 0x248: i32, 0x24c: u32, 0x250: i32. Union size = int6 size 0x254; every ACC-5 field end ≤ 0x254 ✓ (max ACC-5 end 0x238).
2. **HighProcessState** — differs, but ONE-SIDED: w31 == base (fields 0x2e4: i16, 0x2e8: i32, 0x3a4: i32, 0x3a8: i32; size 0x3ac). int6 alone extended it (45 extra fields, size 0x44c). Union == int6 layout exactly; no ACC-5 field involved. (In the INT-19 merge this struct auto-merged; unioning it here too makes w31 identical to int6 for this struct.)
3. **ActorState — STOP-CONDITION EVIDENCE (brief step 2), reported before acting**: int6 == base (only field_0x13c: i32, size 0x140). ACC-5 alone extended it: field_0x138: u8, field_0x139: u8, field_0x194: i32, field_0x198: i32, field_0x19c: i32, size 0x1a0. ACC-5 fields at 0x194–0x1a0 DO extend beyond int6's struct size 0x140. This is the mirror image of HighProcessState (one-sided extension, opposite direction): the true union is w31's existing layout, size 0x1a0 = max(0x140, 0x1a0), and in the INT-19 merge this struct auto-merged to w31's side. **Planned handling: NO change to ActorState in w31 (it already IS the union); union size 0x1a0, not int6's 0x140.** Flagged here and in the final report for coordinator/RA judgement — not silently picked. All other structs (Low, Character, Creature, MiddleLow, PlayerCharacter, Base) are identical between the two files.

## EXACT UNION LAYOUT TO BE WRITTEN (MiddleHighProcessState, size 0x23c → 0x254)

Unchanged head (0x0–0x128) and unchanged spans 0x158–0x19d, 0x1ac–0x1d9 stay as in w31. Changed spans:

- R1: `_pad_0x129: [u8; 11]`, `field_0x134: u8`, `field_0x135: u8`, `_pad_0x136: [u8; 2]`, `field_0x138: i32`, `field_0x13c: i8` (once), `_pad_0x13d: [u8; 7]`, `field_0x144: u8`, `_pad_0x145: [u8; 3]`, `field_0x148: i32`, `_pad_0x14c: [u8; 12]` → next field 0x158. (Pads: 11 / 2 / 7 / 3 / 12 — exactly the brief's recomputation.)
- R2: `_pad_0x19e: [u8; 2]`, `field_0x1a0: i32`, `field_0x1a4: i32`, `_pad_0x1a8: [u8; 4]` → next field 0x1ac (w31 decomposition verbatim).
- R3+R4: `field_0x1da: u8`, `_pad_0x1db: [u8; 61]`, `field_0x218: i32`, `field_0x21c: i32`, `field_0x220: i32`, `field_0x224: i32` (shared), `field_0x228: u8` (shared), `_pad_0x229: [u8; 11]`, `field_0x234: f32`, `field_0x238: f32` (shared), `field_0x23c: f32`, `field_0x240: i32`, `field_0x244: i32`, `field_0x248: i32`, `field_0x24c: u32`, `field_0x250: i32` (struct end 0x254).

## EXACT UNION LAYOUT TO BE WRITTEN (HighProcessState, size 0x3ac → 0x44c)

int6's struct body verbatim (fields: 0x2c0 f32; 0x2e4 i16; 0x2e8 i32; 0x2ec u8; 0x2f0 f32; 0x2f8 [u8;4]; 0x304 i32; 0x308 f32; 0x324 u8; 0x328 f32; 0x32c f32; 0x334 f32; 0x340 u8; 0x341 u8; 0x344 f32; 0x348 i32; 0x34c i32; 0x354 i32; 0x35c u8; 0x364 i32; 0x368 i32; 0x36c u8; 0x370 f32; 0x384 [u8;4]; 0x38c [u8;4]; 0x394 i32; 0x398 u8; 0x3a4 i32; 0x3a8 i32; 0x3b1 u8; 0x3b4 f32; 0x3b8 f32; 0x3bc f32; 0x3c0 f32; 0x3c4 i32; 0x3c8 u8; 0x3c9 u8; 0x3cc u32; 0x3d4 i32; 0x3d8 u8; 0x3dc u32; 0x408 f32; 0x40c u32; 0x410 u8; 0x414 i32; 0x434 u8; 0x435 u8; 0x444 i32; 0x449 u8; pads exactly as int6's file). No accessor methods added or touched (brief step 3); Default impls are `zeroed()` so resizing is safe.

## Size asserts to move (only test edits, per brief step 3)
- MiddleHighProcessState 0x23c → 0x254 in BOTH w31 assert sites (main layout test + acc5 test).
- HighProcessState 0x3ac → 0x44c (main layout test).
- ActorState asserts stay 0x1a0. All offset_of! asserts unchanged and must still pass.

## Status
- [x] Both files read in full; struct diff complete (above).
- [x] Edit w31 ai_process.rs (struct definitions + 3 size asserts only). Local layout simulation verified every named field lands exactly on its encoded offset; sizes 0x254 / 0x44c / 0x1a0. Transferred by direct scp, SHA-256 verified on PC (72822e05…cec13b both sides). PC git diff: 1 file, 150 insertions / 8 deletions.
- [x] Telemetry PRE: RAM free 20.5 GB, A free 96.56 GB, C free 30.86 GB (floor 30 GB OK; nothing written to C:), GPU 39 °C. No cargo/rustc processes before the run or before committing.
- [x] cargo check -p fo3_combat OK; cargo test -p fo3_combat (CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2t-w31): **42 passed / 0 failed** (39 unit + 3 integration golden; doc-tests 0). All offset_of! asserts pass, incl. layout_offsets_match_proven_offsets and acc5_middle_high_process_fields.
- [x] **COMMIT: 698bda05f081f979e1b9be76ebcc085ddc597251** on port/s2-w31, stacked on e78ad89. Local only, no push. Tree clean after commit.

## Final sizes (w31 lineage)
- MiddleHighProcessState: 0x23c → **0x254** (union, = int6 size).
- HighProcessState: 0x3ac → **0x44c** (union, = int6 layout verbatim).
- ActorState: **0x1a0 unchanged** (already the union; int6/base size 0x140 — see STOP-condition evidence above; coordinator/RA to confirm this reading at INT-19 re-run).

## Notes for INT-19 re-run
- After this commit, w31's MiddleHighProcessState and HighProcessState definitions are byte-identical to int6's union expectations: MiddleHigh carries BOTH lineages' fields; High equals int6's body. ActorState remains w31's extended version (auto-merge side). No accessor methods were added/touched in w31 — int6's accessors for the int6-side fields arrive with the merge itself.
- No ledger edits, no flips. RA verification of the union is the next step per the brief.
