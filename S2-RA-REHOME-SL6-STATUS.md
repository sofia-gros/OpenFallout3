# S2-RA-REHOME-SL6 — STATUS / DELIVERABLE (independent element re-audit, read-only)

Lane: S2-RA-REHOME-SL6 (VM-side, read-only; NO code changes, NO ledger edits, NO flips)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-sl6/ (dis_ra.py / dis_ra.txt, full.diff, plus_lines.txt, ra-rehome.tar, ra-base2.tar)
Target: REHOME-SL6-IMPL @ **8af1ec78579aee9221efca577c41bd59027c8ca8** (w41, branch port/s2-w41, base int6 @ ba5800b6788139501347c110f84dfc5fdc4688bd)
Exe verified: `playercam-work/Fallout3.exe` MD5 `cca1519163124089e768cfe336c416a5` ✓ (same canon copy as w27 RA).

## Per-row verdicts

| ledger line | row | verdict |
|---|---|---|
| 339 | R47 type 15 (0x0F) triple get, window dwords 3/4/5 (position) | **PASS** |
| 340 | R47 type 15 triple get, window dwords 0/1/2 (rotation) | **PASS** |
| 341 | R48 type 15 triple set+get, window dwords 3/4/5 (position) | **PASS** |
| 342 | R48 type 15 triple set+get, window dwords 0/1/2 (rotation) | **PASS** |

**4/4 PASS.** D-SL6-3: **preserved identically, NON-BLOCKING, does not re-open** (below). R9 rows L623–626: confirmed untouched / not claimed on int6 (below).

