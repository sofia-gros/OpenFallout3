# S2-W3-S003-NEXT18 lane status

- Lane started 2026-12-05. Base verified on PC: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD be6681fb14b2dd6137c6ec65766812223b612fa1 (NEXT17), clean tree. Matches brief.
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note here and CONTINUE. (None flagged so far.)
- PC BUILD IN PROGRESS at lane start: a `cargo test -p fo3_esm` process (BATCH-NEXT16 verification) is running on the PC against this worktree. Per brief, the worktree is NOT edited until that build finishes; all drafting/binary verification happens VM-side meanwhile.

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)
All rows below are 関数がない未実装 in the CURRENT ledger unless marked. Canon file for all: src/f3staging/f3blk_00440000_o2.cpp.
- 0044ff00 — candidate (actor-base copy; per-field MarkChanged seam; speed set + faction-list copy as seams)
- 00450030 — candidate (actor-base differs; field comparisons + faction rank cross-check as data/closure)
- 00450210 — candidate (actor-base resolve; faction/voice/death-item/template fixups in the NEXT17 resolve pattern; tail karma-fix uses global one-time-init state + global tables — modelled as an explicit state parameter if the binary confirms the trace, else STOP the tail/row)
- 00450eb0 — candidate (byte setter at component offset, outer MarkChanged(8) notify seam)
- 00450f10 — candidate (char setter at +6 of the +0x90-outer sub-object, Notify(8) seam)
- 00450f40 — candidate (char setter at +7, Notify(8) seam)
- 00450f70 — candidate (byte setter gated value < 8, then owner state-change slot call with 8)
- 00450fa0 — candidate (int setter at +0x0c, Notify(8) seam)
- 00450fd0 — candidate (whole-block copy from a data block, MarkChanged(8) after each store; gated store for the +8 byte; final clamp of the +5 byte with NO notify)
- 00450a80 — candidate (list copy-from; list modelled as data)
- 00451220 — candidate (constructor: two zero dwords; vtable install is type identity)
- 004512c0 — candidate (name-set case-insensitive containment over the entry list)
- 00451310 — candidate (bool: either of two fields non-zero — offsets from binary)
- 00451390 — candidate (name-set add when absent; string copy + list push)
- 00451450 — candidate (tagged name-block load: tag check, buffer read as seam, NUL-separated names added one by one)
- 00451570 — candidate (word at +4 zeroed)
- 004515d0 — candidate (free function: cast seam -> virtual slot value as u16, else 0)
- 00451600 — candidate (short field getter)
- 00451610 — candidate (short setter at +4)
- 00451620 — candidate (constructor: zero dword at +4)
- 00451680 — candidate (byte block filled with 5 — size from binary)
- 00451690 — candidate (copy 7 bytes out, return 7)
- 004516b0 — candidate (copy 7 bytes in, return 7)
- 004516d0 — candidate (byte at index param-1 of the embedded array)
- 00451720 — candidate (flag-gated 7-byte read from a source seam)
- 00451750 — candidate (flag-gated 7-byte read from a context seam into +4)
- 00452710 — candidate (constructor: two zero dwords)
- STOPPED up front: 00450980 (settings defaults + one-time global float-table init — global state, NEXT17 stop stands), 00450b40 (global-flag gate), 00450b70 / 00450ba0 (two-step host receiver chains into unported 005acxxx callees — NEXT17 deferral stands), 00450ce0–00450e10 (global save/load stream set — NEXT12 precedent), NEXT17 stops 0044f4b0/0044f620/0044fb70/0044fd40, plus all standing exclusions (intrusive node-surgery family, diagnostics-sink rows + dependents, spell-list family, host-runtime/save-stream/hash-map sets, global singleton/player-chain rows).

