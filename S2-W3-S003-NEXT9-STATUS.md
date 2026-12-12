# S2-W3-S003-NEXT9 lane status

- 2026-12-05 04:33 JST: lane started. Read S2-W2-TESCORE-STATUS.md, S2-W3-S003-NEXT8-STATUS.md, S2-RA-S003-NEXT8-STATUS.md (NEXT8's record names 00458160+ as the next slice start; its RA also flags the already-flipped 00457b70/00457bb0 and modernization-class 00457250/004580f0 lessons behind Improvement #10).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-*) via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, it is noted here and work CONTINUES.
- Worktree verified on PC: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD ab4f03fee76d542f9e18dc423d523bf4b1d4f6f1 (NEXT8 + its FIX stacked), clean status. Matches the brief's required base exactly.

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)

Address run starting at NEXT8's named next start (00458160), current ledger verdicts:
- 00458160 現代化層 — EXCLUDED (modernization layer)
- 00458300 関数がない未実装 — candidate
- 004583e0 合格 — EXCLUDED (already flipped)
- 00458460 合格 — EXCLUDED (already flipped)
- 004584b0 関数がない未実装 — candidate
- 00458640 関数がない未実装 — candidate
- 004586d0 関数がない未実装 — EXCLUDED this slice (its body is a remove-head drain loop of the intrusive list — the same remove-and-shift family as the standing exclusions 00457330/004573b0; not proven to element level as a standalone)
- 00458740 関数がない未実装 — candidate
- 004587a0 現代化層 — EXCLUDED
- 00458800 関数がない未実装 — candidate
- 004588a0 関数がない未実装 — candidate
- 00458950 関数がない未実装 — candidate
- 00458980 関数がない未実装 — candidate
- 004589c0 現代化層 — EXCLUDED
- 004589f0 関数がない未実装 — EXCLUDED this slice (deleting-destructor that calls the modernization-class destructor 004589c0)
- 00458a30 関数がない未実装 — EXCLUDED this slice (refcount pointer assign; collaborator refcount semantics, same caution class as standing exclusion 00455a70)
- 00458a80 現代化層 — EXCLUDED
- 00458ae0 関数がない未実装 — candidate
- 00458c10 合格 — EXCLUDED (already flipped)
- 00458c50 関数がない未実装 — EXCLUDED this slice (scene-graph recursion; geometry/property collaborators not proven to element level)
- 00458d80 関数がない未実装 — candidate
- 00458dd0 現代化層 — EXCLUDED
- 00458e40 関数がない未実装 — candidate
- 00458ea0 関数がない未実装 — EXCLUDED this slice (canon diagnostic messages with no port sink + node removal)
- 00458fd0 合格, 004590a0 合格, 00459100 合格 — EXCLUDED (already flipped)
- 00459180 関数がない未実装 — EXCLUDED this slice (canon diagnostic messages with no port sink)
- 00459340 関数がない未実装 — candidate
- 00459450 関数がない未実装 — candidate
- 00459510 合格 — EXCLUDED (already flipped)
- 00459580 現代化層 — EXCLUDED
- 00459630 関数がない未実装 — candidate
- 00459640 関数がない未実装 — candidate
- 00459670 合格, 004596b0 合格 — EXCLUDED (already flipped)
- 00459780 関数がない未実装 — EXCLUDED this slice (canon diagnostic messages with no port sink)
- 00459850 関数がない未実装 — candidate
- 00459870 関数がない未実装 — candidate
- 00459890 関数がない未実装 — candidate
- 004598c0 関数がない未実装 — candidate
- 00459900 関数がない未実装 — EXCLUDED this slice (canon diagnostic messages with no port sink)
- 004599d0 関数がない未実装 — candidate
- 004599e0 関数がない未実装 — candidate
- 004599f0 関数がない未実装 — candidate
- 00449210 — OPEN OWNER ARBITRATION, not touched. All standing exclusions from the brief (00454480/00454550, 00455a70, 00455d10 + node-surgery family, 00455ef0, 00456040, 00456070/00456190, 004571a0, 00457480, 00457a30, 00457e80, 00458000/004580b0) lie below this slice's start and are not taken.

