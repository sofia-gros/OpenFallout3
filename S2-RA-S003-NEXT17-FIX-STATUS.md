# S2-RA-S003-NEXT17-FIX re-audit status — COMPLETE

- VM-only independent re-audit of the 0044e680 fix, scoped to that row only. No ledger flips, no PC builds/tests.
- Fix commit verified on PC: 1e5326ca55e5f505ad8014971f972ec9acf22f94 on port/s2-w01 (parent 3d9753bd433bd525d830b89be1387a9ed5874f91), HEAD + clean tree.
- Code obtained INDEPENDENTLY: PC `git archive` of 1e5326c and of parent 3d9753b (crates/fo3_esm/src/actor_flags.rs each) → single tars at A:\tmp\ra-next17fix.tar / ra-next17fix-parent.tar; PC SHA-256 3f89e47ab15fd0808ee2a90cc4a49836dbcd655c3516287d92dbf73846d921a8 / 0bbd3cf8be672491b0c654eb3df4e4b9e9a27e0e6f1be8ab82d517cf326358bf; scp (inline quoted options) → VM sha256sum matched exactly before extracting. Scratch: ~/workspace/openfallout3/ra-next17-fix/.
- Canon re-derived independently from the VM copy of Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5) with objdump. No tool result was flagged.

## Confinement (parent 3d9753b → fix 1e5326c, actor_flags.rs)

Full-file diff = 3 hunks only, +44/−11: (1) `DualSoundComponent::resolve` doc comment + body — entry source fetch; (2) one comment inside the existing owner=None test; (3) one new test appended after it. Everything else in the file is byte-identical. Change confined to resolve + its tests, as claimed.

## Canon re-derivation — 0044e680 (binary arbitrates)

- 44e682: owner arg → ebx. 44e686 `test ebx,ebx`; `je 44e6a2` skips the call when owner is null.
- 44e695–44e699: `push $0xffffffff` (−1); ecx = owner; `call 0x455470`; result → edi. Owner null → `xor edi,edi` (source 0). This block runs BEFORE any field test.
- 44e6a4: first field test is on the +4 value (copied to stack at 44e68b–44e68f, before the source call even). Non-zero → fixup `call 0x454a40` (&id, edi) at 44e6b5, lookup `call 0x455190` + cast `call 0xc0050a`, result stored to +4 at 44e6e3 even on failure; failure (result 0) → pickup report (named 0xdbb8b0 / unnamed 0xdbb860 / unknown 0xdbb818, formats byte-verified in the NEXT17 RA).
- 44e742: second field at +8, same shape — fixup at 44e757 with the SAME edi, lookup + cast, store to +8 at 44e785 even on failure, putdown report on failure (0xdbb7d0 / 0xdbb780 / 0xdbb738).
- Call order: source(−1) → [pickup fixup → pickup lookup] → [putdown fixup → putdown lookup]. Source fetched exactly once, gated only on owner presence — including when both fields are zero.

## Element-by-element — fixed port vs canon

- Entry fetch gated only on `owner.is_some()` → `host.owner_source(owner)`, else 0: MATCHES (44e686–44e6a2). Placed before both field tests: MATCHES.
- −1 argument: carried inside the host seam (`owner_source` documented as called with the "any file" selector), the same seam shape the NEXT17 RA judged non-blocking; the resolve body's observable element — one call, owner as receiver, at entry — is exact.
- Pickup (+4) then putdown (+8), in order, each: skip when zero; fixup against the entry source; lookup+cast; store result even on failure; report with the fixed-up ID on failure: ALL MATCH (unchanged by the fix, re-verified against 44e6a4–44e7ee).
- Divergence case pickup==0 / putdown!=0 / owner present: putdown fixup now receives the owner's real source (edi), not 0: FIXED.
- Both-fields-zero with owner: canon still calls the getter once; the fixed port does too (entry fetch is unconditional on owner presence): MATCHES.

## Test judgements

- NEW `dual_sound_resolve_zero_first_with_owner_uses_owner_source` — CANON-DERIVED: scenario is exactly the canon divergence case (pickup 0, putdown 0x200, owner Some(0x77)). Assertions: source_calls == [Some(0x77)] (exactly one fetch, owner passed), fixup_sources == [0x5eed] (the fetched source — i.e. fetch preceded and fed the putdown fixup), lookups == [0x201], putdown stored 0 on lookup failure, named-owner putdown report with single space + quoted name (exe format 0xdbb7d0 shape). The buggy code would produce source_calls == [] and fixup_sources == [0], so the test genuinely discriminates canon from the old implementation — not implementation-derived.
- Existing `dual_sound_resolve_unknown_owner_and_zero_first` (owner=None): assertions unchanged and still coincide with canon — ebx null → no getter call, source 0, putdown fixup receives 0, unknown-owner report with double space (0xdbb738 shape). The corrected comment now attributes source-zero to the absent owner, which is the canon reason (44e686 gate). Correct.
- Existing `dual_sound_resolve_reports_named_owner` untouched by the diff and consistent (one fetch, both fixups on the owner's source).

## Naming grep

Zero matches in the diff for decompiler identifiers (FUN_/DAT_/Cls_/GlobalObject) or canon addresses (0044…/0045…/0xdb…/0xf4…); zero decompiler identifiers in the whole fixed file.

## Verdict

**0044e680 — PASS.** The one element RA-NEXT17 rejected (source-fetch gating/placement) is fixed exactly as canon requires, the change is confined to resolve + its tests, and the corrected/new tests are canon-derived. This row is flip-ready on this fix's evidence. (The other 27 NEXT17 rows are out of scope here; they were flipped via BATCH-NEXT17.)
