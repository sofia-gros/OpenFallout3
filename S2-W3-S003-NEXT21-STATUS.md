# S2-W3-S003-NEXT21 lane status

- Lane started 2026-12-05. Slice NEXT21 of the S003 chain (fo3_esm, worktree A:\Project\openfo3-s2-w01 PC, branch port/s2-w01, base ed846eda NEXT20).
- OWNER PRE-AUTHORIZATION: git, builds and tests on this project's own worktrees via the PC SSH helper are pre-authorized, including reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. Key material off-limits; scp options inline and quoted. (No tool result flagged so far.)
- Frontier re-read (Improvement #10): ledger-S003 verdicts from 0045c000 onward re-read from the CURRENT ledger; NEXT12's exclusions for this region and NEXT20's frontier note reviewed. Landed-tree check (NEXT18 addendum) in progress — candidates must not already exist in the tree.

## Candidate verdicts (BEFORE coding)
All 関数がない未実装 in current ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp, all excluded by NEXT12 as "collaborators not proven to element level as standalones" — this slice proves the helpers from the binary, as NEXT20 did:
- 0045c660 — CANDIDATE: hash-map insert-or-assign (bucket via the already-合格 0045c7c0 hash = key % size; entry allocation as seam if needed).
- 0045c6e0 — CANDIDATE: hash-map lookup (bucket via virtual slot +4, equality via virtual slot +8 — seams; walk + out value provable).
- 0045c740 — CANDIDATE: table advance/iterator step (helper at entry+? to be disassembled).
- 0045c480 — CANDIDATE: recursive parent-walk minimum (node-value helper 008f38a0 as seam; recursion + 1.0 initial provable).
- 0045c870 — CANDIDATE: transform reset (global transform constants read from exe .data/.rdata; identity/zero branch provable).
- 0045c9b0 — CANDIDATE: random selection (random source as seam; index/modulo/GetAt provable; canon dereferences values count unconditionally).
- 0045c110 — CANDIDATE pending binary: constructor copying eight global/function-address values (modelled as supplied host values if binary confirms plain copies).
- 0045c240 — CANDIDATE pending binary: destructor (name bounded-copy, interlocked refcount destroy, singleton removal — last two as seams).
- 0045d300 — CANDIDATE: actor process value via this slice's 0045c6e0 lookup + valid/process/stats seams.
- 0045d630 — CANDIDATE: conditional second-index set + forward to the large excluded 0045d000 as a seam.
- 0045c530 — CANDIDATE pending binary: sequence time update (sequence methods as seams, global clock as supplied value).
- 0045c3f0 — CANDIDATE pending binary: child-tile priority test (group-type + per-tile priority as seams).
STOP stands: 00455a70/00455ef0 (global), 00456040 (destructor chaining 現代化層 00455920), diagnostics-sink rows + dependents, spell-list family, NEXT11–NEXT19 recorded stop sets, 0045cc40/0045cda0/0045ce90/0045d000 itself/0045d6a0/0045e360/0045e4c0/0045e6c0/0045e890/0045ed80/0045edf0/0045dfc0/0045de40/0045f400/0045fba0/0045fcc0/0045fd30/0045feb0 (host chains / save-stream / large bodies resting on unproven globals).
Slice choice: final 8–12 picked from the candidates above after binary arbitration; any candidate whose helper cannot be proven is dropped and recorded.

## Slice choice (recorded BEFORE writing code)
12 rows: 0045c110, 0045c240, 0045c3f0, 0045c480, 0045c530, 0045c660, 0045c6e0, 0045c740, 0045c870, 0045c9b0, 0045d300, 0045d630.
Port target: new module crates/fo3_esm/src/keyed_maps.rs + lib.rs registration. PC verified before coding: HEAD ed846ed (NEXT20), branch port/s2-w01, clean tree; no cargo/rustc process running on the PC. Landed-tree check: no existing implementation of any of the 12 (animation_state.rs carries 0045c6e0 only as a declared lookup seam; std HashMap uses elsewhere are unrelated).

## Binary arbitration (own objdump of VM Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5; .rdata/.data read from exe bytes)
- 0045c110 CONFIRMED: seven dwords copied in order from seven host globals, then a float loaded/stored as the eighth field. Three of the source values are the file-image sentinel float -3.4028234663852886e+38 (bits ffff7fff, read from exe bytes); the rest are runtime host values — the whole source transform is a supplied host value in the port.
- 0045c240 CONFIRMED (trace corrected): held object at +4; its name (at object+8) is bounded-copied into a 0x104 buffer FIRST; the interlocked decrement is on the count at object+4; a zero result calls the object's destroy slot (+4); the manager removal call (buffer, 1) runs afterwards, unconditionally when an object was held.
- 0045c3f0 CONFIRMED: guards = child tile at index 1 present, bone at +0x2c present; group word at +0x4e mapped by the group-kind call, result minus 3 must be unsigned <= 0xb (kinds 3..14); loop over 8 tiles at +0xe0: priority call (bone name at bone+8, 0); strictly greater wins; equal wins only at section 1 (best := tile 1); return best == tile 1.
- 0045c480 CONFIRMED: minimum starts 1.0; node value via the helper call (node, 0); parent at node+0x18; recursion unless node == the object node at this+0x0c; recursive call happens even when the parent is null (returns 1.0).
- 0045c530 CONFIRMED with x87 elements: t == 0.0 test is an x87 compare against 0; state field at sequence+0x44; start at +0x2c, end at +0x30; the clock global is an i32 millisecond count converted with an f64 divide by 1000.0 (constant read from exe bytes) — the start-path sum and the state-1 difference are computed in extended precision and rounded to f32 once; range/value are f32 ops. State is re-read before the state-1 block (the begin call may change it). Target flag word at +8 ORed with 8.
- 0045c660 CONFIRMED: bucket index from the traits slot +4 call with the key; buckets array at this+8, count at this+0x0c; entry key word at +4, value dword at +8, next at +0; equality via traits slot +8 (key, entry key); a hit stores the value at entry+8 and returns; a miss creates an entry via traits slot +0x14, fills it via traits slot +0x0c (entry, key, value), links it at the bucket head, count += 1.
- 0045c6e0 CONFIRMED: same bucket/equality calls and layout as the insert; a hit writes the entry value to the out slot and returns true; a miss returns false without touching the out slot.
- 0045c740 CONFIRMED (trace corrected): out count = entry word at +4, out data = entry dword at +8; the entry's link at +0, when present, becomes the next entry directly; otherwise index = traits slot +4 call with the entry key, plus 1; slots array at this+8, slot count at this+4; the first non-empty slot from index becomes the next entry; none -> next entry is null.
- 0045c870 CONFIRMED: mode byte at +0x0e == 1 -> the transform at this+0x30 becomes a copy of the host default transform (the same eight-field copy as 0045c110); otherwise translate = supplied zero-point triple, rotation = supplied identity rotation (file image (1.0, 0.0, 0.0, 0.0) at the source global), scale = 1.0f literal; the flag byte at +0x54 is set to 1 in both branches.
- 0045c9b0 CONFIRMED: index is a signed char; -1 or (unsigned)index >= count (count at values+8) takes the random path: random source call, its draw call with -1, position = draw % count (canon divides unconditionally — an empty list crashes there, and the port's remainder by zero panics likewise); the item is then walked from the head at values+0 by position (next at +0, item at +8), a short chain yields null.
- 0045d300 CONFIRMED: map at this+0xdc; the lookup key is the actor argument itself and the argument slot is the out slot (the found value replaces it); miss -> 0; the found actor's valid call (slot +0x0c) must pass; the process call (slot +0x10, argument -1) is made twice — once for the null test, once to fetch the process whose stats value (stats at process+0x74) is converted float->int and truncated to a short.
- 0045d630 CONFIRMED: entry null -> nothing at all (no forward call); first index word at +0x4e, second at +0x9e; only when both are 0xff and the entry's group call returns 0 is the second index set — from a SECOND group call; the forward call runs whenever an entry was given.

## COMMIT (recorded immediately after committing, per Improvement #19)
- **Commit: 7f0a057 (full hash in the verification section below)** on port/s2-w01 (parent ed846ed NEXT20, local only, no push). 2 files, 927 insertions: new crates/fo3_esm/src/keyed_maps.rs, lib.rs +1 registration line.
- Rows in this commit: 0045c110, 0045c240, 0045c3f0, 0045c480, 0045c530, 0045c660, 0045c6e0, 0045c740, 0045c870, 0045c9b0, 0045d300, 0045d630.
- Before committing: PC process check found one cargo.exe (Id 5756, started 09:11, ~0.4 s CPU) whose only child is a test binary running from A:\tmp\s2t-snap-w01\ — a batch lane's SNAPSHOT tree, not the w01 worktree; no rustc and nothing building against w01, exactly the brief's expected state. Worktree edited only after that check.
- Transferred files SHA-256-verified on the PC before the commit (keyed_maps.rs 515a26fb..., lib.rs 3b0b1f0d... — both matched the VM copies).
- VM pre-check of the identical tree (git archive of ed846ed + the two files; flock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next21/verify-target, cargo/rustc 1.99.1): cargo test -p fo3_esm PASS — lib 203 passed / 0 failed (base 192 + 11 new), integration 9+1+6+8+5+6+2 = 37 passed / 0 failed, doc-tests 0. Warnings: the same 2 pre-existing lib warnings; none in the new/changed code.

## Final report (2026-12-05)
- DONE: final commit **7f0a057e8e823934536fc6e2ae25adda1f2cbc0d** on port/s2-w01 (parent ed846ed NEXT20, local only, no push). New crates/fo3_esm/src/keyed_maps.rs + lib.rs +1 registration line; diff stat 927 insertions, 0 deletions. PC tree clean after commit.
- VM verification of the committed tree (git archive of 7f0a057, SHA-256 88e10eb7...; flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next21/verify-target2, cargo/rustc 1.99.1): FULL cargo test -p fo3_esm PASS — lib 203 passed / 0 failed (base 192 + 11 new, all in keyed_maps.rs), integration 9+1+6+8+5+6+2 = 37 passed / 0 failed, doc-tests 0. Total 240 passed / 0 failed. Warnings: the same 2 pre-existing lib warnings; none in the new/changed code. No PC build/test run by this lane (the PC cargo seen was a batch lane's snapshot run, see COMMIT section).
- Committed keyed_maps.rs blob is content-identical to the VM original modulo CRLF.
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.
- Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (12 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 0045c110 | HostTransform::new (copy of the supplied host default transform: 3 translation words, 4 rotation words, scale float) |
| 0045c240 | NamedObjectHolder::destroy (name bounded-copy at 259 chars first, interlocked-style decrement, destroy seam at zero, removal seam with (name, 1)) |
| 0045c3f0 | TilePriorityOwner::bone_is_primary (tile-1 + bone guards, group kinds 3..14, strictly-greater wins, equal wins only at section 1, answer = leader is tile 1) |
| 0045c480 | ParentChain::minimum_value (start 1.0, value seam per node, recursion to the parent unless the node is the object node) |
| 0045c530 | update_sequence_timing (free function; target flag |= 8, begin seam, clock = ms/1000.0 in f64, state re-read, elapsed seam; SequenceTiming trait seam) |
| 0045c660 | KeyedMap::insert (bucket + equality trait seams; assign on hit, head-insert + count on miss) |
| 0045c6e0 | KeyedMap::lookup (same seams; hit writes the out slot, miss leaves it) |
| 0045c740 | AdvanceTable::advance (key/data out via return, link wins, else index-of-key + 1 slot scan) |
| 0045c870 | BlendTransform::reset (mode byte -> host default copy, else zero point + identity rotation + scale 1.0; flag raised both ways) |
| 0045c9b0 | SelectionValues::select (signed-char index, random seam with -1 and modulo count on the fallback path) |
| 0045d300 | ActorMapOwner::process_value (map lookup with the argument slot as the out slot; valid seam; process seam consulted twice; float -> int -> short) |
| 0045d630 | GroupIndexOwner::forward_entry (both-sentinel + group-zero gate, group call repeated for the store, forward seam) |

## STOPPED/SKIPPED this slice
All standing exclusions stand: 00455a70 / 00455ef0 (global), 00456040 (destructor chaining 現代化層 00455920), diagnostics-sink rows + dependents, spell-list family, NEXT11–NEXT19 recorded stop sets (incl. NEXT12's host-chain rows 0045cc40, 0045cda0, 0045ce90, 0045d000 itself — used here only as 0045d630's forward seam — 0045d6a0, 0045e360, 0045e4c0, 0045e6c0, 0045e890, 0045ed80, 0045edf0, 0045dfc0, 0045de40, 0045f400, 0045fba0, 0045fcc0, 0045fd30, 0045feb0). The global-scratch family was NOT reconsidered: NEXT20's seam patterns give no model for it (its rows need an owner/text model, not a collaborator seam), so it stays stopped.

## Seams / modelled points (for the re-audit lane)
1. The key map's bucket and equality calls are a trait (KeyMapTraits) — the traits object's virtual slots +4/+8, declared and called, not re-implemented; entry creation/fill (slots +0x14/+0x0c) is Rust ownership of the modelled entry, per the chain's allocator precedent. Bucket chains are Vecs in traversal order; a bucket index outside the array panics (crash-equivalent).
2. 0045c110 / 0045c870: the default transform's source globals are runtime host values and are supplied as a TransformValues parameter; three of its file-image values are the -3.4028234663852886e+38 sentinel (read from exe bytes), the rotation source globals have no file image. 0045c870's identity rotation source reads (1.0, 0.0, 0.0, 0.0) in the file image; its zero-point triple is a runtime global, also supplied. Scale in the non-default branch is the literal 1.0 from the code.
3. 0045c240: the bounded copy is modelled at character granularity (259 chars + terminator in a 0x104 buffer); canon copies bytes. The destroy call is a seam closure invoked with the object after the decrement reaches zero; the manager removal is the second seam closure, always called after (never before) the decrement/destroy.
4. 0045c530: SequenceTiming is a seam trait (state/start/end reads + the three calls); the begin call's argument tuple is (0, false, 1.0, 0.0, 0, false). x87 elements preserved: the clock division is f64, the start-path sum and the state-1 difference round to f32 once from f64 intermediates, range/value are plain f32 ops.
5. 0045c9b0: the random source chain is one draw closure called with -1; the modulo-by-count is unconditional, so an empty list panics in the port where canon divides by zero. The position walk is direct indexing into the traversal-order Vec (a short chain in canon yields null; the Vec's length is the count, so positions are always in range on the modelled paths).
6. 0045d300: the stats fetch inside the process object (stats at +0x74 and its value call) is folded into the process_value closure; the float->int conversion uses Rust `as`, which saturates where the original's conversion overflows undefined — in-range values convert identically (truncation toward zero, then low 16 bits).
7. 0045c480: nodes are an arena with parent indices; the value helper is a closure over the node index. Canon's x87 unordered (NaN) cases are not separately modelled; ordinary comparisons match.

## Next frontier
- From 0045c000 onward, the remaining 関数がない未実装 rows are the stopped host-chain / save-stream / large-body set listed above; this region is now exhausted for provable slices. The next slice should re-read verdicts per Improvement #10 beyond this region (or revisit the global-scratch family only with a genuine owner/text model).
