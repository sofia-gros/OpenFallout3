# S2-W3-S003-NEXT23 lane status

- Lane started 2026-12-05 09:34 JST. Slice NEXT23 of the S003 chain (fo3_esm, worktree A:\Project\openfo3-s2-w01 PC, branch port/s2-w01).
- OWNER PRE-AUTHORIZATION: git, builds and tests on this project's own worktrees via the PC SSH helper are pre-authorized, including reading this project's own git/build/test output. Local commits only — NO pushes. Key material off-limits; scp options inline and quoted.
- Chain state: NEXT22 landed at 54f6e93dfbcb46f304be6868114960ca0e0573a4. NEXT21-FIX lane is mid-work (fix applied to a VM copy, not yet committed as of 09:37 JST) — so NEXT23 stacks on 54f6e93 and the FIX commit (0045c530 precision fix, keyed_maps.rs only) folds ON TOP of NEXT23 at integration. NEXT23 avoids keyed_maps.rs entirely (new module file) to keep that fold conflict-free. Baseline at 54f6e93: lib 221/0, integration 37/0.
- Frontier: NEXT22 exhausted 0045c000+ except its stopped set. Per NEXT22's next-frontier note, this slice re-reads the earlier region (0044xxxx) for rows stopped only as "collaborators not proven as standalones", excluding all standing exclusions (00455a70/00455ef0, 00456040, diagnostics-sink writers + dependents, spell-list family — the whole 0045aab0–0045b4b0 cluster confirmed spell-list and skipped, global-scratch family, NEXT22 stopped set).

## Candidate verdicts (BEFORE coding, from CURRENT ledger-S003 + landed-tree check pending)
- 0044a0b0 — CANDIDATE: one-field setter (value 12); field offset to be proven from binary.
- 0044a130 — CANDIDATE: constructor storing 0x0c into one field; offset from binary.
- 0044a150 — CANDIDATE: pure 3x3 matrix fill from three column points (row/column order from binary).
- 0044a1a0 — CANDIDATE: lazy member construction (member null -> construct); construction as seam (target ctor row is 現代化層).
- 0044a220 — CANDIDATE: bounds-checked indexed access into a counted item array (null/count guards).
- 0044a0c0 — CANDIDATE: runtime cast of an opaque pointer (cast as seam), then copy of the cast target's field at +4.
- 00451640 — CANDIDATE: same cast pattern; stores the target's slot-call result into own field at +4.
- 004516e0 — CANDIDATE: byte store at this[index-1]; optional second cast + virtual notify call (argument 4) when the flag byte is non-zero.
- 004514d0 — CANDIDATE: cast + self reset + walk of the source's string list, copying each non-filtered string (filter = already-ported row in NEXT18's slice; heap copy as seam).
- 00451330 — CANDIDATE: pop-and-delete loop over an embedded entry list (pop helper as seam if not already ported).
- 00448da0 — STRETCH CANDIDATE: thin state reset + count adjust, delegating to the stream-advance row as a seam (that row itself stays stopped: stream/error-format body).
STOP stands: everything in the standing exclusions above, plus 00448b50/00448f60/004490f0 (stream bodies with OS error formatting — seam only), 00442b60 (large multi-call body), 004514d0 drops if its filter/pop collaborators cannot be proven.

## Slice choice (recorded BEFORE writing code)
10 rows: 0044a0b0, 0044a130, 0044a150, 0044a1a0, 0044a220, 0044a0c0, 00451640, 004516e0, 004514d0, 00451330. (00448da0 stretch dropped — 10 clean rows suffice.)
Port target: new module crates/fo3_esm/src/cast_components.rs + lib.rs registration.
Landed-tree check (git archive of 54f6e93, SHA-256 466d7ee4... matches PC): none of the 10 exists in the tree. The ported containment row used by 004514d0 is NameSet::contains_name in actor_base_accessors.rs; the one-based byte getter sibling of 004516e0 is byte_at_one_based in the same file.

