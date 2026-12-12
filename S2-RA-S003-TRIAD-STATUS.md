# S2-RA-S003-TRIAD — independent element re-audit of the actor-base triad (VM lane)

- Lane: S2-RA-S003-TRIAD, 2026-12-05. VM-only re-audit; NO PC builds/tests run; ledger NOT flipped by this lane.
- OWNER PRE-AUTHORIZATION noted (standing 2026-11-26 + order 2026-12-04 23:33): git on the project's PC worktrees via the SSH helper is pre-authorized; local commits only, no pushes (none made — this lane made no commits at all). No tool result was flagged during this lane.

## Code obtained independently (not from any prior lane's scratch)
- PC `A:\Project\openfo3-s2-w01`: HEAD = 3d9753b (NEXT18). `git log -- crates/fo3_esm/src/actor_base_data.rs` shows the file was last touched by 1aa1871 (S003 TESActorBaseData family), i.e. it is present and unchanged in the 3d9753b tree.
- `git archive --format=tar 3d9753b crates/fo3_esm/src/actor_base_data.rs crates/fo3_esm/src/lib.rs` staged on the PC, SHA-256 computed on PC = `5e297e0c5606fbd827e212044882198e9a392c57c27ecc7d360c83bec9566676`; scp'd (inline quoted options) to `~/workspace/s2-ra-s003-triad/`; VM SHA-256 = identical `5e297e0c…6676` verified BEFORE extracting. Extracted file: 853 lines; lib.rs registers `pub mod actor_base_data;`.
- Binary arbitrated on the VM copy of Fallout3.exe, MD5 `cca1519163124089e768cfe336c416a5` (matches brief). All disassembly below is my own objdump of that exe; all constants/strings read from its bytes by VA.

## Getter identity — binary-proven (settles claims (a) and (b))
The component vtable (in .rdata, copy at slot +0x0c, differs at +0x10) gives the three source-object virtual slots used by copy/differs:
- slot +0x60 → 0x830d20: `mov 0x8(%ecx),%ax; ret` — the level getter; returns the word at +8 exactly.
- slot +0x64 → 0x44f5c0: `flds 0x14(%ecx); ret` — the karma getter; returns the float at +0x14 exactly.
- slot +0x68 → 0x4c0140: `mov 0x20(%ecx),%eax; ret` — the voice-type getter; returns the dword at +0x20 exactly.

Re-derived claims:
- (a) CONFIRMED with a correction to the paraphrase: differs (00450030) DOES call slot +0x64 on both objects (0x450086–0x4500a6, double compare via fstp/fcomp) — it is a genuine GetKarma comparison in differs itself; and the same getter's value is what copy (0044ff00, 0x44ff5e–0x44ff6d) feeds to the karma setter 0x44f890. The setter itself disassembled: stores to +0x14, clamps against exe floats [0xf4a200]=1000.0 / [0xf4a1f4]=−1000.0, then notifies the owner (this−0x30) through slot +0x48 with argument 2. Rust `set_karma` (store, clamp [−1000,1000], notify 2) matches exactly. Because the getter is proven to return the +0x14 field verbatim, Rust comparing/copying the `karma` field directly is element-identical.
- (b) CONFIRMED: slot +0x68 is the voice-type getter (returns +0x20). The ledger trace's "GetTemplateValue" label for it is a TRACE ERROR; NEXT18's correction stands. Rust `voice_type_value()` returns the +0x20 field — identical.

