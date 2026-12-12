# S2-RA-F4-M1 — Re-audit (READ-ONLY) — COMPLETE

Lane: S2-RA-F4-M1 (VM re-audit, read-only; no code/ledger edits made)
Subject: commit 0e4f4ee30babb2729b45bbdbb0fc61fd1493f92f on port/s2-w76, base b373511
Files: crates/fo3_gamebryo_core/src/tes_form.rs, crates/fo3_esm/src/form_accessors.rs (+433/-1)

## Verdicts
- **ledger-S003 line 436 (TESForm dtor, canon 0x00455a70): PASS**
- **ledger-S015 line 299 (MagicHitEffect dtor, canon 0x006b1ea0): FAIL** — owner-slot width seam (details below)

## Evidence base (own verification)
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (p12-3-scratch/Fallout3.exe).
- Both canon dtors disassembled by me (objdump), plus head-drain 0x006c8220.
- Port diff fetched from PC worktree (git show via ssh-pc.sh); both files additionally fetched via git archive + scp (inline quoted options) and their git blob SHA-1s verified against PC ls-tree at 0e4f4ee after CRLF→LF normalisation (archive exports CRLF under autocrlf): tes_form.rs = 78c790f4853ccb772069462dba582fbee414f25c ✓, form_accessors.rs = 32d9b938120c052d78b9a3e54d272468c2ced707 ✓. Audit was performed on the verified blobs.
- Diff confined to the 2 named files ✓. Naming grep on added lines: no FUN_/DAT_/Cls_/GlobalObjectO2/?? names ✓. Only deletion in the whole diff is the form_accessors pad line (28-byte pad → 24-byte pad + named `owner`), replaced in place.

---

## Row S003:436 — TESForm dtor (0x00455a70) — PASS

Canon (my disasm): movl $0xdbd194,(%esi); call 0x4552a0; lea 0x10(%esi) → call 0x6c8220; flags@+0x08 shr 14 — if bit14 SET skip both groups; group 1: global 0x1079ca4 non-null → call 0x6dcd50(this,0), reload global, call 0x6ddfb0(this); group 2: global 0x1079858 non-null → call 0x6ce6f0(this); subl $1,0x106dd10 — jne skip, else call 0x455200; call 0x6c8220 on this+0x10 AGAIN (edi preserved). Head-drain 0x6c8220 confirmed: head {data @+0x00, next @+0x04}, recursive node drain, free via 0x86ba60, head.data zeroed last.

Port `TesFormBase::destroy(own_vtable, first_global_present, second_global_present, hooks)` — element record:
1. Vtable word @+0x00: `(base as *mut u32).write(own_vtable)` raw offset 0 ✓ (tests pass canon 0xdbd194).
2. Pre-teardown hook at 0x4552a0 position, before any drain ✓.
3. First head drain: `drain_list_head(base.add(0x10))` ✓.
4. Flags read raw @+0x08; `(flags >> 14) & 1 == 0` gate suppresses BOTH map-removal groups and nothing else (drains and counter run outside the gate) ✓. Group order inside the gate: remove_from_form_map(state, 0) [0x6dcd50 position, arg 0 ✓] then remove_from_form_map_followup [0x6ddfb0] ✓; then remove_secondary [0x6ce6f0] gated on second_global_present ✓. (Canon re-reads flags/global between groups; flags cannot change in between and presence is caller-supplied — no observable difference.)
5. Counter: `decrement_global_counter() -> bool`; counter_reached_zero hook [0x455200 position] fires ONLY when the hook reports the decrement reached zero ✓ (canon: subl/jne semantics matched).
6. SECOND drain on base+0x10, last, same address ✓.

R-1 compliance — VERIFIED from the diff: tes_form.rs hunks are pure additions (hooks struct + destroy after the Default impl; tests appended). The ctor side is byte-identical to base: `field_10: u32` / `field_14: u32` storage, the public accessors, `base.field_10 = file.effective_form_list_entry()`, and all flipped ctor tests are untouched. destroy reinterprets the pair as the head {data @+0x10, next @+0x14} only by passing the raw head address (base+0x10) to the drain hook — it never reads/writes the typed fields. ✓

Tests (+4, core): full-order trace incl. both drains on the same address (asserted base+0x10 twice), map arg == 0, vtable word written; bit-14 test asserts suppression scope exactly (events = pre_teardown, drain, counter_dec, drain — groups gone, drains/counter intact); counter nonzero → no zero hook; counter zero → zero hook in position. All trace-derived, no fixture distortion. PASS.

---

## Row S015:299 — MagicHitEffect dtor (0x006b1ea0) — FAIL

