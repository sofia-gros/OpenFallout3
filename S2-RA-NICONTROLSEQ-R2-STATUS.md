# S2-RA-NICONTROLSEQ-R2 status — scoped re-audit of NICONTROLSEQ-FIX2 @ d803021 (w19, port/s2-w19)

- Lane: S2-RA-NICONTROLSEQ-R2 (VM re-audit only, NEW PROTOCOL — no builds/tests run in this lane, no flips made here).
- Scope: ONLY the two elements flagged by S2-RA-NICONTROLSEQ-R on FIX1-unchanged code, as changed by commit d803021 (stacked on 927b629): (1) ctor row 008ac9e0 initial values — checked over the FULL ctor element set; (2) transition helper row 008aee80 stored value. All other prior PASSes (S2-RA-NICONTROLSEQ-R FIX1 elements; S2-V-NICONTROLSEQ 5 divergent rows) stand untouched — FIX2's diff does not touch them. Where the S2-V spot-checks of the ctor / transition helper conflict with the binary, this verdict supersedes them.
- Diff verified independently via PC git: d803021 = exactly 1 file (crates/fo3_render/src/controller_sequence.rs), +9/−6, three hunks (new POSITIVE_FLT_MAX constant; five ctor values in `ControllerSequence::new`; one value in `transition_to_target`). Port file at d803021 read in full for the ctor/transition bodies. Diff saved in step2-scratch-ra-nicontrolseq-r2/fix2-diff.txt.
- Binary arbitration done independently in this lane on the VM copy of Fallout3.exe (~/workspace/openfallout3/playercam-work/Fallout3.exe): objdump disassembly of 0x008ac9e0 and 0x008aee80 re-run from scratch (step2-scratch-ra-nicontrolseq-r2/ctor.txt, trans.txt), and the constant bytes re-read from the file image with a hand-parsed PE section map — NOT taken from the fix lane's disassembly.

## Binary constants (independently re-read from the file image)
- 0x00DB7260: bytes `ff ff 7f ff` = f32 −3.4028234663852886e+38 (−FLT_MAX). Port NEGATIVE_FLT_MAX = -3.402823466e+38 matches.
- 0x00E2CFC0: bytes `ff ff 7f 7f` = f32 +3.4028234663852886e+38 (+FLT_MAX). Port's new POSITIVE_FLT_MAX = 3.402823466e+38 matches.
- 0x00DBF91C: bytes `17 b7 d1 38` = f32 9.999999747378752e-05 (≈0.0001) — see the flagged observation under Item 2.

## Item 1 — Ctor row 008ac9e0: **PASS** (full element set)

Binary ctor head (0x008ac9e0, my objdump): base-ctor call 0x825800; vtable [esi]=0x00E2CFF4; fld1 loaded once at 0x8ac9ea and stored to BOTH 0x1C (0x8aca04 `fsts`) and 0x28 (0x8aca1a `fstps`); [0x2C] = +FLT_MAX (0x8aca1d `flds 0xe2cfc0`, 0x8aca26 `fstps 0x2c`); −FLT_MAX loaded once at 0x8aca2c (`flds 0xdb7260`) and `fsts`-stored to 0x30, 0x34, 0x38, 0x3C, 0x48, 0x4C, 0x50 with final `fstps` to 0x54; zero (ebx) stored to 0x14, 0x18, 0x20, 0x24, 0x40, 0x44, 0x58, 0x60, 0x64, 0x6C; [0x68] = 0xFFFF (−1 as i16); [0x70] = 0 (u16), [0x72] = 0 (byte); constructor args stored to 0x0C / 0x10, name fixed-string assigned at the tail, arrays allocated at the tail when count > 0.

