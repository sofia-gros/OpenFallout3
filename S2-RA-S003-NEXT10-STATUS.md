# S2-RA-S003-NEXT10 — independent element re-audit of S2-W3-S003-NEXT10 (READ-ONLY)

- 2026-12-05: VM scoped re-audit, read-only. No builds, no tests, no flips, no worktree modification.
- OWNER PRE-AUTHORIZATION noted (git/build/test output of this project's own worktrees via PC SSH helper; local only, no pushes). No tool result was flagged during this audit.
- Subject: worktree A:\Project\openfo3-s2-w01, commit **5ef4ce356ea216b6829d10d3836e41d028c93b01** (verified on PC: `git log -1` = that hash, parent eefeb12f000f752e002bcdcb2940ed846ec17f53, tree clean). Diff read read-only via PC git into scratch (~/workspace/openfallout3/step2-scratch-ra-s003-next10/diff-full.txt).
- Evidence basis (Improvement #8): ledger-S003 traces + f3_decomp bodies (audit/chunks/s003-scratch/bodies.json) + my own objdump disassembly of the VM Fallout3.exe copy at every row address (scratch disasm.txt, 3802 lines, range 0x459a10–0x45c000) + strings read directly from the binary's data segment. The binary arbitrated all disagreements.

## Structural checks

- **Additions-only**: PC `git diff --stat eefeb12..5ef4ce3` = 644 insertions, 0 deletions (lib.rs +2, reaction_component.rs +175, small_components.rs +467). The only `-` lines in the diff are the three `---` file headers.
- **lib.rs**: exactly +2 lines, `pub mod reaction_component;` and `pub mod small_components;`, inserted in the existing module list after `race_component`; no other line touched, no shadowing (both are new files with new module names).
- **Prior-flip safety**: all 25 rows read from audit/chunks/ledger-S003.tsv BEFORE judging — every one carries verdict 関数がない未実装, none is 合格. No flip risk.
- **Naming grep** over all added lines: zero matches for FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ / f3m_ / canon addresses. Clean.
- **Function inventory**: the diff's public functions map 1:1 onto the 25 rows, plus five private helpers (c_strings_equal_case_insensitive, stored_paths_differ, write_name_chunk, bounded_copy, build_derived_path) and the seam traits. No extra row is implemented.

## Excluded rows — confirmed genuinely absent from the diff

The diff touches only lib.rs (+2 registrations) and the two new files; the function inventory above contains no implementation of any excluded row, and a grep for spell/diagnostic markers over the diff is empty. Specifically absent: the node-surgery family 00459f80 / 0045a0f0 / 0045a170 / 0045a450 / 0045a580 / 0045b7b0, diagnostics-sink 0045a740, save-stream collaborator 00459c50, the spell-list family 0045aa10 / 0045aab0 / 0045ab80 / 0045ad10 / 0045add0 / 0045ae40 / 0045ae90 / 0045af20 / 0045afe0 / 0045b310 / 0045b430 / 0045b4b0 / 0045b6e0, 0045a840, 0045ba90, 0045ba50 / 0045bd90 / 0045be20, and 00449210 (owner arbitration — untouched). All of these still carry 関数がない未実装 in the ledger. Confirmed.

## Named seams — all NON-BLOCKING

1. **Reaction save buffer trait** (ReactionSaveBuffer: is_saving / open_header / write_form / write_dword / close_header): carries exactly the values 00459dc0 branches on; my disassembly confirms each use — saving test = (dword at buffer +0x17 >> 2) & 1 (459dc6–459dce), header 006e16c0, form write 006e17e0 with (form, 0), dword writes 006e1830 with (bytes, 4, 0), close 006e16e0 with (count, header). The form write receives the form's identity token because the row passes the form pointer itself. NON-BLOCKING.
2. **0045a8d0's virtual set-text slot (+0x10)**: binary confirms the call goes through this object's vtable slot +0x10 (45a8fe: edx=[esi]; 45a901: eax=[edx+0x10]; 45a906: call eax, ecx=esi) with the source text or the empty string at 0xdb3438. Modelled as the trait method set_text_through_virtual_slot, declared and called, not implemented — the NEXT8/NEXT9 virtual-slot precedent. NON-BLOCKING.
3. **Global stream and argument/context stream traits** (rows 0045be80/0045bea0/0045bed0/0045bef0): each row's gate, order and size (4) are binary-verified in the per-row table below; the traits carry exactly the flag words and the dword transferred. NON-BLOCKING.
4. **0045bbf0's return carried as the host-maintained stored text value** (TextureTextObject::text_value): binary returns the object's first dword after the set call (45bc85: mov eax,[esi]); the host keeping that dword pointing at the text's characters is exactly the state the row reads, and the set's effect on the text itself is modelled by FullName::set_from_characters, as in full_name.rs. NON-BLOCKING.
5. **Intrusive lists carried as nodes in order** (Vec of optional entries / node values): every walk in this slice branches only on node presence, entry presence and next-node presence, all of which the model preserves (00459a10 breaks on a missing entry; 00459dc0 passes over one without breaking — both reproduced). The NEXT8/NEXT9 convention. NON-BLOCKING.
6. **Bounded copy's overflow failure state not modelled**: the canon copy 0xc007fc is the bounded copy whose in-bound behaviour is truncation at the buffer's last byte plus a terminating zero, which the port reproduces exactly; paths reaching these rows are bounded by the same 0x104 buffers in canon, so the failure state is not a state these rows produce. NON-BLOCKING.
7. **Case-insensitive compare folds ASCII case**: 0xc009eb is the CRT case-insensitive compare (the same compare as NEXT8/NEXT9's rows); for the path characters these rows carry its behaviour is ASCII folding, which the port reproduces (the NEXT9 00458980 precedent). NON-BLOCKING.
8. **00459a10's swap-back not reproduced**: after the write the binary re-reads the byte at 0x106dd0e and bswaps the local record back (459a76–459a9d); the record is a stack local that is never read again, so the swap-back has no observable effect. The written payload bytes match the binary exactly. NON-BLOCKING.
9. Secondary modelled points (recorded, not blocking): 0045bea0's second argument and 0045bd30's fastcall second argument are never read in the binary (45bea0 tail-calls with only the pointer and size rewritten; 0045bd30's decomp names it iUnused) and are not carried in the port signatures — a modelling identity, not an element difference. 00459b40/00459b70's key is compared as a dword in the binary (cmp edx,[entry]) and is carried as u32.

## Binary claims independently re-verified (the four named in the brief, plus the strings)

- **00459b40 — CONFIRMED as the lane claimed, binary over the decomp's map Find**: the ledger trace says `items04.Find(key)`, but the body is a list walk — zero key → 0 (459b44–459b46); walk the nodes at this +0x04, a missing entry → 0 (459b52–459b54), key compared against entry +0x00 (459b56), match returns the dword at entry +0x04 (459b66). No map anywhere. Port matches.
- **0045a6a0 — CONFIRMED, binary over decomp**: the body is three instructions — dword at +0x04 zeroed (45a6a2: mov [ecx+4],eax) and the **byte** at +0x08 zeroed (45a6a5: mov [ecx+8],**al**), not a dword. Port's StoredDwordAndByte { value: u32, byte: u8 } matches.
- **0045bef0 — CONFIRMED, binary over the decomp's flag-call reading**: the gate is the flag word — the dword at context +0x17, shifted right 1, bit 0 (45bef6–45befb) — NOT a virtual flag call; when set, the context's own stream read 006e0750 is called with (this +0x04, 4) (45bf00–45bf06). Port matches.
- **Texture strings — CONFIRMED from the binary's data segment** (read directly from the VM Fallout3.exe copy): 0xdbdf34 = "_n.dds", 0xdbdf3c = "_sk.dds", 0xdbdf50 = "%s_n.dds", 0xdb3438 = "" (the shared empty string). The port's literals match byte for byte.

## Per-row verdicts (25 rows)

| row | port item | verdict | grounding (binary) |
|---|---|---|---|
| 00459a10 | ReactionList::save_reactions | PASS | head node at this +0x04; entry = [node], missing entry breaks (459a29); skip = ([form +0x08] >> 5) & 1 (459a2f–459a38); record {[form +0x0C], [entry +0x04], [entry +0x08]} (459a3c–459a4d); all three bswapped under the byte at 0x106dd0e; one 004548c0 write, tag 0x4d414e58 'MANX', size 12; swap-back unobservable (seam 8) |
| 00459b40 | KeyedList::lookup_first | PASS | see arbitration above: zero key → 0; walk at this +0x04; missing entry → 0; key at entry +0x00; returns entry +0x04 |
| 00459b70 | KeyedList::lookup_second | PASS | identical walk and gates to 00459b40 (459b70–459b93), returning entry +0x08 on a match (459b96) |
| 00459dc0 | ReactionList::save_reactions_to_buffer | PASS | saving test = ([buffer +0x17] >> 2) & 1; header 006e16c0; per present entry 006e17e0 (form, 0), 006e1830 (entry +0x04, 4, 0), 006e1830 (entry +0x08, 4, 0); count increments only for present entries and a missing entry does NOT break the walk (459e19 advances regardless); close 006e16e0 (count, header) |
| 0045a6a0 | StoredDwordAndByte::clear_state | PASS | see arbitration above: dword at +0x04 zeroed, BYTE at +0x08 zeroed |
| 0045a6b0 | ScriptReference::save_script_reference | PASS | script at this +0x04; when non-null its ID at script +0x0C via 00454890 with tag 0x49524353 'IRCS' (45a6b7–45a6c0) |
| 0045a6d0 | CastDwordComponent::copy_value_from | PASS | cast pair 0xf46040 / 0xf461fc via 0xc0050a; on success dword at source +0x04 copied to this +0x04 (45a6f2–45a6f5) |
| 0045a700 | CastDwordComponent::differs_from | PASS | same cast pair; failed cast returns 1 (45a722); otherwise setne(this +0x04 != source +0x04) (45a72f) |
| 0045a860 | NamedComponent::save_name | PASS | length = word at +0x08, 0xffff meaning strlen of the characters at +0x04, computed twice; when non-zero the 00455560 thunk is called with tag 0x4d414e46 'MANF', the characters (or the empty string at 0xdb3438 when the pointer is missing), size length + 1 |
| 0045a8d0 | VirtualTextSetter::set_text_from_component | PASS | cast pair 0xf46040 / 0xf49e50; on success text = source +0x04 or the empty string at 0xdb3438; call through this vtable slot +0x10 (seam 2) |
| 0045a910 | SoundFileComponent::differs_from_sound_file | PASS | cast pair 0xf46040 / 0xf49e50; failed cast → true; both lengths zero → false (45aa05); otherwise unequal lengths → true, equal lengths decided by 0xc009eb over the character pointers (missing pointer = empty string at 0xdb3438), non-zero compare → true |
| 0045aa80 | ValueList::contains_value | PASS | walk from the node at this +0x04 comparing the argument against the node's OWN value at node +0x00 (45aa90: cmp ecx,[eax]); next node at node +0x04; end of list → false |
| 0045b840 | is_icon_tag | PASS | body is exactly sete(argument == 0x4e4f4349 'ICON') (45b840–45b848) |
| 0045b850 | normal_map_path | PASS | bounded copy 0xc007fc (destination, 0x104, source); strrchr 0xc010d0 for '.'; when found, bounded copy at the extension with bound 0x104 − (extension − destination) and the string at 0xdbdf34 = "_n.dds" (data segment, verified above) |
| 0045b890 | specular_map_path | PASS | identical shape to 0045b850; the string at 0xdbdf3c = "_sk.dds" (data segment, verified above) |
| 0045b8e0 | NamedComponent::save_name_with_tag | PASS | same length gate, recompute and payload as 0045a860, with the tag taken from the caller's argument through the 00455560 thunk (45b935–45b93b) |
| 0045b950 | TextureComponent::differs_from_texture | PASS | cast pair 0xf46040 / 0xf46024; the remaining body is instruction-identical to 0045a910's (verified by normalised diff of the two bodies), so the shared stored_paths_differ helper is exact |
| 0045bbb0 | TextComponent::set_text_from | PASS | cast pair 0xf46040 / 0xf46024; on success the text (source +0x04 or the empty string) is set via 004019c0 into the string at this +0x04 with a zero second argument (45bbde–45bbe4) |
| 0045bbf0 | load_normal_map_text | PASS | null source → 0; bounded copy bound 0x104 into a 260-byte buffer; strrchr '.' returning null → 0; '.' byte zeroed (45bc5c); format 00403230 writes "%s_n.dds" (0xdbdf50) into the second 260-byte buffer with bound 0x104 (port's truncate to 259 chars is the same bound); set 004019c0 (result, 0); return is the object's first dword (45bc85) |
| 0045bd30 | SourceTextOwner::load_into | PASS | source = [this +0x04] or the empty string at 0xdb3438 when missing; the object argument is passed through to 0045bbf0 and its return value in eax is passed through unchanged (45bd3c–45bd4a; the decomp's void return is a decompiler artifact — the binary arbitrates) |
| 0045bd50 | HeldDwordComponent::differs_from | PASS | cast pair 0xf46040 / 0xf49e6c; failed cast → true (45bd72); otherwise setne(this +0x04 != source +0x04) (45bd7f) |
| 0045be80 | StreamValueComponent::save_value | PASS | flags byte test & 2 (45be80); when set, the global stream at 0x1079ca4 is called via 006db460 with (this +0x04, 4) — host stream seam (seam 3) |
| 0045bea0 | StreamValueComponent::load_value | PASS | flags & 2; when set, the global stream read 006db490 is tail-called with (this +0x04, 4) (45bebc: jmp); the second argument is never read (seam 9) |
| 0045bed0 | StreamValueComponent::write_value_through_argument | PASS | gate = (dword at argument +0x17 >> 1) & 1 (45bed6–45bedb); when set, the argument's own 006e1830 writes (this +0x04, 4, 0) with the argument as the call's object |
| 0045bef0 | StreamValueComponent::read_value_through_context | PASS | see arbitration above: gate = (dword at context +0x17 >> 1) & 1, NOT a virtual flag call; the context's own 006e0750 reads (this +0x04, 4) |

**Result: 25 PASS / 0 MISMATCH / 0 UNPROVEN.** All named seams NON-BLOCKING with reasons above. Rows are ready for the coordinator's flip + PC batch (this audit ran no builds and no tests, per brief; the lane's VM cargo check PASS is recorded in the W3 record, not re-run here).
