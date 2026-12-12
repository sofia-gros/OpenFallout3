# S2-W3-S003-NEXT11 lane status

- 2026-12-05 05:08 JST: lane started. Read S2-W2-TESCORE-STATUS.md, S2-W3-S003-NEXT10-STATUS.md, S2-RA-S003-NEXT10-STATUS.md (NEXT10's run reached 0045bef0; its 25 rows are flipped 合格 at the current HEAD).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-*) via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, it is noted here and work CONTINUES. (No tool result flagged so far.)
- Worktree verified on PC: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD 5ef4ce356ea216b6829d10d3836e41d028c93b01, clean status. Matches the brief's required base exactly.

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)

Address run starting after NEXT10's last row (0045bef0), current ledger verdicts:
- 0045be60 関数がない未実装 — candidate
- 0045be80 / 0045bea0 / 0045bed0 / 0045bef0 合格 — EXCLUDED (already flipped by NEXT10)
- 0045bf10 関数がない未実装 — candidate
- 0045bf30 合格 — EXCLUDED (already flipped)
- 0045bf90 関数がない未実装 — candidate
- 0045bfa0 関数がない未実装 — candidate
- 0045bfd0 合格 — EXCLUDED (already flipped)
- 0045c0a0 関数がない未実装 — candidate
- 0045c0c0 関数がない未実装 — candidate
- 0045c0f0 関数がない未実装 — candidate
- 0045c110 関数がない未実装 — EXCLUDED this slice (constructor copies eight global / function-address values whose element identities are host runtime state, not settled as a standalone)
- 0045c160 関数がない未実装 — candidate
- 0045c1c0 関数がない未実装 — candidate
- 0045c200 関数がない未実装 — candidate
- 0045c230 関数がない未実装 — candidate
- 0045c240 関数がない未実装 — EXCLUDED this slice (destructor: bounded-copy name buffer, interlocked refcount destroy and a singleton removal call — collaborator chain not modelled as a standalone in this slice)
- 0045c310 関数がない未実装 — candidate
- 0045c320 関数がない未実装 — candidate
- 0045c330 関数がない未実装 — candidate
- 0045c390 関数がない未実装 — candidate
- 0045c3c0 関数がない未実装 — candidate
- 0045c3e0 関数がない未実装 — candidate
- 0045c3f0 関数がない未実装 — EXCLUDED this slice (tile/bone priority search over a group switch and a per-child priority collaborator — not proven to element level as a standalone)
- 0045c480 関数がない未実装 — EXCLUDED this slice (recursive parent walk over an unproven node-value collaborator)
- 0045c500 関数がない未実装 — candidate
- 0045c530 関数がない未実装 — EXCLUDED this slice (sequence state machine over several unproven sequence collaborators and a global time value)
- 0045c660 / 0045c6e0 / 0045c740 関数がない未実装 — EXCLUDED this slice (hash-table bucket / entry-allocation collaborators not proven to element level as standalones)
- 0045c7c0 関数がない未実装 — candidate
- 0045c7d0 関数がない未実装 — candidate
- 0045c7f0 関数がない未実装 — candidate
- 0045c830 関数がない未実装 — candidate
- 0045c870 関数がない未実装 — EXCLUDED this slice (blend transform built from global transform constants whose host-supplied values are not settled here)
- 0045c980 関数がない未実装 — candidate
- 0045c9b0 関数がない未実装 — EXCLUDED this slice (random-selection collaborator chain: global random source plus a per-object random call — not proven as a standalone)
- Spell-list family 0045aa10–0045b6e0 re-checked: still 関数がない未実装, still resting on the intrusive spell-list traversal/removal and player/singleton collaborators; no NEW binary evidence settles them, so the standing exclusion stands. All other standing exclusions in the brief (00454480/00454550, 00455a70, the node-surgery family, 00455ef0, 00456040, 00456070/00456190, 004571a0, 00457480, 00457a30, 004589f0, 00458a30, 00458c50, 00459c50, 0045a840, 0045ba90, 0045ba50/0045bd90/0045be20, the diagnostics-sink rows and dependents) lie below this slice's start and are not taken. 00449210 — OPEN OWNER ARBITRATION, not touched.

