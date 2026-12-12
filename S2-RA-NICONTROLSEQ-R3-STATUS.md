# S2-RA-NICONTROLSEQ-R3 status — scoped re-audit of NICONTROLSEQ-FIX4 @ 5b66890 (w19, port/s2-w19)

- Lane: S2-RA-NICONTROLSEQ-R3 (VM re-audit only — NO builds/tests run in this lane, no flips made here).
- Scope: ONLY the element flagged by S2-RA-NICONTROLSEQ-R2 — transition helper row 008aee80, default-duration branch — as changed by commit 5b66890 (FIX4, stacked on 0e2fde9). R2's other verdicts (ctor row 008ac9e0 PASS; helper last_time element PASS) stand and are out of scope except to confirm FIX4 touched nothing else (check d).
- All binary evidence below was re-derived in THIS lane from the VM copy of Fallout3.exe (~/workspace/openfallout3/playercam-work/Fallout3.exe, SHA-256 03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107) with my own PE parser / scans / objdump runs — NOT taken from the FIX4 or R2 records. Scratch: ~/workspace/openfallout3/step2-scratch-ra-nicontrolseq-r3/ (verify.py, reloc.py, trans-r3.txt, full-disasm.txt, fix4-diff.txt).

## (a) Constant file-image value — CONFIRMED

My own hand-parsed PE section map (image base 0x00400000, 8 sections):
- Slot VA 0x00DBF91C (RVA 0x9BF91C) lies in `.rdata` (VA 0x00D9B000–0x00F4567C), file offset 0x9BE31C.
- Bytes at that offset: `17 b7 d1 38` → bit pattern **0x38D1B717** → f32 **9.999999747378752e-05** (≈0.0001). Exactly the value both the R2 record and the FIX4 record state.

## (b) No-runtime-write arbitration — CONFIRMED (my own scans)

- Section writability: `.rdata` characteristics 0x40000040 = INITIALIZED_DATA | MEM_READ; IMAGE_SCN_MEM_WRITE (0x80000000) is CLEAR — the section is not writable at runtime.
- Reference scan (raw, whole file image): the slot's little-endian VA bytes `1c f9 db 00` occur exactly **19** times, ALL in `.text`, and every occurrence is immediately preceded by bytes `d9 05` — the operand of an x87 `flds` (FLD m32real, a READ). Full objdump disassembly grep independently confirms: 19 references to 0xdbf91c, zero non-`flds` instructions (no `fst`/`fstp`/`mov`/arithmetic to that address anywhere). Any absolute-addressed write would necessarily contain those 4 VA bytes, so the raw scan is exhaustive for direct writes; the address is never materialised in any other form.
- Relocation check: my own parser walked all **461,048** `.reloc` entries — NONE targets the slot's RVA (0x9BF91C), so the loader never patches the slot's contents either.
- Reading site re-disassembled in this lane (helper 0x008aee80): 0x8aee96 `fldz`; 0x8aee98 `fcomps 0x10(%esp)` (time argument); 0x8aeea1 `jne 0x8aeead`; fall-through (argument NOT > 0): 0x8aeea3 `flds 0xdbf91c`; 0x8aeea9 `fstps 0x10(%esp)` — the constant overwrites the effective-time stack slot. (The raw scan's occurrence at VA 0x008aeea5 is exactly this instruction's operand.) Read-only use, exactly as the records describe.
- **Conclusion: no runtime code writes the slot before or after any read; the file-image value 0x38D1B717 governs.**

## (c) Port change — CONFIRMED exact value, exact branch

Verified via PC git at A:\Project\openfo3-s2-w19 @ 5b66890 (HEAD = 5b66890, parent 0e2fde9, tree clean):
- New constant (controller_sequence.rs:24): `pub const DEFAULT_TRANSITION_DURATION: f32 = f32::from_bits(0x38D1B717);` — the exact bit pattern from (a), reproduced bit-for-bit via `from_bits` (not a decimal approximation).
- Sole use (controller_sequence.rs:1310, inside `transition_to_target`, fn at :1297): `effective_time = DEFAULT_TRANSITION_DURATION;` inside `if effective_time <= 0.0 { … }` — exactly the branch the record names (canon: argument NOT > 0 → load the constant over the effective time). The branch condition and all other elements are unchanged; the old `effective_time = 0.0;` and its two-line "runtime-initialized / unproven" disclosure comment are removed.

## (d) FIX4 diff scope — CONFIRMED nothing else touched

PC `git show --stat 5b66890`: exactly **1 file** (crates/fo3_render/src/controller_sequence.rs), **+5/−3**, two hunks (the constant at the file head; the one assignment in `transition_to_target`). The diff retrieved independently in this lane is byte-identical in content to the diff printed in the FIX4 record. Nothing in the ctor (row 008ac9e0) or the helper's last_time element (R2 PASS items) is touched — those verdicts stand unaffected.

## (e) Naming grep on the diff — PASS

Added lines of 5b66890 grepped in this lane: zero FUN_ / DAT_ / Cls_ / GlobalObjectO2 tokens; the only hex literal is 0x38D1B717, which is the constant's bit-pattern VALUE (data, not an address identifier). The only new name, DEFAULT_TRANSITION_DURATION, is descriptive; comments are Japanese descriptive text. Complies with the RULES.md naming rule.

## Verdict

**PASS** — row 008aee80's default-duration element: the canon constant at 0x00DBF91C is statically 0x38D1B717 = 9.999999747378752e-05 in a non-writable section, provably never written at runtime (19/19 references are `flds` reads; zero of 461,048 relocations target it), and the port at 5b66890 now uses exactly that bit pattern, via `f32::from_bits(0x38D1B717)`, in exactly the named branch (`effective_time <= 0.0` in `transition_to_target`). No discrepancy found. The R2 flag on this element is resolved. No builds/tests run in this lane (per brief); no flip made here — row 008aee80's flip rests on the coordinator's CK/batch lanes for the w19 stack at 5b66890.

S2-RA-NICONTROLSEQ-R3 done.
