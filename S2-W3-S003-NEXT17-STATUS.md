# S2-W3-S003-NEXT17 lane status

- Lane started 2026-12-05. Base verified on PC: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD 269506fed69ffda5a35becb29af75c5953ef3dd3 (NEXT16), clean tree. Matches brief.
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note here and CONTINUE. (None flagged so far.)

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)
Frontier: NEXT16 last taken row = 0044f480. Deferred-for-size rows from NEXT16 are candidates. All rows below are 関数がない未実装 unless marked:
- 0044e680 — candidate (dual-field sound resolve, two fields with three report variants each; same pattern as NEXT16's ported 0044e850; strings read from binary)
- 0044eac0 — candidate (Actor Effect resolve + enchantment-compatibility host check seam + extra report; strings from binary)
- 0044f1c0 — candidate (chunk save: global byte-swap flag as seam bool, chunk writer + three chunk-value writes; chunk swap via the already-ported swap row)
- 0044f2a0 — candidate (linked-entry scan: per-entry virtual pass flag as data, mask word AND-accumulation; entries modelled as a slice)
- 0044f380 — candidate (karma band classifier; threshold constants read from binary: -750 / -250 / 250 / 750)
- 0044f3e0 — candidate (rank title lookup: actor level + skill value as inputs, rank table as seam slice; empty-string fallback read from binary)
- 0044f490 — candidate (context-gated load of a 24-byte value block; context flag + read as seams)
- 0044f4b0 — STOP (brief: global singleton accessor)
- 0044f520 — excluded up front (現代化層)
- 0044f540 — candidate (bit 20 of dword at +4)
- 0044f550 — candidate (bit 21 of dword at +4)
- 0044f560 — candidate (bit 28 of dword at +4)
- 0044f570 — candidate (bit 29 of dword at +4)
- 0044f580 — candidate (binary over trace: sign bit (bit 31) of dword at +4 as bool)
- 0044f590 — candidate (bit 22 of dword at +4)
- 0044f5a0 — candidate (bit 23 of dword at +4)
- 0044f5d0 — candidate (binary: top bit of the word at +0x1a)
- 0044f5e0 — candidate (set/clear bit 0x8000 of the word at +0x1a)
- 0044f600 — candidate (binary: form pointer at +0x24; its type byte at +4 is 44 or 45)
- 0044f620 — STOP (TLS global state + factory/init virtual chain — global host chain)
- 0044f6a0 — candidate (key-record search over the embedded list at +0x2c; flag-3 skip as entry data; signed-byte value at entry +4)
- 0044f6f0 — candidate (all-entries check over the embedded list at +0x2c; inner flag bit 1 as entry data)
- 0044f730 — candidate (store at combined +0x34, then combined virtual state call with 2 as a notify seam)
- 0044fb70 — STOP (reads the global player object — global player chain family)
- 0044fc00 — candidate (key containment over the embedded list at +0x2c)
- 0044fd40 — STOP (uses the 0044f4b0 singleton + global change-flag objects)
- 0044ff00 / 00450030 / 00450210 — SKIP this slice (actor-base copy / differs / resolve triad; deferred for slice size, belongs with the actor-base module work)
- 00450980 — SKIP this slice (settings defaults plus one-time global float-table initialisation — global state)
- 00450a00 — candidate (byte at +0x12)
- 00450a10 — candidate (byte at +0x13)
- 00450a20 — candidate (byte at +0x05)
- 00450a30 — candidate (global karma-scale table getter; table constants read from binary: 1000.0, 2.0, 1.0, 0.5, 0.0; index >= 5 -> 0.0)
- 00450a50 — candidate (byte at +0x06)
- 00450a60 — candidate (byte at +0x07)
- 00450a70 — candidate (dword at +0x0c masked test)
- 00450a80 — SKIP this slice (tail-call into the unported package-list copy; deferred)
- 00450b40 / 00450b70 / 00450ba0 — SKIP this slice (global-flag gate / two-step receiver chains; deferred for slice size)
- 00450ce0 / 00450d00 / 00450d70 / 00450de0 / 00450e10 — SKIP this slice (gated on the global save/load stream — NEXT12 save-stream exclusion precedent; 00450de0/00450e10 are the context variants and stay with that set)
- 00450eb0 / 00450f10 / 00450f40 / 00450f70 / 00450fa0 / 00450fd0 — SKIP this slice (outer-offset notify setters; deferred for slice size)
- Standing exclusions re-affirmed, not taken: door/animation host chains (0044dc70/0044df30/0044e010/0044e120/0044e380/0044e430), 0044d020, 0044d910, 00449210 (DECIDED-BY-OWNER-(c) — closed), 0044f2e0 (global player chain), diagnostics-sink rows 00457e80/00458ea0/00459180/00459780/00459900/0045a740 + dependents 00458000/004580b0, 00447550 + dependents, intrusive node-surgery family, spell-list family 0045aa10–0045b6e0, NEXT12 host-runtime/save-stream/hash-map exclusion sets, NEXT14 stopped families, already-合格 rows, 現代化層 rows.

## Slice choice (recorded BEFORE writing code; binary arbitration follows)
28 rows: 0044e680, 0044eac0, 0044f1c0, 0044f2a0, 0044f380, 0044f3e0, 0044f490, 0044f540, 0044f550, 0044f560, 0044f570, 0044f580, 0044f590, 0044f5a0, 0044f5d0, 0044f5e0, 0044f600, 0044f6a0, 0044f6f0, 0044f730, 0044fc00, 00450a00, 00450a10, 00450a20, 00450a30, 00450a50, 00450a60, 00450a70.
Port target: new module crates/fo3_esm/src/actor_flags.rs + lib.rs registration.

## Binary arbitration (own objdump of VM Fallout3.exe)
- 0044f540–0044f5a0 CONFIRMED: dword at +4, shr by 20/21/28/29/22/23, &1. 0044f580: test dword +4, 0x80000000, setne (bit 31).
- 0044f5d0 CONFIRMED: word at +0x1a >> 15 & 1. 0044f5e0 CONFIRMED: word at +0x1a |= 0x8000 / &= 0x7fff.
- 0044f600 CONFIRMED (binary over trace): form pointer at +0x24 (not +0); type byte at form+4; (type - 44) unsigned <= 1.
- 0044f6a0 CONFIRMED: list head embedded at +0x2c (item at node+0, next at node+4); entry record pointer at entry+0; when the check flag is set, entries whose record flag dword (+0x34) bit 3 is set are skipped; match returns the sign-extended byte at entry+4; no match -> -1.
- 0044f6f0 CONFIRMED: list at +0x2c; has-items = head item or head next non-null; each present item's inner record flag dword (+0x34) bit 1 clear -> result false.
- 0044f730 CONFIRMED: combined = this - 0x30; value stored at combined+0x34; if combined non-null, tail-call its virtual slot +0x48 with argument 2.
- 0044fc00 CONFIRMED: list at +0x2c; item key dword at item+0 compared.
- 0044e680 CONFIRMED: fields at +4/+8 resolved in order; file source computed once from the owner (owner ? owner source call (-1) : 0) BEFORE the first field, and only when the first field is non-zero (binary: source call sits inside the first field's non-zero path; second field reuses it). Failure reports (strings read from the binary): field +4 "pickup sound": named `MASTERFILE: Unable to find pickup sound (%08X) for owner object "%s".`, unnamed `MASTERFILE: Unable to find pickup sound  (%08X) for owner object (%08X).` (double space), no owner `MASTERFILE: Unable to find pickup sound  (%08X) for unknown owner.`; field +8 "putdown sound": same three shapes with "putdown sound".
- 0044eac0 CONFIRMED: field at +4; owner null -> no fixup call at all (id unchanged). Failure reports: `MASTERFILE: Unable to find Actor Effect (%08X) on owner object "%s".` / `... on owner object (%08X).` / `... on unknown owner.`. Then: resolved item's type call (through its +0x18 chain, virtual slot +0x18) == 6 and owner present and the compatibility call returns false -> report `MASTERFILE: Enchanting (%08X) '%s' has invalid effect trigger type or effect for object (%08X) '%s'.` (item id, item name, owner id, owner name) and the field is zeroed.
- 0044f1c0 CONFIRMED: chunk block at +4 (0x18 bytes); global byte-swap flag non-zero -> swap the block before and after the chunk write; chunk write tag 0x53424341, size 0x18; then chunk-value writes for the references at +0x1c/+0x20/+0x24 (form ID at referenced form +0x0c) with tags 0x4d414e49 / 0x4b435456 / 0x544c5054, skipping missing references.
- 0044f2a0 CONFIRMED: mask out-param starts at 0xffff unconditionally; per entry: virtual slot +0xf8 pass flag false -> return that entry; else mask &= word at entry+0x4a; next pointer at entry+0x54; end of chain -> return null.
- 0044f380 CONFIRMED (x87 compare order worked through instruction by instruction): value <= -750 -> 4; -750 < value <= -250 -> 2; -250 < value < 250 -> 1; 250 <= value < 750 -> 0; value >= 750 -> 3; NaN -> 1. Threshold constants read from the binary data: -750.0, -250.0, 250.0, 750.0.
- 0044f3e0 CONFIRMED: actor null -> fallback. Level = actor level call result (unsigned short) minus 1, clamped to [0, 29]. Skill value = the actor value-container call (index 0x17) converted through fild/fstp (i32 -> f32). Rank = 0044f380 of it; rank > 2 folds: 3 -> 0, 4 -> 2. Table index = rank * 30 + level; entry null or its text pointer (at entry +4) null -> fallback, which is the empty string at the binary's fallback address.
- 0044f490 CONFIRMED: context flag = bit 1 of the dword at context+0x17 (the trace's GetFlag); when set, the context read fills 24 bytes at this+4.
- 00450a00/a10/a20/a50/a60 CONFIRMED: bytes at +0x12/+0x13/+0x05/+0x06/+0x07.
- 00450a30 CONFIRMED: unsigned index >= 5 -> 0.0f; else the global table entry. Table initial values read from the binary (the one-time init copies them from read-only data): [1000.0, 2.0, 1.0, 0.5, 0.0].
- 00450a70 CONFIRMED: (dword at +0x0c & mask) != 0.

## Final report (2026-12-05)
- DONE: final commit be6681fb14b2dd6137c6ec65766812223b612fa1 on port/s2-w01 (parent 269506f NEXT16, local only, no push). New crates/fo3_esm/src/actor_flags.rs + lib.rs +1 registration line; diff stat 1095 insertions, 0 deletions. Commit history: 0c65a81 (first landing; VM check failed on a missing lifetime in rank_title) -> be6681f (lifetime fix only, amended in place while still local-only).
- Hash verification: installed actor_flags.rs SHA-256 matched the VM original before commit (04523c70..., after the lifetime fix 924d0512...); the verification tar of commit be6681f (SHA-256 a9443cb30c738de6b2011252cd4e41ec8769f585e08b5643a157a6125576a915) matched the PC-computed hash, and the extracted module is byte-identical to the VM original modulo CRLF.
- VM verification (git archive of be6681f, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next17/verify-target, cargo/rustc 1.99.1): cargo check -p fo3_esm PASS (0 errors; 2 warnings, both pre-existing in untouched records/image_space.rs and records/dial.rs; none in the new file). FULL cargo test -p fo3_esm: lib binary 158 passed / 0 failed (NEXT16's 139 + 19 new); all integration test binaries pass (9+1+6+8+5+6+2). No PC build/test run by this lane.
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.
- Rows NOT flipped — pending independent re-audit + PC batch.

## Rows implemented (28 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 0044e680 | DualSoundComponent::resolve (DualSoundResolveHost seam; source fetched once inside the first field's non-zero path; six report variants with the binary's exact format strings, incl. the double-space unnamed/unknown variants) |
| 0044eac0 | ActorEffectComponent::resolve (ActorEffectResolveHost seam; no fixup without an owner; type-6 + compatibility check clears the field after the Enchanting report) |
| 0044f1c0 | ChunkSaveComponent::save (byte-swap flag as bool; reuses the ported ChunkSwapBlock swap; chunk tag 0x53424341, value tags 0x4d414e49/0x4b435456/0x544c5054) |
| 0044f2a0 | first_failing_entry (entries as ScanEntry slice; mask out starts 0xffff, AND-accumulates passing entries' words at +0x4a) |
| 0044f380 | karma_band (thresholds -750/-250/250/750 from binary data; bands 4/2/1/0/3; NaN -> 1) |
| 0044f3e0 | rank_title (level-1 clamped 0..=29; skill i32 -> f32; band folds 3->0, 4->2; table as seam slice; empty-string fallback) |
| 0044f490 | ContextLoadBlock::load_from_context (context flag as bool, read as closure seam; 24 bytes at +4) |
| 0044f540 | FormFlagBits::bit_20_set |
| 0044f550 | FormFlagBits::bit_21_set |
| 0044f560 | FormFlagBits::bit_28_set |
| 0044f570 | FormFlagBits::bit_29_set |
| 0044f580 | FormFlagBits::top_bit_set (bit 31, binary over the trace's bare "flag") |
| 0044f590 | FormFlagBits::bit_22_set |
| 0044f5a0 | FormFlagBits::bit_23_set |
| 0044f5d0 | TopBitWord::top_bit_set (word at +0x1a >> 15) |
| 0044f5e0 | TopBitWord::set_top_bit (0x8000 set / 0x7fff clear on the word at +0x1a) |
| 0044f600 | ReferencedFormKind::referenced_is_actor_form (form at +0x24 per binary, kind byte 44/45) |
| 0044f6a0 | KeyRecordList::find_value (list at +0x2c; empty node breaks; flag-3 skip; signed byte at entry +4; -1 on miss) |
| 0044f6f0 | InnerFlagList::all_inner_flagged (has-items = head item or successor; inner flag bit 1) |
| 0044f730 | SecondaryValueHolder::set_value (store at combined +0x34; state-change slot +0x48 as notify seam, argument 2) |
| 0044fc00 | KeyChainList::contains_key (list at +0x2c; key dword at item +0) |
| 00450a00 | AiFormBytes::byte_at_12 |
| 00450a10 | AiFormBytes::byte_at_13 |
| 00450a20 | AiFormBytes::byte_at_05 |
| 00450a30 | karma_scale (table constants from binary data: 1000.0, 2.0, 1.0, 0.5, 0.0; index >= 5 -> 0.0) |
| 00450a50 | AiFormBytes::byte_at_06 |
| 00450a60 | AiFormBytes::byte_at_07 |
| 00450a70 | AiFormBytes::mask_matches (dword at +0x0c & mask) |

## STOPPED/SKIPPED this slice
0044f4b0 (global singleton), 0044f520 (現代化層), 0044f620 (TLS global + factory chain), 0044fb70 (global player chain), 0044fd40 (singleton + global change-flag objects), 0044ff00/00450030/00450210 (actor-base copy/differs/resolve triad — deferred for slice size), 00450980 (settings defaults + one-time global table init), 00450a80 (tail-call into unported package-list copy — deferred), 00450b40/00450b70/00450ba0 (global-flag gate / receiver chains — deferred for slice size), 00450ce0/00450d00/00450d70/00450de0/00450e10 (global save/load stream set — NEXT12 precedent), 00450eb0/00450f10/00450f40/00450f70/00450fa0/00450fd0 (outer-offset notify setters — deferred for slice size), plus all standing exclusions listed in the candidate section.

## Seams / modelled points (for the re-audit lane)
1. 0044e680/0044eac0 follow NEXT16's ported resolve pattern: owner file source, in-place ID fixup, registry lookup + cast combined into one host result (0 on failure), diagnostics sink receiving the fully formatted message; all format strings read from the binary bytes (note the pickup/putdown unnamed and unknown variants carry TWO spaces before the ID; the named variant and all Actor Effect variants carry one).
2. 0044e680: the file source is fetched only inside the first field's non-zero path (binary order, over the trace's unconditional fetch); the second field reuses it, so a zero first field means the second fixup runs with source 0.
3. 0044eac0: with no owner there is no fixup call at all; the enchantment check reads the resolved item's type through its +0x18 chain (host seam effect_type), and the compatibility call is item-side with the owner as argument.
4. 0044f1c0: the global byte-swap flag is a bool parameter; the block reuses the already-ported ChunkSwapBlock (NEXT16) so the swap field layout has a single home.
5. 0044f2a0: the entries' virtual pass check (slot +0xf8) and next pointers (+0x54) are modelled as a slice of ScanEntry { passes, mask_word }; the return is the failing entry's index.
6. 0044f3e0: the actor's level call and value-container call (index 0x17) are modelled as the (u16, i32) actor input; the global rank table is a seam slice of ninety title slots; the fallback is the binary's empty string.
7. 0044f490: the context flag (bit 1 of the dword at context +0x17) is a bool parameter and the context read is a closure seam filling the 24-byte block.
8. 0044f6a0/0044f6f0/0044fc00: the three embedded lists at +0x2c belong to different canon classes and are modelled as three separate node-slice types, keeping each row's node semantics (empty node breaks the key-record search; the key chain skips empty nodes; the inner-flag list's has-items reads the head node plus successor presence).
9. 0044f730: the combined object's state-change virtual (slot +0x48) is an optional notify closure called with argument 2 after the store; the binary's combined-null check is degenerate (this - 0x30) and is modelled by the closure's presence.
10. 00450a30: the global table is carried as the constant KARMA_SCALE_TABLE with the values the binary's one-time init copies from read-only data.