## Slice choice (recorded BEFORE writing code; binary arbitration follows)
27 rows: 0044ff00, 00450030, 00450210, 00450a80, 00450eb0, 00450f10, 00450f40, 00450f70, 00450fa0, 00450fd0, 00451220, 004512c0, 00451310, 00451390, 00451450, 00451570, 004515d0, 00451600, 00451610, 00451620, 00451680, 00451690, 004516b0, 004516d0, 00451720, 00451750, 00452710.
Port target: new module crates/fo3_esm/src/actor_base.rs + lib.rs registration (sibling of NEXT17's actor_flags.rs).

## REVISION after tree check (Improvement #10 applied to the landed tree, not just the ledger)
The be6681f tree ALREADY contains crates/fo3_esm/src/actor_base_data.rs (landed by an earlier lane; the Dec-4 draft in the NEXT17 scratch is its source) with copy_from / differs_from / resolve / set_karma / copy_factions / faction_rank / set_faction_rank — i.e. rows 0044ff00, 00450030, 00450210 are ALREADY IMPLEMENTED in the tree although the ledger still marks them 未実装 (flips pending RA). Re-implementing them would duplicate. They are REMOVED from this slice and flagged for the coordinator/RA. The landed setters (set_level/set_word_*/set_flag, change flag 2) are a different canon family from the 00450eb0-family (single-byte writes, outer at -0x90, notify argument 8), and landed sync_from_form_block is not 00450fd0 — the notify family stays in scope.
REVISED slice = 24 rows: 00450a80, 00450eb0, 00450f10, 00450f40, 00450f70, 00450fa0, 00450fd0, 00451220, 004512c0, 00451310, 00451390, 00451450, 00451570, 004515d0, 00451600, 00451610, 00451620, 00451680, 00451690, 004516b0, 004516d0, 00451720, 00451750, 00452710.
Port target: new module crates/fo3_esm/src/actor_base_accessors.rs + lib.rs registration.
PC build check at revision time: no cargo/rustc process on the PC (BATCH-NEXT16's run finished) — worktree free to edit.

## Binary arbitration (own objdump of VM Fallout3.exe; .rdata/.data read from exe bytes)
- Triad (for the record; already landed, not re-implemented): 0044ff00 copy order = flags dword +4 (notify 2 via combined this-0x30 slot +0x48), word +8 via source slot +0x60, karma float via source slot +0x64 fed to the 0044f890 setter (store +0x14, clamp [-1000, 1000] from exe data, notify 2), words +0xa/+0xc/+0xe/+0x10/+0x12/+0x18 each + notify 2, faction copy call, dword +0x1c, voice via source slot +0x68 -> +0x20, dword +0x24, word +0x1a. TRACE ERRORS found: the differs trace's "GetKarma" for slot +0x64 is the same getter whose value the copy feeds to the karma setter (consistent), but its "GetLevel" (slot +0x60) writes the +8 word (fatigue position) and its "GetTemplateValue" (slot +0x68) is the voice-type getter (the resolve casts its result to the voice type). 00450210 tail CONFIRMED: karma field is the float at +0x14; global validation state (-1 in exe data) checks karma_band of the exe table [500.0, 0.0, -500.0, 900.0, -900.0] against 0..4; broken path computes spans 750-250 / 250-(-250) / -750-(-250) and fixes karma by near-tests (tolerance 0.001, read as f64 and f32 from exe bytes) in the order table[1], table[0], table[2], table[3], table[4] -> 250-span_lo*0.5 / 250+span_hi*0.5 / -250+span_mid*0.5 / 750+100 / -750-100, else reports "Invalid karma value found. Unable to fix." (string read from exe bytes). Report strings read from exe bytes: "MASTERFILE: Unable to find death item (%08X) on ActorBase (%08X) '%s'." and "MASTERFILE: Unable to find template form (%08X) on ActorBase (%08X) '%s'."
- 00450eb0 CONFIRMED: byte -> +4; if notify flag set, outer (this-0x90) slot +0x48 called with 8. 00450f10: byte -> +6, same notify. 00450f40: byte -> +7, same notify. (00450ee0, byte -> +5, is already 合格.) 00450fa0: dword -> +0x0c, same notify shape.
- 00450f70 CONFIRMED: value >= 8 -> nothing; else byte -> outer+0x98 (component +8) and the outer slot +0x48 is tail-called with 8 (no notify parameter).
- 00450fd0 CONFIRMED store order (outer = this-0x90, notify 8 after each store): +4 <- data[0]; +0x12 <- data[0x0e]; +5 <- data[1]; +6 <- data[2]; +7 <- data[3]; dword +0x0c <- data dword +8; if data[4] < 8 { +8 <- data[4] + notify }; +0x13 <- data[0x0f]; dword +0x14 <- data dword +0x10; then WITHOUT notify +0x10 <- data[0x0c], +0x11 <- data[0x0d]; finally if byte +5 >= 5 { byte +5 = 0 }. Null data -> return.
- 00450a80 CONFIRMED: tail-jump to the list copy with both list pointers offset +0x18.
- 00451220 CONFIRMED: constructor zeroes the two dwords at +4/+8 (the embedded list head). 004512c0 CONFIRMED: empty when head item (+4) and head next (+8) are both zero -> false; else case-insensitive string compare (_stricmp) per node item. 00451390 CONFIRMED: contains-check first (calls 004512c0), else copy the string and push it on the list at +4. 00451450 CONFIRMED: context and input both required; input tag call must return 0x5a46464b; size = dword at input+0x25c; buffer read via the input's read call; NUL-separated names added one by one via 00451390 until an empty name; buffer freed after.
- 00451310 CONFIRMED: true iff dword +8 or dword +4 is non-zero.
- 00451570 CONFIRMED: word at +4 = 0. 00451600 CONFIRMED: return the word at +4 (signed short). 00451610 CONFIRMED: word at +4 = argument. 00451620 CONFIRMED: constructor zeroes the word at +4.
- 004515d0 CONFIRMED: cast the argument; on success tail-call the object's slot +0x10 and return its unsigned-short result; else return 0.
- 00451680 CONFIRMED: seven bytes at +4..+0x0a filled with 5 (dword + word + byte stores of 0x05050505 pattern). 00451690 CONFIRMED: copy the 7 bytes at +4 out, return 7. 004516b0 CONFIRMED: copy 7 bytes in to +4, return 7. 004516d0 CONFIRMED: return the byte at this + index - 1 (array at the object start, 1-based index).
- 00451720 CONFIRMED: gate = bit 2 of the dword at source+0x17 (binary shifts right 2 and tests bit 0; the trace's bare "flags & 1" is the post-shift view); when set, the source read fills 7 bytes at +4. 00451750 CONFIRMED: same gate on the context; the context read fills 7 bytes at +4.
- 00452710 CONFIRMED: constructor zeroes the two dwords at +4/+8.

## Final report (2026-12-05)
- DONE: final commit 3d9753b on port/s2-w01 (parent be6681f NEXT17, local only, no push). New crates/fo3_esm/src/actor_base_accessors.rs + lib.rs +1 registration line; diff stat 575 insertions, 0 deletions.
- Hash verification: installed actor_base_accessors.rs SHA-256 matched the VM original (394e520a...); the verification tar of commit 3d9753b (SHA-256 4c3aeb8e...) matched the PC-computed hash, and the extracted module is byte-identical to the VM original modulo CRLF.
- VM verification (git archive of 3d9753b, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next18/verify-target, cargo/rustc 1.99.1): cargo check -p fo3_esm PASS (0 errors; 2 warnings, both pre-existing in untouched records/image_space.rs and records/dial.rs; none in the new file). FULL cargo test -p fo3_esm: lib binary 172 passed / 0 failed (NEXT17's 158 + 14 new); all integration test binaries pass (9+1+6+8+5+6+2). No PC build/test run by this lane (the PC cargo process seen at lane start was BATCH-NEXT16's, finished before any worktree edit).
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.
- Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (24 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 00450eb0 | OuterDataBlock::set_first_flag_byte (byte at +4; optional owner notify with argument 8) |
| 00450f10 | OuterDataBlock::set_third_flag_byte (byte at +6; same notify shape) |
| 00450f40 | OuterDataBlock::set_fourth_flag_byte (byte at +7; same notify shape) |
| 00450f70 | OuterDataBlock::set_level_byte (value < 8 gate; byte at component +8; owner told with 8) |
| 00450fa0 | OuterDataBlock::set_level_dword (dword at +0x0c; optional owner notify with 8) |
| 00450fd0 | OuterDataBlock::load_data_block (per-store notify 8 in binary order; gated level byte; two un-notified trailing bytes; final >= 5 reset of the second flag byte) |
| 00450a80 | ListCopyOwner::copy_list_from (list at +0x18 cloned from the other owner) |
| 00451220 | NameSet::new (empty list head) |
| 004512c0 | NameSet::contains_name (case-insensitive scan; empty set -> false) |
| 00451390 | NameSet::add_name (contains-check first, then append) |
| 00451450 | NameSet::load_name_block (context + block required; tag 0x5a46464b; NUL-separated names until an empty name) |
| 00451310 | PairState::either_nonzero (dword +8 or dword +4) |
| 00452710 | TwinDwordBlock::new (both dwords zero) |
| 00451570 | ShortValue::clear (word at +4 = 0) |
| 00451600 | ShortValue::get (the word at +4 as a short) |
| 00451610 | ShortValue::set (word at +4 = argument) |
| 00451620 | ShortValue::new (word at +4 zeroed) |
| 004515d0 | resolved_short_value (cast result's value call, else 0) |
| 00451680 | SevenByteBlock::fill_with_fives (7 bytes at +4..+0x0a set to 5) |
| 00451690 | SevenByteBlock::write_to (copy 7 bytes out, return 7) |
| 004516b0 | SevenByteBlock::read_from (copy 7 bytes in, return 7) |
| 004516d0 | byte_at_one_based (byte at object start + index - 1) |
| 00451720 | SevenByteBlock::load_from_source (gate = bit 2 of the source flag dword at +0x17; read seam fills 7 bytes) |
| 00451750 | SevenByteBlock::load_from_context (same gate on the context; read seam fills 7 bytes) |

## STOPPED/SKIPPED this slice
0044ff00 / 00450030 / 00450210 (actor-base triad — ALREADY IMPLEMENTED in the tree at be6681f as actor_base_data.rs copy_from / differs_from / resolve, landed by an earlier lane; ledger flips pending RA — flagged for the coordinator, NOT re-implemented), 00450980 (settings defaults + one-time global float-table init), 00450b40 (global-flag gate), 00450b70 / 00450ba0 (two-step host receiver chains into unported callees), 00450ce0–00450e10 (global save/load stream set), NEXT17 stops 0044f4b0/0044f620/0044fb70/0044fd40, plus all standing exclusions listed in the candidate section.

## Seams / modelled points (for the re-audit lane)
1. The notify family (00450eb0–00450fd0) treats the component as the raw twenty-byte payload block (OuterDataBlock.bytes) because the binary addresses it byte-wise; the owner at the fixed negative offset and its change slot (argument 8) are modelled as an optional notify closure — presence stands for the (degenerate) owner null check, following NEXT17's SecondaryValueHolder precedent.
2. 00450fd0: notify calls follow the binary store order exactly (flag byte 0, byte 0x0e, flag bytes 1–3, level/calc dword, gated level byte, byte 0x0f, karma dword); the last two byte stores and the final second-flag-byte reset carry no notify.
3. 00450a80: the list at +0x18 is modelled as a Vec of entry tokens; the canon list copy is the entries' clone.
4. Name set (00451220/004512c0/00451390/00451450): the intrusive string list is modelled as a Vec<String>; the heap copy in the original is Rust ownership here. The block load takes the tag and bytes as data (the original reads them through the input object's tag call, size field and read call); the loop stops at the first empty name, and names are decoded lossily (canon works on C strings).
5. 004515d0: the cast and the object's value call (slot +0x10, tail-called) are modelled together as an optional closure returning the short.
6. 00451720/00451750: the gate is bit 2 of the flag dword at source/context +0x17 per the binary (shift right 2, test bit 0); the two different original read callees are two methods sharing the gate, each with its own closure seam.
7. 004516d0: modelled as a free function over a byte slice because the binary indexes from the object start with a 1-based index and the array's length is not established by this row alone.

## Next frontier
- The triad rows 0044ff00/00450030/00450210 need RA attention, not implementation (code already in tree).
- Remaining deferred in this region: 00450b70/00450ba0 (host receiver chains), 00450b40 (global-flag gate), the global save/load stream set 00450ce0–00450e10, 00450980 (global init), then the unimplemented rows from 00452470 / 00452730 onward and the 00453570+ cluster in ledger order (verdicts to be re-read per Improvement #10).