## Row 0044ff00 — copy_from — PASS
Binary order (this = component, owner = this−0x30, notify = owner slot +0x48, arg 2, only when owner non-null), re-derived instruction by instruction:
cast-fail → return; flags dword +4 (store, notify); word +8 ← source slot +0x60 (notify); karma ← source slot +0x64 → setter 0x44f890 (clamp + notify inside); words +0x0a, +0x0c, +0x0e, +0x10, +0x12, +0x18 (each store, notify); call 0x44fc90 (faction copy: disassembled — clears this list via 0x44fc30, then appends copies of the source list at +0x2c in list order, 8-byte entries faction dword + rank byte); dword +0x1c (death item, no notify); voice +0x20 ← source slot +0x68 (no notify); dword +0x24 (template form, no notify); word +0x1a (template flags, no notify, LAST).
Rust `copy_from` reproduces this exactly: same field set, same order, notify after each of the same stores (karma's notify inside `set_karma`), faction copy at the same position, and the four un-notified tail assignments in the same order (death item, voice, template form, template flags).

## Row 00450030 — differs_from — PASS
Binary comparison set/order: cast-fail → true; flags +4; level via slot +0x60 on BOTH objects; karma via slot +0x64 on BOTH (double compare); words +0x0a, +0x0c, +0x0e, +0x10; dword +0x1c (death item — between the +0x10 and +0x12 words, exactly where Rust puts it); words +0x12, +0x18; faction count via 0x49fa20 on both lists at +0x2c compared first, then per-entry cross-check: for each entry of this list, scan the other list for the same faction dword and compare its rank byte (signed) against this entry's rank, −1 when absent; voice via slot +0x68 on both; dword +0x24 (template form); word +0x1a (template flags) last (result = setne on that final compare).
Rust `differs_from` matches element-for-element: None → true, same order, `factions.len()` count first, then `other.faction_rank(entry.faction) != entry.rank` (faction_rank = first-match scan, −1 when absent — same semantics as the binary's inner scan).

## Row 00450210 — resolve — PASS
Binary dispatch re-derived:
- file = owner ? owner->0x455470(−1) : 0 (Rust: `owner.file_token` — data seam, see below).
- Faction loop over the intrusive list at +0x2c: entry with faction == 0 → RemoveHead (unlink/free, re-examine same slot); faction != 0 → fixup 0x454a40(&id, file), lookup 0x455190(id), dynamic_cast to TESFaction; success → store + advance; failure → RemoveHead. Rust index loop with `Vec::remove` on failure/zero and replace+advance on success is the same observable sequence.
- Voice +0x20: if non-zero, fixup + lookup + cast to BGSVoiceType, store result (0 on failure), NO report. Rust identical.
- Death item +0x1c: if non-zero, fixup + lookup + cast to TESLevItem, store; on failure report with format string read from exe bytes at 0xdbbd08 (below), args (fixed id, owner formID at owner+0x0c, owner editor name via owner slot +0x130). Rust identical (arg order fixed, form_id, editor_name).
- Template form +0x24: if non-zero, fixup + lookup 0x455190 with NO dynamic cast, store; on failure report string at 0xdbbcb8, same arg shape. Rust identical.
- Gate: if template_form != 0 && (word +0x1a & 1) → return. Rust identical (`template_flags & 1`).
- Karma tail (claim (c) CONFIRMED in full): field = float at +0x14 (all tail loads/stores are `0x14(%ebp)`). Global validation state at 0xf4a640, initial value read from exe bytes = −1. If −1: for i in 0..5, karma_level_of(table[i]) must equal i, else broken. karma_level_of (0x44f380) disassembled and checked against Rust `karma_level_of`: default 1; karma ≤ −250 → (karma ≤ −750 ? 4 : 2); karma ≥ 250 → (karma ≥ 750 ? 3 : 0) — matches, boundaries included. Sound → state = 0, return. Broken → state = 1 and spans stored to globals: 0x106db98 = [0xf4a1e8]−[0xf4a1d0] = 750−250; 0x106db94 = [0xf4a1d0]−[0xf4a1c4] = 250−(−250); 0x106db90 = [0xf4a1dc]−[0xf4a1c4] = −750−(−250) — Rust `span_above_high / span_high_to_low / span_lowest_to_low` assignments are exactly these (threshold constants read from exe bytes: −250, 250, −750, 750). If state != −1 and != 1 → return. Broken/fixup path then runs IN THE SAME CALL (fall-through), as in Rust.
- Fixup chain order and results (binary): near(karma, table[1]) → karma = 250 − span_high_to_low×0.5; near(karma, table[0]) → 250 + span_above_high×0.5; near(karma, table[2]) → −250 + span_lowest_to_low×0.5; float-near 0x408df0(karma, table[3], eps) → 750 + 100; float-near(karma, table[4], eps) → −750 − 100; else report "Invalid karma value found. Unable to fix." Rust chain is identical in order, operands and results (THRESHOLD_HIGH − span×0.5, THRESHOLD_HIGH + span×0.5, THRESHOLD_LOW + span×0.5, THRESHOLD_HIGHEST + 100, THRESHOLD_LOWEST − 100, else report).
- Constants read from exe bytes: karma table at 0xf4a008 = [500.0, 0.0, −500.0, 900.0, −900.0] (f32) = Rust `KARMA_LEVEL_VALUES` exactly. Tolerance: f64 at 0xdbbcb0 = bytes `000000e04d62503f` = 0.0010000000474974513 (the f32 0.001 promoted), used by the three inline near tests; eps f32 at 0xdb7df0 = bytes `6f12833a` = 0.001f32, passed to 0x408df0 for the last two tests; multiplier f64 at 0xdb7de8 = 0.5; addend f64 at 0xdba730 = 100.0. Rust uses 0.001 for both near kinds — matches (see seam 4 for the arithmetic-precision note). 0x408df0 disassembled: eps < 0 → false; else |a−b| < eps strict — Rust `float_near` identical.
- Report strings byte-exact from exe bytes:
  - 0xdbbd08: `MASTERFILE: Unable to find death item (%08X) on ActorBase (%08X) '%s'.`
  - 0xdbbcb8: `MASTERFILE: Unable to find template form (%08X) on ActorBase (%08X) '%s'.`
  - 0xdbbc80: `Invalid karma value found. Unable to fix.`
  Rust format strings in `resolve` match byte-for-byte (with `{:08X}` / `'{}'` rendering of the same three arguments).

## Naming check
grep of the extracted actor_base_data.rs for decompiler identifiers (FUN_…, DAT_…, Cls_…, GlobalObject…) and canon addresses (0044…/0045…/0x00……, f3blk, f3staging): ZERO matches. Code/comments use descriptive names only.

## Seam judgements (all NON-BLOCKING)
1. Change notification (copy_from / set_karma): the binary calls the owner slot +0x48 with 2 only when the owner pointer (this−0x30) is non-null; Rust calls the `mark_changed` closure unconditionally. The closure IS the owner seam — a caller with no owner supplies a no-op. Same modelling as the landed NEXT17/NEXT18 notify seams. NON-BLOCKING.
2. Resolve lookups: the binary pairs lookup 0x455190 with a per-target dynamic_cast (TESFaction / BGSVoiceType / TESLevItem; template form has NO cast). Rust routes all four through the single `lookup_form` closure (plus `fixup_id` for 0x454a40, whose in/out id parameter matches: the fixed id is what gets looked up, stored, and reported). Type-cast failure and lookup failure are indistinguishable at this function's boundary (both yield 0/remove). NON-BLOCKING.
3. Resolve owner: the binary dereferences owner unconditionally in the two report paths (owner == null there is a null dereference in the original — undefined behaviour, out of scope per the owner's 2026-12-05 UB ruling), and reads the file token via owner->0x455470(−1) (0 when owner is null). Rust reports only when `owner` is `Some` and takes `file_token` as data. Diverges only where the original is undefined. NON-BLOCKING.
4. Karma near arithmetic: the binary's inline near tests compute the difference in x87 precision and compare against the f64 0.0010000000474974513; Rust `karma_near` computes in f32 against 0.001f32. For near-equal f32 operands the f32 subtraction is exact (Sterbenz), and the compared threshold is the same real number, so the outcomes coincide on every reachable input; likewise the differs karma compare (binary: getters compared as doubles; Rust: f32 `!=`) — f32→f64 conversion is exact and NaN reports "differs" on both sides. NON-BLOCKING.
5. Karma one-time state: the binary's globals (state −1 in exe data, spans in BSS) are modelled as the explicit `KarmaFixupState` parameter, default −1 / 0.0 spans matching the exe's initial bytes. Sharing one state across calls is the caller's obligation, exactly as the NEXT18 candidate note prescribed. NON-BLOCKING.
6. Faction list modelled as `Vec` (count = length; rank lookup = first-match linear scan; resolve removal = Vec::remove preserving order) — the binary's intrusive list at +0x2c has the same observable semantics in all three functions. NON-BLOCKING (standing list-modelling precedent).

No BLOCKING seams found.

## Counts and flip-ready list
- Rows re-audited: 3 (0044ff00, 00450030, 00450210). PASS: 3. NOT-PASS: 0.
- Trace errors confirmed against the binary: 2 — (1) the copy trace's "GetSpeedMult" label for slot +0x64: the slot is the karma getter (0x44f5c0, returns +0x14), and 0x44f890 is the karma setter; (2) the differs trace's "GetTemplateValue" label for slot +0x68: the slot is the voice-type getter (0x4c0140, returns +0x20). Slot +0x60 (0x830d20, returns +8) is the level getter, consistent with the traces' "GetLevel" use, and slot +0x64 is used consistently as the karma getter in both copy and differs.
- Flip-ready VA list (fully proven, ready for the coordinator's ledger flip): **0044ff00, 00450030, 00450210**.
- This lane did NOT flip the ledger, did NOT run any PC build/test, and made no commits.