## Slice choice (recorded BEFORE writing code)

- Slice chosen: 22 ledger-S003 rows (canon file src/f3staging/f3blk_00440000_o2.cpp), the address run 00458300–004599f0, taking every fully-provable currently-未実装 row and skipping only the rows named EXCLUDED above:
  1. The model name-set / texture-swap family, new module crates/fo3_esm/src/texture_swap.rs — 00458300 (write the name list as one packed chunk: total = 1 + sum of strlen+1 per named node, bounded copy of each name, final zero byte, one chunk write, buffer freed), 004584b0 (clear the owned entry array: each entry released and freed, the array freed and its pointer zeroed, the count zeroed unconditionally after), 00458640 (copy the owned entry array: clear first, then count copied, array allocated, each element default-constructed and filled by the dword-array copy), 00458740 (add a name when absent: membership test, allocate strlen+1, bounded copy, append), 00458800 (load the name set from a chunk file: 'TFIN' delegates to the entries load, 'ZFIN' reads the chunk into a fresh buffer and adds each zero-terminated name), 004588a0 (copy from a model list component: virtual clear call, add each absent name, copy the owned entries), 00458950 (assign the reference-counted string: increment the source's count unless it is the shared empty string, then take its value — the old value's count is NOT decremented), 00458980 (string equality: identical pointers equal, either null unequal, otherwise the case-insensitive compare decides), 00458ae0 (serialize the texture-swap list: count dword with the swap rule, per entry the name length, name bytes, texture-set ID or zero, and index — length/ID/index themselves unswapped), 00458d80 (whether a form has a texture swap: resolver result or cast result, then the swap list non-empty test at +0x18/+0x1C), 00458e40 (save the texture-swap model: the sound-name save with both tags, then the serialized list written under the third tag and freed), 00459340 (load serialized texture swaps: count, per entry name length/name/texture/index with every short read failing, the version-15 index rule, registration only for a non-empty name with a non-zero texture), 00459450 (dispatch a model chunk load: the four 'MODxS' types read the chunk and run the serialized loader with the file version, model record types delegate to the model loader, anything else does nothing).
  2. The produce / race component family, new module crates/fo3_esm/src/race_component.rs — 00459630 (zero the two dwords at +0x04/+0x08), 00459640 (save the produce form: the form's ID under 'PGIF' when a form is held, then the value dword at +0x08 under 'PFOC'), 00459850 (construct: zero dwords at +0x04/+0x08), 00459870 (save the race: when a race is held, its form ID under 'RNAM'), 00459890 (copy the race from a cast source), 004598c0 (race difference test: failed cast differs, otherwise the race tokens at +0x04 decide), 004599d0 (construct: zero the dword at +0x04), 004599e0 (set the byte at +0x0C to 8), 004599f0 (construct: zero dwords at +0x04/+0x08 and set the byte at +0x0C to 8).
- Grounds (dependency order): (1) address successor of NEXT8 in the canon file, starting where its record names the next slice (00458160+, itself modernization-class and excluded); (2) every row's element behaviour is fully provable from the decomp body + ledger trace + my own objdump disassembly of the VM Fallout3.exe copy (arbitration below) — no row needs the excluded intrusive-list node surgery, a diagnostics sink with no port counterpart, refcount teardown, or the arbitration-held TESFile row; (3) the collaborators these rows use are either already implemented in w01 (the record-save chunk writers of NEXT5/NEXT6 including the 00455560 thunk = write_chunk, the dword-array copy and held-pointer release of NEXT8, the model name list membership test of NEXT8, the sound-name save of NEXT8, the model record-type test of NEXT8) or are modelled as host traits / supplied values following the NEXT..NEXT8 conventions (the RTTI cast results, the chunk-file view, the entries load and model loader seams, the resolver of NEXT8's model rows, the registry registration, the shared-empty-string value and refcount increment, the virtual clear call); (4) sized like the previous slices (21–24 rows).

