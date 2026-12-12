# S2-ARB-LOADSAVE-ABBC00 — status (COMPLETE)

Lane: binary+ledger arbitration (VM only, no builds, no ledger edits, no
flips) for the S2-W-LOADSAVE-T1-3 D5 attribution finding in ledger-G349.

Evidence basis: real exe ~/workspace/openfallout3/playercam-work/
Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified this lane).
All bodies below disassembled by this lane from that binary (capstone);
class identity proven by this lane via RTTI type-descriptor → COL →
vtable slots (NiObject LoadBinary slot = vtable+0x4c, SaveBinary =
vtable+0x58) plus a full-exe dword-reference scan for each body VA.
Scratch (disasm + RTTI scripts):
~/workspace/openfallout3/s2-arb-loadsave-abbc00-scratch/
(disasm1.py, disasm2.py, disasm3.py)

Headline: T1-3 is RIGHT about the body at 00abbc00 and RIGHT that the
G349 trace matches no element of it — but its ICF/vtable claim (Q2) is
WRONG in a way that changes the disposition, and the
NiPSysEmitterCtlr::LoadBinary work item turns out to already exist in
the ledgers at a different, also-mis-bound VA (Q4). Details below.

## Q1 — real body at 00abbc00: T1-3's claim VERIFIED, element by element

Disassembly (this lane, complete body, 0x14 bytes, int3 padding after):

```
00abbc00: push esi
00abbc01: mov  esi, [esp+8]          ; stream argument
00abbc05: push esi
00abbc06: call 0x008d0e00            ; base LoadBinary (this in ecx)
00abbc0b: mov  ecx, esi              ; stream becomes "this"
00abbc0d: call 0x0082b560            ; stream epilogue (ResetStreamState)
00abbc12: pop  esi
00abbc13: ret  4
```

Element check:
- Base call 0x008d0e00 — disassembled this lane: call 0x008b2710
  (NiSingleInterpController::LoadBinary) FIRST; then cmp
  dword [stream+0xd8], 0x14010001; if below, call 0x0082bf90
  (fixed-string read) into this+0x38; if >=, call 0x0082bee0
  (string-table-entry read) into this+0x38; ret 4. This is exactly
  the body ledger-G061 line 420 keys at 008d0e00 under the name
  NiPSysModifierCtlr::LoadBinary (canon
  src/gamebryo2.2/corelibs/nianimation/niextradatacontroller.cpp
  @fnv 0x00a571a0: NiSingleInterpController::LoadBinary +
  version-gated target-name string at +0x38). T1-3's description of
  the base ("controller base … version-gated target-name string")
  is correct; its identity is NiPSysModifierCtlr::LoadBinary.
- Epilogue 0x0082b560 = the ResetStreamState stream call used as the
  caller epilogue throughout the Load/Save slices (disassembled this
  lane: underlying-stream 4-byte read + loaded-object list append —
  consistent with the slices 1–3 identification).
- NO own fields, NO ReadUnsignedInteger, NO NiExtraData base call,
  NO other element. Shape = BaseCall + StreamCall, ret 4.
- This shape matches canon NiPSysEmitterCtlr::LoadBinary
  (f3_decomp src/gamebryo2.2/corelibs/niparticle/
  nipsysemitterctlr.cpp @fnv 0x00c1bdf0, read this lane:
  `NiPSysModifierCtlr::LoadBinary(stream);
  stream.ResetStreamState();`) element-for-element: base identity
  (0x008d0e00 is the ModifierCtlr Load, above) ✓, epilogue ✓,
  no own fields ✓.
- Corroboration verified this lane: body at 00ab5120
  (BSPSysMultiTargetEmitterCtlr Load, ledger-S021 line 380) calls
  0x00abbc00 FIRST as its base call, then reads its own count —
  a controller-family base, not an extra-data base. ✓

**Disposition Q1: T1-3's real-body claim is correct in every
element. The G349 trace describes none of it (see Q3).**