## Slice choice (recorded BEFORE writing code)

- Slice chosen: 23 ledger-S003 rows (canon file src/f3staging/f3blk_00440000_o2.cpp), the address run 0045be60–0045c980, taking every fully-provable currently-未実装 row and skipping only the rows named EXCLUDED above:
  0045be60, 0045bf10, 0045bf90, 0045bfa0, 0045c0a0, 0045c0c0, 0045c0f0, 0045c160, 0045c1c0, 0045c200, 0045c230, 0045c310, 0045c320, 0045c330, 0045c390, 0045c3c0, 0045c3e0, 0045c500, 0045c7c0, 0045c7d0, 0045c7f0, 0045c830, 0045c980.
- Grounds (dependency order): (1) address successor of NEXT10 in the canon file, starting where its run ended (0045bef0); (2) every row's element behaviour is fully provable from the decomp body + ledger trace + my own objdump disassembly of the VM Fallout3.exe copy (arbitration below) — no row needs the excluded intrusive-list node surgery, a diagnostics sink, or the arbitration-held row; (3) the collaborators these rows use are modelled as host traits / supplied values following the NEXT..NEXT10 conventions (the RTTI cast result, the shared flags source, the global stream, the refcounted-object operations, the virtual set-value / update slots, the singleton removal call); (4) sized like the previous slices (21–25 rows).

## Binary arbitration (done before code, 2026-12-05)