## 1. Fetch & diff identity
- PC `git log`/`rev-parse` in A:\Project\openfo3-s2-w41: HEAD = 8af1ec7…, parent ba5800b…, tree clean. `git diff --stat ba5800b..8af1ec7` = 1 file (extra_data.rs), 210 insertions, 0 deletions.
- Fetched via PC `git archive -o` (file form) → scp (inline quoted options, explicit paths): new tar SHA-256 `0d0fcf46b08646c28f3800a2f1898ad578f3b091ae7e92834da389641a9a07c4` and base tar SHA-256 `0aa7a2eb5685ca4c176700d2f130eaff0dab10a8699b442842e1d85f256efa8c` — PC certutil == VM sha256sum on both; the base hash also equals the analysis lane's recorded int6 hash ✓.
- Local diff (CRLF-normalised): **0 deleted / 210 added lines exactly** — purely additive: 2 entry helpers (`triple_window` :2451 / `set_triple_window`), 1 create helper (`get_or_create_entry_for_type_15` :3467), 2 compositions (:3477/:3486), 4 public wrappers (:3503/:3510/:3517/:3528), `sl6_rehome_tests` module (:10552) with 4 tests. In-file `#[test]` count 139 → 143 (+4 ✓, consistent with impl's 169 → 173 crate total).
- **R9 surface untouched**: no `keyed_flag_*` / `keyed_item_*` name occurs anywhere in the diff (grep 0) or is claimed for types 101/102; with 0 deletions no L623–626 basis surface (nor any existing body/arm/test) was modified. The 4 STAY rows remain solely on the w27 basis a865b3e, as the analysis required.

## 2. Binary verification (my own capstone pass, dis_ra.txt)
- **L339**: GBT push `0xf`; absent → call 0x40af40(this, reference); copies [entry+0x18],[+0x1C],[+0x20] to out, ret 8. Payload base is +0xC, so these are dwords **3/4/5**. Impl wrapper passes first_dword 3 → `position`. ✓
- **L340**: same skeleton; copies [entry+0xC],[+0x10],[+0x14] = dwords **0/1/2**; impl first_dword 0 → `rotation`. ✓ Window↔field identity corroborated twice: ctor 0x41ec50 (below) and int6's variant doc/type_id arm (base :583 "ctor copies the reference's rotation (at +0x0C) and position (at +0x18)"; :2039 `ExtraStartingPosition(_) => 0x0F`, re-read by me, keyed by type byte).
- **L341/L342 (set+get composition order)**: canon loads the 3 arg dwords into registers FIRST, stores them to the window ([+0x18..] / [+0xC..]), then copies **the same registers** to out, ret 0x14 — i.e. the returned triple is the stored argument, not a re-read. Impl `set_triple_window_for_type_15` stores via `set_triple_window` then returns `value` itself — exact composition, including on a pre-existing entry (other window untouched: the helpers write only the selected field). ✓
- **Bit exactness**: canon moves raw dwords (no float arithmetic anywhere in the 4 bodies or the ctor). Impl reads via `f32::to_bits` and stores via `f32::from_bits` on plain field storage — a bit-exact round-trip for every pattern incl. NaN payloads and −0.0 (S-pin 3 ✓).
- **Helper 0x40af40**: GBT(0x0F); present → return it; absent → ALLOC(0x24), ctor 0x41ec50(new, reference), ADD (0x40a320), return entry; alloc failure leaves null → ADD(null), callers deref — the same genuine-UB class as w27 (model allocator never fails; fallback `[0,0,0]` reachable only there). Impl `get_or_create_entry_for_type_15` reproduces the contract in the form the rows need (by-product seam only, not ledger line 308 — same scope as w27 RA §5). ✓
- **Create path / tail landing — prepend set verified on BOTH sides**:
  - int6 `add` (base :239–243, re-read): prepend set `{0x0C, 0x0D, 0x0E, 0x15, 0x2B}` → `insert(0)`, else push (tail). 0x0F ∉ set (the 0x15 entry is type byte 21, not 15). ✓
  - Canon `add` 0x40a320 (my disassembly + raw table decode): type byte −0xC, range-checked ≤0x1F (else tail path 0x40a3a4 = walk-to-end append); jump table @0x40a3c0 has exactly two targets — index 0 = 0x40a351 (head prepend), index 1 = 0x40a3a4 (tail append); byte table @0x40a3c8 decoded per type: 0x0C/0x0D/0x0E/0x15/0x2B → 0 (prepend), **0x0F → 1 (TAIL)**. The canon prepend set is exactly the claimed set and 0x0F is not in it. ✓ Created type-15 entries land at the tail on both bases.

## 3. D-SL6-3 disposition — PRESERVED IDENTICALLY (NON-BLOCKING, not re-opened)
My ctor trace re-confirms the canon fact: 0x41ec50 sets byte [this+4]=0x0F, copies payload dwords 0/1/2 from the 3-dword struct returned by the virtual call [vtable+0x1F4] on the reference, and dwords 3/4/5 from [reference+0x20/+0x24/+0x28] — all 6 birth dwords come from the reference object, outside the extra-data model. On int6, element for element the same situation as w27:
- Wrappers/compositions pass `reference: u32` through to the create helper, which takes it as opaque **`_reference: u32`** and never reads it (grep-verified in the fetched file).
- Created entries are born `ExtraStartingPosition::new([0.0; 3], [0.0; 3])` — bit patterns 0×6, exactly w27's modelled zero birth.
- **No reference-reading create seam for type 15 exists on int6**: no `new_for_type_15` (grep 0 in the new file), no other type-15 creator; the only construction is the zeroed one above. Nothing in the int6 basis changes the w27 judgement.
- Get/set on an EXISTING entry is exact on both models (§2). The modelled item is confined to birth values only — same item, same scope, same basis (SL-5 D-SL5-1 external-member precedent). **Judgement stands unchanged.**

## 4. W-3 improvement — REAL
New test `triple_window_create_births_both_windows_zero_and_lands_at_tail` (:10638): plants a pre-existing type-3 entry, performs a **window-3 GET** on absent type 15 (creating it), then asserts (a) tail landing — `entries().len()==2`, [0].type_id()==3, [1].type_id()==15; (b) **both windows zero** — window-0 get returns [0,0,0] AND `starting_position_dwords` (all 6 dwords via the typed accessor) == all-zero. The w27 weakness (get-on-create asserted only for window 0) is closed on this basis: creation is now exercised through window 3 with both windows asserted. (It asserts the modelled zeros of D-SL6-3, as on w27 — by construction it cannot test canon's external copies; that is the disclosure working as intended.)

## 5. Naming grep (on the +210 lines)
Clean. No `FUN_`/`DAT_`/`Cls_`/`GlobalObjectO2` or other decompiler identifiers; no canon VAs in code/comments/tests (grep for VA-shaped literals: none — the only hex constants are the type byte 0x0F, the prepend-set-free code, and test reference handles 0x1234/0x5678, which are opaque test inputs, not addresses).

## 6. Test audit (4 sl6_rehome_tests, all present at :10588/:10601/:10617/:10638)
- `triple_window_reads_the_planted_window_of_each_row` — six distinct planted dwords [10..15]; both windows read back exactly and the entry is unchanged after reads. A swapped-window implementation fails. ✓ discriminates window mapping.
- `triple_window_set_stores_only_its_window_and_returns_the_value` — set window 3 then window 0; after each, the full 6-dword state shows only that window changed and the return equals the stored value. ✓ discriminates store isolation + return-the-arg.
- `triple_window_get_or_create_makes_a_zeroed_type_15_entry` — get on absent creates (type_id 15 present, all 6 dwords zero), post-create set/get exact on both windows. ✓ pins the modelled create (D-SL6-3 disclosed in its comment).
- `triple_window_create_births_both_windows_zero_and_lands_at_tail` — §4. ✓ pins tail landing + both-windows-zero birth.
Impl lane's PC run (173 passed / 0 failed, +4 over the 169 baseline) is consistent with the in-file count delta I measured; this read-only lane did not re-run the suite.

Weaknesses: none new. W-1/W-2 attach to the STAY R9 rows and remain on w27 with them (not carried, not re-opened). W-3 is closed (§4).

## Stage log
- [x] Stage 0: early status written (Improvement #22); impl + analysis + w27 RA statuses read fully.
- [x] Stage 1: diff @8af1ec7 fetched via PC git archive, SHA-256 verified PC↔VM (base hash == analysis lane's recorded hash); +210/−0 confirmed; R9 surface confirmed untouched.
- [x] Stage 2: own capstone disassembly of L339–L342 + 0x40af40 + ctor 0x41ec50 + add 0x40a320 with raw jump/byte-table decode — window mapping, set+get order, tail landing all verified against the binary; int6 `add` prepend set re-read.
- [x] Stage 3: D-SL6-3 preserved identically confirmed; W-3 pin verified real; naming grep clean; 4 tests audited for discrimination.
- [x] Stage 4: verdicts written — **4/4 PASS**. DELIVERABLE COMPLETE.