## Q2 — vtable / ICF claim: INCORRECT as stated (one vtable, not three)

RTTI proof (this lane; TD → COL at vtable−4 → vtable; plus full-exe
dword-reference scan for the body VA):

- NiPSysEmitterCtlr: TD 01066bb4, COL 00eee46c, vtable 00e8c224 →
  Load(+0x4c) = **00abbc00**, Save(+0x58) = 00abbc50.
- NiExtraDataController: TD 00f7866c, COL 00ee1494, vtable
  00e313e4 → Load(+0x4c) = **008d0e00** (NOT 00abbc00),
  Save(+0x58) = 00ac64b0.
- NiPSysModifierCtlr: TD 01066bd4, COL 00eeea9c, vtable 00e8d364 →
  Load(+0x4c) = **008d0e00** (NOT 00abbc00), Save(+0x58) = 00ac64b0.
- Reference scan: the dword 00abbc00 occurs as a vtable slot
  EXACTLY ONCE in the whole exe (at 00e8c270 = e8c224+0x4c); its
  only other reference is the direct base call at 00ab512b (Q1).
  The dword 008d0e00 occurs as a vtable slot exactly twice
  (NiExtraDataController and NiPSysModifierCtlr, above).

So there is NO three-way ICF sharing at 00abbc00. The sharing that
actually exists is one level down: NiExtraDataController and
NiPSysModifierCtlr share the base body 008d0e00 directly in their
vtable slots (no separate NiExtraDataController::LoadBinary body
exists in the binary — it inherits the ModifierCtlr body), and
00abbc00 is the NiPSysEmitterCtlr-specific wrapper that CALLS that
shared base. T1-3's vtfind result for the other two vtables is not
reproduced; the corrected picture strengthens, not weakens, the
EmitterCtlr attribution of 00abbc00 (it is that class's own,
unshared LoadBinary slot).

## Q3 — ledger-G349's 00abbc00 row: what it claims, what survives

Row: ledger-G349 line 174, 8 fields:
- Field 1 (VA): 00abbc00
- Field 2 (symbol): `?LoadBinary@FUN_00cc1970@@QAEXAAUNiStream@@@Z`
- Field 3 (canon file): src/staging/blk_00cc0000_o2.cpp
- Field 4 (port location): `-`
- Field 5 (verdict): 関数がない未実装
- Field 6 (canon_trace): `SIG void FUN_00cc1970::LoadBinary
  (NiStream& stream) ; CALL NiExtraData::LoadBinary(stream) ;
  CALL stream.ReadUnsignedInteger()`
- Field 7 (port_trace): searched all 14 crates for '00cc1970' and
  distinctive tokens — no counterpart found.
- Field 8 (difference): "no port counterpart: this NiStream
  load/save body exists nowhere in the port …"

What is right / wrong:
- The trace is a FAITHFUL transcription of its staging canon
  source: f3_decomp blk_00cc0000_o2.cpp lines 51–59 (read this
  lane) define `struct FUN_00cc1970 : NiExtraData` with exactly
  `NiExtraData::LoadBinary(stream); stream.ReadUnsignedInteger();`
  (@fnv 0x00cc1970). As a transcription, the row is accurate.
- As a description of the body at its key VA 00abbc00, it is wrong
  in EVERY element beyond the generic shape: wrong base class
  (NiExtraData vs the real NiPSysModifierCtlr base 0x008d0e00),
  wrong second call (ReadUnsignedInteger — a field read — vs the
  real ResetStreamState epilogue 0x0082b560), wrong owning class
  (an unnamed NiExtraData-derived staging class vs
  NiPSysEmitterCtlr). Only the signature shape
  (thiscall LoadBinary(NiStream&), ret 4, base-call + one stream
  call, no other elements) coincides.
- The staging @fnv 0x00cc1970 is a canon-source name-token, not
  the binary VA of that body; the row is a VA-MIS-BINDING of the
  staging body onto 00abbc00, of the same kind as the VAMAP
  mismaps (trace follows a different body than the keyed VA).