Element-by-element vs port `ControllerSequence::new` at d803021 (offsets judged by the field mapping confirmed in S2-RA-NICONTROLSEQ-R; ledger-G061 ctor trace as the element list, binary as arbiter of every value):
- weight (0x1C) = 1.0 ✓; frequency (0x28) = 1.0 ✓ (single fld1 in canon, two 1.0 literals in port — same values).
- first_key_time (0x2C) = +FLT_MAX → port POSITIVE_FLT_MAX ✓ **FIX2-changed, correct** (the ledger trace's attribution for this field is a runtime-named constant; the binary load at 0x8aca1d is from 0x00E2CFC0 = +FLT_MAX).
- last_key_time (0x30) = −FLT_MAX ✓ **FIX2-changed, correct**.
- last_time (0x34) = −FLT_MAX ✓ (already correct, untouched by FIX2 — confirmed still NEGATIVE_FLT_MAX).
- accumulated_time (0x38) = −FLT_MAX ✓ **FIX2-changed, correct** (the RA-flagged item proper).
- scaled_time (0x3C) = −FLT_MAX ✓ **FIX2-changed, correct**.
- sequence_offset (0x48) = −FLT_MAX ✓ (already correct, untouched neighbour confirmed).
- start_time (0x4C) = −FLT_MAX ✓ (already correct, untouched neighbour confirmed — note this is the ctor; the transition helper's start_time is a different store, Item 2).
- end_time (0x50) = −FLT_MAX ✓ **FIX2-changed, correct**.
- destination_frame (0x54) = −FLT_MAX ✓ (already correct, untouched neighbour confirmed).
- Zero/null group: interp array ptr (0x14) / ID-tag array ptr (0x18) = 0 → port empty Vecs ✓; 0x20 = 0 → array_grow_by 0 ✓; cycle_type (0x24) = 0 ✓; owner (0x40) = 0 → None ✓; state (0x44) = 0 → animation_state::INACTIVE (0) ✓; time_sync_partner (0x58) = 0 → None ✓; accumulation_root = 0 → None ✓, accumulation_root_name = empty handle → String::new() ✓; note_index (0x68) = −1 ✓; anim_notes empty / num-notes (0x70) = 0 ✓ (Vec length).
- Modelling notes (transparent, not value mismatches; same modelling accepted file-wide in the prior audits): canon's array-size/grow constructor arguments are modelled by the port's empty Vecs + array_grow_by 0 (port `new` takes the name only); the refcounted global-default handles at 0x08/0x5C are modelled by the port's String/None fields; the m_bRemoveActivatorsOnDeactivate = false element (0x72) has no port field — no other G061 body sets or reads it, and the port can only represent the false value. No ctor initial VALUE in the port contradicts the binary.
- The S2-V-era position (ctor values following the ledger's 0.0 file-image attribution) is superseded: the binary instruction operands (0x00DB7260 / 0x00E2CFC0) arbitrate, exactly as S2-RA-NICONTROLSEQ-R flagged.

**Ctor row 008ac9e0: PASS — the whole row's initial-value element set now matches the binary.**

## Item 2 — Transition helper row 008aee80: **PASS** on the FIX2 element, with one flagged pre-existing observation

Binary 0x008aee80 (my objdump): at 0x8aef11 `flds 0xdb7260` (−FLT_MAX), 0x8aef18 `fstps 0x34(%esi)` — the helper stores −FLT_MAX into the last-time slot; the instruction stream never references the ledger-attributed 0.0 constant for this store. Port at d803021: `transition_to_target` now does `self.last_time.set(NEGATIVE_FLT_MAX)` ✓ **FIX2-changed, correct** — this supersedes the S2-V spot-check's "lastTime = 0.0 — exact" claim, which followed the ledger attribution and is contradicted by the binary.
- Untouched neighbouring element confirmed: start_time — binary 0x8aef06 `fldz`, 0x8aef0c `fstps 0x4c(%esi)` (start_time = 0.0, a different field/store from the 0x34 sentinel store); port keeps `self.start_time = 0.0` immediately before the last_time store, unchanged by FIX2 ✓.
- Remaining helper elements (unchanged by FIX2, re-checked against my disassembly, all match): initial deactivate vcall with (0.0, true) → port deactivate(0.0, true); weight (0x1C) = sequence_weight argument; partner (0x58) = 0 → None; attach call 0x8aa8c0; state set to 1 when previously 0 → set_state(ACTIVE); target start_sequence call 0x8aecd0 with the stored last_time on the stack; second deactivate(effective_time, true) vcall; destination_frame self = [0x3C]/[0x28] (scaled/frequency) → [0x54], target destination_frame = timeout / target frequency → [ebx+0x54]. All match the port body.
- **Flagged observation (pre-existing, NOT a FIX2 element; coordinator decision):** the helper's default-duration branch — binary 0x8aee96–0x8aeea9: if the time argument is NOT > 0, it is replaced by the f32 loaded from 0x00DBF91C, whose file-image bytes I read directly as ≈0.0001 (9.999999747378752e-05). The port instead sets effective_time = 0.0, with a code comment disclosing the constant as runtime-initialized/unproven (the original lane's disclosure, carried in S2-V). The binary evidence in this lane shows the constant IS statically present in .rdata at 0x00DBF91C, so that element appears provable and the port's 0.0 appears to differ from canon. This element was outside FIX2's scope and outside this lane's assigned verdict element (the stored last_time value), so it does not change the PASS below — but row 008aee80 should not be flipped on this record alone until the coordinator decides whether to route a small follow-up fix (effective_time default = the 0x00DBF91C value) or accept the disclosure. My scoped verdict covers the FIX2-changed element only.

**Transition helper row 008aee80: PASS (scoped to the FIX2-changed stored value, last_time = −FLT_MAX at offset 0x34, plus the confirmed untouched start_time neighbour); default-duration element flagged above for the coordinator.**

## Naming check on the fix diff
Added lines of d803021 (retrieved independently via PC git show): zero FUN_/DAT_/Cls_/GlobalObjectO2 tokens, zero hex-address identifiers; the only new name, POSITIVE_FLT_MAX, is descriptive; comments are Japanese descriptive text. PASS.

## Verdict
**PASS** — both FIX2 items are element-correct against independently re-disassembled binary evidence: (1) ctor row 008ac9e0 — the full initial-value element set now matches (five FIX2-changed values correct: first_key_time +FLT_MAX, last_key_time / accumulated_time / scaled_time / end_time −FLT_MAX; all already-correct fields incl. start_time, sequence_offset, destination_frame confirmed untouched and matching); (2) transition helper row 008aee80 — the stored last_time value is now −FLT_MAX at offset 0x34 per 0x8aef11/0x8aef18, with the neighbouring start_time = 0.0 store confirmed distinct and unchanged. One flagged pre-existing observation (transition default duration, binary 0x00DBF91C ≈ 0.0001 vs port 0.0, previously disclosed as unproven) is routed to the coordinator above; it is not a FIX2 element but bears on whether row 008aee80 flips on this record alone. No builds/tests run in this lane (new protocol); flips rest on the coordinator's CK/batch lanes for the w19 stack at d803021.
S2-RA-NICONTROLSEQ-R2 done.
