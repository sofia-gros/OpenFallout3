# S2-W3-S003-NEXT16 lane status

- Lane started 2026-12-05. Base verified on PC: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD 05dd3389c625712a69ec7f243ba8a98a551a06e0 (NEXT14-FIX on NEXT15 8ab00d4 on NEXT14 abf6f5d), clean tree. Matches brief.
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note here and CONTINUE. (None flagged so far.)

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)
Frontier: NEXT15 last taken row = 0044dbf0. Continue from 0044dc70 onward. All rows below are 関数がない未実装 unless marked:
- 0044dc70 / 0044df30 / 0044e010 / 0044e120 — STOP (brief: door/animation host chains, NEXT15 STOP set)
- 0044e380 — STOP (door Open/Close event handler resting on global animation manager + node chain; same door host family)
- 0044e430 — STOP (door lock Open/Close handler; global player/lock host chain, same family)
- 0044e5c0 — candidate (two save-writer calls, tags 0x4d414e59/0x4d414e5a, item form-id each; thin forwarder like NEXT15 0044ced0)
- 0044e600 — candidate (RTTI cast seam; copy dwords at +4/+8 from casted)
- 0044e640 — candidate (cast seam; both dwords equal -> false else true)
- 0044e680 — SKIP this slice (dual-field id resolve with six report branches; larger variant of the 0044e850 pattern — deferred for slice size, not an excluded family)
- 0044e800 — candidate (constructor: vtable not carried, dwords +4/+8 zeroed)
- 0044e830 — candidate (save call 0x4c504552 with field of object at +4; offsets to prove from binary)
- 0044e850 — candidate (single id resolve: resolve-id seam (ported row), form lookup + cast seams, report seam with three format variants)
- 0044e920 — candidate (cast seam; copy dword at +4)
- 0044e950 — candidate (cast seam; dword at +4 differs -> true)
- 0044e990 — candidate (constructor: vtable not carried, dword +4 zeroed)
- 0044e9b0 — candidate (linked-list contains: owner list head seam modelled as slice/iterator)
- 0044e9e0 — candidate (form-in-container: uses 0044e9b0; container list-data as seam)
- 0044ea30 — candidate (reset: dword +4 = 0, field +8 = 0xff — width from binary)
- 0044ea40 — candidate (cast of int argument; copy dword +4 and word +8)
- 0044ea80 — candidate (cast seam; dword +4 / word +8 compare)
- 0044eac0 — SKIP this slice (id resolve plus enchantment-compatibility host check + extra report; deferred for slice size)
- 0044ec00 — candidate (fastcall init: vtable not carried, dword +4 = 0, word +8 = 0xff)
- 0044ec20 — candidate (38 slots: call slot-0 seam on each non-null entry)
- 0044ec40 — candidate (38 slots: clear seam on each non-null entry)
- 0044ec70 — candidate (38 slots: pairwise copy seam when both non-null)
- 0044ecb0 — candidate (38 slots: differs check, element compare seam returning match flag)
- 0044ed00 — candidate (constructor zeroing 0x98 bytes)
- 0044ed20 — candidate (form cast cache: zero 0x98, form at +0, 37 cast results as seam values in binary assignment order)
- 0044f0c0 — candidate (chunk byte-swap: swap32/swap16 field list from binary)
- 0044f130 — candidate (field u32 byte swap)
- 0044f1c0 — SKIP this slice (save function gated on a global byte-swap flag plus chunk writer seams; deferred for slice size)
- 0044f250 — candidate (index <= 15 bit test; mask construction from binary)
- 0044f290 — candidate (setter: short stored at +0x1a)
- 0044f2a0 — SKIP this slice (linked-list scan with per-entry virtual call; deferred for slice size)
- 0044f2e0 — STOP (reads global player object chain DAT_0107a104)
- 0044f380 / 0044f3e0 — SKIP this slice (global float threshold constants / global rank table + actor virtuals; deferred)
- 0044f470 — candidate (dword at +0x28 |= value)
- 0044f480 — candidate (dword at +0x28 &= ~value)
- 0044f490 — SKIP this slice (context virtual-call chain; deferred)
- 0044f4b0 — STOP (global singleton accessor)
- 0044f520 — excluded up front (現代化層)
- Standing exclusions re-affirmed, not taken: 0044d020 (global form-creation/registry chain), 0044d910 (forwarder into unexamined 0045bab0 — not proven standalone), 00449210 (DECIDED-BY-OWNER-(c) — closed), diagnostics-sink rows 00457e80/00458ea0/00459180/00459780/00459900/0045a740 + dependents 00458000/004580b0, 00447550 + dependents, intrusive node-surgery family, spell-list family 0045aa10–0045b6e0, NEXT12 host-runtime/save-stream/hash-map exclusion sets, NEXT14 stopped families (0044a2d0, 0044b030/0044b130/0044b210, 0044b540/0044b690/0044b950, 0044b980, 0044bbd0/0044be40/0044c060 + dependent 0044bf00, 0044bc90), already-合格 rows, 現代化層 rows.