Canon (my disasm): movl $0xe0b30c,(%esi); **mov 0x18(%esi),%eax — a 32-bit load of owner**; test %eax,%eax; **movl $0,0x1c(%esi) — independent 4-byte zero of +0x1c**; if owner non-null: mov 0x40(%eax),%eax; if list non-null: call 0x421610(list, &this_local); **movl $0,0x18(%esi) — 4-byte zero of the owner slot only**; call 0x5af3a0 (base), last. Canon's owner is the 32-bit dword at +0x18, zero-extended; +0x1c is a separate dword, loaded by nobody, zeroed on its own schedule, and never part of the owner value or of the owner clear.

Port `MagicHitEffectState::destroy` — element record:
1. Vtable word @+0x00 <- own_vtable as u32 ✓ (tests pass 0xe0b30c).
2. Zero @+0x1c: present, 4-byte write ✓ — but see the owner load below.
3. Remove hook position (0x421610) and base hook last (0x5af3a0) ✓ in sequence shape.
4. **Owner load — FAIL.** Code: `let owner = (base.add(0x18) as *const *mut u8).read();` — a **pointer-width (8-byte) read** spanning +0x18..+0x1f. The value used as `owner` is the 64-bit composite `(field_0x1c << 32) | owner_dword`, NOT canon's 32-bit word. The read happens BEFORE the +0x1c zero store, so the entry value of +0x1c is captured in the composite. The implementer's disclosure is accurate; this is not a wording confusion — the code evidence above is explicit.
5. **Owner clear — FAIL (secondary).** Code: `(base.add(0x18) as *mut *mut u8).write(null_mut())` — an **8-byte store**; canon's is 4 bytes. In the port's own sequence the high half rewrites 0 over the already-zeroed +0x1c, so the isolated final bytes coincide; but any +0x1c write performed by the remove hook (canon-reachable: canon never touches +0x1c after its zero) is erased by the port's clear and preserved by canon.

### Exact diverging input classes (any entry state with field_0x1c != 0)
- **Class A — owner_dword != 0, field_0x1c != 0:** canon dereferences owner_dword (zero-extended) at +0x40 and calls the remove hook with the real list. Port dereferences the composite address (field_0x1c<<32)|owner_dword — a different, generally unmapped address: wrong list / crash. Diverges.
- **Class B — owner_dword == 0, field_0x1c != 0:** canon takes the owner-null path (no list read, no remove hook). Port's composite owner is non-null, so it dereferences address field_0x1c<<32 — crash/UB where canon does nothing. Diverges. (Empirically demonstrated: the implementer's first final test run crashed with STATUS_ACCESS_VIOLATION in exactly this class — FIN2 status records the null-owner test originally planted a nonzero dword at +0x1c.)
- Only field_0x1c == 0 at entry makes the port coincide with canon.

This is precisely the widening the F4-M2 precedent forbade: DetailedActorPathHandler's adjacent refcount dwords were kept at canon 32-bit width because widening would overlap the neighbour. Here the widening overlaps a proven, independently-zeroed field (field_0x1c, the very field the flipped accessor rows read/write), so the divergence is on a canon-reachable, accessor-proven state, not an exotic one.

### Test judgement (+3, esm)
- Full-path test: plants 0x77 at +0x1c and then writes the owner **pointer-width**, which overwrites +0x1c with the owner pointer's high half — the fixture cannot represent the canon entry state {32-bit owner, field_0x1c = 0x77}; the comment claiming a nonzero dword at +0x1c survives is misleading. The remove-hook observations it pins (+0x1c already zeroed at remove time; owner slot not yet cleared) are true of the port's sequence but are measured on the distorted fixture.
- Null-owner test: rewritten after the crash to an all-zero block, with a comment conceding "a null owner means those bytes start at zero" — i.e. the fixture **excludes the canon-reachable state {owner = 0, field_0x1c != 0}** because the production code cannot survive it. Per the audit brief, that restriction is evidence for the FAIL, not a cosmetic note.
- Null-list test: sound as far as it goes (owner present pointer-width with +0x1c = 0 — the coinciding class).
- No test exercises field_0x1c != 0 at entry in any path.

### Non-regression of flipped rows on this type
The pad split keeps size 0x20 and field_0x1c at +0x1c; `set_field_0x1c_to_zero` and all other existing bodies are untouched by the diff (single deletion = the pad line). The flipped accessor rows do not regress **as accessors** — the failure is confined to the new destroy's owner element. (Note the asymmetry: the accessors prove +0x1c is an independent dword; destroy treats it as the owner pointer's high half.)

## Fix direction (for the coordinator; not applied — read-only lane)
Read and clear the owner slot at u32 width in destroy: load the dword at +0x18 zero-extended to a pointer, test that, read list from owner+0x40, and clear with a 4-byte store at +0x18 — leaving +0x1c to its own zero store. Then restore the null-owner test's nonzero-+0x1c fixture (Class B) and add the Class A fixture (owner non-null, field_0x1c != 0, remove hook must observe the real list).

## Scratch
Audit scratch (diff + verified blobs) in ~/workspace/openfallout3/s2-ra-f4-m1-scratch/ (not a deliverable).
