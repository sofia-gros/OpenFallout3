# S2-W3-S003-NEXT12 lane status

- Lane started. Base: PC A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD 92afc5f5c2ef40e871d00772bc13e085c434fa88 (NEXT11, ledger-S003 288/687).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, it is noted here and work CONTINUES. (No tool result flagged so far.)

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)

Address run after NEXT11's last row 0045c980; ALL rows below are currently 関数がない未実装 except 0045f2c0 (現代化層):
- 0045c9b0 未実装 — EXCLUDED (standing exclusion from brief: random-selection collaborator chain)
- 0045ca00 未実装 — candidate
- 0045cbe0 未実装 — candidate
- 0045cc10 未実装 — candidate
- 0045cc40 未実装 — EXCLUDED (global singleton/player + node + flags host-runtime chain, not proven standalone)
- 0045cd20 未実装 — candidate
- 0045cda0 未実装 — EXCLUDED (fade-node / animation-manager host runtime chain)
- 0045ce90 未実装 — EXCLUDED (refcounted smart-pointer + host chain; used only as a seam by 0045f3e0)
- 0045d000 未実装 — EXCLUDED (large body resting on the excluded hash-map collaborator 0045c6e0 plus global action tables)
- 0045d300 未実装 — EXCLUDED (hash-map collaborator + actor process/stats chain)
- 0045d630 未実装 — EXCLUDED (depends on excluded 0045d000)
- 0045d680 未実装 — candidate (single forwarding call; hash-map lookup modelled as host trait seam, hash rows themselves not implemented)
- 0045d6a0 未実装 — EXCLUDED (recursive remap over global action tables + hash collaborator)
- 0045d9e0 未実装 — candidate
- 0045da70 未実装 — candidate
- 0045db50 未実装 — candidate (self-recursive; controller collaborator as seam)
- 0045dca0 未実装 — EXCLUDED (depends on standing-excluded 0045c870)
- 0045dd90 未実装 — candidate (hash-map lookup as host trait seam)
- 0045ddd0 未実装 — candidate
- 0045de40 未実装 — EXCLUDED (save-stream chain + hash collaborator)
- 0045df10 未実装 — candidate (global stream / lookup modelled as seams)
- 0045dfc0 未実装 — EXCLUDED (save-stream block writer chain)
- 0045e140 未実装 — candidate
- 0045e160 未実装 — candidate
- 0045e180 未実装 — candidate
- 0045e1b0 未実装 — candidate
- 0045e1c0 未実装 — candidate
- 0045e240 未実装 — candidate
- 0045e290 未実装 — candidate (recursive controller walk; kind checks as seams)
- 0045e360 未実装 — EXCLUDED (animation-manager / scene-root host chain)
- 0045e4c0 未実装 — EXCLUDED (large body over actor/process host chain + globals)
- 0045e6c0 未実装 — EXCLUDED (size chain resting on global stream state + extra-size collaborator; used only as a seam by 0045ed30)
- 0045e890 未実装 — EXCLUDED (save-stream writer chain)
- 0045ed30 未実装 — candidate (0045e6c0 modelled as a host trait seam)
- 0045ed80 未実装 — EXCLUDED (virtual-call chain into excluded 0045e6c0/0045e890)
- 0045edf0 未実装 — EXCLUDED (save-stream reader chain, large)
- 0045f220 未実装 — candidate (updater collaborator as seam)
- 0045f2a0 未実装 — candidate
- 0045f2c0 現代化層 — EXCLUDED up front (modernization layer)
- 0045f3e0 未実装 — candidate (0045ce90 modelled as a host seam)
- 0045f400 未実装 — EXCLUDED (very large blend body over actor/process host chain)
- 0045fba0 未実装 — EXCLUDED (depends on excluded 0045f400)
- 0045fcc0 未実装 — EXCLUDED (depends on excluded 0045f400 + hash collaborator)
- 0045fd30 未実装 — EXCLUDED (refcount teardown family, cf. 00455a70 standing exclusion)
- 0045feb0 未実装 — EXCLUDED (depends on 0045fd30 teardown + hash collaborator)
- Standing exclusions below the slice start (00449210 arbitration, spell-list family 0045aa10-0045b6e0, node-surgery family, diagnostics sinks, NEXT11 named exclusions) are not taken; spell-list family re-check: no NEW binary evidence found in this pass, standing exclusion stands.