## Binary arbitration (done before code, 2026-12-05)

- Method: decomp bodies (audit/chunks/s003-scratch/bodies.json) + ledger traces + my own objdump disassembly of the VM Fallout3.exe copy at every slice address (scratch: ~/workspace/openfallout3/step2-scratch-s003-next9/).
- 00458300 CONFIRMED: the list head is at this +0x04 (item at node +0x00, next at node +0x04); emptiness is head item == 0 AND head next (this +0x08) == 0. total starts at 1; the send is the chunk writer thunk 00455560 (= 004548c0) called with (first argument, buffer, total) — the first argument is the chunk tag; the buffer is freed after.
- 004584b0 CONFIRMED: count dword at +0x00, array pointer at +0x04; the loop calls the held-pointer release 00457c90 on each non-null entry then frees the entry (allocator 0x1090a78 / 0086ba60); the array is freed and +0x04 zeroed; the count at +0x00 is zeroed unconditionally after the pointer test.
- 00458640 CONFIRMED: clear (004584b0) first; a zero source count ends there; otherwise count copied, array of count*4 bytes allocated (0086b930), each element allocated as 8 bytes and default-constructed (byte at +0x00 = 0, dword at +0x04 = 0) and stored BEFORE the dword-array copy 00457cc0 runs on it with the source element.
- 00458740 CONFIRMED: membership via 00458460 on this; length is strlen; allocation is strlen+1 (0086b930); bounded copy 0xc007fc with size strlen+1; append via 0061c430 on the list at this +0x04 with the new string's address.
- 00458800 CONFIRMED: both arguments must be non-null; the chunk type comes from the file call 004487d0; 'TFIN' (0x5446494e) calls the entries load 00458510 on this +0x0C with (owner, file); 'ZFIN' (0x5a46494e) allocates the file's chunk size dword at file +0x25C, reads the chunk via 00447d60 with (buffer, 0), adds each name via 00458740 advancing strlen+1 until a zero byte, then frees the buffer.
- 004588a0 CONFIRMED: cast pair 0xf46040 / 0xf49e14; on success this object's vtable slot +0x04 is called (the clear operation — a host seam, called not re-implemented, the NEXT8 00457a00 precedent); the source list head is at source +0x04; each name is added only when 00458460 finds it absent, with the same allocate/copy/append sequence as 00458740; finally the owned-entries copy 00458640 runs on this +0x0C from source +0x0C.
- 00458950 CONFIRMED: the source's string value at source +0x00 is compared against the dword stored at 0xe207a8 (the shared empty string's value, host-supplied); when different, the counter at value − 8 is incremented through the import at 0xd9b068 (InterlockedIncrement); then this value = source value. No decrement of the old value anywhere in the body.
- 00458980 CONFIRMED: the string pointer is at this +0x00; identical pointers return true; either null returns false; the compare call 0x89eb00 is a thunk to 0xc009eb — the same case-insensitive compare as NEXT8's rows — and equality is compare == 0.
- 00458ae0 CONFIRMED with binary refinements over the decomp: the list head is at this +0x18; *outData and *outSize are zeroed first; the size starts at 4 and grows by 4 + (strlen(name at entry +0x08) + 8) per entry; the count dword is byte-swapped when the swap byte at 0x106dd0e is set, but the per-entry length, texture-set ID (the dword at texture set +0x0C, or 0 when no texture set) and index (entry +0x04) are written UNSWAPPED (the decomp's repeated swap of the reused local has no effect on the stored bytes); the result is *outData != 0.
- 00458d80 CONFIRMED: the resolver 004523b0 is called with (form, subject) FIRST; only on a null result is the cast (pair 0xf46078 / 0xf461a0) attempted; the result is true exactly when the resolved object's dwords at +0x1C or +0x18 are non-zero (the swap list head at +0x18 holding an item or a successor).
- 00458e40 CONFIRMED: arguments are (first tag, second tag, chunk tag); the sound-name save 00457d90 is called with (first tag, second tag); the serialize outputs are zeroed locals; on success the chunk writer 004548c0 writes (chunk tag, data, size) and the data is freed.
- 00459340 CONFIRMED instruction-for-instruction: a null data pointer or a size ≤ 4 returns true at once; the count is the first dword; per entry the name length needs 4 remaining bytes and must be ≤ remaining and < 0x104, the name is copied and terminated, the texture dword needs 4 bytes, the geometry index (default −1) is read only when the version ≥ 15 and then also needs 4 bytes — any short read returns false; registration (00459100 on this, itself an already-flipped row used here as a seam) happens only when the name's first byte and the texture are both non-zero, with (name, geometry index, texture).
- 00459450 CONFIRMED: null file or null model returns; the four chunk types 0x53324f4d / 0x53334f4d / 0x53344f4d / 0x53444f4d read the chunk (size at file +0x25C, read via 00447d60) and call the serialized loader with the version word at file +0x254; otherwise the model record-type test 00457b40 gates a call to the model loader 00458210 (a collaborator seam, another chunk's row).
- 00459640 CONFIRMED: the form at +0x04, when held, writes its ID (form +0x0C) via the chunk-value writer 00454890 with tag 0x47494650 ('PGIF'); the value dword at +0x08 is then written unconditionally via the thunk 00455560 with tag 0x43504650 ('PFOC') and size 4.
- 00459850 CONFIRMED: vtable 0xdbdb38 installed (not modelled); dwords at +0x04 and +0x08 zeroed.
- 00459870 CONFIRMED: the race pointer is at +0x04; when non-null its form ID (race +0x0C) is written via 00454890 with tag 0x4d414e52 ('RNAM').
- 00459890 CONFIRMED: cast pair 0xf46040 / 0xf49ec0; on success the dword at source +0x04 is copied to this +0x04.
- 004598c0 CONFIRMED: same cast pair; a failed cast returns true; otherwise the result is this +0x04 != source +0x04.
- 00459630 CONFIRMED: dwords at +0x04 and +0x08 zeroed, nothing else.
- 004599d0 CONFIRMED: vtable 0xdbdc18 (not modelled); dword at +0x04 zeroed.
- 004599e0 CONFIRMED (binary over decomp): the byte set to 8 is at +0x0C.
- 004599f0 CONFIRMED: vtable 0xdbdc30 (not modelled); dwords at +0x04/+0x08 zeroed; byte at +0x0C set to 8.

## Final report (2026-12-05)

- DONE: commit eefeb12 on port/s2-w01 (stacked on ab4f03f, local only, no push). New crates/fo3_esm/src/texture_swap.rs (568 lines) and crates/fo3_esm/src/race_component.rs (166 lines), lib.rs +2 registrations; diff stat 736 insertions, 0 deletions; tree clean after commit.
- Hash verification: committed git blob IDs (via git ls-tree) match the scratch content exactly — texture_swap.rs 2a620ffdd5c2f061713545a3dbae2a9776c3b381, race_component.rs eca59692fa27c4b0ab6ca7c5891c2f121d8eb7b1, lib.rs 896d834f3f6f061fc60f8b2878e46d6a46d49103. PC-side SHA-256 of the three staged files matched the VM originals before copying; the lib.rs diff was reviewed on the PC before committing: exactly the +2 registration lines.
- VM cargo check: PASS, run on the PC git archive of commit eefeb12 (tar SHA-256 d4b3bfc8927b4d7eb499583198d7c95c48754696b430cb2511d039413dbb856d, matching the PC-computed hash), under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next9/verify/target, rustc 1.99.1: `cargo check -p fo3_esm` exit 0, 0 errors, 2 warnings — both pre-existing in untouched files (records/image_space.rs, records/dial.rs); none in the new/changed files. No PC build/test run (coordinator verification queue). Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (22 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)

| row | port item | canon grounding |
|---|---|---|
| 00458300 | PackedStringList::write_packed_strings (texture_swap.rs) | disasm: head at this +0x04, empty iff head item and successor both zero; total = 1 + Σ(strlen+1); bounded copy of each name, final zero; one chunk write through the 00455560 thunk with (tag, buffer, total); buffer freed after |
| 004584b0 | OwnedDwordArrays::clear_entries | disasm: count at +0x00, array at +0x04; each non-null entry released via 00457c90 then freed; array freed and +0x04 zeroed; count zeroed unconditionally after |
| 00458640 | OwnedDwordArrays::copy_from | disasm: clear first; zero source count ends; count copied, array allocated, each element default-constructed (zero byte, zero pointer) and stored before the 00457cc0 dword-array copy runs on it |
| 00458740 | ModelNameList::add_name | disasm: 00458460 membership first; allocate strlen+1; bounded copy 0xc007fc; append 0061c430 on the list at this +0x04 |
| 00458800 | ModelNameSet::load_from_file | disasm: both arguments non-null; chunk type via 004487d0; 'TFIN' → entries load 00458510 on this +0x0C (owner, file); 'ZFIN' → allocate chunk size (file +0x25C), read via 00447d60 (buffer, 0), add each name via 00458740 until a zero byte, free |
| 004588a0 | copy_from_model_list | disasm: cast pair 0xf46040/0xf49e14; vtable slot +0x04 clear call on this; source head at +0x04; each name added only when absent (same allocate/copy/append as 00458740); 00458640 entries copy on this +0x0C from source +0x0C last |
| 00458950 | SharedString::assign_from | disasm: source value compared against the dword at 0xe207a8; when different, InterlockedIncrement (import 0xd9b068) on value − 8; then value assigned; no decrement of the old value |
| 00458980 | StoredString::equals | disasm: pointer at +0x00; identical pointers true; either null false; compare 0x89eb00 is a thunk to 0xc009eb (case-insensitive); equality is compare == 0 |
| 00458ae0 | TextureSwapList::serialize | disasm with binary refinements over the decomp (see arbitration): list at this +0x18; size 4 + Σ(4 + strlen(name at entry +0x08) + 8); only the count dword is swapped under the swap byte at 0x106dd0e; length, texture-set ID (texture set +0x0C, else 0) and index (entry +0x04) unswapped; result is *outData != 0 |
| 00458d80 | form_has_texture_swap | disasm: resolver 004523b0 (form, subject) first, cast pair 0xf46078/0xf461a0 only on null; true iff the found object's +0x1C or +0x18 dword is non-zero |
| 00458e40 | TextureSwapModel::save_texture_swap | disasm: (first tag, second tag, chunk tag); 00457d90 sound-name save with the first two; serialize into zeroed locals; on success 004548c0 writes (chunk tag, data, size) and the data is freed |
| 00459340 | load_serialized_swaps | disasm instruction-for-instruction: null data or size ≤ 4 returns true; count first; per entry name length (needs 4, ≤ remaining, < 0x104), name copy + terminate, texture dword (needs 4), geometry index only when version ≥ 15 (needs 4, default −1); any short read returns false; registration via 00459100 only for non-empty name and non-zero texture |
| 00459450 | dispatch_model_chunk_load | disasm: null file/model returns; chunk types 0x53324f4d/0x53334f4d/0x53344f4d/0x53444f4d read the chunk (size at file +0x25C, read via 00447d60) and run the serialized loader with the version word at file +0x254; otherwise 00457b40 gates the model loader 00458210 |
| 00459630 | StoredPair::clear_pair (race_component.rs) | disasm: dwords at +0x04/+0x08 zeroed, nothing else |
| 00459640 | ProduceForm::save_produce | disasm: form at +0x04, when held, writes its ID (form +0x0C) via 00454890 tag 0x47494650 ('PGIF'); value dword at +0x08 then written via the 00455560 thunk tag 0x43504650 ('PFOC'), size 4, unconditionally |
| 00459850 | StoredPair::new_zeroed | disasm: vtable 0xdbdb38 (not modelled); dwords at +0x04/+0x08 zeroed |
| 00459870 | RaceForm::save_race | disasm: race at +0x04; when non-null its ID (race +0x0C) via 00454890 tag 0x4d414e52 ('RNAM') |
| 00459890 | RaceForm::copy_race_from | disasm: cast pair 0xf46040/0xf49ec0; on success dword at source +0x04 copied to this +0x04 |
| 004598c0 | RaceForm::differs_from_race | disasm: same cast pair; failed cast returns true; otherwise this +0x04 != source +0x04 (setne) |
| 004599d0 | StoredDword::new_zeroed | disasm: vtable 0xdbdc18 (not modelled); dword at +0x04 zeroed |
| 004599e0 | StoredStateWithByte::set_byte_to_eight | disasm (binary over decomp): the byte set to 8 is at +0x0C |
| 004599f0 | StoredStateWithByte::new | disasm: vtable 0xdbdc30 (not modelled); dwords at +0x04/+0x08 zeroed; byte at +0x0C set to 8 |

## Seams / modelled points (for the verification lane)

1. The chunk-file view (chunk type via 004487d0, chunk size dword at file +0x25C, version word at file +0x254, chunk read via 00447d60) is a host trait carrying exactly the values the rows branch on; the read's second argument is passed through as the binary passes it (0 for the 'ZFIN' read, the chunk size for the dispatch read).
2. The entries load (00458510, on the name set's +0x0C member), the model loader (00458210) and the texture-swap registration (00459100, an already-flipped row whose w01 implementation lives outside this diff) are host trait seams: called, not re-implemented. Each row's own elements — the gates, orders and argument values — are binary-verified above.
3. 004588a0's vtable slot +0x04 clear call is a host seam on the copy target (trait method, declared and called, not implemented in this diff), following the NEXT8 00457a00 precedent for the called-not-implemented entry clear.
4. The resolver of 00458d80 (collaborator 004523b0, the same resolver as NEXT8's model rows) is carried as a supplied lookup view: the resolver result and the cast result, with the resolver consulted first exactly as the binary orders them.
5. The reference-counted string's shared empty value (the dword stored at 0xe207a8) is host-supplied, and the count increment is a host trait call: the row branches only on the comparison, and the increment's target (value − 8) is carried by the host. The row's observable elements — compare, conditional increment, assignment, and the absence of any old-value decrement — match the binary.
6. Held-pointer releases and array frees model the allocator free by dropping the held values; the end states (fields zeroed, counts zeroed, unconditional clears in the binary's order) match. The dword-array element release inside 004584b0 is the 00457c90 shape applied to the element's own fields (count byte zeroed, array dropped).
7. The produce form is carried by the form ID the save row reads (form +0x0C); the race is carried by an identity token plus its form ID (race +0x0C), since the copy and difference rows branch only on the pointer identity at +0x04 and the save row reads only the ID.
8. The texture-swap list's emptiness is carried as an empty entry vec; a head node holding no entry but having a successor is a state the canon list operations do not construct (the NEXT8 auditor's note (b) class).
9. Fields whose canon names the stand-ins do not prove keep positional descriptions: the stored pair/state dwords and bytes, the value dword at produce +0x08, and the texture set's ID dword at +0x0C.

## Naming check

grep of the three committed files for the decompiler identifier patterns (FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ and canon addresses) = zero matches (the substring "unk_" appears only inside the ordinary English word "chunk", which is a descriptive name, not a decompiler identifier).
