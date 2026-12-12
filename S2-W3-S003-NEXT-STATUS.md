# S2-W3-S003-NEXT lane status

- 2026-12-05 01:20 JST: lane started. Read STEP2-BRIEF-TEMPLATE.md, RULES.md, S2-W2-TESCORE-STATUS.md, S2-W2-TESCOMP-STATUS.md.
- OWNER PRE-AUTHORIZATION: the owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-* trees) via the PC SSH helper, and reading this project's own git/build/test output (standing instruction 2026-11-26; direct order 2026-12-04 23:33). Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, it is noted here and work CONTINUES.
- Worktree verified: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD ee5848e, clean status.
- Slice chosen (dependency-ordered, independent of the w14 TESCORE/TESCOMP stacks): the TESActorBaseData component family in ledger-S003 — 19 rows: 0044f750 (flag setter), 0044f7f0/0044f810/0044f830/0044f850/0044f870/0044f8e0/0044f900 (field setters), 0044f890 (karma setter), 0044f920 (save size), 0044f9c0 (save), 0044fb30 (sync from form block), 0044fc30 (faction list clear), 0044fc90 (faction list copy), 0044ff00 (copy from component), 00450030 (compare), 004501a0 (set faction rank), 00450210 (resolve + karma fixup), 00450640 (load). Row 00449210 NOT touched (open arbitration).
- Grounding: canon bodies from f3_decomp f3blk_00440000_o2.cpp (via audit s003-scratch bodies.json); field offsets, setter targets, copy/compare field order, and the karma clamp bounds (+/-1000.0) verified by disassembling Fallout3.exe (VM copy) at the row addresses; karma level thresholds (-250/250/-750/750) and the karma value table (500/0/-500/900/-900) read from the binary .rdata; KarmaLevelOf/KarmaNear/float-near helper bodies read in f3_decomp (f3blk_00440000_o2.cpp lines 36265/36313, f3blk_00400000_o2.cpp line 3539); load diagnostic format strings extracted from the binary .rdata.
- Port target: new module crates/fo3_esm/src/actor_base_data.rs in w01 (own types; no dependency on w14 form_runtime.rs/form_components.rs).
- 2026-12-05 DONE: commit 1aa1871 on port/s2-w01 (stacked on ee5848e). New crates/fo3_esm/src/actor_base_data.rs (853 lines) + one-line lib.rs registration. SHA-256 of both files verified identical on the PC after scp. NO builds/tests run (coordinator verification queue). STEP2-STATUS.md per-file entry appended.

## Rows implemented (19, all ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)

Canon citations: decomp bodies in f3_decomp/src/f3staging/f3blk_00440000_o2.cpp (per-row @f3 marker regions; bodies also in audit/chunks/s003-scratch/bodies.json); binary arbitration from Fallout3.exe (VM copy) disassembly at the row addresses and .rdata reads.