## Slice choice (recorded BEFORE writing code)
22 rows: 0045ca00, 0045cbe0, 0045cc10, 0045cd20, 0045d680, 0045d9e0, 0045da70, 0045db50, 0045dd90, 0045ddd0, 0045df10, 0045e140, 0045e160, 0045e180, 0045e1b0, 0045e1c0, 0045e240, 0045e290, 0045ed30, 0045f220, 0045f2a0, 0045f3e0.

## Binary arbitration (done before code, 2026-12-05)
Method: decomp bodies + ledger traces + own objdump disassembly of the VM Fallout3.exe copy (scratch step2-scratch-s003-next12/disasm.txt + funcs/). Strings read from .rdata via objdump -s.
- 0045ca00 CONFIRMED (binary over ledger's garbled strcat): name = strrchr(arg name, '\\' 0x5c), null -> return null. Type 5 -> suffix "Up" (string at 0xdbe0d4), type 6 -> "Down" (0xdbe0d8): search name built as prefix-before-first-'_' + suffix + original-from-first-'_' (strcpy at the '_' then strcat of strchr(original,'_')); with no '_' the suffix is appended at the end. Walk: head = *(list at this+4); item at node+8; compare strrchr(item name at item+8, '\\') with _stricmp; match returns the item; else null.
- 0045cbe0 CONFIRMED: list at this+4, item token at node+8, index is a BYTE counter (al), miss returns -1 (or al,0xff).
- 0045cc10 CONFIRMED (binary over ledger): item pointer at node+8; the compared dword is at item+0x74.
- 0045cd20 CONFIRMED: free function; null -> false; properties via vtable slot +0x18, true when properties' dword at +0xbc is non-zero; node via vtable slot +0x0c; child count is the UNSIGNED SHORT at node+0xa6, child array at node+0xa0; null children skipped; recursion breaks on first true.
- 0045d680 CONFIRMED: map at this+0xdc; the argument slot itself is passed by pointer as the out slot to the map lookup (0045c6e0, modelled as a seam); result discarded, void return.
- 0045d9e0 CONFIRMED: data at this+0xf0, info at data+0x20, count at info+0x0c, entry array at info+0x10, entry stride 8 with text pointer at entry+4. Prefix string at 0xdbe198 read from .rdata = "a:". _strnicmp over the prefix length; return is tolower of the SIGNED byte at text[length].
- 0045da70 CONFIRMED: *timeOut = 0.0 first when the pointer is given; sequence pointer read by direct indexing at this+0xe0 + index*4; duration float at sequence+0x3c, table at sequence+0x20, key count at table+0x0c, keys at table+0x10, key stride 8 (time float at +0, name at +4); match requires _strnicmp == 0 AND key time >= duration; on match *timeOut = key time and return is tolower of the signed byte at name[length].
- 0045db50 CONFIRMED (binary fallthrough over the ledger's case split): switch has NO breaks — type 20 runs its block (gate call 006191f0 != 1 -> recurse 7; byte at +0x114 clear -> recurse 0; then recurse 1), falls into the 21 block (gate called AGAIN; != 1 -> recurse 2; recurse 3), falls into the 4 block (recurse 5, recurse 6, slot = 4). Tail: manager at +0xd8 present AND slot < 8 (signed): sequence at +0xe0 + slot*4; only when sequence present AND its dword at +0x44 non-zero: controller at sequence+0x58 passed to the manager call 0044db80(controller, time) when non-null, then the sequence virtual slot +0x8c called with (time, 0); when slot == 1 the dword at +0xe4 (sequence slot 1) is copied to +0x100. Clearing is UNCONDITIONAL for every type: sequence slot = 0, u16 at +0x4c + slot*2 = 0xff, u16 at +0x9c + slot*2 = 0xff, dword at +0x5c + slot*4 = -1.
- 0045dd90 CONFIRMED: map at this+0xdc; lookup (0045c6e0 seam) with the argument as key and the argument slot as out; miss -> 0; hit -> virtual slot +0x10 of the found object called with -1, return is the dword at the result's +0x74.
- 0045ddd0 CONFIRMED: state dword at +0x08 must be 1 else false; held at +0x18; on pointer change: old decremented via the interlocked call on old+4, destroy through vtable slot +0x04 only when the decrement returns 0; new stored, then incremented when non-null. Mode dword at +0x0c is READ before state at +0x08 is set to 2; when mode == 3 the object at +0x34 is called (006ff040) with (0xd, held). Returns true.
- 0045df10 CONFIRMED (binary over ledger): first argument never read (not carried). Size starts at 6 when the global stream's saving test (006daa00) is true, then += 4; item non-null AND its dword at +0x2c non-zero: += 2, inner size = 0xd, replaced by (short)(sub->0049cb90() + 0xe) when the sub-object at item+0x18 is present. Diagnostics block only when the byte at 0x1079d20 is set AND the stream info at +0x88 is present: form lookup 00455190(info key at +0), virtual slot +0x130 of the LOOKED-UP object yields the label value, report call 00c24b70 carries (size as u16, info key, label, unaligned dword at info+5, line 0x119d) plus the sink's own format/path constants (not carried). Return is the zero-extended low 16 bits.
- 0045e140 CONFIRMED: object at +0x118; null -> false; return dword at object+0x08 == 1.
- 0045e160 CONFIRMED: same offsets; == 2.
- 0045e180 CONFIRMED: blocked dword at +0x11c non-zero -> false; state at +0x118 null -> true; state dword at +0x18 zero -> false; return state dword at +0x08 == 3.
- 0045e1b0 CONFIRMED: pointer at +0x118 returned as-is when null (result 0); else the dword at pointer+0x18.
- 0045e1c0 CONFIRMED (asymmetric checks, binary over any simplification): slots at +0x118/+0x11c match when key at +0x2c equals AND dword at +0x08 != 1; slots at +0x120/+0x124 match on key alone, or when the global mode value at 0x108d0a0 == 4 AND the slot's dword at +0x18 is non-zero. Global mode read once, before the third slot is examined.
- 0045e240 CONFIRMED (asymmetric null-leaf): first slot at +0x118: leaf at +0x18 null -> return (kind at +0x08 != 3); leaf kind at +0x44 == 2 or 5 -> 1; otherwise fall to second slot at +0x11c: leaf null -> return 1; leaf kind 2 or 5 -> 1; else 0.
- 0045e290 CONFIRMED: free recursive function; controller chain at object+0x0c, next at controller+0x30; per controller the kind chain (vtable slot +0x08, parent links at +0x04) is walked for the first type id 0x1091f5c -> virtual slot +0xc8 called with (0, 0); else walked for the second type id 0x1091f0c -> call 008aa230(controller). Node via vtable slot +0x0c; child count UNSIGNED SHORT at node+0xa6, children at node+0xa0, each child recursed with NO null check (children are references in the model).
- 0045ed30 CONFIRMED: free function; result 2; only when the second argument is present AND the first object's virtual slot +0x22c called with 0 returns false is the second object's 0045e6c0 (seam) result added; return is the zero-extended low 16 bits. First object is dereferenced unconditionally when the second is present (a reference in the model).
- 0045f220 CONFIRMED: object at +0x0c; when present its position (3 dwords at object+0x58) is first overwritten from the saved triple at this+0x1c/+0x20/+0x24; the updater at this+0x08 is called (0049dd70) with (time, object) unconditionally; when the object is present: the output (when given) receives the object's position, then the object's position is overwritten from the global triple at 0x108ec68/6c/70 (runtime .data, not present in the file image — modelled as a supplied value).
- 0045f2a0 CONFIRMED: list embedded at this+0x104; empty when both dwords at list+0 and list+4 are zero; otherwise the count is 1 + the number of next links followed (next at node+4) — the embedded head counts as the first node.
- 0045f3e0 CONFIRMED: flag BYTE at this+0x00 tested against 2; when set the 0045ce90 operation (seam, excluded row) runs on this object, the byte is ANDed with 0xfd, returns true; else false.

## Landing progress
- animation_state.rs staged via A:\Project\openfo3-re\staging; PC-side SHA-256 1e30a5ea1d8234ef3432ee9232edb87cbb05911e43ed3fda07fbb56ad64e9e9d matched the VM original before copying.
- lib.rs diff reviewed on PC before committing: exactly +1 registration line (pub mod animation_state;).
- Commit 69a4d1487355ca618c5ead911f5ed8de9d8ca375 on port/s2-w01, stacked on 92afc5f, local only, no push. Diff stat: 1153 insertions, 0 deletions (new animation_state.rs + lib.rs line).
- Blob verification: committed animation_state.rs blob b25960e2a813444debd1bfd37178cb25774b6d48 == VM git hash-object of the original; lib.rs blob 38fddea79557aa2803a3adbf8d52eea0e6158cf3.
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.
- VM check in progress: PC git archive tar SHA-256 810358f7cdee48ac4f409d2fc080eccb745704372aa0cc7a5575677951e71e8e.

## Final report (2026-12-05)
- DONE: commit 428cfaea3cd4bbd06d0a8a119070c539f69dca73 on port/s2-w01 (stacked on 92afc5f, local only, no push). New crates/fo3_esm/src/animation_state.rs and lib.rs +1 registration; diff stat 1150 insertions, 0 deletions; tree clean after commit. (First landing 69a4d14 failed the VM check with one lifetime error in the controller-chain model; the chain was remodelled as a traversal-order vector — the same intrusive-list modelling as the other rows — and the commit was amended in place to 428cfae before verification.)
- Hash verification: committed blob IDs match the VM originals exactly — animation_state.rs fc73bb4d9616f5d39398cf3a4db69b6005b6a6ce, lib.rs 38fddea79557aa2803a3adbf8d52eea0e6158cf3. PC-side SHA-256 of the staged animation_state.rs (bce6e02f3d3249247c0615ae9e3874283c4ceed2ba8d102e7246a5db4294b1ba) matched the VM original before copying; the lib.rs diff was reviewed on the PC before committing: exactly the +1 registration line.
- VM cargo check: PASS, run on the PC git archive of commit 428cfae (tar SHA-256 9c5d54d7f0fff10c6fae8b4bc1521fecb913fbe6f25b3d1b4ae5094a19a3bbb5, size 10383360, both matching the PC-computed values), under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next12/verify-target, rustc/cargo 1.99.1: cargo check -p fo3_esm exit 0, 0 errors, 2 warnings — both pre-existing in untouched files (records/image_space.rs, records/dial.rs); none in the new/changed files. No PC build/test run. Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (22 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item | canon grounding |
|---|---|---|
| 0045ca00 | NamedItemList::find_by_name | disasm: strrchr '\\' name split; type 5 "Up" / type 6 "Down" suffix rebuilt at the first '_'; _stricmp on the separator suffix |
| 0045cbe0 | TokenList::index_of | disasm: token at node+8, byte index counter, -1 on miss |
| 0045cc10 | KeyedItemList::find_by_value | disasm: item at node+8, compared dword at item+0x74 |
| 0045cd20 | subtree_has_properties | disasm: vtable slots +0x18/+0x0c; marker at properties+0xbc; child count u16 at node+0xa6, array at +0xa0 |
| 0045d680 | ValueMapOwner::forward_lookup | disasm: map at +0xdc, argument slot passed as the out slot, result discarded |
| 0045d9e0 | TextHolder::prefixed_character | disasm + .rdata: prefix string "a:"; entry stride 8, text at +4; tolower of the signed byte after the prefix |
| 0045da70 | SequenceSet::prefixed_key_character | disasm: direct indexing at +0xe0+index*4; duration at +0x3c; key stride 8; time >= duration gate; *timeOut zeroed first |
| 0045db50 | SequenceSlotSet::deactivate | disasm: switch fallthrough 20 -> 21 -> 4; gate consulted per block; tail gated on manager + slot < 8 + sequence +0x44; unconditional clearing at +0xe0/+0x4c/+0x9c/+0x5c |
| 0045dd90 | ObjectMapOwner::related_value | disasm: map at +0xdc; virtual get slot +0x10 with -1; returned dword at result+0x74 |
| 0045ddd0 | GatedRefHolder::replace | disasm: state gate at +0x08 == 1; interlocked decrement, destroy slot +0x04 at zero; mode at +0x0c read before state set to 2; notifier at +0x34 called with (0xd, held) when mode == 3 |
| 0045df10 | saved_item_size | disasm: first argument never read; saving test +6, +4; extra dword at +0x2c, sub-object at +0x18, inner (short)(size + 0xe); diagnostics report with line 0x119d |
| 0045e140 | KindStateHolder::state_is_one | disasm: state at +0x118, kind at +0x08 == 1 |
| 0045e160 | KindStateHolder::state_is_two | disasm: kind == 2 |
| 0045e180 | BlockedStateHolder::is_kind_three_state | disasm: blocked at +0x11c; missing state -> true; value at +0x18 zero -> false; kind at +0x08 == 3 |
| 0045e1b0 | CurrentValueHolder::current_value | disasm: null state returns 0; else value at +0x18 |
| 0045e1c0 | KeyedStateSlots::contains_key | disasm: slots +0x118/+0x11c need kind != 1; slots +0x120/+0x124 key-only or global mode 4 + non-zero value at +0x18 |
| 0045e240 | LeafStateSlots::active_flag | disasm: asymmetric null-leaf (first: kind != 3; second: 1); leaf kind at +0x44 == 2 or 5 |
| 0045e290 | clear_controller_interpolators | disasm: chain at object+0x0c / next at +0x30; kind walks; set-interpolator slot +0xc8 with (0,0) else secondary reset call; node children u16 count at +0xa6, array at +0xa0, no null check |
| 0045ed30 | saved_size_with_extra | disasm: base 2; virtual slot +0x22c with 0 must be false; extra-size call as seam |
| 0045f220 | PositionRestore::restore_and_update | disasm: position at object+0x58; saved triple at +0x1c; updater call unconditional; output then global reset triple (supplied host value) |
| 0045f2a0 | ChainNode::chain_length | disasm: list embedded at +0x104; empty when both dwords zero; count = 1 + next links |
| 0045f3e0 | DeferredFlagHolder::take_deferred_update | disasm: flag byte at +0x00 & 2; deferred operation as seam; byte AND 0xfd; true |

## Seams / modelled points (for the verification lane)
1. The map lookup behind 0045d680/0045dd90 (the hash-map collaborator family, itself standing-excluded as an implementation target) is a host trait carrying exactly the found flag and out-slot value each row branches on.
2. 0045db50's gate is a supplied closure consulted at exactly the binary's call points (twice on the kind-20 path); the manager update and the sequence deactivate are trait calls, declared and made, not re-implemented. Its slot arrays are read/written by direct indexing (panic = crash-equivalent for out-of-range slots, per the ownership-model rule).
3. 0045df10's global stream and report sink are one diagnostics trait; the sink's format/source-path constants are the sink's own and are not carried, only the five measured arguments (size, key, label, packed dword, line 0x119d). Its first argument is never read in the binary and is not carried.
4. 0045ddd0's pointer-equality test is modelled by an identity value on the counted object; the store precedes the increment, matching the binary's order.
5. 0045e290's type-chain walks are two boolean kind queries per controller; the controller chain is modelled in traversal order (a vector), like the other intrusive lists in this file.
6. 0045ed30's extra-size call and 0045f3e0's deferred operation are host seams to rows excluded from this slice (0045e6c0 collaborator chain; 0045ce90 host chain) — declared and called, not implemented.
7. 0045f220's reset triple is a runtime global not present in the file image; it is supplied by the host as a value.
8. 0045f2a0's embedded list head counts as the first node, per the binary's counting loop (the ledger trace's head walk agrees once the embedded head is counted).

## Naming check
grep of the new file for the decompiler identifier patterns (FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ and canon addresses) = zero matches.
