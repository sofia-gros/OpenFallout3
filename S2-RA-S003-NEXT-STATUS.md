# S2-RA-S003-NEXT — independent element re-audit of S2-W3-S003-NEXT (TESActorBaseData, w01 @ 1aa1871)

- Lane: VM, read-only audit. No builds, no tests, no flips, no code changes.
- Code audited: `crates/fo3_esm/src/actor_base_data.rs` (853 lines) + `lib.rs` registration (`pub mod actor_base_data;` line 11), fetched read-only from A:\Project\openfo3-s2-w01 @ 1aa18719002781cf75c9e8eb3e410f4792241660 via scp of the two explicit files into `~/workspace/openfallout3/step2-scratch-ra-s003-next/`.
- Canon: f3_decomp bodies (audit/chunks/s003-scratch/bodies.json, identical to the ledger-S003 traces — spot-checked against ledger-S003.tsv for all 19 rows), helper bodies in f3_decomp text, and the BINARY (VM copy Fallout3.exe) as arbiter: disassembly at every row address + .rdata reads.
- **Verdicts: PASS 16 / MISMATCH 0 / UNPROVEN 3. Flip scope = 16 rows** (list at the end).

## Binary arbitration performed independently (not taken from the lane's record)

- Karma clamp: .rdata 0x00f4a200 = **1000.0**, 0x00f4a1f4 = **−1000.0**; setter disasm 0044f890 stores to [component+0x14] first, then `if (1000.0 < v) = 1000.0; else if (−1000.0 > v) = −1000.0`, then owner vtable slot 0x48 call with 2. Port matches exactly, including the +0x14 float field being karma (the compare stand-in's "speed" label does not survive: the only float compare in 00450030 goes through vtable slot 0x64, the same getter whose result feeds the clamped setter in 0044ff00).
- Karma thresholds: 0x00f4a1c4 = **−250.0**, 0x00f4a1d0 = **250.0**, 0x00f4a1dc = **−750.0**, 0x00f4a1e8 = **750.0**. Karma value table 0x00f4a008[0..5] = **500 / 0 / −500 / 900 / −900**. All match the port constants.
- KarmaLevelOf (f3blk_00440000_o2.cpp, helper before 00450210): level=1; `karma <= −250 → (karma <= −750 ? 4 : 2)`; else `karma >= 250 → (karma >= 750 ? 3 : 0)`. Port `karma_level_of` is element-identical. KarmaNear: `a>b ? a−b : b−a < 0.001f` — port identical. FUN_00408df0 (f3blk_00400000_o2.cpp:3539): `eps < 0 → false; (a>b ? a−b : b−a) < eps` — port `float_near` identical.
- Resolve spans recomputed from the binary values: DAT_0106db98 = 750−250 = 500 (port span_above_high = 750−250 ✓); DAT_0106db94 = 250−(−250) = 500 (port span_high_to_low ✓); DAT_0106db90 = −750−(−250) = −500 (port span_lowest_to_low = −750−(−250) ✓). Fixup results agree numerically in all five branches (0 / 500 / −500 / 850 / −850).
- Six load diagnostic format strings read verbatim from binary .rdata and compared character-for-character (modulo %i/%s/%08X substitution): 0x00db6120 (header, with form), 0x00db60b0 (header, no form), 0x00db5f90 (overrun, with form), 0x00db5f08 (underrun, with form), 0x00db5ea8 (overrun, no form), 0x00db5e48 (underrun, no form); source path 0x00dbbc38 = `c:\_Fallout3\Platforms\Common\Code\Fallout Shared\TESActorBaseData.cpp`. All six match the port strings exactly, including the double space after "line %i.". Save/save-size strings (`GetSaveSize(): %-5i …` line 0xbd4 = 3028; `SaveGame(): %-5i …` line 0xbfd = 3069) confirmed in the binary string table and the decomp bodies; the port's `{:<5}` is the exact equivalent of `%-5i` for these non-negative values.
- Setter offsets from disassembly (component at form+0x30; writes are form-relative): 0044f870 → +0x38 (component +0x08, level), 0044f8e0 → +0x3A (+0x0A, signed short per symbol `F`), 0044f850 → +0x3C (+0x0C), 0044f7f0 → +0x3E (+0x0E, signed short), 0044f810 → +0x40 (+0x10), 0044f900 → +0x42 (+0x12), 0044f830 → +0x48 (+0x18). Every setter then calls owner vtable slot 0x48 with argument 2. Port assignments match one-for-one, including signedness (i16 for +0x0A/+0x0E, u16 elsewhere).
- Flag setter 0044f750 disasm: current = `(flags@+0x04 & flag) != 0`; on change with flag==1, a __RTDynamicCast gate (cast failure skips to the flags update), then FUN_006ce610(form, 0x1000000): not recorded → vtable slot 0x48 with 0x1000000 (set), recorded → vtable slot 0x4C with 0x1000000 (clear) — the flag-bit-1 change-manager reconciliation is exactly as the port implements it; else-branch (flag != 1) with markModified → slot 0x48 with 2; flags word updated last in all paths. Port matches.
- Copy 0044ff00 disasm: flags (+0x04) → notify(2); level via vtable slot 0x60 → +0x08 → notify(2); float via slot 0x64 → call 0044f890 (clamped karma setter, self-notifying, no extra notify); words +0x0A/+0x0C/+0x0E/+0x10/+0x12/+0x18 each followed by notify(2); call 0044fc90; death item +0x1C direct; voice via slot 0x68 → +0x20; template form +0x24; template flags +0x1A — no notifications for the last four. Port order and notification placement match exactly. ("MarkChanged" in the stand-in is this same slot-0x48/arg-2 call.)
- Compare 00450030 disasm order: flags +0x04; slot 0x60 (level) both; slot 0x64 float (karma) both; words +0x0A, +0x0C, +0x0E, +0x10; death item +0x1C; words +0x12, +0x18; faction count via FUN_0049fa20 on the list at +0x2C; per-entry rank lookup in the other list (−1 when absent, null items skipped); slot 0x68 both (the stand-in's "GetTemplateValue" label is a mislabel — the same slot 0x68 that copy uses for the voice getter); template form +0x24; template flags +0x1A; null source returns true. Port order matches exactly. FUN_0049fa20 disasm (0x49fa20) counts only nodes with a non-null item, so the port's Vec-length count is exact.
- Sync 0044fb30 disasm: gate = bit 1 of the byte at source form +0x17; previous = flags(+0x04) & 1 captured before the 0x18-byte block read over component +0x04 (call 0x6e0750); then set_flag(1, previous, mark_modified=1). Port matches.

## Per-row verdicts

| row | verdict | evidence |
|---|---|---|
| 0044f750 set_flag | PASS | decomp body + disasm above; reconciliation, order, flags-last all match |
| 0044f7f0 set_word_0e (+0x0E, i16) | PASS | disasm write at form+0x3E, notify slot 0x48/2 |
| 0044f810 set_word_10 (+0x10) | PASS | disasm form+0x40 |
| 0044f830 set_word_18 (+0x18) | PASS | disasm form+0x48 |
| 0044f850 set_word_0c (+0x0C) | PASS | disasm form+0x3C |
| 0044f870 set_level (+0x08) | PASS | disasm form+0x38 |
| 0044f890 set_karma | PASS | disasm + .rdata clamp ±1000.0, if/elif order, notify |
| 0044f8e0 set_word_0a (+0x0A, i16) | PASS | disasm form+0x3A |
| 0044f900 set_word_12 (+0x12) | PASS | disasm form+0x42 |
| 0044f920 save_size | PASS | decomp body; binary format string; line 3028; u16 wrapping arithmetic equivalent (canon unsigned-short truncation); count = non-null entries |
| 0044f9c0 save | PASS | decomp body; 'BLOK' 0x424c4f4b; patch order (list count → diagnostic → header block size) matches; line 3069 |
| 0044fb30 sync_from_form_block | PASS | disasm above (gate byte +0x17 bit 1, previous captured pre-read, 0x18 block, set_flag(1, previous, true)) |
| 0044fc30 clear_factions | PASS | decomp body; net state empty; allocator internals not observable |
| 0044fc90 copy_factions | PASS | decomp body + disasm claim checked: clear, then 8-byte copies of non-null entries appended in list order |
| 0044ff00 copy_from | UNPROVEN | every offset/order/notification element binary-proven (above), but the level (slot 0x60), karma (slot 0x64) and voice (slot 0x68) values are read through virtual getters in canon and as stored fields in the port — seam 2 (c) touches this row |
| 00450030 differs_from | UNPROVEN | comparison order/offsets/count binary-proven (above), but level/karma/voice comparisons go through the same virtual getters — seam 2 (c) touches this row |
| 004501a0 set_faction_rank | PASS | decomp body: null faction no-op; found → rank −1 removes, else update; not found → append new 8-byte entry (including for rank −1 — port pushes unconditionally, matching) |
| 00450210 resolve | UNPROVEN | all arithmetic elements proven (table/thresholds/spans/helpers above; faction fixup/remove order, voice/death/template order, template early return on template_flags bit 0, MASTERFILE strings verbatim from the decomp body), but seam 6 (c) touches this row |
| 00450640 load | PASS | decomp body + six format strings verbatim from binary .rdata; lines 0xc06/0xc28; data block on flags&2; clear + rebuild with prepend-on-resolve (AddHead); overrun/underrun arithmetic `(u16)blockSize + start` matches the port's block_end computation |

## Per-seam judgements

1. **Positional word names (word_0a…word_18)** — (a) acceptable. Binary arbitration above fixes every slot's offset, width and signedness; the names are port-internal and carry no game-visible behaviour.
2. **Virtual level/karma/voice getters (slots 0x60/0x64/0x68) modelled as stored-field reads** — (c) UNPROVEN. The base getter bodies are not among this slice's rows and no evidence in canon or the binary was produced that no derived form class overrides these slots; if an override exists, copy/compare on such a form would read a different value than the port. Missing evidence: the base getter bodies plus an override census for the derived form classes. Touches 0044ff00, 00450030.
3. **Host traits/closures for owner, change manager, streams, registry, diagnostics** — (a) acceptable. All canon diagnostic text is formatted verbatim inside the component, call/patch order is preserved element-for-element (verified for save/load/save_size/set_flag), and the seams are the port's standing subsystem boundary; no behaviour is invented or dropped on any path these rows control.
4. **Faction list as Vec (null-item nodes unrepresentable)** — (a) acceptable for this slice. Every row in the slice creates only non-null entries; canon consumers in these rows skip null items (count proven by FUN_0049fa20 disasm; save/save_size loops, compare loop, copy loop and set-rank search all test the item), so for every state these rows can produce or observe, results are identical. Resolve's canon preservation of a null node has no observable consequence through any list consumer. (The representability gap for states manufactured by list surgery outside this slice is noted; it does not change any of these 19 rows' observable results.)
5. **set_flag host as Option (dynamic_cast model)** — (a) acceptable. The binary shows the cast gate on the flag==1 branch and the this−0x30 owner for the other branch; `None` reproduces the cast-failure path (only the flags word changes) and `Some` the embedded path, exactly.
6. **Resolve: type casts after lookup modelled by token return; diagnostics only when an owner is present** — (c) UNPROVEN. Canon applies dynamic_cast<TESFaction*> / <BGSVoiceType*> / <TESLevItem*> after FUN_00455190, so a wrong-type form resolves to null (entry removed / field zeroed, death-item diagnostic fired); the port's lookup closure returns a bare token with no type information, so that path can neither be reproduced nor excluded. Separately, canon dereferences `owner` unconditionally in the death-item/template diagnostics, while the port suppresses the report when the owner is absent — on the owner-absent path canon's behaviour (a null dereference) is not something the port reproduces, and no evidence shows the path is unreachable. Touches 00450210.
7. **KarmaFixupState as a caller-passed struct vs canon globals** — (a) acceptable. Default values match the canon globals' initial state (state −1, spans 0) as used by the first-validation branch; the one-shared-state contract is the caller's side of the seam-3 boundary.
8. **save_size counts every Vec entry vs canon's non-null-node count** — (a) acceptable; identical for every representable state (see seam 4), and canon's loop was verified to count only non-null items, which is exactly the Vec length.

## Naming check

grep of the committed module for `FUN_` / `DAT_` / `Cls_` / `param_` / `unk_` / `GlobalObject` and for canon address literals (`0044f…` / `00450…` / `0x44f…`): **zero matches**. The implementation lane's naming claim is confirmed.

## FLIP SCOPE (16 rows — every element proven, no (b)/(c) seam touching them)

0044f750, 0044f7f0, 0044f810, 0044f830, 0044f850, 0044f870, 0044f890, 0044f8e0, 0044f900, 0044f920, 0044f9c0, 0044fb30, 0044fc30, 0044fc90, 004501a0, 00450640

Held back: 0044ff00 and 00450030 (seam 2, virtual getters), 00450210 (seam 6, resolve casts / owner-absent diagnostics).