| row | port item | canon grounding |
|---|---|---|
| 0044f750 | ActorBaseData::set_flag | decomp body + disasm: current = (flags & flag) != 0 at component +0x04; flag==1 branch reconciles change flag 0x1000000 via change-manager query (set when unrecorded, clear when recorded); else-branch mark_modified records change flag 2; flags updated last |
| 0044f870 | set_level | disasm: word write at form +0x38 = component +0x08, then owner change notification (2) |
| 0044f8e0 | set_word_0a | disasm: word write at form +0x3A = component +0x0A (signed short parameter), then notification (2) |
| 0044f850 | set_word_0c | disasm: word write at form +0x3C = component +0x0C, then notification (2) |
| 0044f7f0 | set_word_0e | disasm: word write at form +0x3E = component +0x0E (signed short parameter), then notification (2) |
| 0044f810 | set_word_10 | disasm: word write at form +0x40 = component +0x10, then notification (2) |
| 0044f900 | set_word_12 | disasm: word write at form +0x42 = component +0x12, then notification (2) |
| 0044f830 | set_word_18 | disasm: word write at form +0x48 = component +0x18, then notification (2) |
| 0044f890 | set_karma | disasm: float write at component +0x14, clamp bounds read from binary .rdata (upper 1000.0, lower -1000.0), then notification (2) |
| 0044f920 | save_size | decomp body; diagnostic format string and line 3028 (0xbd4) verbatim from the body; size arithmetic is 16-bit wrapping per the canon return type |
| 0044f9c0 | save | decomp body: 'BLOK' tag 0x424c4f4b, placeholder counts patched at recorded positions (list count, then header block size), data block written when flags & 2, faction IDs through the stream's ID-writing entry point, rank 1 byte each; diagnostic format + line 3069 (0xbfd) verbatim |
| 0044fb30 | sync_from_form_block | decomp body + disasm: gated on the source form's flag byte (form +0x17, bit 1); previous = flags bit 1; 24-byte block read over component +0x04; then set_flag(1, previous, mark_modified = true) |
| 0044fc30 | clear_factions | decomp body: every list item and node released; net state = empty list (allocator internals not modelled) |
| 0044fc90 | copy_factions | decomp body + disasm: clear, then append an 8-byte copy of each source entry in list order |
| 0044ff00 | copy_from | decomp body + disasm field order: flags, level (via level getter), karma (via the clamped karma setter — the setter itself notifies, no separate notification), words 0x0A/0x0C/0x0E/0x10/0x12/0x18 each followed by notification (2), faction copy, then death item / voice type (via voice getter) / template form / template flags without notification |
| 00450030 | differs_from | decomp body + disasm comparison order: flags, level getter, karma getter (float), words +0x0A/+0x0C/+0x0E/+0x10, death item (+0x1C), words +0x12/+0x18, faction count, per-entry rank lookup in the other component (-1 when absent), voice getter, template form (+0x24), template flags (+0x1A); null source differs |
| 004501a0 | set_faction_rank | decomp body: null faction no-op; existing entry updated, rank -1 removes it, new faction appended (8-byte entry: faction token + rank byte) |
| 00450210 | resolve | decomp body: per-entry ID fixup + form lookup (unresolved entries removed), voice type / death item / template form fixup + resolution with the two verbatim "MASTERFILE: Unable to find ..." diagnostics; template-inheritance early return (template form set and template flags bit 0); one-time karma table validation + fixup using the helper bodies at f3blk_00440000_o2.cpp lines 36265 (level-of) and 36313 (near) and f3blk_00400000_o2.cpp line 3539 (float-near); table values 500/0/-500/900/-900 and thresholds -250/250/-750/750 read from binary .rdata |
| 00450640 | load | decomp body: 'BLOK' tag check with the two verbatim header diagnostics (format strings extracted from binary .rdata at the referenced addresses, line 3078 = 0xc06, source path string likewise), data block when flags & 2, faction list cleared and rebuilt with prepend-on-resolve, overrun/underrun diagnostics (four verbatim format variants, line 3112 = 0xc28) |

Collaborator helpers implemented inside the module (their home rows belong to other chunks): karma level-of, karma near, float-near — bodies grounded as cited above; faction_rank lookup used by compare.

## Seams / modelled points (for the verification lane)

1. Component stored words at offsets 0x0A/0x0C/0x0E/0x10/0x12/0x18 keep positional names: the canon stand-in layouts for the copy and compare rows disagree on the field names for these slots (the compare stand-in's labels do not survive binary arbitration — e.g. its "speed" label sits on a word slot while the only float field, at +0x14, is the karma field per the resolve stand-in and the ±1000 clamp). Binary offset order was followed everywhere; a later lane with the real class header may rename.
2. Level and voice-type "getters" are virtual in canon (vtable slots 0x60 / 0x68); the port reads the stored fields directly. Derived-form overrides are not modelled.
3. The owning form, change manager, save/load streams, form registry lookup and ID fixup are host traits/closures (ActorBaseFlagHost, ActorBaseSaveStream, ActorBaseLoadStream, ActorBaseBlockSource, lookup/fixup closures, diagnostic closures). Canon diagnostic messages are formatted verbatim inside the component and handed to those seams — no diagnostics sink was invented.
4. Faction list is a Vec: canon list nodes can hold null items (only reachable through list surgery outside this slice); all rows in this slice create only non-null entries, and the count/compare/copy semantics match for every representable state. Allocator calls in clear/copy are not modelled (net state identical).
5. set_flag's form-backing is modelled by passing the flag host as an Option (canon: runtime type check of the component's owner). When the host is absent, only the flags word changes, exactly as canon behaves when the cast fails.
6. resolve: when the owner is absent, canon would dereference it in the death-item/template diagnostics; the port reports only when an owner is present (the resolution itself is identical). Type checks after form lookup (faction / voice type / leveled-item casts) are modelled by the lookup returning the token; a wrong-type form would need the registry's type information to reproduce the cast-to-null path.
7. Karma fixup state (validation state + three spans) is a port-side struct passed by the caller; canon keeps it in globals whose initial values (state -1, spans 0) match the struct's Default.
8. save_size's per-entry count counts every list entry; canon counts nodes with a non-null item — identical for representable states (see seam 4).

## Naming check

grep of the committed module for the decompiler identifier patterns (FUN_ / DAT_ / Cls_ / param_ / unk_ / GlobalObject and canon addresses) = zero matches.