- Method: decomp bodies (audit/chunks/s003-scratch/bodies.json) + ledger traces + my own objdump disassembly of the VM Fallout3.exe copy at every slice address (scratch: ~/workspace/openfallout3/step2-scratch-s003-next11/disasm.txt, range 0x45be60–0x45ca20).
- 0045be60 CONFIRMED: result 0; when the flags byte test & 2 is set, result 4; stdcall, one argument.
- 0045bf10 CONFIRMED: constructor sets the vtable pointer (0xdbdf90) and zeroes the dword at +0x04, returns this. The vtable assignment is the ownership model's type identity and is not carried as data.
- 0045bf90 CONFIRMED: the float at +0x04 is set to 0.0 (fldz / fstps [ecx+4]).
- 0045bfa0 CONFIRMED: cast pair 0xf46040 / 0xf4621c via 0xc0050a; on success the FLOAT at source +0x04 is copied to this +0x04 (flds/fstps) — not a dword copy.
- 0045c0a0 CONFIRMED: constructor sets the float at +0x04 to 0.0 first, then the vtable pointer (0xdbdfbc); returns this.
- 0045c0c0 CONFIRMED: the reciprocal 1.0/scale is computed once, then the floats at +0x00, +0x04, +0x08 are each multiplied by it, in that order; returns this.
- 0045c0f0 CONFIRMED: the supplied float is stored at +0x1c; when it is below 0.0, 0.0 is stored at +0x1c instead (the clamp of the decomp body).
- 0045c160 CONFIRMED: the float at +0x00 is compared (as a double) against the double constant read directly from the binary's data segment at 0xdb7268 = -3.4028234663852886e38; returns 1 when unequal, 0 when equal.
- 0045c1c0 CONFIRMED: index 0x14 is replaced by 1, index 0x15 by 4, any other index is unchanged; the return is the dword at this +0xe0 + index*4.
- 0045c200 CONFIRMED: the flags source 006f58b0 is called; only when its value & 0x400 is set is it called a second time, and the result is true exactly when the second value & 0x800 is clear. (Short-circuit order is observable and reproduced.)
- 0045c230 CONFIRMED: one flags-source call; the result is ((value & 0xF) != 0) as a byte.
- 0045c310 CONFIRMED: returns the dword at +0x04; the argument is never read.
- 0045c320 CONFIRMED: returns -1 (or al, 0xff); the argument is never read.
- 0045c330 CONFIRMED: when an object is held at +0x04: when notify is set, the singleton at 0x106ca70 is called (00427160) with (the held object's dword at +0x08, 1); then the held object's refcount (at object +0x04) is decremented atomically, and when the decrement reaches 0 the object's destroy slot (vtable +0x04) is called. The new object is then stored at +0x04 unconditionally, and when it is non-null its refcount is incremented atomically. Order verified instruction by instruction (45c330–45c384).
- 0045c390 CONFIRMED (binary over the decomp's named SetValue): the key is the dword at +0x04; on a match the call goes through this object's vtable slot +0x04 with arguments (0, value) — a virtual seam, called not re-implemented — and the result is true; a mismatch returns false with no call.
- 0045c3c0 CONFIRMED (binary over the decomp's field names): a null range returns 0.0; otherwise the result is the float at range +0x30 minus the float at range +0x2c (upper − lower by those offsets).
- 0045c3e0 CONFIRMED: the argument byte is stored at +0xcc.
- 0045c500 CONFIRMED: the global stream at 0x1079ca4 reads a 2-byte id (006db490 with size 2); when the id is non-zero the same stream's load call 006db810 runs with (target, id) — a host stream seam.
- 0045c7c0 CONFIRMED: the return is the zero-extended key divided by the dword at +0x04 (the hash size), remainder returned.
- 0045c7d0 CONFIRMED (binary for the offsets): the short argument is stored at entry +0x04 and the int argument at entry +0x08.
- 0045c7f0 CONFIRMED: the count is the dword at +0x4c, the item array pointer is at +0x44; for each index in order, the item's virtual update slot (+0x8c) is called with (time, false) — a virtual seam, called not re-implemented.
- 0045c830 CONFIRMED: the gate is the BYTE at +0x68; the count is the unsigned short at +0x3e; the array is at +0x38; the first non-null item's dword at +0x60 is returned; no non-null item (or a closed gate) returns 0.
- 0045c980 CONFIRMED: when both dwords at +0x108 and +0x104 are zero the intermediate result is 1, otherwise 0; the return is its negation — true exactly when at least one of the two dwords is non-zero.

## Final report (2026-12-05)

- DONE: commit 92afc5f5c2ef40e871d00772bc13e085c434fa88 on port/s2-w01 (stacked on 5ef4ce3, local only, no push). New crates/fo3_esm/src/component_state.rs (460 lines) and lib.rs +1 registration; diff stat 461 insertions, 0 deletions; tree clean after commit.
- Hash verification: committed git blob IDs (via git ls-tree) match the VM originals exactly — component_state.rs 970ca9571539be9292dda1ea03fb8516449520e2, lib.rs 34889f7c02023d12247a277e45bb48c0d3626f72. PC-side SHA-256 of the two staged files matched the VM originals before copying; the lib.rs diff was reviewed on the PC before committing: exactly the +1 registration line.
- VM cargo check: PASS, run on the PC git archive of commit 92afc5f (tar SHA-256 bc6503292c92a5dba6eecf389c5c4d481327894d8c75557ea64bf862af975de3, matching the PC-computed hash), under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next11/verify/target, rustc/cargo 1.99.1: `cargo check -p fo3_esm` exit 0, 0 errors, 2 warnings — both pre-existing in untouched files (records/image_space.rs, records/dial.rs); none in the new/changed files. No PC build/test run. Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (23 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)

| row | port item | canon grounding |
|---|---|---|
| 0045be60 | saved_value_size (component_state.rs) | disasm: result 0; flags byte test & 2 set → result 4 |
| 0045bf10 | ZeroedDwordHolder::new | disasm: vtable installed (ownership model), dword at +0x04 zeroed |
| 0045bf90 | FloatHolder::reset_value | disasm: fldz / fstps [ecx+4] — float at +0x04 = 0.0 |
| 0045bfa0 | CastFloatComponent::copy_value_from | disasm: cast pair 0xf46040/0xf4621c; on success the FLOAT at source +0x04 copied (flds/fstps) |
| 0045c0a0 | ZeroedFloatHolder::new | disasm: float at +0x04 = 0.0, then vtable installed (ownership model) |
| 0045c0c0 | Vector3::divide_by_scale | disasm: reciprocal 1.0/scale computed once; components at +0x00/+0x04/+0x08 multiplied in order; returns this |
| 0045c0f0 | ClampedFloat::set_value | disasm: supplied stored at +0x1c; when below 0.0, 0.0 stored instead |
| 0045c160 | SentinelFloat::is_set | disasm: float at +0x00 compared as double against the constant at 0xdb7268, read from the binary's data segment = -3.4028234663852886e38; unequal → true |
| 0045c1c0 | IndexedDwords::value_at | disasm: index 0x14 → 1, 0x15 → 4, otherwise unchanged; dword at +0xe0 + index*4 read unconditionally (direct indexing) |
| 0045c200 | flag_400_set_and_800_clear | disasm: flags source called; only when & 0x400 is set is it called again, true exactly when the second & 0x800 is clear (Rust && reproduces the short-circuit) |
| 0045c230 | any_low_flag_set | disasm: one call; ((value & 0xF) != 0) |
| 0045c310 | StoredDword::stored_value | disasm: returns the dword at +0x04; the argument is never read and is not carried |
| 0045c320 | not_found_result | disasm: or al, 0xff — returns -1; the argument is never read and is not carried |
| 0045c330 | RefObjectHolder::replace_object | disasm: held object → notify (singleton call with (object +0x08, 1)) only when notify set; atomic decrement of the count at object +0x04, destroy through vtable slot +0x04 when it reaches 0; new object stored unconditionally; when non-null its count is incremented atomically |
| 0045c390 | KeyedValueSetter::set_value_if_key_matches | disasm (binary over the decomp's named call): key = dword at +0x04; on a match the call goes through this object's vtable slot +0x04 with (0, value) — virtual seam |
| 0045c3c0 | range_width | disasm (binary over the decomp's fields): null → 0.0; otherwise float at +0x30 minus float at +0x2c |
| 0045c3e0 | FarByteHolder::set_value | disasm: argument byte stored at +0xcc |
| 0045c500 | load_object_by_stream_identifier | disasm: global stream at 0x1079ca4 reads a 2-byte id; when non-zero its load call runs with (target, id) — host stream seam |
| 0045c7c0 | ShortKeyMap::bucket_for_key | disasm: zero-extended key modulo the dword at +0x04 |
| 0045c7d0 | set_entry_kind_and_value | disasm: short stored at entry +0x04, int at entry +0x08, in that order |
| 0045c7f0 | ItemArrayHolder::update_all_items | disasm: count at +0x4c, array at +0x44; each item's virtual update slot (+0x8c) called with (time, false) in order — virtual seam |
| 0045c830 | FirstPresentScan::first_present_value | disasm: gate = BYTE at +0x68; count = unsigned short at +0x3e; array at +0x38; first non-null item's dword at +0x60, else 0 |
| 0045c980 | PairedDwords::either_is_set | disasm: both dwords (+0x108, +0x104) zero → intermediate 1, else 0; return is its negation |

## Seams / modelled points (for the verification lane)

1. The two constructor rows' vtable-pointer assignments (0xdbdf90 / 0xdbdfbc) are the ownership model's type identity and are not carried as data (the NEXT..NEXT10 constructor precedent).
2. The shared flags source (0045c200/0045c230) is a host trait carrying exactly the bits each row branches on; 0045c200's second call is made only under the first call's 0x400 test, matching the binary's short-circuit.
3. 0045c330's refcount operations, destroy slot and singleton removal notification are host traits (RefCountedObject / RemovalNotifier) carrying exactly the values the row branches on: the name token at +0x08, the decrement result, and the flag value 1.
4. 0045c390's set-value and 0045c7f0's per-item update are virtual-slot trait methods: declared and called, not implemented in this diff (the NEXT8–NEXT10 virtual-slot precedent).
5. 0045c500's global stream is a host trait carrying the 2-byte identifier read and the load call.
6. 0045c7f0's item count (dword at +0x4c) and 0045c830's item count (unsigned short at +0x3e) are carried as the item vectors' lengths; every walk branches only on index-vs-count and item presence, which the model preserves.
7. 0045c310's and 0045c320's arguments are never read in the binary and are not carried in the port signatures (the NEXT10 seam-9 precedent).

## Naming check

grep of the new file for the decompiler identifier patterns (FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ and canon addresses) = zero matches.
