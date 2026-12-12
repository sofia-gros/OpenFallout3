# S2-W3-S003-NEXT10 lane status

- 2026-12-05 04:51 JST: lane started. Read S2-W2-TESCORE-STATUS.md, S2-W3-S003-NEXT9-STATUS.md, S2-RA-S003-NEXT9-STATUS.md (NEXT9's address run reached 004599f0; its slice ended at 004599f0).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-*) via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, it is noted here and work CONTINUES. (No tool result was flagged during this lane so far.)
- Worktree verified on PC: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD eefeb12f000f752e002bcdcb2940ed846ec17f53 (NEXT9's commit), clean status. Matches the brief's required base exactly.

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)

Address run starting after NEXT9's last row (004599f0), current ledger verdicts:
- 00459a10 関数がない未実装 — candidate
- 00459ac0 合格 — EXCLUDED (already flipped)
- 00459b40 関数がない未実装 — candidate
- 00459b70 関数がない未実装 — candidate
- 00459ba0 合格 — EXCLUDED (already flipped)
- 00459c50 関数がない未実装 — EXCLUDED this slice (save-stream collaborator family: the global stream at 0x1079ca4 plus a save-info diagnostic call whose sink/collaborator semantics are not proven to element level as a standalone)
- 00459dc0 関数がない未実装 — candidate
- 00459e40 合格, 00459ea0 合格 — EXCLUDED (already flipped)
- 00459f80 関数がない未実装 — EXCLUDED this slice (intrusive-list copy with tail-append node surgery — the standing node-surgery family class)
- 0045a060 合格 — EXCLUDED (already flipped)
- 0045a0f0 関数がない未実装 — EXCLUDED this slice (list append / remove-by-key via the intrusive list — node-surgery family class)
- 0045a170 関数がない未実装 — EXCLUDED this slice (list append via the intrusive list — node-surgery family class)
- 0045a1e0 合格 — EXCLUDED (already flipped)
- 0045a450 関数がない未実装 — EXCLUDED this slice (in-place node removal/shift — node-surgery family)
- 0045a4d0 関数がない未実装 — EXCLUDED this slice (head-insertion into the intrusive list plus an unproven stream collaborator)
- 0045a580 関数がない未実装 — EXCLUDED this slice (in-place node removal/shift — node-surgery family)
- 0045a640 現代化層 — EXCLUDED (modernization layer)
- 0045a6a0 関数がない未実装 — candidate
- 0045a6b0 関数がない未実装 — candidate
- 0045a6d0 関数がない未実装 — candidate
- 0045a700 関数がない未実装 — candidate
- 0045a740 関数がない未実装 — EXCLUDED this slice (canon diagnostic messages with no port sink — the diagnostics-sink class)
- 0045a820 現代化層 — EXCLUDED
- 0045a840 関数がない未実装 — EXCLUDED this slice (its body is exactly the string length operation already present in w01 as FullName::length, implemented for an earlier flipped family; no distinct port function remains to write)
- 0045a860 関数がない未実装 — candidate
- 0045a8d0 関数がない未実装 — candidate
- 0045a910 関数がない未実装 — candidate
- 0045aa10 関数がない未実装 — EXCLUDED this slice (spell-list save over the intrusive spell list; deferred with the spell-list family below)
- 0045aa80 関数がない未実装 — candidate
- 0045aab0, 0045ab80, 0045ad10, 0045add0, 0045ae40, 0045ae90, 0045af20, 0045afe0, 0045b310, 0045b430, 0045b4b0, 0045b6e0 関数がない未実装 — EXCLUDED this slice (the spell-list family: intrusive spell-list traversal/removal/copy and player/singleton collaborators not proven to element level as standalones)
- 0045b7b0 関数がない未実装 — EXCLUDED this slice (a one-line forward into the intrusive-list removal entry — node-surgery family)
- 0045b7d0 現代化層 — EXCLUDED
- 0045b840 関数がない未実装 — candidate
- 0045b850 関数がない未実装 — candidate
- 0045b890 関数がない未実装 — candidate
- 0045b8e0 関数がない未実装 — candidate
- 0045b950 関数がない未実装 — candidate
- 0045ba50 関数がない未実装 — EXCLUDED this slice (falls back to an unproven path-lookup collaborator outside this run)
- 0045ba90 関数がない未実装 — EXCLUDED this slice (the string Set(0,0) result state — pointer cleared vs. set to the shared empty string — is not settled by the binary alone)
- 0045bbb0 関数がない未実装 — candidate
- 0045bbf0 関数がない未実装 — candidate
- 0045bca0 現代化層 — EXCLUDED
- 0045bd30 関数がない未実装 — candidate (depends on 0045bbf0, in this slice)
- 0045bd50 関数がない未実装 — candidate
- 0045bd90 関数がない未実装 — EXCLUDED this slice (two-step cast chain over value/magic collaborators outside this run)
- 0045be20 関数がない未実装 — EXCLUDED this slice (calls a virtual slot on a cast result whose target semantics are not proven)
- 0045be60 関数がない未実装 — not taken (slice size; the run's remaining rows below are taken instead)
- 0045be80 関数がない未実装 — candidate
- 0045bea0 関数がない未実装 — candidate
- 0045bed0 関数がない未実装 — candidate
- 0045bef0 関数がない未実装 — candidate
- 00449210 — OPEN OWNER ARBITRATION, not touched. All standing exclusions from the brief lie below this slice's start and are not taken.

## Slice choice (recorded BEFORE writing code)

- Slice chosen: 25 ledger-S003 rows (canon file src/f3staging/f3blk_00440000_o2.cpp), the address run 00459a10–0045bef0, taking every fully-provable currently-未実装 row and skipping only the rows named EXCLUDED above:
  1. The reaction / keyed-list save-and-lookup family, new module crates/fo3_esm/src/reaction_component.rs — 00459a10 (save the reaction entries under 'MANX': walk the list at +0x04, break on a missing entry, skip entries whose form's flag word at +0x08 has bit 5 set, build the 12-byte record {form ID at form +0x0C, entry +0x04, entry +0x08}, byte-swap all three dwords when the swap byte is set, write the chunk, swap back when the swap byte is set), 00459b40 (keyed lookup: a zero key returns zero; walk the list at +0x04, a missing entry returns zero, a key match at entry +0x00 returns the dword at entry +0x04), 00459b70 (the same walk returning the dword at entry +0x08), 00459dc0 (save the reaction list through a save buffer: not saving returns at once; otherwise open the header, per entry write the form, then the dwords at +0x04 and +0x08, count the written entries, close with the count and the header).
  2. The small component rows, new module crates/fo3_esm/src/small_components.rs — 0045a6a0 (zero the dword at +0x04 and the byte at +0x08), 0045a6b0 (save the script reference: when a script is held at +0x04, its form ID is written through the chunk-value writer under 'IRCS'), 0045a6d0 (copy from a cast source: on success the dword at source +0x04 is copied to this +0x04), 0045a700 (difference test over the same cast pair: a failed cast differs, otherwise the dwords at +0x04 decide), 0045a860 (save the name under 'MANF': when the name length is non-zero, the characters plus the terminating zero are written through the chunk writer), 0045a8d0 (set the name from a cast source: the source's characters at +0x04, or the empty string when missing, are passed to this object's virtual set-text slot), 0045a910 (sound-file difference test: a failed cast differs; when either path has a length, unequal lengths differ and equal lengths are decided by the case-insensitive compare), 0045aa80 (value membership: walk the value list at +0x04 comparing each node's own value), 0045b8e0 (save the name under a caller-supplied tag: same gate and payload as the 'MANF' save), 0045b950 (texture difference test: the same shape as the sound-file test over its own cast pair), 0045bbb0 (set the text from a cast source: the source's characters at +0x04, or the empty string when missing, are set into the text at this +0x04), 0045bd50 (difference test over its own cast pair: a failed cast differs, otherwise the dwords at +0x04 decide).
  3. The texture-path free functions, in small_components.rs — 0045b840 (the tag equality test against 'ICON'), 0045b850 (build the normal-map path: bounded copy into a 0x104 buffer, find the last '.', replace from it with "_n.dds" under the remaining bound), 0045b890 (the same with "_sk.dds"), 0045bbf0 (load a texture object's text from a source path: a null source returns zero; the path is bounded-copied into a 260-byte buffer, a missing '.' returns zero, the '.' is zeroed, the result is formatted as "%s_n.dds" into a second 260-byte buffer, set into the object, and the object's stored text value is returned), 0045bd30 (load through 0045bbf0 with this object's own source text at +0x04, or the empty string when missing).
  4. The global-stream value rows, in small_components.rs — 0045be80 (when flags & 2, write the dword at +0x04 to the global stream), 0045bea0 (when flags & 2, read the dword at +0x04 from the global stream; the second argument is unused), 0045bed0 (when the argument's flag word at +0x17, shifted right by 1, has bit 0 set, the argument's stream writes the dword at this +0x04), 0045bef0 (when the context's flag word at +0x17, shifted right by 1, has bit 0 set, the context's stream reads the dword at this +0x04).
- Grounds (dependency order): (1) address successor of NEXT9 in the canon file, starting where its run ended (004599f0); (2) every row's element behaviour is fully provable from the decomp body + ledger trace + my own objdump disassembly of the VM Fallout3.exe copy (arbitration below) — no row needs the excluded intrusive-list node surgery, a diagnostics sink with no port counterpart, refcount teardown, or the arbitration-held TESFile row; (3) the collaborators these rows use are either already implemented in w01 (the record-save buffer of form_core with its swap mode and chunk writers, the FullName string model of full_name.rs) or are modelled as host traits / supplied values following the NEXT..NEXT9 conventions (the RTTI cast results, the reaction save buffer, the global stream, the virtual set-text slot, the argument/context stream views); (4) sized like the previous slices (21–25 rows).

## Binary arbitration (done before code, 2026-12-05)

- Method: decomp bodies (audit/chunks/s003-scratch/bodies.json) + ledger traces + my own objdump disassembly of the VM Fallout3.exe copy at every slice address (scratch: ~/workspace/openfallout3/step2-scratch-s003-next10/disasm.txt).
- 00459a10 CONFIRMED with binary refinements over the decomp: the list head is at this +0x04; a missing entry breaks the loop; the skip test is the form's dword at form +0x08 shifted right 5, bit 0 (459a2f–459a38); the record is {dword at form +0x0C, entry +0x04, entry +0x08} (459a3c–459a4d); all three dwords are bswapped when the byte at 0x106dd0e is set, the chunk writer 004548c0 is called with tag 0x4d414e58 ('MANX') and size 12, and the three dwords are bswapped back when the byte (re-read after the call) is set.
- 00459b40 CONFIRMED (binary over the decomp's map claim): a zero key returns 0; the walk is over the list at this +0x04 comparing the key against entry +0x00 and returning entry +0x04 on a match; a missing entry returns 0.
- 00459b70 CONFIRMED: identical walk and gates to 00459b40, returning entry +0x08 on a match (459b96).
- 00459dc0 CONFIRMED: the saving test is the buffer dword at buffer +0x17 shifted right 2, bit 0 (459dc6–459dce); the header call is 006e16c0; per entry the form write is 006e17e0 with (entry's form at entry +0x00, 0), then 006e1830 with (entry +0x04, 4, 0) and (entry +0x08, 4, 0); the count increments only for present entries, and a missing entry does NOT break the walk (459de6–459e1e); the close call is 006e16e0 with (count, header).
- 0045a6a0 CONFIRMED (binary over decomp): the dword at +0x04 is zeroed and the BYTE at +0x08 is zeroed (45a6a2/45a6a5: mov al) — not a dword at +0x08.
- 0045a6b0 CONFIRMED: the script pointer is at this +0x04; when non-null its form ID at script +0x0C is written via the chunk-value writer 00454890 with tag 0x49524353 ('IRCS').
- 0045a6d0 CONFIRMED: cast pair 0xf46040 / 0xf461fc; on success the dword at source +0x04 is copied to this +0x04.
- 0045a700 CONFIRMED: same cast pair; a failed cast returns 1; otherwise setne(this +0x04 != source +0x04).
- 0045a860 CONFIRMED: the name length is computed inline (stored word at +0x08, 0xffff meaning strlen of the characters at +0x04) and recomputed for the write; when non-zero the chunk writer thunk 00455560 is called with tag 0x4d414e46 ('MANF'), the characters at +0x04 (or the empty string at 0xdb3438 when the pointer is missing), and size length + 1.
- 0045a8d0 CONFIRMED: cast pair 0xf46040 / 0xf49e50; on success the text is the source's pointer at +0x04 or the empty string at 0xdb3438 when missing, and the call goes through this object's vtable slot +0x10 with (this, text) — a host seam, called not re-implemented.
- 0045a910 CONFIRMED: cast pair 0xf46040 / 0xf49e50; a failed cast returns true; the path string fields are the characters at +0x04 and the length word at +0x08 on both objects; when either length is non-zero, unequal lengths return true, and equal lengths are decided by the case-insensitive compare 0xc009eb over the character pointers (missing pointer = the empty string at 0xdb3438), a non-zero compare returning true.
- 0045aa80 CONFIRMED: the walk starts at the node at this +0x04 and compares the argument against the node's OWN value at node +0x00 (not an item pointer); the next node is at node +0x04.
- 0045b840 CONFIRMED: the result is exactly (argument == 0x4e4f4349 'ICON'), sete.
- 0045b850 CONFIRMED: bounded copy 0xc007fc (destination, 0x104, source); strrchr 0xc010d0 for '.'; when found, bounded copy at the extension with size 0x104 − (extension − destination) and the string at 0xdbdf34, which the binary's data segment reads as "_n.dds".
- 0045b890 CONFIRMED: identical shape; the string at 0xdbdf3c reads as "_sk.dds".
- 0045b8e0 CONFIRMED: same length gate and payload shape as 0045a860, with the tag taken from the argument; the chunk writer thunk 00455560 is called with (tag, characters or empty, length + 1).
- 0045b950 CONFIRMED: cast pair 0xf46040 / 0xf46024; otherwise identical in shape to 0045a910.
- 0045bbb0 CONFIRMED: cast pair 0xf46040 / 0xf46024; on success the text (source +0x04 or the empty string) is set via 004019c0 into the string at this +0x04 with a zero second argument.
- 0045bbf0 CONFIRMED: a null source returns 0; the bounded copy 0xc007fc uses size 0x104 into the first 260-byte buffer; strrchr for '.' returning null returns 0; the '.' byte is zeroed; the format call 00403230 writes "%s_n.dds" (string at 0xdbdf50) into the second 260-byte buffer with size 0x104; the set call 004019c0 runs on the object with (result, 0); the return is the object's first dword (its stored text value).
- 0045bd30 CONFIRMED: the source is this +0x04's pointer or the empty string at 0xdb3438 when missing; the second argument is passed through to 0045bbf0 unchanged (fastcall: the object in the second register argument).
- 0045bd50 CONFIRMED: cast pair 0xf46040 / 0xf49e6c; a failed cast returns true; otherwise setne(this +0x04 != source +0x04).
- 0045be80 CONFIRMED: when flags & 2, the global stream at 0x1079ca4 is called (006db460) with (this +0x04, 4) — a host-supplied stream seam.
- 0045bea0 CONFIRMED: when flags & 2, the global stream read 006db490 is tail-called with (this +0x04, 4); the second argument is never read.
- 0045bed0 CONFIRMED: the flag word is the dword at argument +0x17, shifted right 1, bit 0 (45bed6–45bedb); when set, the argument's own stream write 006e1830 is called with (this +0x04, 4, 0).
- 0045bef0 CONFIRMED (binary over the decomp's flag-call reading): the gate is the same flag word — the dword at context +0x17, shifted right 1, bit 0 (45bef6–45befb), NOT a virtual flag call; when set, the context's own stream read 006e0750 is called with (this +0x04, 4).

## Final report (2026-12-05)

- DONE: commit 5ef4ce3 on port/s2-w01 (stacked on eefeb12, local only, no push). New crates/fo3_esm/src/reaction_component.rs (175 lines) and crates/fo3_esm/src/small_components.rs (467 lines), lib.rs +2 registrations; diff stat 644 insertions, 0 deletions; tree clean after commit.
- Hash verification: committed git blob IDs (via git ls-tree) match the scratch content exactly — reaction_component.rs 48d8631ad978974dab2eefc734187c745d4b4751, small_components.rs 3ca099d9ae1b30e44b153eb242d453d480a6498b, lib.rs d7e634f6f5a973a498a7be963980b87b7bb79d26. PC-side SHA-256 of the three staged files matched the VM originals before copying; the lib.rs diff was reviewed on the PC before committing: exactly the +2 registration lines.
- VM cargo check: PASS, run on the PC git archive of commit 5ef4ce3 (tar SHA-256 b85860b229b5f9343bb65344972b12a1e265f93f65ff36b3c59a450d2caf59fb, matching the PC-computed hash), under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next10/verify/target, rustc/cargo 1.99.1: `cargo check -p fo3_esm` exit 0, 0 errors, 2 warnings — both pre-existing in untouched files (records/image_space.rs, records/dial.rs); none in the new/changed files. No PC build/test run. Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (25 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)

| row | port item | canon grounding |
|---|---|---|
| 00459a10 | ReactionList::save_reactions (reaction_component.rs) | disasm: head at this +0x04, missing entry breaks; skip = (form +0x08 >> 5) & 1; record {form +0x0C, entry +0x04, entry +0x08} all bswapped under the byte at 0x106dd0e (= buffer swap mode), one 004548c0 write tag 'MANX' size 12 |
| 00459b40 | KeyedList::lookup_first | disasm (binary over the decomp's map claim): zero key → 0; walk at this +0x04, missing entry → 0, key at entry +0x00 matches → entry +0x04 |
| 00459b70 | KeyedList::lookup_second | disasm: identical walk, returns entry +0x08 |
| 00459dc0 | ReactionList::save_reactions_to_buffer | disasm: saving test = (buffer +0x17 >> 2) & 1; header 006e16c0; per entry 006e17e0 (form, 0), 006e1830 (entry +0x04, 4, 0), 006e1830 (entry +0x08, 4, 0); count only for present entries, missing entry does not break; close 006e16e0 (count, header) |
| 0045a6a0 | StoredDwordAndByte::clear_state (small_components.rs) | disasm (binary over decomp): dword at +0x04 zeroed, BYTE at +0x08 zeroed |
| 0045a6b0 | ScriptReference::save_script_reference | disasm: script at +0x04, when held its ID (script +0x0C) via 00454890 tag 'IRCS' |
| 0045a6d0 | CastDwordComponent::copy_value_from | disasm: cast pair 0xf46040/0xf461fc; on success dword at source +0x04 copied |
| 0045a700 | CastDwordComponent::differs_from | disasm: same pair; failed cast → true; else setne(this +0x04 != source +0x04) |
| 0045a860 | NamedComponent::save_name | disasm: inline length (word at +0x08, 0xffff = strlen of characters at +0x04); when non-zero, chunk thunk 00455560 tag 'MANF', characters (or empty when pointer missing), size length + 1 |
| 0045a8d0 | VirtualTextSetter::set_text_from_component | disasm: cast pair 0xf46040/0xf49e50; text = source +0x04 or the empty string; call through this vtable slot +0x10 — host seam, called not re-implemented |
| 0045a910 | SoundFileComponent::differs_from_sound_file | disasm: cast pair 0xf46040/0xf49e50; failed cast → true; either length non-zero → unequal lengths differ, equal lengths decided by 0xc009eb case-insensitive compare (missing pointer = empty) |
| 0045aa80 | ValueList::contains_value | disasm: walk from the node at this +0x04 comparing the node's OWN value at +0x00; next at node +0x04 |
| 0045b840 | is_icon_tag | disasm: sete(argument == 0x4e4f4349 'ICON') |
| 0045b850 | normal_map_path | disasm: bounded copy 0xc007fc bound 0x104; strrchr '.'; when found, bounded copy at the extension with the remaining bound, string at 0xdbdf34 = "_n.dds" (read from the binary's data segment) |
| 0045b890 | specular_map_path | disasm: identical shape, string at 0xdbdf3c = "_sk.dds" |
| 0045b8e0 | NamedComponent::save_name_with_tag | disasm: same gate/payload as 0045a860 with the caller's tag through the 00455560 thunk |
| 0045b950 | TextureComponent::differs_from_texture | disasm: cast pair 0xf46040/0xf46024; otherwise identical in shape to 0045a910 |
| 0045bbb0 | TextComponent::set_text_from | disasm: cast pair 0xf46040/0xf46024; on success the source text (+0x04 or empty) is set via 004019c0 into the text at this +0x04 |
| 0045bbf0 | load_normal_map_text | disasm: null source → 0; bounded copy bound 0x104 into a 260-byte buffer; missing '.' → 0; '.' zeroed; format 00403230 "%s_n.dds" (string at 0xdbdf50) into the second 260-byte buffer; set 004019c0 (result, 0); return the object's first dword |
| 0045bd30 | SourceTextOwner::load_into | disasm: source = this +0x04's pointer or the empty string at 0xdb3438; the object argument passed through to 0045bbf0 |
| 0045bd50 | HeldDwordComponent::differs_from | disasm: cast pair 0xf46040/0xf49e6c; failed cast → true; else setne(this +0x04 != source +0x04) |
| 0045be80 | StreamValueComponent::save_value | disasm: flags & 2 → global stream at 0x1079ca4 write 006db460 (this +0x04, 4) — host stream seam |
| 0045bea0 | StreamValueComponent::load_value | disasm: flags & 2 → global stream read 006db490 tail-called (this +0x04, 4); second argument never read |
| 0045bed0 | StreamValueComponent::write_value_through_argument | disasm: gate = (argument +0x17 dword >> 1) & 1; the argument's own 006e1830 writes (this +0x04, 4, 0) |
| 0045bef0 | StreamValueComponent::read_value_through_context | disasm (binary over the decomp's flag-call reading): gate = (context +0x17 dword >> 1) & 1; the context's own 006e0750 reads (this +0x04, 4) |

## Seams / modelled points (for the verification lane)

1. The reaction save buffer (is-saving test, header open/close, form write, dword write) is a host trait carrying exactly the values the row branches on; the form write receives the form's identity token, since the row passes the form pointer itself.
2. 0045a8d0's virtual set-text slot (+0x10) is a host trait method: declared and called, not implemented in this diff (the NEXT8/NEXT9 virtual-slot precedent).
3. The global stream (rows 0045be80/0045bea0) and the argument/context streams (0045bed0/0045bef0) are host traits carrying the flag words and the dword transferred; each row's gate, order and size (4) are binary-verified above.
4. 0045bbf0's return (the object's first dword after the set) is carried as the host-maintained stored text value on TextureTextObject; the set's observable result on the text itself is modelled by FullName::set_from_characters, as in full_name.rs.
5. The intrusive lists are carried as their nodes in order (Vec of optional entries / node values), following the NEXT8/NEXT9 convention; the head node is the first element.
6. The bounded copy models the copy as truncating at the buffer's last byte with a terminating zero; the canon copy's overflow failure state for over-long sources is not modelled (paths reaching these rows are bounded by the same 0x104 buffers in canon).
7. The case-insensitive compare folds ASCII case, matching the compare's behaviour for the path characters these rows carry (the NEXT9 00458980 precedent).
8. 00459a10's swap-back of the local record after the write has no observable effect and is not reproduced; the written payload bytes match the binary exactly.

## Naming check

grep of the three committed files for the decompiler identifier patterns (FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ and canon addresses) = zero matches.