## Binary arbitration (own objdump of VM Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5)
- 0044a0b0 CONFIRMED: single byte store — byte at +4 = 12 (0x0c), ret.
- 0044a130 CONFIRMED: constructor — vtable dword at +0 (type identity, not carried), byte at +4 = 12, returns this.
- 0044a150 CONFIRMED: nine f32 load/store pairs in column order: entries [0][0]=col0.x, [1][0]=col0.y, [2][0]=col0.z, [0][1]=col1.x, [1][1]=col1.y, [2][1]=col1.z, [0][2]=col2.x, [1][2]=col2.y, [2][2]=col2.z (row-major [3][3], arguments are the columns); returns this, ret 0x0c.
- 0044a1a0 CONFIRMED: member at +0x14; when null: allocate 0x20 bytes via the global heap; allocation null -> store 0 (no construction); otherwise construct on the block and store the result at +0x14. (SEH frame is plumbing.)
- 0044a220 CONFIRMED: holder pointer at +4; null -> 0. Count is a BYTE at holder+4; index (unsigned) >= count -> 0; else items pointer at holder+8, return items[index] (dword array).
- 0044a0c0 CONFIRMED: runtime cast of the argument (cast = seam; target descriptor pair is the binary's own); cast null -> no-op; else byte at cast+4 copied to byte at this+4. ret 4.
- 00451640 CONFIRMED (trace corrected): cast of the argument (seam); null -> no-op; else the cast target's virtual slot +0x10 is called and its WORD result stored at this+4.
- 004516e0 CONFIRMED: byte store FIRST and unconditional — byte at this[index-1] = value (index is a signed int argument); then, only when the flag byte argument is non-zero, a runtime cast of this (seam) whose non-null result receives a virtual slot +0x48 call with argument 4. ret 0x0c.
- 004514d0 CONFIRMED (+decomp agrees): cast of the input (seam); null -> nothing (reset NOT called). Else: own virtual reset call (slot +4, seam), then walk the source's node chain starting at the embedded head (source+4): node text at +0, next at +4; a non-null text that the already-ported containment test (NameSet::contains_name) rejects is copied (length = strlen+1; heap copy = String ownership) and pushed onto own list at +4, in walk order. Containment is tested against the destination's current contents, including copies appended during the walk.
- 00451330 CONFIRMED: embedded head node (item at +4, next at +8). While next non-null OR item non-null: old item taken; when a next node exists — head's next = node's next, head's item = node's item, node's next zeroed, node cleared (the chain-clear helper on a next-less node only zeroes its item field — unobservable beyond the move) and freed, then the old item freed; when no next node — head's item zeroed and the old item freed. Frees per iteration in canon order (node before old item); Rust drop order in the port matches.
STOPPED in this frontier: 00448b50/00448f60/004490f0 (stream bodies, OS error formatting), 00442b60 (large), all standing exclusions.

## COMMIT (recorded immediately after committing, per Improvement #19)
- **Commit: 96e656f156dae3e2d8d3db99bc2051fad693c582** on port/s2-w01 (parent 63596b75 NEXT21-FIX, local only, no push). 2 files, 446 insertions: new crates/fo3_esm/src/cast_components.rs, lib.rs +1 registration line.
- Chain note: the NEXT21-FIX lane landed at 63596b7562b1560bda2b55211482bdf65ab64eef on top of 54f6e93 while this lane worked, so NEXT23 stacks directly on the FIX commit (no fold needed). FIX baseline: lib 222/0, integration 37/0.
- Rows in this commit: 0044a0b0, 0044a130, 0044a150, 0044a1a0, 0044a220, 0044a0c0, 00451640, 004516e0, 004514d0, 00451330.
- Before committing: PC process check found one cargo.exe whose child test binary runs from A:\tmp\s2t-snap-w01\ — a batch lane's SNAPSHOT tree, not the w01 worktree; no rustc against w01. Worktree edited only after that check.
- Transferred files SHA-256-verified on the PC before the commit (cast_components.rs d6cfbcb5..., lib.rs b86c04d8... — both matched the VM copies); PC git diff showed exactly the +1 lib.rs registration line.
- VM pre-commit verification of the identical new code on the 54f6e93 base tree (flock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next23/verify-target, cargo/rustc 1.99.1): cargo test -p fo3_esm PASS — lib 230/0 (base 221 + 9 new), integration 37/0, doc 0; only the 2 pre-existing lib warnings.

## Final report (2026-12-05)
- DONE: final commit **96e656f156dae3e2d8d3db99bc2051fad693c582** on port/s2-w01 (parent 63596b75 NEXT21-FIX, local only, no push). New crates/fo3_esm/src/cast_components.rs + lib.rs +1 registration line; diff stat 446 insertions, 0 deletions. PC tree clean after commit.
- VM verification of the committed tree (git archive of 96e656f, SHA-256 238a71a3...; flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next23/verify-target2, cargo/rustc 1.99.1): FULL cargo test -p fo3_esm PASS — lib 231 passed / 0 failed (FIX baseline 222 + 9 new, all in cast_components.rs), integration 9+1+6+8+5+6+2 = 37 passed / 0 failed, doc-tests 0. Total 268 passed / 0 failed. Warnings: the same 2 pre-existing lib warnings; none in the new/changed code. No PC build/test run by this lane (the PC cargo seen was a batch lane's snapshot run).
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.
- Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (10 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 0044a0b0 | TypeTaggedValue::set_type_tag_twelve (cast_components.rs; byte at +4 = 12) |
| 0044a130 | TypeTaggedValue::new (byte at +4 starts at 12; the constructor's type-identity install is the port's own type) |
| 0044a150 | ColumnMatrix::set_from_columns (nine f32 copies in column order into the row-major entries) |
| 0044a1a0 | LazyChild::ensure_child (member at +0x14; allocate-then-construct modelled as one factory returning None on allocation failure) |
| 0044a220 | ItemTableOwner::item_at (holder at +4; byte count at holder+4 bounds the dword items at holder+8) |
| 0044a0c0 | ByteFieldOwner::copy_field_byte_from (runtime cast as the supplied Option source; byte at cast+4 -> byte at +4) |
| 00451640 | WordFieldOwner::store_slot_word_from (cast as Option target; its slot-word result stored at +4) |
| 004516e0 | write_byte_one_based (unconditional store at index-1 first; flagged cast notify with argument 4 after) |
| 004514d0 | NameListOwner::copy_names_from (cast as Option source chain; reset seam first on success only; ported NameSet::contains_name filter against the growing list; copies appended in walk order) |
| 00451330 | NameChain::drain (embedded head at +4/+8; unlink-and-release loop, node released before the old text each iteration) |

## STOPPED/SKIPPED this slice
All standing exclusions stand: 00455a70 / 00455ef0 (global), 00456040, diagnostics-sink rows + dependents, the spell-list family (the whole 0045aab0–0045b4b0 cluster re-confirmed as spell-list and skipped), the global-scratch family, NEXT11–NEXT22 recorded stop sets including NEXT22's (0045dfc0/0045e890/0045edf0, 0045e360/0045e4c0, 0045f400, 0045fd30/0045feb0, 0045d000). Within this slice's frontier specifically: 00448b50 / 00448f60 / 004490f0 (TESFile stream bodies with OS error-message formatting — not proven element-clean), 00442b60 (large multi-call body), 00448da0 (thin, but its only collaborator is the stopped 00448b50 — stretch dropped once 10 clean rows were in hand).

## Seams / modelled points (for the re-audit lane)
1. Runtime casts (0044a0c0, 00451640, 004516e0, 004514d0) are supplied as Option values/trait objects carrying exactly the field or slot result the binary reads after a successful cast; a failed cast is None and every row's null branch matches the binary.
2. 0044a1a0: allocation failure and construction are one factory seam — the binary allocates 0x20 bytes, stores 0 without constructing when allocation returns null, and otherwise constructs in place and stores the constructor's return. The factory's None is exactly the allocation-failure branch.
3. 004516e0: the byte store precedes the flag test in the binary and in the port; the index is the signed argument, and an out-of-range index panics on the slice index (canon writes out of bounds — no defined behaviour differs). The cast target is the port's supplied cast outcome for the owner itself.
4. 004514d0: the owner's virtual reset (slot +4) is a FnMut seam invoked once, only on the successful-cast path, before the walk; the source chain is a slice of per-node text options in walk order (head first). Containment uses the already-ported NameSet::contains_name; the appended copy is a fresh String (canon's strlen+1 heap copy).
5. 00451330: the chain-clear helper called on each unlinked node only zeroes that node's item field after its next was zeroed — unobservable once the node's text has been moved into the head, so the port drops the emptied node; drop order (node, then old text) matches the binary's free order.
6. 0044a220: the count is a byte in the binary (movzbl) and a u8 field in the port; the items vector's length models the allocated array, and indices inside the byte count index it directly.

## Next frontier
- The 0044a0xx/00451xxx small-row clusters are now exhausted. Remaining earlier-region rows are the stopped families (stream bodies 00448b50/00448f60/004490f0 + 00448da0, group/record chains, destructors) or large bodies (00442b60, 0045d000, 0045dfc0/0045e890/0045edf0, 0045e360/0045e4c0, 0045f400). A next slice could take one large body as a dedicated single-row slice with full binary proof, or the 00448da0 + 00448b50 pair if the stream seek/error elements can be proven clean.
