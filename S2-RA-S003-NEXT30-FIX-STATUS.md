# S2-RA-S003-NEXT30-FIX — Scoped independent re-audit (NEXT30-FIX commit ce22b15)

Lane: S2-RA-S003-NEXT30-FIX (VM, read-only, no ledger/code edits, no flips)
Commit audited: ce22b15bdf59ca7869d677bae248c7cd14c82005 on PC A:\Project\openfo3-s2-w01, branch port/s2-w01, parent f52db915dc05d51f049e2f4267d9593038151408 (git log verified: ce22b15 -> f52db91 -> 95fe586)
Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 VERIFIED. Own capstone 5.0.7 disassembly.
Committed file fetched via git show: crates/fo3_esm/src/tagged_holders.rs, CRLF-normalized SHA-256 fec081c1b7843b0103fd8ba76c09c9176b613efeb1f7ed99d19b2754ee597382 (raw == normalized, LF-only).

## Diff scope — VERIFIED
- git show --stat / --numstat for ce22b15: ONLY crates/fo3_esm/src/tagged_holders.rs, +32/-14 (matches fix-record claim exactly).
- git diff --name-only f52db91..ce22b15: that single file only => all OTHER files byte-identical to f52db91. NEXT31 files untouched.
- 6 hunks, all confined to: ScaleEntry.value type + scale_references amount line + its doc, AttachOwner::ensure_object register line + its doc, and the two corresponding tests. Nothing outside the two fixed elements + their tests.
- Naming grep on 32 added lines: ZERO FUN_/DAT_/Cls_/GlobalObjectO2, ZERO canon addresses / hex addresses in port code or tests (large decimal literals are the pinned test values 4_294_967_294 / 16_777_217 / result floats, not addresses).

## Row 1: 0044b540 scale_references (amount element) — PASS
Canon re-verified in exe by me:
- 44b583 mov ebp,[esi+8] (entry +8 dword); gates shr/test bit 11 (44b5cc-44b5d7) then bit 5 (44b5dd-44b5e2) — unchanged, already PASS in RA-NEXT30, not re-audited.
- 44b5e8 test ebp,ebp; 44b5ea mov [esp+0xc],ebp; 44b5ee fild dword [esp+0xc] (SIGNED load); 44b5f2 jge 44b5fa; 44b5f4 fadd dword [0xdb5744]. Constant bytes at VA 0xdb5744 (file off 0x9b4144) = 00 00 80 4f = f32 4294967296.0 = 2^32 VERIFIED from exe bytes. Net effect: UNSIGNED conversion of the dword.
- 44b601 fmul dword [esp+0x10] (f32 scale) in x87 extended precision; 44b605 fstp dword [esp+0xc] — SINGLE final rounding to f32.
Port (line 2107, 2143): `pub value: u32` and `let amount = (f64::from(entry.value) * f64::from(scale)) as f32;` — u32->f64 exact, f32 scale->f64 exact, one final `as f32` rounding. Matches canon trace and the brief-prescribed fix exactly.
Pinned test values re-derived numerically by me (f64 product + single f32 rounding):
- 4294967294 x 0.5 -> 2147483648.0 VERIFIED (exact product 2147483647 rounds to nearest f32 2147483648.0). Test asserts 2_147_483_648.0 in both pair/flagged (mode 1) and manager (mode 2) routes. Old signed code gave -1.0.
- 16777217 x 3.0 -> 50331652.0 VERIFIED (exact 50331651 rounds up to f32 50331652.0). Test asserts 50_331_652.0. Old double-rounding code (value as f32 first) gave 50331648.0 — reproduced by me.
Element verdict: PASS (amount element only; rest of row was PASS in RA-NEXT30 and diff touched none of it).

## Row 2: 0044bc90 AttachOwner::ensure_object (register gating) — PASS
Canon re-verified in exe by me:
- 44bcb6-44bcbb data [esi+4] null -> je 44bd6d return; 44bcc1 cmp [eax+0x10],0 jne 44bd5a (pre-held skips to tail).
- Empty-slot branch: 44bccb push 0x28 / call 0x86b930 (alloc); 44bcdd state word 0; 44bce5 je 44bcf2 on alloc failure -> 44bcf2 xor eax,eax (null, ctor 0xaa5160 at 44bceb SKIPPED); success path ctor with push 5 at 44bce7.
- Assign: 44bcf4 mov ecx,[esi+4]; push eax; add ecx,0x10; call 0xade450 (assign into slot at data+0x10).
- Register UNCONDITIONAL: immediately after assign, no branch intervenes — 44bd08 mov eax,[esi+4]; 44bd0b mov ecx,[eax+0x10] (STORED object, null on failure); 44bd0e mov edx,[esp+0x24] (arg); push ecx; push 5; push edx; mov ecx,esi; 44bd18 call 0x44a6e0. Register therefore runs with the stored (possibly null) object on alloc failure too, BEFORE the inner-pointer check at 44bd20+.
Port (line 2214-2216): inside `if data.object.is_none()`: `data.object = create(); register(arg, 5, data.object.map_or(0, |object| object.id));` — register is NOT gated on Some; failed creation registers identity 0. Order create->assign->register->clear-check matches canon. AttachObject is Copy, map_or does not consume the slot.
Corrected gating test (lines 5224-5234) VERIFIED as discriminating: registered Cell init (0,0,0), create returns None, ensure_object(1,...) -> asserts registered.get()==(1,5,0) (distinguishes a call from no call, since (1,5,0)!=(0,0,0)), asserts slot object==None (stays empty), use_count==0 (no increment — port tail at 2227 increments only if object.is_some(), matching canon tail). Reused release closure from prior block is the recording one, not a panic closure.
Element verdict: PASS (register-gating element only; rest of row was PASS in RA-NEXT30 and diff touched none of it).

## Summary
2 PASS / 0 FAIL for the two fixed elements. Both rows are now clear to flip (flip itself is NOT done by this lane). No ledger edits, no code edits, no flips by this lane.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-next30-fix/ (diff.txt, tagged_holders_ce22.rs, bytes_*.bin).