**Disposition Q3: symbol, canon file and trace all belong to the
staging FUN_00cc1970 body; none of them describes 00abbc00. The
only correct part is the generic LoadBinary signature shape.**

## Q4 — cross-ledger search: the EmitterCtlr Load work item ALREADY EXISTS (at a wrong VA); no row correctly describes 00abbc00

Searches run this lane over ALL audit/chunks/ledger-*.tsv (row-key
match, symbol-field match, and trace-field match):

- Key 00abbc00: exactly ONE row in the whole audit — the G349
  staging row of Q3. No other ledger has a row at this VA.
- Key 00c1bdf0 (the canon @fnv): NO row anywhere. (The @fnv is a
  canon-source token; the audit's R3 binding note —
  audit/work-merge4/r3-drops.txt — records "00c1bdf0
  NiPSysEmitterCtlr::LoadBinary twin body bound with final record
  at ['00aaa050']".)
- **Key 00aaa050 — ledger-G072 line 66: THE NiPSysEmitterCtlr::
  LoadBinary work item.** Symbol
  `?LoadBinary@NiPSysEmitterCtlr@@QAEXAAVNiStream@@@Z`, canon file
  src/gamebryo2.2/corelibs/niparticle/nipsysemitterctlr.cpp,
  trace `CALL NiPSysModifierCtlr::LoadBinary(stream) ; CALL
  stream.ResetStreamState()` — i.e. exactly the shape of the real
  00abbc00 body. Verdict: **合格** (with a difference note recording
  an element-level re-check that downgraded an earlier PASS claim
  about its port_trace, fo3_nif/src/blocks/particles.rs
  NiPSysEmitterCtlr::read). So the work item is already carried —
  and already marked PASS — at 00aaa050.
- BUT the body at 00aaa050 is NOT that work item either
  (disassembled this lane): push stream; call **0x0082db60**;
  mov ecx, stream; call 0x0082b560 (ResetStreamState); ret 4.
  Base 0x0082db60 is NiNode::LoadBinary (ledger-G068 line 121,
  shell FUN_00a5dd40 in ninode.cpp: NiAVObject::LoadBinary
  0x00826d00 + 2× ReadUnsignedInteger + `flags &= ~0x200000` at
  +0x30 — all verified in the 0x0082db60 disassembly), NOT
  NiPSysModifierCtlr::LoadBinary (0x008d0e00). And the only
  vtable slot referencing 00aaa050 (at 00e8a0a8) belongs to the
  vtable at 00e8a05c whose COL/TD names **BSMultiBoundNode**
  (TD 010663f4) — a NiNode-derived class, consistent with the
  NiNode base call. **The G072 row at 00aaa050 is itself
  VA-mis-bound: its trace describes the 00abbc00 body, not the
  body at its own key.** Flagged for the coordinator; this ARB
  does not touch its verdict.
- NiPSysModifierCtlr::LoadBinary: carried at its true VA —
  ledger-G061 line 420, key 008d0e00, verdict 関数がない未実装,
  trace verified correct against the binary in Q1. This row also
  covers NiExtraDataController's Load, since that class's vtable
  slot points at the same 008d0e00 body (Q2); there is no separate
  NiExtraDataController::LoadBinary row anywhere, and none is
  needed for the binary body.
- NiExtraDataController Load rows (symbol or trace mention):
  only ledger-G061 line 425 (008d1060, a LinkObject-side
  FUN_00a57400) — no LoadBinary row, per the inheritance above.
- FUN_00abbc00 as a callee: only ledger-S021 line 380 (00ab5120,
  Q1 corroboration) and the G349 row itself.

**Disposition Q4: NO row anywhere correctly describes the real
00abbc00 body at its own VA. The correctly-shaped work item
exists only at the wrong VA (G072 line 66, keyed 00aaa050,
verdict 合格). No row is keyed 00c1bdf0.**

## Q5 — disposition recommendation (VAMAP precedent)

### (a) Exact annotation text for ledger-G349's 00abbc00 row
Append to field 8 (difference/annotation), verdict unchanged,
coordinator executes:

```
[ARB S2-ARB-LOADSAVE-ABBC00 2026-12-05] VA-MIS-BINDING: exe body at 00abbc00 (MD5 cca1519163124089e768cfe336c416a5) is NiPSysEmitterCtlr::LoadBinary (RTTI TD 01066bb4, COL 00eee46c, vtable 00e8c224 slot +0x4c — the ONLY vtable slot in the exe referencing 00abbc00): call 0x008d0e00 (NiPSysModifierCtlr::LoadBinary — NiSingleInterpController::LoadBinary 0x008b2710 + version-gated target-name string read at this+0x38, cmp [stream+0xd8] 0x14010001), then call 0x0082b560 (ResetStreamState), ret 4; no own fields. This row's canon_trace (staging FUN_00cc1970: NiExtraData::LoadBinary + stream.ReadUnsignedInteger(), src/staging/blk_00cc0000_o2.cpp @fnv 0x00cc1970) matches NO element of that body beyond the generic LoadBinary signature shape; it faithfully transcribes the staging canon body but is bound to the wrong VA. The NiPSysEmitterCtlr::LoadBinary work item is already carried at ledger-G072 line 66 (keyed 00aaa050, verdict 合格) — itself VA-mis-bound, see ARB Q4. T1-3's three-vtable ICF claim is NOT reproduced: NiExtraDataController (vtable 00e313e4) and NiPSysModifierCtlr (vtable 00e8d364) carry 0x008d0e00, not 0x00abbc00, in their Load slots. Verdict unchanged by ARB.
```

### (b) Flip eligibility — the G349 row may NOT flip on the implemented real body
Following the VAMAP precedent (mis-keyed/mis-bound rows are
annotated, never flipped; the flip, if any, happens at the true
work-item row after its attribution is corrected):

1. The G349 row's stored symbol/file/trace describe the staging
   FUN_00cc1970 body. Flipping it on the port's
   NiPSysEmitterCtlr::LoadBinary implementation (stream_load_save.rs
   @ ecc88e8, per T1-3) would credit the wrong work item, erase
   the staging body's audit record, and double-count the
   EmitterCtlr Load (already carried at G072 line 66). **Not
   flip-eligible, even after RA-T1-3 + batch evidence land.**
2. The implemented real body must be credited at the
   NiPSysEmitterCtlr::LoadBinary work item — the G072 line-66
   lineage — once the coordinator resolves that row's VA
   mis-binding (re-key/correct it to 00abbc00, superseding by
   annotation, or an equivalent coordinator correction). Only
   then is it flip-/credit-eligible on the RA-T1-3 element proof
   of the ecc88e8 implementation against the 00abbc00 body
   (this ARB independently verified the binary side of that
   proof, Q1/Q2; the port side is RA-T1-3's, not re-run here —
   no builds, port tree is PC-side).
3. Caution for the coordinator: G072 line 66 already carries
   verdict 合格 on a DIFFERENT port_trace (particles.rs
   NiPSysEmitterCtlr::read) and at the wrong VA. Crediting
   ecc88e8 there, or letting the existing PASS stand as covering
   the 00abbc00 body, both require an explicit coordinator/RA
   decision — the existing PASS was not audited against the
   00abbc00 body by this lane and its VA is wrong.

### (c) Audit-coverage gaps created / exposed (explicit)
1. **Body described by no row at its own VA:** the real
   00abbc00 body (NiPSysEmitterCtlr::LoadBinary) has no correctly
   describing row keyed 00abbc00 — the G349 row at that key
   describes a different body, and the correct-shaped row sits
   at 00aaa050 in G072. Gap until the coordinator re-keys.
2. **Body described by no row anywhere:** the real body at
   00aaa050 (BSMultiBoundNode::LoadBinary — NiNode::LoadBinary
   base 0x0082db60 + ResetStreamState 0x0082b560, per RTTI TD
   010663f4 / vtable 00e8a05c and this lane's disassembly) is
   described by no row: the G072 row keyed at its VA claims it
   is NiPSysEmitterCtlr::LoadBinary. Newly exposed by this ARB;
   flagged for the coordinator (outside the original D5 scope).
3. **Row describing no body at its key:** the G349 staging body
   FUN_00cc1970 (NiExtraData base + ReadUnsignedInteger) is not
   the body at 00abbc00; its true binary VA, if it has one, was
   NOT identified by this lane and must not be guessed (same
   restraint as T1-3). The row remains the only audit record of
   that staging body — a further reason not to flip or delete it.
4. **No gap** for NiExtraDataController / NiPSysModifierCtlr
   Load: both vtables point at 0x008d0e00, correctly carried by
   ledger-G061 line 420 (under the NiPSysModifierCtlr name).
   T1-3's ICF claim, had it stood, would have falsely implied
   these classes share the 00abbc00 body; corrected in Q2.

## Counts
- T1-3 D5 body claim (Q1): verified 1/1, element-for-element.
- T1-3 ICF claim (Q2): refuted — 1 vtable carries 00abbc00, not 3;
  the other two carry 0x008d0e00.
- G349 row (Q3): trace = faithful staging transcription, 0 elements
  match the keyed VA's body beyond generic signature shape.
- Cross-ledger (Q4): 00abbc00 rows = 1 (G349, mis-bound);
  00c1bdf0 rows = 0; EmitterCtlr Load work item = 1 (G072 line 66,
  keyed 00aaa050, verdict 合格, itself VA-mis-bound — newly
  flagged); ModifierCtlr Load at true VA = 1 (G061 line 420).
- Coverage gaps: 3 stated (00abbc00 body, 00aaa050 body, staging
  FUN_00cc1970 binding), 1 non-gap confirmed (008d0e00).
- No ledger edited, nothing flipped, no builds, no PC work.

## Addendum (2026-12-05, coordinator relay of S2-RA-LOADSAVE-T1-3)
RA-T1-3 independently reached the same Q2 conclusion (one vtable,
not three; sharing at the called base 0x008d0e00). This lane
re-verified Q2 against the binary on receipt (MD5
cca1519163124089e768cfe336c416a5), on its own scans, not RA's:
- Whole-binary dword-reference scan: 00abbc00 occurs exactly once
  (0x00e8c270 = NiPSysEmitterCtlr vtable 00e8c224 +0x4c);
  0x008d0e00 occurs exactly twice (0x00e31430, 0x00e8d3b0 = the
  NiExtraDataController / NiPSysModifierCtlr Load slots).
- Whole-binary E8 relative-call scan (new in this addendum):
  the ONLY code caller of 00abbc00 is at 0x00ab512b, inside
  00ab5120 (BSPSysMultiTargetEmitterCtlr Load) — matching RA's
  reported caller exactly. Callers of 0x008d0e00 include
  0x00abbc06 (the base call inside 00abbc00 itself).
- RTTI re-check: vtable 00e8c224 (TD 01066bb4 NiPSysEmitterCtlr)
  Load = 00abbc00; vtable 00e313e4 (TD 00f7866c
  NiExtraDataController) Load = 008d0e00; vtable 00e8d364
  (TD 01066bd4 NiPSysModifierCtlr) Load = 008d0e00.
Concordance: this lane's Q2 and RA-T1-3 agree in every particular.
The Q5 disposition in this file was already based on this lane's
own Q2 finding and is UNCHANGED: G349 row not flip-eligible;
credit belongs at the corrected NiPSysEmitterCtlr work-item row
(G072 line-66 lineage) once the coordinator resolves its VA
mis-binding; RA's "flip-ready only under corrected attribution"
judgement is consistent with that disposition.