## Slice choice (recorded BEFORE writing code; binary arbitration follows)
27 rows: 0044e5c0, 0044e600, 0044e640, 0044e800, 0044e830, 0044e850, 0044e920, 0044e950, 0044e990, 0044e9b0, 0044e9e0, 0044ea30, 0044ea40, 0044ea80, 0044ec00, 0044ec20, 0044ec40, 0044ec70, 0044ecb0, 0044ed00, 0044ed20, 0044f0c0, 0044f130, 0044f250, 0044f290, 0044f470, 0044f480.
Port target: new module crates/fo3_esm/src/component_forms.rs + lib.rs registration (pending existing-module check).

## Binary arbitration (own objdump of VM Fallout3.exe, scratch dis1.txt)
- 0044e5c0 CONFIRMED: item pointers at +4/+8; each non-null -> writer call (tag, dword at item+0x0c); tags 0x4d414e59 then 0x4d414e5a. Writer is the already-ported chunk-value writer.
- 0044e600 CONFIRMED: cast (target data 0xf4627c); non-null -> copy dwords +4/+8.
- 0044e640 CONFIRMED: same cast; null or either dword differs -> true; both equal -> false.
- 0044e800 CONFIRMED: vtable 0xdbb8fc (not carried), dwords +4/+8 = 0.
- 0044e830 CONFIRMED: object at +4; non-null -> writer (0x4c504552, dword at object+0x0c).
- 0044e850 CONFIRMED: id = dword at +4; zero -> return. File = owner ? owner source call (-1) : 0; resolve-id in place; form lookup + cast combined; result stored at +4 even on failure (0). Failure reports (strings read from the binary): owner with name -> "MASTERFILE: Unable to find repair item list (%08X) for owner object \"%s\"." (id, owner name via vtable +0x130); owner without name -> "MASTERFILE: Unable to find repair item list (%08X) for owner object (%08X)." (id, owner dword +0x0c); no owner -> "MASTERFILE: Unable to find repair item list (%08X) for unknown owner." (id). Same pattern as the already-ported container entry resolve.
- 0044e920 / 0044e950 CONFIRMED: cast (target data 0xf49d4c), field dword +4 copy / compare (null cast -> differs true).
- 0044e990 CONFIRMED: vtable 0xdbba08 (not carried), dword +4 = 0.
- 0044e9b0 CONFIRMED (binary over trace): owner = pointer at +4; null -> false. Chain starts at the owner's embedded head node (owner+0x18): node item at +0, next pointer at +4; result = item found.
- 0044e9e0 CONFIRMED (binary over trace — the trace's list-data getter is inlined): form/container null -> false; form == container -> true; container kind byte at +4: 0x18 -> contains-check on the sub-object at container+0x15c, 0x28 -> sub-object at container+0xbc, any other kind -> false.
- 0044ea30 CONFIRMED: dword +4 = 0, WORD at +8 = 0xff.
- 0044ea40 / 0044ea80 CONFIRMED: cast (target data 0xf49d84); copy/compare dword +4 and WORD +8 (null cast -> differs true).
- 0044ec00 CONFIRMED: vtable 0xdbbb6c (not carried), dword +4 = 0, word +8 = 0xff (same field values as 0044ea30).
- 0044ec20 CONFIRMED: 38 entries at this+0..; each non-null -> call through vtable slot +0x00.
- 0044ec40 CONFIRMED: same loop, vtable slot +0x04.
- 0044ec70 CONFIRMED: source null -> nothing; per index both entries non-null -> entry call through vtable slot +0x08 with the source entry as argument.
- 0044ecb0 CONFIRMED: other array null -> true; per index: this entry non-null -> call through vtable slot +0x0c with the other entry, a non-zero (differs) result returns true; this entry null -> other entry non-null returns true; all 38 pass -> false.
- 0044ed00 CONFIRMED: memset(this, 0, 0x98), returns this.
- 0044ed20 CONFIRMED: memset 0x98; form stored at +0; then 37 cast results stored in call order to offsets 0x04,0x0c,0x10,0x14,0x18,0x1c,0x20,0x24,0x28,0x2c,0x30,0x34,0x38,0x3c,0x40,0x44,0x48,0x4c,0x50,0x54,0x58,0x5c,0x60,0x08,0x64,0x68,0x6c,0x70,0x74,0x78,0x7c,0x80,0x84,0x88,0x8c,0x90,0x94 (binary store order; the trace's late +0x08 placement matches — it is the 24th cast).
- 0044f0c0 CONFIRMED: byte swaps in place — u32 at +0x00, u16 at +0x04,+0x06,+0x08,+0x0a,+0x0c,+0x0e, u32 at +0x10, u16 at +0x14,+0x16 (0x18-byte block).
- 0044f130 CONFIRMED: u32 at +0 byte-swapped in place (bswap).
- 0044f250 CONFIRMED (binary over trace): index (unsigned) > 15 -> true; else test bit (1 << index) of the WORD at +0x1a (16-bit shift/test).
- 0044f290 CONFIRMED: word argument stored at +0x1a (full store).
- 0044f470 / 0044f480 CONFIRMED: dword at +0x28 |= value / &= ~value.

Final slice: 27 rows as listed in the slice choice above (0044e990 kept).
STOPPED/SKIPPED this slice: 0044dc70/0044df30/0044e010/0044e120 (brief STOP set), 0044e380/0044e430 (door host chains), 0044e680 + 0044eac0 + 0044f1c0 + 0044f2a0 + 0044f380/0044f3e0 + 0044f490 (deferred for slice size, reasons in candidate list), 0044f2e0 (global player chain), 0044f4b0 (global singleton), 0044f520 (現代化層).

## Final report (2026-12-05)
- DONE: final commit 269506fed69ffda5a35becb29af75c5953ef3dd3 on port/s2-w01 (parent 05dd338, local only, no push). New crates/fo3_esm/src/component_forms.rs + lib.rs +1 registration line; diff stat 1039 insertions, 0 deletions. Commit history: eebec43 (first landing; VM check failed on derived Default for [u32; 38]) -> f268e7f (manual Default impls for EntrySlotArray/FormCastCache) -> 269506f (test-expectation fix below; amended in place while the commit was still local-only — BATCH-60's gate ran against f268e7f's content, which differs from 269506f ONLY in the one test assertion block).
- Hash verification: staged component_forms.rs SHA-256 matched the VM original before every install (final 6a3290df537c02e6aae1000cc039cbddc288ec0773b68f98f4ea56374c743412); the verification tar of commit 269506f (SHA-256 1e6e6a9303ff41927ec554f462a17451c11326526b5beaa0129a51098748c0b6) matched the PC-computed hash, and the extracted module is byte-identical to the VM original modulo CRLF (PC git line-ending conversion).
- VM verification (git archive of 269506f, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next16/verify-target, cargo/rustc 1.99.1): cargo check -p fo3_esm PASS (0 errors; 2 warnings, both pre-existing in untouched records/image_space.rs and records/dial.rs; none in the new file). FULL cargo test -p fo3_esm: lib binary 139 passed / 0 failed; all integration test binaries pass (9+1+6+8+5+6+2). No PC build/test run by this lane (BATCH-60 ran the PC gate separately).
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.

## Arbitration outcome for row 0044ed20 (coordinator steer, 2026-12-05)
- BATCH-60's PC full-crate gate at f268e7f failed exactly one test: component_forms::tests::cast_cache_fill_places_results_by_store_order, at the FINAL assertion of that test (component_forms.rs:977): left [100..136, 1911] vs right [1911, 100..136].
- Re-arbitrated from my own objdump of the binary function: the 37 casts run in a fixed call order and each result is stored to its offset's slot; the store to +0x08 is the 24th store (after +0x60), out of offset order. The port's store-order table encodes exactly this, and the test's per-slot assertions derived from the binary store order — slot 1 = cast #1, slot 3 = cast #2, slot 24 = cast #23, slot 2 = cast #24, slot 25 = cast #25, slot 37 = cast #37 — ALL PASSED at f268e7f. The implementation's placement agrees with canon; it was never contradicted.
- The failing assertion was the test's closing "every slot written exactly once" multiset check: it sorted the actual slot values but compared them against an UNSORTED expected vector ([0x777, 100..=136] in construction order). Plainly: that expectation was a careless test-harness bug of mine — it was not derived from the binary, and the part of the test that WAS derived from the binary (the per-slot placement assertions) passed. The wrong side was the test, not the code.
- Fix (only change in 269506f vs f268e7f): sort the expected vector before the comparison. Every other element of the slice is unchanged. Full-crate VM re-run at 269506f: 139 passed / 0 failed (lib), all integration binaries green. idle_collection.rs and destructible.rs untouched.

## Rows implemented (27 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 0044e5c0 | DualSpellComponent::save_spells (chunk-value writer seam via the ported save buffer; tags 0x4d414e59 / 0x4d414e5a; form ID at referenced form +0x0c modelled as the stored Option) |
| 0044e600 | PairValueComponent::copy_from_component (cast as Option) |
| 0044e640 | PairValueComponent::differs_from_component |
| 0044e800 | TwoDwordComponent::new (dwords +4/+8 zeroed; vtable not carried) |
| 0044e830 | RepairItemComponent::save_repair_item (tag 0x4c504552) |
| 0044e850 | RepairItemList::resolve (RepairListResolveHost seam; three report variants with the binary's exact format strings) |
| 0044e920 | RepairItemList::copy_from_component (cast as Option) |
| 0044e950 | RepairItemList::differs_from_component |
| 0044e990 | SingleDwordComponent::new (dword +4 zeroed; vtable not carried) |
| 0044e9b0 | ItemChainComponent::contains_item (owner chain modelled as the item tokens in chain order; no owner -> false) |
| 0044e9e0 | form_is_contained (kind byte 0x18 -> chain at +0x15c, 0x28 -> chain at +0xbc, other kinds -> false; identity -> true) |
| 0044ea30 | SentinelWordComponent::reset_fields (dword +4 = 0, word +8 = 0xff) |
| 0044ea40 | MixedValueComponent::copy_from_component (cast as Option; dword +4, word +8) |
| 0044ea80 | MixedValueComponent::differs_from_component |
| 0044ec00 | SentinelWordComponent::new (same resting state as the reset; vtable not carried) |
| 0044ec20 | EntrySlotArray::call_entry_first_virtual (38 slots, vtable slot +0x00 as closure seam) |
| 0044ec40 | EntrySlotArray::call_entry_clear (vtable slot +0x04 seam) |
| 0044ec70 | EntrySlotArray::copy_entries_from (vtable slot +0x08 seam; both sides filled only) |
| 0044ecb0 | EntrySlotArray::entries_differ (vtable slot +0x0c seam returning the differs flag; missing other array -> true) |
| 0044ed00 | FormCastCache::new_empty (0x98 bytes zeroed) |
| 0044ed20 | FormCastCache::fill (form at slot 0; 37 cast results supplied as values, stored in the binary's exact store order — +0x08 written by the 24th cast) |
| 0044f0c0 | ChunkSwapBlock::swap_all_fields (u32 at +0x00/+0x10, u16 at +0x04..+0x0e/+0x14/+0x16) |
| 0044f130 | SwappableDword::swap_bytes_in_place |
| 0044f250 | IndexedFlagWord::flag_at (index > 15 -> true; else bit (1 << index) of the word at +0x1a) |
| 0044f290 | IndexedFlagWord::set_word (full store at +0x1a) |
| 0044f470 | FlagBitHolder::add_flags (dword at +0x28 |= value) |
| 0044f480 | FlagBitHolder::remove_flags (dword at +0x28 &= ~value) |

## Seams / modelled points (for the re-audit lane)
1. All runtime casts are supplied as Option results, per the NEXT13–15 precedent.
2. 0044e5c0 / 0044e830: the referenced form pointers are modelled by the form ID stored at the referenced form's +0x0c (Option<u32>); the null check and the written value are exactly the binary's.
3. 0044e850's resolve follows the already-ported container-entry resolve pattern: owner file source, in-place ID fixup, registry lookup + cast combined into one host result (0 on failure), and the diagnostics sink receiving the fully formatted message; the three format strings were read from the binary bytes.
4. 0044e9b0: the owner's embedded head node and next-pointer walk are modelled as the owner's item tokens in chain order; a missing owner is None. 0044e9e0's inlined kind dispatch (byte at container +4) selects between the two embedded chain components.
5. 0044ec20/ec40/ec70/ecb0: the entries' virtual calls are closure seams; the slot indices (+0x00/+0x04/+0x08/+0x0c) are recorded in the port doc comments. In ecb0 the comparison call runs even when the other slot is empty (argument 0), as in the binary.
6. 0044ed20: cast results are supplied as an array of 37 values in cast call order; the store-order table in the port is the binary's store order, including +0x08 as the 24th store.
7. 0044ea30 and 0044ec00 produce the same field state (dword +4 = 0, word +8 = 0xff) and are modelled on one component type with reset_fields / new; the two canon classes' vtables are not carried.
8. Rows NOT flipped — pending independent re-audit + PC batch (BATCH-60 re-run at 269506f).
