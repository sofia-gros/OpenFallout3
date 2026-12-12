# S2-RA-S003-NEXT9 — independent element re-audit of S2-W3-S003-NEXT9 (READ-ONLY)

- 2026-12-05: VM scoped re-audit, read-only. No builds, no tests, no flips, no worktree modification.
- OWNER PRE-AUTHORIZATION noted (git/build/test output of this project's own worktrees via PC SSH helper; local only, no pushes). No tool result was flagged during this audit.
- Subject: worktree A:\Project\openfo3-s2-w01, commit **eefeb12f000f752e002bcdcb2940ed846ec17f53** (verified on PC: `git log -1` = that hash, tree clean, parent ab4f03fee76d542f9e18dc423d523bf4b1d4f6f1). Diff read read-only via PC git into scratch (~/workspace/openfallout3/step2-scratch-ra-s003-next9/diff-full.txt).
- Evidence basis (Improvement #8): ledger-S003 traces + f3_decomp bodies (audit/chunks/s003-scratch/bodies.json) + my own objdump disassembly of the VM Fallout3.exe copy at every row address (scratch disasm.txt, 1831 lines). The binary arbitrated all disagreements.

## Structural checks

- **Additions-only**: PC `git diff --stat` = 736 insertions, 0 deletions (lib.rs +2, race_component.rs +166, texture_swap.rs +568). The only `-` lines in the diff are the three `---` file headers.
- **lib.rs**: exactly +2 lines, `pub mod race_component;` and `pub mod texture_swap;`, inserted in the existing module list; no other line touched, no shadowing (both are new files with new module names).
- **Prior-flip safety**: all 22 rows read from audit/chunks/ledger-S003.tsv BEFORE judging — every one carries verdict 関数がない未実装, none is 合格. No flip risk.
- **Naming grep** over all added lines: zero matches for FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ / f3m_ / canon addresses. The substring `unk_` appears 11 times, every one inside the ordinary word "chunk" — not a decompiler identifier. Clean.
- **Function inventory**: the diff's functions map 1:1 onto the 22 rows plus two private helpers (c_string_length, c_strings_equal_case_insensitive), one private read_dword, and the seam traits. No extra row is implemented.

## Excluded rows — confirmed genuinely absent from the diff

The diff touches only lib.rs (+2 registrations) and the two new files; the function inventory above contains no implementation of any excluded row. Specifically absent: 004586d0 (remove-head drain — appears in my disassembly only as a call inside the binary's own 004587a0 destructor, not in the diff), 004589f0 (deleting destructor), 00458a30 (refcount pointer assign), 00458c50 (scene-graph recursion), the diagnostics-sink rows 00458ea0 / 00459180 / 00459780 / 00459900 (grep for diagnostic/message terms: none), 00449210 (owner arbitration — untouched), and all already-flipped / modernization-class / standing-exclusion rows named in the W3 record. Confirmed.

## Named seams — all NON-BLOCKING

1. **Chunk-file view trait** (ChunkFileView: chunk_type / chunk_size / version / read_chunk): carries exactly the values the rows branch on, and my disassembly confirms each use — chunk type via 004487d0, size dword at file +0x25C, version as the **word** at file +0x254 (movzx at 4594db, matching the trait's "version word"), read via 00447d60 with the second argument passed as the binary passes it (0 for the 'ZFIN' read at 458842; the chunk size for the dispatch read at 4594d2). NON-BLOCKING.
2. **Called-not-implemented seams 00458510 / 00458210 / 00459100**: each is called with binary-verified gates, order and arguments (00458510 on this+0x0C with (owner, file) at 458887–45888c; 00458210 with (model, file) gated by 00457b40 at 4594a5; 00459100 with (name, geometry index, texture) and the saved `this` at 459405–459410). The rows' own elements are fully in the diff; the callees belong to other slices (00459100 is already flipped and implemented outside this diff). Same convention as NEXT..NEXT8. NON-BLOCKING.
3. **004588a0's virtual-slot clear**: binary confirms the call is through this object's vtable slot +0x04 (4588ca: edx=[ebx], eax=[edx+0x4], call eax, ecx=ebx) before any name is added. Modelled as the trait method clear_through_virtual_slot, declared and called, not implemented — the NEXT8 00457a00 precedent. NON-BLOCKING.
4. **00458950's host-supplied shared-empty-string**: binary confirms the source value is compared against the dword stored at 0xe207a8 and the increment goes through the InterlockedIncrement import at 0xd9b068 on (value − 8); the host supplying that global's value and performing the increment carries exactly the two facts the row branches on. NON-BLOCKING.
5. Secondary modelled points (recorded, not blocking): the resolver-then-cast order of 00458d80 is carried as a supplied lookup (resolver consulted first, cast only on null — confirmed at 458d8e/458d9a); the texture-swap list head-node-with-no-item-but-a-successor state is the NEXT8 note-(b) class (in the binary that state would dereference a null item in 00458ae0's write loop, so it is not a state canon constructs); allocator frees modelled by dropping held values, with end states matching.

## Binary claims independently re-verified (the four named in the brief, plus spot arbitration)

- **00458ae0 — CONFIRMED as the lane claimed, binary over decomp**: outputs zeroed first; size starts at 4 and grows by 4 + (strlen(name at entry +0x08) + 8) per entry; the count dword is bswapped only when the byte at 0x106dd0e is set (458b6d). In the write loop the bswap at 458bb9 operates on the reused local at [esp+0x1c] (the count copy), while the value actually stored is edi = strlen, unswapped (458bc0) — so per-entry **length, texture-set ID (texture set +0x0C, or 0) and index (entry +0x04) are written unswapped**, exactly as implemented. Result is *outData != 0 (setne at 458bfd).
- **004599e0 — CONFIRMED**: the entire body is `mov BYTE PTR [ecx+0xc], 0x8; ret` — the byte set to 8 is at **+0x0C** (the decomp body's bare `m = 8` does not name the offset; the binary arbitrates). Port's byte_c at +0x0C matches.
- **00458980 — CONFIRMED**: 0x89eb00 is a one-instruction thunk, `jmp 0xc009eb`; 0xc009eb is the CRT case-insensitive compare dispatcher (locale branch to 0xc00918 / tail-jump to 0xc008e3), the same compare as NEXT8's rows. 00458980 itself: identical pointers → true; either null → false; otherwise equality is compare == 0 (neg/sbb/+1 at 4589a1–4589a5). Port matches, including (null, null) → true via pointer equality.
- **00459340 — CONFIRMED instruction-for-instruction**: null data or size ≤ 4 → true at once (459365/459375); count is the first dword, zero count → true; per entry the name length needs 4 remaining bytes (jb fail at 4593a0), must be ≤ remaining (ja fail at 4593b0) and < 0x104 (jae fail at 4593bc); name copied into a 0x104 buffer and terminated at [buffer+len]; texture dword needs 4 bytes; geometry index defaults to −1 (ebx = or −1 at 459395) and is read **only when version ≥ 15** (cmp [esp+0x12c], 0xf; jb skip at 4593e3–4593eb), also needing 4 bytes; any short read returns false (45943d); registration via 00459100 only when name[0] != 0 AND texture != 0, with (name, index, texture). The port reproduces every element, in order. (Port carries the size as the slice length where canon takes an explicit size argument — a modelling identity, not an element difference.)

## Per-row verdicts (22 rows)

| row | port item | verdict | grounding (binary) |
|---|---|---|---|
| 00458300 | PackedStringList::write_packed_strings | PASS | empty iff head item [this+0x4]==0 AND successor [this+0x8]==0 (458303/45830d); total = 1 + Σ(strlen+1); bounded copy 0xc007fc per name, final zero byte at 4583b8, one write via the 00455560 thunk (tag, buffer, total), buffer freed after |
| 004584b0 | OwnedDwordArrays::clear_entries | PASS | count [this], array [this+0x4]; each non-null entry released via 00457c90 then freed (0x86ba60); array freed, +0x04 zeroed; count zeroed unconditionally at 4584fb (outside the pointer test) |
| 00458640 | OwnedDwordArrays::copy_from | PASS | clear (004584b0) first at 458644; zero source count ends; count copied, array of count*4 allocated, each element 8-byte allocated, default-constructed (byte +0x00 = 0, dword +0x04 = 0 at 458690/458693) and stored BEFORE the 00457cc0 copy runs on it |
| 00458740 | ModelNameList::add_name | PASS | membership 00458460 first (458749, found → return); alloc strlen+1 (0x86b930); bounded copy 0xc007fc; append 0061c430 on the list at this+0x04 |
| 00458800 | ModelNameSet::load_from_file | PASS | both arguments null-checked; chunk type via 004487d0; 'TFIN' (0x5446494e) → 00458510 on this+0x0C with (owner, file); 'ZFIN' (0x5a46494e) → alloc size [file+0x25C], read 00447d60 (buffer, 0), add each name via 00458740 advancing strlen+1 until a zero byte, buffer freed |
| 004588a0 | copy_from_model_list | PASS | cast pair 0xf46040/0xf49e14; virtual slot +0x04 clear call on this; source head at source+0x04; name added only when non-null and 00458460 finds it absent (same alloc/copy/append as 00458740); 00458640 entries copy on this+0x0C from source+0x0C last |
| 00458950 | SharedString::assign_from | PASS | source value cmp dword [0xe207a8] (458958); when different, InterlockedIncrement (import 0xd9b068) on value−8; then this value = source value; no decrement of the old value anywhere in the body |
| 00458980 | StoredString::equals | PASS | see arbitration above: pointer at this+0x00, identical → true, either null → false, thunk 0x89eb00 → 0xc009eb case-insensitive, equality is compare == 0 |
| 00458ae0 | TextureSwapList::serialize | PASS | see arbitration above: list at this+0x18, outputs zeroed first, only the count dword swapped under [0x106dd0e], length/ID/index unswapped, result *outData != 0 |
| 00458d80 | form_has_texture_swap | PASS | resolver 004523b0 called with (form, subject) FIRST (pushes at 458d8a/458d8b); cast pair 0xf46078/0xf461a0 only on a null result; true iff the found object's dword at +0x1C or +0x18 is non-zero (458db3/458db9) |
| 00458e40 | TextureSwapModel::save_texture_swap | PASS | 00457d90 sound-name save with (first tag, second tag); serialize outputs are zeroed locals (458e54–458e5e); on success 004548c0 writes (third tag, data, size) and the data is freed |
| 00459340 | load_serialized_swaps | PASS | see arbitration above: instruction-for-instruction, incl. version ≥ 15 index rule and every short-read failure |
| 00459450 | dispatch_model_chunk_load | PASS | null file/model returns; types 0x53324f4d/0x53334f4d/0x53344f4d/0x53444f4d read the chunk (size [file+0x25C], read 00447d60 with the size) and call 00459340 with the version **word** [file+0x254]; otherwise 00457b40 is called **with the chunk type** (push eax at 459498 — the port passing `chunk` to is_model_record_type is correct) and gates 00458210 (model, file) |
| 00459630 | StoredPair::clear_pair | PASS | body is exactly [ecx+0x4]=0, [ecx+0x8]=0, ret (459630–459638) |
| 00459640 | ProduceForm::save_produce | PASS | form at +0x04, when held its ID [form+0x0C] via 00454890 tag 0x47494650 ('PGIF'); then the value dword at +0x08 via the 00455560 thunk tag 0x43504650 ('PFOC'), size 4, unconditionally |
| 00459850 | StoredPair::new_zeroed | PASS | vtable 0xdbdb38 installed (not modelled, standing convention); dwords at +0x04/+0x08 zeroed |
| 00459870 | RaceForm::save_race | PASS | race at +0x04; when non-null its ID [race+0x0C] via 00454890 tag 0x4d414e52 ('RNAM') |
| 00459890 | RaceForm::copy_race_from | PASS | cast pair 0xf46040/0xf49ec0; on success the dword at source+0x04 copied to this+0x04 (4598b2/4598b5) |
| 004598c0 | RaceForm::differs_from_race | PASS | same cast pair; failed cast returns true (4598e2); otherwise setne(this+0x04 != source+0x04) at 4598ef |
| 004599d0 | StoredDword::new_zeroed | PASS | vtable 0xdbdc18 (not modelled); dword at +0x04 zeroed |
| 004599e0 | StoredStateWithByte::set_byte_to_eight | PASS | see arbitration above: byte at +0x0C set to 8 |
| 004599f0 | StoredStateWithByte::new | PASS | vtable 0xdbdc30 (not modelled); dwords at +0x04/+0x08 zeroed; byte at +0x0C set to 8 (459a00) |

**Result: 22 PASS / 0 MISMATCH / 0 UNPROVEN.** All named seams NON-BLOCKING with reasons above. Rows are ready for the coordinator's flip + PC batch (this audit ran no builds and no tests, per brief; the lane's VM cargo check PASS is recorded in the W3 record, not re-run here).
