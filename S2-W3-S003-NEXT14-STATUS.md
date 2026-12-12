# S2-W3-S003-NEXT14 lane status

- Lane started 2026-12-05. Base verified on PC: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD 86915888fb0fa559f27ba8341582382bfeeaf7e9 (NEXT13 + FIX + FIX2), clean tree. Matches the brief.
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, it is noted here and work CONTINUES. (No tool result flagged so far.)
- Ledger state: ledger-S003.tsv 687 rows, 334 合格 per brief. NEXT13's rows are flipped 合格 in the current ledger EXCEPT 0044a250, which still reads 関数がない未実装 in the ledger although its code is implemented (2172e7b) and fixed (0fa2bfa, 8691588) — flip pending its batch, per the brief. Not touched by this lane.

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)
Frontier: NEXT13 stopped at 0044a250. Pool = still-未実装 rows after 0044a250 in address order. All rows below are 関数がない未実装 unless marked:
- 0044a250 未実装 in ledger but IMPLEMENTED in code (NEXT13+fixes) — skip (not this lane's row to re-take; flip pending batch)
- 0044a290 未実装 — candidate (random range; RNG collaborator as seam)
- 0044a2d0 未実装 — EXCLUDED this slice (returns the global generator singleton itself; host-runtime global state, no standalone element behaviour)
- 0044a330 未実装 — candidate (random range via the generator seam)
- 0044a380 未実装 — candidate (form-type switch to component address; pure switch like 00449ee0)
- 0044a490 未実装 — candidate (uses 0044a380 + key scan)
- 0044a4e0 未実装 — candidate (uses 0044a380 + indexed array)
- 0044a520 未実装 — candidate (array scan for any set field/flag)
- 0044a570 未実装 — candidate (virtual-call pair + fallback field; virtual seams)
- 0044a5e0 未実装 — candidate (uses 0044a380/0044a570/0044a250 + timer seam)
- 0044a6e0 合格 — skip
- 0044a7b0 未実装 — candidate (uses 0044a380/0044a570/0044a250)
- 0044a890 / 0044aa60 / 0044ab80 合格 — skip
- 0044adf0 未実装 — candidate (count-gated array construction; element factory as seam)
- 0044ae70 未実装 — STOP candidate pending check (copy + delete/new of a collaborator object whose constructor sits in the diagnostics-adjacent 00458xxx region; decide after full trace)
- 0044af40 未実装 — candidate (pure 3x3+ permutation of stored floats)
- 0044afd0 未実装 — candidate (state getter + global scale as seams/supplied value)
- 0044b000 未実装 — candidate (constructor: vtable install not carried, dword at +4 zeroed — NEXT11 precedent)
- 0044b010 未実装 — candidate (uses 0044a380 + 0044a520)
- 0044b030 未実装 — EXCLUDED this slice (node traversal over global sentinel + unproven node collaborator chain)
- 0044b130 未実装 — EXCLUDED this slice (same node-traversal family as 0044b030)
- 0044b210 未実装 — EXCLUDED this slice (recursive scene-node walk over RTTI/node collaborators not proven standalone)
- 0044b290 未実装 — candidate (leveled-list scan; list/timer seams, uses 0044a250)
- 0044b3b0 未実装 — candidate (leveled-list apply; full trace check required)
- 0044b540 未実装 — EXCLUDED (global registry map chain DAT_00f49bb8 iteration/mutation)
- 0044b690 未実装 — EXCLUDED (single call into the same global registry map)
- 0044b6a0 未実装 — candidate (recursive kind check; info/node collaborators as seams)
- 0044b740 未実装 — candidate (ranked selection; state getter + global scale seams, cf. 0044afd0)
- 0044b810 未実装 — candidate (leveled weighted selection; full trace check required)
- 0044b950 未実装 — EXCLUDED (global registry map chain, same as 0044b690)
- 0044b980 未実装 — EXCLUDED this slice (large extra-list/3D-reset host chain)
- 0044bbd0 未実装 — EXCLUDED (destructor teardown: release + free over entries)
- 0044bc90 未実装 — EXCLUDED this slice (smart-pointer assignment + resource-load collaborator chain)
- 0044bd90 未実装 — candidate (small refcount-handle release: decrement + flag clear at zero)
- 0044be10 未実装 — candidate (callback release via supplied free function seam)
- 0044be40 未実装 — EXCLUDED (scalar-deleting destructor teardown)
- 0044be90 未実装 — candidate (lazy node construction; allocator as seam)
- 0044bf00 未実装 — candidate pending full trace (uses 0044adf0 + RTTI cast seam + data copy)
- 0044c060 未実装 — EXCLUDED (destructor teardown of child table)
- 0044c090 未実装 — candidate (recursive name-match walker; node/output seams)
- Standing exclusions re-affirmed, not taken: 00449210 (owner arbitration open), diagnostics-sink rows 00457e80/00458ea0/00459180/00459780/00459900/0045a740 + dependents 00458000/004580b0, 00447550 + dependents, intrusive node-surgery family, spell-list family 0045aa10–0045b6e0, NEXT12 host-runtime/save-stream/hash-map exclusion sets, every NEXT11/12/13-named exclusion. None of the candidates above is in those sets (0044ae70 held for a collaborator check against the 00458xxx region).

## Slice choice (recorded BEFORE writing code)
25 rows: 0044a290, 0044a330, 0044a380, 0044a490, 0044a4e0, 0044a520, 0044a570, 0044a5e0, 0044a7b0, 0044adf0, 0044ae70, 0044af40, 0044afd0, 0044b000, 0044b010, 0044b290, 0044b3b0, 0044b6a0, 0044b740, 0044b810, 0044bd90, 0044be10, 0044be90, 0044c090, 0044cef0.
Port target: new module crates/fo3_esm/src/destructible.rs + lib.rs registration.

## Final report (2026-12-05)
- DONE: commit abf6f5d on port/s2-w01 (stacked on 8691588, local only, no push). New crates/fo3_esm/src/destructible.rs (1326 lines incl. tests) + lib.rs +1 registration; diff stat 1327 insertions, 0 deletions; tree clean after commit. (First landing e5eea89 had one test-only compile error — a test asserted a field name the element type does not have — fixed and amended in place to abf6f5d before verification.)
- Hash verification: committed destructible.rs blob de5423d29acb5c8b73ebf3cb78ca443fad85b52f == VM git hash-object of the original; PC-side SHA-256 of the staged file (8a400da35bdc270acdfccdfa56c42c054a67c9ced546612a7bf25da25e3229db) matched the VM original before copying; the lib.rs diff was reviewed on the PC before committing: exactly the +1 registration line.
- VM verification: run on the PC git archive of commit abf6f5d (tar SHA-256 8d5813d70e2bcaf5099630a4e04a40409b8b9b3a697a86f7aa823f287a0b6a7c, size 10455040, matching the PC-computed hash), under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next14/verify-target, cargo/rustc 1.99.1: cargo check -p fo3_esm PASS (0 errors, 2 warnings — both pre-existing in untouched records/image_space.rs and records/dial.rs; none in the new file); cargo test -p fo3_esm destructible: all 15 new unit tests PASS (plus 1 pre-existing records::destructible test matched by the filter). No PC build/test run. Rows NOT flipped — pending independent re-audit + PC batch.
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.

## Rows implemented (25 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 0044a290 | random_range (generator next-value seam; double-precision formula, 2^-32 constant read from the binary) |
| 0044a330 | random_range_shared (same formula via the shared generator seam) |
| 0044a380 | stage_component_address (jump table at 0x44a408 decoded from the binary; cases 34/38 secondary-base adjustments verbatim) |
| 0044a490 | stage_index_of_key (byte count, key dword at entry+0x14) |
| 0044a4e0 | stage_value_at (index -1 / bounds, value at entry+0x14) |
| 0044a520 | StageComponent::has_active_stage (dwords +0x14/+0x08/+0x0c, flag byte +0x02 bit 1) |
| 0044a570 | StageComponent::scaled_total (virtual pair as ScaledObject seam; truncating conversion; fallback = list total dword) |
| 0044a5e0 | stage_index_for_object (timer seam, scaled/limit via round_up_float, level byte) |
| 0044a7b0 | stage_value_for_object (last not-below-limit entry's dword at +0x04) |
| 0044adf0 | make_component_elements (count-gated zeroed 24-byte elements) |
| 0044ae70 | ComponentElement::copy_from (field order verbatim; nested release(1) + factory/copy seams) |
| 0044af40 | ProjectionMatrix::transposed (permutation [0,3,6,1,4,7,2,5,8]) |
| 0044afd0 | scaled_bound (state flags bit 0, global scale supplied) |
| 0044b000 | ZeroedHandle::new (dword at +4 zeroed; vtable not carried) |
| 0044b010 | form_has_active_stage (null component -> false, else the 0044a520 body) |
| 0044b290 | apply_stage_walk (Get3D/timer seams; excluded scene walk as the apply seam) |
| 0044b3b0 | clamp_object_to_stage (percent scan, timer set, effect calls, then the 0044b290 body) |
| 0044b6a0 | mark_kind_subtree (kind seam, flags at +0x30 bit 0, child recursion) |
| 0044b740 | select_ranked (bound computation shared with 0044afd0; -1.0 on no match) |
| 0044b810 | weighted_stage_value (prev/cur weighted sum; -1.0 = constant read from the binary) |
| 0044bd90 | release_ref_handle (interlocked decrements modelled as wrapping decrements; destroy seam) |
| 0044be10 | CallbackHolder::release_callback (free-function seam; clear order +4/+0x0c/+0x08) |
| 0044be90 | LazyNodeHolder::ensure_node (20-byte zeroed node; allocator seam) |
| 0044c090 | collect_named_nodes (name pointer equality; append-index modelled as slot reservation) |
| 0044cef0 | copy_value_from_casted (RTTI cast supplied as its result) |

## Seams / modelled points (for the verification lane)
1. The RNG rows take the generator's next value as a closure; the generator singleton row itself (0044a2d0) is not implemented.
2. Stage-list counts are byte counts in the binary; the port carries them as the entry vectors' lengths (the NEXT11/12 precedent). Entries the binary dereferences unconditionally are unwrapped in the port (panic = crash equivalent); the one row that skips null entries (0044a520) models them as None.
3. 0044a570's fallback reads the dword through the pointer at component+4, which is the stage list itself — the port reads the list's total dword and unwraps (the binary dereferences unconditionally).
4. 0044ae70's nested-object constructor is a factory seam and its release/copy are trait calls; the store-then-copy order of the original is modelled as create-copy-store (the stored pointer is not observable during the copy in the model).
5. 0044b3b0's timer-set expression follows the decomp formula (threshold / 100 * maximum, f32); the x87 stack order for that single expression could not be fully resolved from the disassembly. Its percent is (100 * health) / maximum in double precision stored as f32, per the binary's fstps point.
6. 0044b290's final scene walk is the standing-excluded 0044b210 row, declared and called as a seam, not implemented; the node token is fetched through a second Get3D call, as in the binary.
7. 0044b6a0's kind chain (info -> inner -> kind object -> dword at +0x2c) is a single supplied Option<u32>; both null checks collapse into None, which takes the same walk branch as a zero kind.
8. 0044b740/0044b810's selected/out writes carry the data object by value (BoundData is a small Copy struct); identity with the entry's object is not modelled.
9. 0044c090's append-index call is modelled as reserving the next collector slot; the target name is the supplied global name pointer value, compared by pointer equality as in the binary.
10. Interlocked decrements (0044bd90) are modelled as wrapping decrements returning the new value; the destroy call is a closure seam.
STOPPED rows: 0044a2d0 (global singleton return), 0044ae70 TAKEN with factory/virtual seams (its nested-object ctor is a seam, not implemented — NEXT12 seam precedent), 0044bf00 STOPPED (depends on excluded teardown 0044bbd0 in its else branch), 0044b030/0044b130/0044b210 (node-traversal family; 0044b210 used only as a seam by 0044b290), 0044b540/0044b690/0044b950 (global registry map), 0044b980 (extra-list host chain), 0044bbd0/0044be40/0044c060 (destructor teardowns), 0044bc90 (smart-pointer/resource chain), 0044ced0 + 0044cf20 (slice size cap; ced0 also a single forwarding call into the save-writer family).

## Binary arbitration (done before code, 2026-12-05; own objdump of VM Fallout3.exe, scratch disasm1.txt/disasm2.txt)
- 0044a290 CONFIRMED: generator member call with 0xffffffff; u32 result converted via fild + 2^32 correction (constant at 0xdb5744 = 4294967296.0); result = min + (max-min)*value*2^-32 in double (constant at 0xdbb288 = 2.3283064365386963e-10), stored f32.
- 0044a330 CONFIRMED: identical formula; generator obtained via the 0044a2d0 singleton call, then the same member call.
- 0044a380 CONFIRMED via the binary jump table at 0x44a408 (index = type-21, types 21..51): offsets match the ledger trace exactly, including case 34 (form-0x14, null-checked, +0xc) and case 38 (form-0x0c, null-checked, +0x74); type is the byte at form+4; null form / out-of-range type -> 0.
- 0044a490 CONFIRMED (binary over trace): list = component+4; count is a BYTE at list+4; items at list+8; key compared at item+0x14; -1 on null component/list/miss.
- 0044a4e0 CONFIRMED: index == -1 or null -> 0; count BYTE at array+4, signed index < count; returns dword at item+0x14.
- 0044a520 CONFIRMED: array at this+4; size BYTE at array+4; data at array+8; entry null skipped; tests in order entry+0x14, +0x08, +0x0c, byte at +0x02 & 2.
- 0044a570 CONFIRMED: object vtable slot +0x100 boolean; true -> sub-object at object+0x9c, its vtable slot +0x04 called with 0x10, float result converted to i64 with truncation (fistpll under truncating control word), low dword returned; false -> dword read through the pointer at this+4 (= the stage list's total dword at list+0).
- 0044a5e0 CONFIRMED: form dword at object+0x1c; timer call on object+0x40; time == -1.0 -> -1 (NaN proceeds, matching Rust !=); scaled = (time*100.0)/(scaled-total as u32) in double, stored f32; limit = round_up_float(scaled) truncated to i32, low byte; level is the BYTE at entry+0x01; first entry below limit returns its index, otherwise the byte count.
- 0044a7b0 CONFIRMED: object null or value == 0.0 -> 0 (NaN proceeds); same scaled/limit computation; result = dword at entry+0x04 of the last entry whose level byte is not below the limit; 0 default.
- 0044adf0 CONFIRMED: count byte 0 -> null; array of count pointers; each element a 24-byte zeroed allocation (bytes 0..2 and dwords at 4..0x14 zeroed); failed element allocation leaves a null entry.
- 0044ae70 CONFIRMED (binary over trace "delete"): field copies in order byte+1, dword+4, byte+0, byte+2, dword+8, dword+0x0c, dword+0x10; held nested object released through its vtable slot +0x10 with argument 1, then cleared; source nested object -> 0x20-byte allocation + collaborator constructor (seam) stored, then its vtable slot +0x08 copy call with the source nested object.
- 0044af40 CONFIRMED: 9-float transpose permutation [0,3,6,1,4,7,2,5,8] by source index.
- 0044afd0 CONFIRMED: state getter call; flags dword at state+0x14 & 1 -> value at this+0x7c unchanged, else value * global float at 0xf61008 (runtime .data, supplied as a value).
- 0044b000 CONFIRMED: vtable install (not carried) + dword at +4 zeroed.
- 0044b010 CONFIRMED: component null -> false; else tail call to the 0044a520 body.
- 0044b290 CONFIRMED: Get3D via vtable slot +0x1d0 null -> false; time == -1.0 -> force decides; else limit from (time*100.0)/(list total as u32), value = last non-zero BYTE at entry+0 among entries not below limit; value 0 + no force -> false; final call is the excluded 0044b210 walk (seam) with a freshly fetched Get3D result and the value; returns true.
- 0044b3b0 CONFIRMED: health == -1.0 -> return; percent = (100.0*health)/(total as f32) in double stored f32; value = round_up_float(percent) truncated, low byte; loop tracks previous entry's dword at +4 (zero -> break when a threshold is below value), effect = last non-zero dword at entry+0x14 below value, enabled = last threshold byte; enabled < value -> timer set with (enabled/100 * maximum) (decomp formula; the x87 stack order for this one expression is not fully resolvable from the disassembly and the decomp reading is used, flagged as a seam), virtual slot +0x1cc with (0,1) and the effect-start call with (effect, dword at actor+0x1c) when effect non-zero, then the 0044b290 body with force=false.
- 0044b6a0 CONFIRMED (binary over trace): kind chain info+0x10 -> inner, inner+0x08 -> kind object, kind dword at kind object+0x2c (two null checks); (kind & 0x7f) == 0x13 -> flags dword at object+0x30 |= 1, return true; else node via vtable slot +0x0c, child count u16 at node+0xa6, children at node+0xa0, recurse all children, found accumulates without early exit.
- 0044b740 CONFIRMED: table at this+4 (deref unconditional); rank BYTE at entry+1 < limit; data at entry+8; bound = the 0044afd0 computation on the data object (state flags + value at +0x7c + global scale); bound >= minimum7c and value at data+0x78 >= minimum78 (NaN fails both, matching Rust >=); result = (rank/100.0)*(table total as u32) in double stored f32; selected out written when given; no match -> -1.0f.
- 0044b810 CONFIRMED: prev = (total as u32 * level)/100.0 stored f32; per entry below level: prevCount zero -> return -1.0f; cur likewise with entry rank; sum (f32) += (prev-cur)/prevCount in double stored f32 per step; prev = cur; entry data's bound (0044afd0 computation) >= minValue and data+0x78 >= minValue2 -> write out, return sum; prevCount = dword at entry+4 after every entry; end -> -1.0f (constant at 0xdb38b8 read from the binary = -1.0f).
- 0044bd90 CONFIRMED (binary over trace): gate = target at this+4 non-null AND its inner pointer at +0x10 non-null; interlocked decrement of target count at +0x0c, result > 0 -> return; inner count at inner+0x08 decremented, zero -> inner destroy through vtable slot +0x00 with argument 1 (seam); inner pointer cleared afterwards.
- 0044be10 CONFIRMED: vtable reset (not carried); callback at +4 non-null -> global free-function pointer call (seam), then +4 = 0, +0x0c = 0, +0x08 = 0 in that order.
- 0044be90 CONFIRMED: node at +4 null -> allocate 20 bytes; success -> zeroed node (dword +0, bytes +4/+5, dwords +8/+0x0c/+0x10) stored; failure -> null stored.
- 0044c090 CONFIRMED: input null -> return; node via vtable slot +0x0c null -> return; name pointer at node+0x08 non-null and pointer-equal to the supplied global name pointer -> append-index call (seam) and store node at output array (at output+4) at that index; children u16 count at node+0xa6, array at +0xa0, recurse each child object.
- 0044cef0 CONFIRMED: RTTI cast pair (seam); cast success -> dword at this+4 = dword at casted+4; failure -> no write.
