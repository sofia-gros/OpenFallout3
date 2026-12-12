# S2-REPAIR-PREP — STATUS: COMPLETE (2026-12-06, VM read-only; NO ledger/code edits made)

Deliverables: this grouped definitive item list + machine-readable TSV
`step2-scratch-repair-prep/repair-items.tsv` (190 per-row rows for the
enumerable sets) + sweep scripts/outputs in the same scratch dir
(sweep.py, thunks-S025/S026/S027/S028.txt).
Exe used for all first-hand work: playercam-work/Fallout3.exe,
MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane).
Ledger field key: 1=va 2=canon_symbol 3=canon_file 4=port_location
5=verdict 6=canon_trace 7=port_trace 8=difference/annotation.

## COUNTS PER GROUP (items; per-row counts in brackets)
- A trace-text corrections (count-neutral): 20 items [≥630 rows]
- B keying corrections (count-neutral, flip-safety): 14 items [70 rows]
- C classification changes (count-changing): 3 items [110 rows]
- D new-row proposals: 1 item [1 row]
- E no-action / already-applied / verify-only: 10 items
TOTAL census impact of C+D: work queue −110 (C) +1 (D) = **net −109 work
rows**; 現代化層 +110; total ledger rows +1 (D only); 合格 unchanged by
every item in this list. A/B/E change NO verdict and NO count.

=====================================================================
## GROUP A — trace-text corrections (all count-neutral; verdicts unchanged)

A1. ledger-S001 line 414, VA 0x0040cc60 (verdict 合格, flipped).
Defect: field-6 SIG reads `FUN_0040cc60(void* a, int b, int c)` — args
b/c are mis-keyed as ints.
Evidence: S2-RA-BESPOKE-7 judgement 6 (lane's own disassembly of callee
0x004209c0: record+4/+8/+0xC ← 3 dwords dereferenced from b;
record+0x10/+0x14/+0x18 ← 3 dwords dereferenced from c);
S2-BESPOKE-8-PREP §5.2; BESPOKE-8D1 lanes per coordinator brief.
Exact edit (field 6 only): SIG → `void ExtraOwner::FUN_0040cc60(void* a,
int* b, int* c)` + append note "b and c are each pointers to a 3-dword
array (dereferenced by callee FUN_004209c0)". Field 2's mangled symbol
embeds the same wrong HH (int,int) — decomp-mangled, leave; the trace is
the repair target.

A2. ledger-S001 line 527, VA 0x0040fe60 (合格).
Defect: narrative must not claim a &ExtraData return for this row.
Evidence: S2-RA-BESPOKE-7 (tip returns Option<u32>, the stored handle;
canon present+null returns null, binary-verified at 0x40fea4 xor
eax,eax; S2-BESPOKE-7-IMPL line 28).
Exact edit: append to field 8: "[REPAIR] Port counterpart returns
Option<u32> (stored handle value), NOT &ExtraData; any narrative
claiming a &ExtraData return for this row is wrong (RA-BESPOKE-7)."

A3. ledger-S001 line 786, VA 0x0041e760 (未実装) — the L597 blocker ctor.
Defect: field-6 trace renders its callee as an unnamed `Helper(a, b)`
and a base initialiser `B6(0x55)`; the callee is FUN_0041e540
(ledger-S001 line 784), itself a D8 DESYNC-class row (see A9), so the
ctor row's trace cannot be element-verified by a linear sweep and the
row was excluded by BESPOKE-5 for exactly this chain
(0x41e760 → 0x41e540 DESYNC + vtable).
Evidence: S2-GEN-S001-BESPOKE-5 exclusion list; S2-BESPOKE-6-PREP
§1.3/§4; S2-BESPOKE-8-PREP R11 (L597 0x004130d0 stays blocked until
this ctor chain is resolved). EVIDENCE-SECOND-HAND for the trace
correction — re-verify by Ghidra-body comparison of 0x41e540.
Exact edit: field 6: replace `Helper(a, b)` with `FUN_0041e540(a, b)`;
append to field 8: "[REPAIR] Callee is FUN_0041e540 (ledger-S001:784),
a DESYNC-class body (D8); trace elements resting on it are
Ghidra-body-based, not linear-sweep verified."

A4. ledger-S001 — PREP-F3BLK defect D1 (HIGH): 23 ctor traces claim a
phantom base-ctor initialiser call the binary does not contain (of 33
colon-initialiser traces; one further trace renders it as an explicit
`CALL Base()`). Binary truth: base initialisation is an inline store
sequence, no call. Named examples (prep-verified): 0x004091b0
(`: Base_004091b0(), f0xc(arg)`), 0x0041d690, 0x0041d6b0, 0x0041d870.
Evidence: step2-scratch-prep-f3blk-00400000/PREP-REPORT.md §5 D1.
Exact edit (per row, field 6): delete the phantom base-ctor initialiser
element; record the inline-store base initialisation instead. The exact
23-row list = the prep's binary-checked subset (its sweep data in
step2-scratch-prep-f3blk-00400000/); EVIDENCE-SECOND-HAND for rows
beyond the 4 named — re-verify per row: colon-init trace AND body
contains no call instruction.

A5. ledger-S001 — PREP-F3BLK D2: trace string literals not byte-exact.
True byte mismatch: row VA 0x00402ef0 — exe string is
`DEFAULT: Setting key '%s' already used in map.\nSetting keys must be
unique.\n` (single backslash-n); trace renders `\\n` (escape-layered).
Also `;`-bearing format strings (e.g. 0x00403cf0 `%s %+i(%.1f%c)`)
collide with the trace statement separator (parser hazard, 20 rows
carry string literals, only 0x00402ef0 is a true byte mismatch).
Evidence: PREP-REPORT §5 D2. Exact edit: field 6 of the 0x00402ef0 row
— replace `\\n` with `\n` in the literal.
 [CORRECTION — S2-REPAIR-ROUND2-PREP, 2026-12-06] A5's claim does NOT hold and its proposed edit is a NO-OP: DO NOT APPLY, and do not re-propose. The row is ledger-S001 FNR 78, VA 0x00402ef0. Byte-level re-verification (round-1 apply lane, confirmed again by S2-REPAIR-ROUND2-PREP): the ledger row's literal already contains single backslash-n — bytes 0x5c 0x6e at both occurrences; a search of the raw row bytes for a double-backslash pair (0x5c 0x5c) before 'n' returns ZERO occurrences. The exe string itself holds real 0x0a newline bytes, which the ledger's trace convention renders as the two characters backslash+n — the same rendering the row already has. The apparent \\n in some tool outputs is an escape layer of the DISPLAY tool, not of the ledger file. A5 is closed as PREP-CLAIM-WRONG; the ledger was already correct.
A6. ledger-S001 — PREP-F3BLK D3: TLS globals rendered as absolute DAT_.
Rows: 0x0040a110 (trace `DAT_0117c27c >> 2`; binary: mov eax,
[0x01179af4] TLS index → fs:[0x2c] TLS array → [edx+0x27c]) and
0x0040ecb0 (trace DAT_0117c000; binary offset 0x0 from the TLS slot).
(0x00401eb0/0x00405070's DAT_0116d104 verified genuine absolute — NOT
items.) Evidence: PREP-REPORT §5 D3. Exact edit (field 6, both rows):
render as TLS-relative access via index cell 0x01179af4 + slot offset
(0x27c / 0x0), not an absolute global.

A7. ledger-S001 — PREP-F3BLK D4 (cosmetic normalisation, optional):
callee 0x0040a4c0 rendered `FUN_0040a4c0` in 292 traces vs
`GetByType`/`GetByType_40a4c0` in 29. Proposed: normalise all to one
spelling. No semantic difference. Evidence: PREP-REPORT §5 D4.

A8. ledger-S001 — PREP-F3BLK D5: row VA 0x00401db0 trace indexes
`DAT_00f462b0[aiIndex].unk04`; binary computes `lea ecx,[ecx*16 +
0xf462b4]` (the +4 is folded into the base). Exact edit (field 6):
render base as 0x00f462b4 with no separate .unk04 offset. Evidence:
PREP-REPORT §5 D5.

A9. ledger-S001 — PREP-F3BLK D8: 21 DESYNC rows (linear disassembly
desyncs before a clean ret — switch jump tables / embedded data):
0x004073c0, 0x0040a320, 0x0040a590, 0x0040bfc0, 0x0040c080, 0x0040edc0,
0x004125c0, 0x00412920, 0x00414660, 0x00415080, 0x00415ff0, 0x00417a10,
0x0041a300, 0x0041a610, 0x0041b2c0, 0x0041b3c0, 0x0041b480, 0x0041cdf0,
0x0041e540, 0x0041ffa0, 0x00405570 (padding case, cf. D6). Not trace
errors: the traces are Ghidra-body transcriptions. Exact edit (field 8,
per row — all 21 in TSV): append DESYNC-class annotation so no future
lane trusts a linear sweep for these rows. Evidence: PREP-REPORT §5 D8.

A10. ledger-S025 — GEN-F3BLK-THUNK-PREP defect D1 (HIGH): all 522 G-A
"Register" traces claim a Setting ctor call (`Setting::Setting()` /
`RegisteredNNNN()`) that does NOT exist in the binary — the object is a
static 12-byte .data record (register = ensure → Register → exit
cleanup). Most G-A rows are now flipped on binary-faithful generation;
the trace text remains wrong. Evidence:
step2-scratch-gen-thunk-prep/PREP-REPORT.md §5 D1 + STEP2-STATUS
Window-52 coordinator note. Exact edit (field 6, per row): remove the
phantom ctor-call element. Row list: the prep's G-A set (522 rows,
sweep.json/classified.json in its scratch). EVIDENCE-SECOND-HAND for
the full list (prep capstone sweep; spot re-verify = body has no call
to a Setting ctor).

A11. ledger-S025 — GEN-THUNK-PREP D2: trace string literals not
byte-exact. Shared default string at 0x00db9388 is `No Default string.
Must be loaded from INIFile` with TWO spaces after "string."; traces
render one space — 8 rows: 0x00c86210, 0x00c86230, 0x00c86250,
0x00c86270, 0x00c862b0, 0x00c862d0, 0x00c86310, 0x00c86330. Plus
escape-layered backslash/quote/CRLF literals in 0x00c865d0, 0x00c865f0,
0x00c86630, 0x00c86650. Exact edit: field 6 literals corrected to exe
bytes. Evidence: PREP-REPORT §5 D2.

A12. ledger-S025 — GEN-THUNK-PREP D6: row 0x00c955d0 (flipped via
BATCH-BESPOKE) trace ASN omits that the stored value is the byte in AL
(callee 0x004b0c30 returns AL=1 unconditionally — GEN-THUNK-11-BESPOKE
record). Exact edit (field 6): annotate the store as byte-width (AL).
Evidence: PREP-REPORT §5 D6.

A13. ledger-G060 line 97, VA 008b19a0 (合格) — two trace defects:
(1) trace places "FOR: items" OUTSIDE the !(flags&1) block in the
>= 0x0a010070 regime; binary skips item loads AND the resolve when
flags&1 (jne → ret after threshold). (2) trace delegates the item body
to "LoadInterpItem::LoadFromStream" without the item-internal version
gate on the priority read (u32 + 0x80000000→0x80 conversion only when
version < 0x0a01006e; single-byte read at >=) — the exact element the
implementation initially got wrong. Exact edits (field 6): move the
item loop inside the !(flags&1) block for the >=0x0a010070 regime;
expand the delegation note with the priority gate. Evidence:
S2-RA-LOADSAVE-T3-2 §"Ledger-trace defects found" items 1–2.

A14. ledger-G060 line 98, VA 008b1ee0 (合格): trace labels the written
+0xd byte "entryCount (m_ucInterpCount)" — binary writes the +0xd
array-size byte; the interp count lives at +0xe. Exact edit (field 6):
relabel +0xd byte as array-size (m_ucArraySize); byte size/order in
trace are correct. Evidence: S2-RA-LOADSAVE-T3-2 defect 3.

A15. ledger-G060 line 272, VA 008cab10 (未実装): field-2 symbol +
field-6 trace are Load-titled (`LoadFloatInterpolator@FUN_00a50c70_cls`,
LoadStream base call) but the real body is
NiBSplineFloatInterpolator::SaveBinary (spline-interpolator base SAVE
call + float value @+0x1c + handle @+0x20, backing-stream writes).
The VA-MIS-TITLE annotation is ALREADY in field 8 (coordinator,
Window 21); the row must NOT flip on the unclaimed helper
save_bspline_float_interpolator (commit 268bfb6, no spec entry).
Residual exact edit: field 2 → NiBSplineFloatInterpolator::SaveBinary
form; field 6 → the SaveBinary trace per S2-W-LOADSAVE-T2-1 §6.
Evidence: S2-W-LOADSAVE-T2-1 D2 + STEP2-STATUS Window-21 note.

A16. ledger-S026 line 1314, VA 0x00cbedd0 (合格): field-6 DAT label
`DAT_00f6269c` is wrong — exe object is 0x00f621e0
(fSayOncePerDayInfoTimer); 0x00f6269c is line 1098's object
(fFatigueCastBase record: vtable 0x00db3a94, bits 0x41700000), i.e.
line 1314's prose duplicated line 1098's object. Row was implemented
per the exe object and flipped. Exact edit (field 6):
DAT_00f6269c → DAT_00f621e0. Evidence: S2-RA-F3BLK-CA-53 finding
(lane implemented per exe; ledger label defect for the repair pass).

A17. ledger-S018 line 146, VA 0x00727070 (合格): trace renders
`RET FUN_00db7260` — 0x00db7260 is the .rdata address of the
−f32::MAX bit pattern, not a function; binary is `fld [0x00db7260]`.
Exact edit (field 6): `RET FUN_00db7260` → `RET dword [0x00db7260]
(-f32::MAX)`. Evidence: PREP-ACCESSORS §3 D2; ACC-2 implemented per
binary.

A18. ledger-G013 line 266, VA 005d8c80 (未実装): trace is incomplete —
records only the +0x54/+0x58 pointer teardowns; the binary also
destroy_buffer's THREE embedded array headers at +0x44 (vtable
0x00dd8fd0), +0x34 and +0x24 (vtable 0x00e00d68). Exact edit (field 6):
add the three destroy_buffer elements in body order. Evidence:
S2-F4-MODEL-PREP RP-1. EVIDENCE-SECOND-HAND (re-verify: disassemble
005d8c80 and match the three array-header teardowns).

A19. ledger-G072 — PARTICLE RTTI attribution/trace text (all 合格,
flipped in BATCH-44 on binary-corrected port content; ledger text
still wrong): line 43 VA 008b4ff0 (ledger attribution NiParticleSystem
— binary: NiGeomMorpherController RTTI accessor, object 0x01091f78);
line 44 VA 008b6c30 (ledger NiPSysMeshEmitter — binary:
NiKeyBasedInterpolator accessor, object 0x01091f98); line 45 VA
008b7570 (ledger NiPSysVolumeEmitter — binary: NiColorInterpolator
accessor, object 0x01092688); line 11 VA 00855550 (trace target
`FUN_00c31750` — binary body is exactly `jmp 0x831b00`, 5 bytes).
Exact edits: field 2/3/6 corrected to the binary-proven
attribution/content per S2-ARB-PARTICLE-RTTI table. Evidence:
S2-ARB-PARTICLE-RTTI (SETTLED-LEDGER-WRONG ×4).

A20. ledger-S001 — PAIRS-ANALYSIS D-P3 (rendering family): traces
render inline-store creation as a ctor call — R2 rows render
`new ExtraPatrolRefData()`, R51 renders `Add(new ExtraRadius(radius))`;
the binaries only ALLOC + zero/store inline, no ctor call exists
(extends A4's D1 family beyond G-C*). Exact edit (field 6, per row):
replace the ctor-call rendering with alloc + inline stores. Evidence:
S2-GEN-S001-PAIRS-ANALYSIS §5 D-P3. EVIDENCE-SECOND-HAND for the exact
row list (R2/R51 groups in step2-scratch-pairs-analysis/groups.txt).

=====================================================================
## GROUP B — keying corrections (count-neutral; flip-safety relevant.
## No verdict changes anywhere in this group.)

B1. ledger-G041 line 18, VA 005b9530 (未実装) — disposition CORRECTED
by this lane's first-hand disassembly: the row's own trace is CORRECT
for its key. Binary at 005b9530 (this lane, objdump): a complete
5-instruction thunk `mov eax,[esp+4]; lea ecx,[eax*8]; mov [esp+4],ecx;
mov ecx,0x01090a78; jmp 0x0086b930` — exactly the trace's
`CALL DAT_01090a78.FUN_0086b930(n * 8)`. The defect is the DTORCORE
family pairing: this row was treated as the row for the dtor body at
005b9550 (`push esi; mov esi,ecx; … mov [esi],0x00dfff08` vtable-reset
dtor — this lane verified), which is a DIFFERENT function, already
implemented and flipped via its twin row ledger-S012 line 426 (合格).
Exact edit (field 8 append): "[REPAIR] This row's body is the n*8
scaling thunk at 005b9530 (jmp FUN_0086b930 on DAT_01090a78); it is NOT
the 005b9550 destructor (credited at ledger-S012:426, 合格). Do NOT
flip this row on the 005b9550 implementation; its own work item is the
thunk, unimplemented." Do NOT re-key (re-keying to 005b9550 would
duplicate S012:426's key). Evidence: FAM4-PREP §5; S2-BATCH-GEN-
DTORCORE-2 coordinator ruling (G041:18 NOT flipped); this lane's
objdump of both addresses.

B2. ledger-G072 line 66, VA 00aaa050 (合格) — RE-KEY DECISION ITEM.
The row describes NiPSysEmitterCtlr::LoadBinary; that body truly lives
at 00abbc00 (RTTI TD 01066bb4, COL 00eee46c, vtable 00e8c224 slot
+0x4c — the ONLY vtable slot referencing 00abbc00; body: call
0x008d0e00 NiPSysModifierCtlr::LoadBinary, call 0x0082b560
ResetStreamState, ret 4). The ARB annotation is ALREADY in field 8.
The standing 合格 rests on fo3_nif particles.rs NiPSysEmitterCtlr::read,
which was NOT audited against the 00abbc00 body (the ecc88e8
stream_load_save implementation WAS element-audited against it by
RA-LOADSAVE-T1-3). Proposed (coordinator chooses): (i) re-key field 1
00aaa050 → 00abbc00 AND re-audit/re-credit the PASS against the
00abbc00 body, freeing 00aaa050 for new row D1; or (ii) keep the key +
annotation and record the PASS basis explicitly. Census impact: none
under (i) or (ii) (verdict unchanged unless a re-audit fails — that
risk is stated, not assumed). Evidence: S2-ARB-LOADSAVE-ABBC00 Q4/Q5.

B3. ledger-G349 line 174, VA 00abbc00 (未実装) — VA-MIS-BINDING,
annotation ALREADY APPLIED (field 8 carries the full ARB text). The
row's symbol/file/trace faithfully transcribe the staging FUN_00cc1970
body (NiExtraData::LoadBinary + ReadUnsignedInteger, blk_00cc0000_o2
@fnv 0x00cc1970) but describe NO element of the exe body at 00abbc00
beyond the generic signature shape. Standing repair content: the row
must NEVER flip on the NiPSysEmitterCtlr implementation; it remains
the only audit record of the staging body (its true VA unidentified —
do not guess). No further edit proposed. Evidence:
S2-ARB-LOADSAVE-ABBC00 Q3/Q5 (independently concordant RA-T1-3).

B4. ledger-G060 lines 11/12/13 (all 未実装) — MIS-KEYED DUPLICATES,
ARB annotations ALREADY APPLIED. Line 11 VA 004af650: trace describes
NiBlendQuaternionInterpolator::LoadBinary, true body at 008cf0d0
(vtable 00e30d7c +0x4c); exe body at 004af650 is a TESForm-family
virtual (call 0x454390 + list-load 0x457880 at +0x30). Line 12 VA
004af670: trace = NiBlendQuaternionInterpolator::SaveBinary, true body
008cf0f0 (vtable +0x58); exe body calls 0x78c030 (empty ret-4 stub) +
0x457a00. Line 13 VA 004afa50: trace = NiBlendPoint3Interpolator::
SaveBinary, true body 008cf700 (vtable 00e30e6c +0x58); exe body calls
0x454370 + 0x4571a0. Standing content: none of the three may flip at
its key; the TES bodies at these VAs have no rows anywhere (verified
by ARB grep) — whether they merit rows is a coverage question for the
coordinator, NOT proposed here (they are TESLev* virtuals, separate
work items). Evidence: S2-ARB-LOADSAVE-VAMAP Q1/Q5.

B5. ledger-G060 line 368, VA 008cf0d0 (合格 — flipped after ARB) —
residual symbol/trace correction: field 2/6 still name
NiBlendColorInterpolator::SaveBinary; the body is
NiBlendQuaternionInterpolator::LoadBinary (call 0x8b19a0 base Load
FIRST; 16-byte load helper 0x83faa0 at +0x30). MISATTRIBUTION
annotation already in field 8. Exact edit: field 2 → quaternion-Load
form; field 6 → the Load trace per ARB Q5 text. (NiBlendColorInterpo-
lator::LoadBinary is at 008d0080 = G060 line 391, trace verified
correct; its SaveBinary at 008cfc60 = ledger-G041 line 110.)
Evidence: S2-ARB-LOADSAVE-VAMAP Q2/Q5.

B6. ledger-G073 line 79, VA 008cf0f0 (未実装) + ledger-G072 line 57,
VA 008cf700 (未実装) — MISATTRIBUTED rows at the TRUE VAs, ARB
annotations ALREADY APPLIED. G073:79 claims NiPSysVortexFieldModifier
LoadBinary; body is NiBlendQuaternionInterpolator::SaveBinary (call
0x8b1ee0 + quaternion save helper 0x8377c0 at +0x30). G072:57 claims
NiPSysGravityFieldModifier SaveBinary; body is NiBlendPoint3Interpola-
tor::SaveBinary (call 0x8b1ee0 + NiPoint3 save helper 0x83fa20 at
+0x30). These are currently the ONLY rows at the true VAs of the B4
work items. Residual exact edit (optional, coordinator's call): field
2/6 attribution correction to the Blend identities, so the work items
are findable under their true names. Evidence: ARB-VAMAP Q3/Q5.

B7. ledger-G061 line 32, VA 0061aa60 (未実装) — VA mismap. This lane
verified first-hand: body at 0061aa60 is a single `jmp 0x65a340`
(objdump), no vtable references it; the trace's
NiFloatInterpController::LoadBinary is inherited at
008d1870 → 008b2710. An implementation exists (load_float_interp_
controller, w13 @ 884e1d7) but the row is NOT flip-eligible at this
key. Exact edit (field 8 append): VA-MISMAP annotation per
RECONCILE-LOADSAVE #2. Evidence: S2-RA-LOADSAVE-T1-2 via
S2-RECONCILE-LOADSAVE-STATUS #2 + this lane's objdump.

B8. ledger-G067 line 212, VA 00945080 (未実装) — VA mismap: body at
00945080 is bhkExtraData::LoadBinary (RTTI vtable 00e7a35c slot
+0x4c); the trace's NiCollisionObject::LoadBinary truly lives at
00a9f0c0 (different base 0x825ad0, different epilogue 0x82b560). NOT
flip-eligible at this key. Exact edit (field 8 append): VA-MISMAP
annotation per RECONCILE-LOADSAVE #6. Evidence: S2-RA-LOADSAVE-T1-2
via S2-RECONCILE-LOADSAVE #6. EVIDENCE-SECOND-HAND (re-verify: RTTI
COL walk from TD of vtable 00e7a35c, slot +0x4c).

B9. ledger-S052 — 39 GAP rows: MIS-KEYED DUPLICATES. Each row's field-1
VA is the object-address token embedded in its twin placeholder symbol
(??__Eg_01268f78…), NOT the initializer's function VA; each row's own
trace states the bound VA, which is the real initializer in this exe
and already has its own (GEN-drafted) row in the same ledger with the
same canon_symbol. GAP VAs hold .rsrc (4) / .reloc (35) data — not
code; zero imm32 occurrences of any GAP VA in the exe. All 39 with
ledger line + bound VA are in the TSV (lines 498–500, 506, 885–910,
915–923). Exact edit (per row, field 8 append): "MIS-KEYED DUPLICATE
of the bound-VA row <bound VA>; do not flip at this key." The ARB
recommends closing the 39 as duplicates — IF the coordinator closes
them by a verdict change, that is a SEPARATE count-changing decision
(not proposed here; impact if taken: up to −39 work rows depending on
the closure class chosen). Evidence: S2-ARB-RTTI-GAP (all 39 resolved
per-row: bound VA, object VA, class name, base — table in that file).

B10. PREP-ACCESSORS D1 — 5 rows whose VA does not address the traced
function (trace follows the twin body; the exe body at the key is a
same-shaped accessor for a DIFFERENT global). ALL FIVE first-hand
re-verified by this lane (objdump): G074:3 VA 0x00516780 — exe
`mov al,[0x00f50b79]; ret` vs trace `RET DAT_011f607c` (FUN_00aa1d40);
G345:355 VA 0x004af640 — exe `mov eax,[0x00f4e56c]; ret` vs trace
`RET DAT_011f95f0`; G345:384 VA 0x00ad5a50 — exe
`mov eax,[0x0116f3dc]; ret` vs trace `RET DAT_011f95ec`; G347:241 VA
0x005539e0 — exe `mov al,[0x010721c0]; ret` vs trace
`RET g_unk012023f0` (symbol, trace and VA are three different
addresses); G348:184 VA 0x00407b60 — exe `fld [0x00f46ddc]; ret` vs
trace `RET 3.402820018375656e+38`. Exact edit (per row, field 8
append): VA/BODY MISMATCH annotation naming the exe body; do not flip
on the trace body at this key. True exe VA of each traced body is a
twin token — NOT determinable, do not re-key. Evidence:
PREP-ACCESSORS §3 D1 + this lane's objdump (all 5 in TSV).

B11. Family-#4's 14 KEYING-DEFECT rows — VA column points into .rdata
data, or is '-'. Per-row first-hand checks by this lane (section +
bytes at VA + .text xref scan for the VA as a vtable-reset immediate):
G063:209 VA 0x00e98fa0 (dword pointer table 0x00afc6f0/0x00b860f0/… —
no COL at VA−4 (dword there = 0x0052a5e0, .text), no .text xref);
G145:128 VA 0x00e23c70 (bytes = ASCII "CdAt…NiTask…" string data);
G208:10 VA 0x00e49f40 (float constants 0x3e99999a/0x3cf5c28f/…);
G274:14 VA 0x00e3b9a0 (ASCII "INDEX_TYPE_…" string); G302:49 VA '-'
(symbol token FUN_00c6aca0 — this lane probed 0x00c6aca0: mid-body EH
funclet code `push 0x74; mov eax,[ebp-0x60]; push eax; call …`, not a
dtor entry; the row's own trace already records this); G310:16 VA
0x00dd5d90 (ASCII "n Query : %s" string); G326:19 VA 0x00e3a3d0 (ASCII
"Byd…ropeLength…" string fragments); G326:21 VA 0x00e3ad80 (ASCII
"CODING_COS_SIGN_…" string); G339:10 VA 0x00e466e0 (ASCII
"hkPoweredChainM…" string; its 6 .text xrefs are string references,
not vtable resets); G339:40 VA 0x00e45040 (ASCII "xtendedMeshShape…"
string); G341:23 VA 0x00e38bf0 (ASCII "dPostIntegrateLi…" string);
G341:30 VA 0x00e39400 (ASCII "tomListeners…" string); G342:17 VA
0x00e36b80 (dword pointer table 0x00887da0/0x00aa2340/… — no COL at
VA−4, no .text xref); G351:1292 VA 0x00e46900 (ASCII "hkpSeriali…"
string). Verdict for ALL 14: true body VA is NOT determinable from the
binary with the evidence at hand (VAs are data; traces embed no
distinct body address; no vtable-reset xref exists for any of them).
Exact edit (per row, field 8 append — all 14 in TSV): "KEYING DEFECT —
VA addresses .rdata data, not a function body; do not flip/generate at
this key; route to the identification pass (RTTI/call-site search)."
Evidence: S2-GEN-FAM4-PREP §4 + this lane's own checks above.

B12. Coverage-gap MARKER rows ×3 (all 未実装, no annotation yet):
G068:463 VA 00eb5410 (NiSphere::SaveBinary) — VA lies in .rdata, bytes
decode as float-data garbage, no function exists there; G072:484 VA
00c2cf90 (NiPSysColorModifier::LoadBinary) — VA is mid-function (prev
function ends ret at 00c2cf8b; next begins 00c2cf8c; VA falls 4 bytes
inside it); G347:416 VA 00c430d0 — VA is mid-instruction (jmp opcode at
00c430cf, VA is its operand byte) in a CRT thunk-table region. All
three rows self-describe as coverage-gaps markers. Exact edit (per
row, field 8 append): "VA-DEFECT MARKER — no function at this VA in
the real exe; DO NOT FLIP; keep as marker record pending coordinator
disposition." Evidence: S2-RA-LOADSAVE-T2-3 (per-row disassembly
findings) + S2-RECONCILE-LOADSAVE ##9/14/16.

B13. ledger-G348 line 85, VA 008f7ea0 (未実装) — IDENTITY defect (NOT
a VA defect: VA and trace verified CORRECT — call 0x825ad0 NiObject
base load + vtable slot-43 dispatch, ret 4, exactly the trace). The
body occurs as a vtable entry at FOUR distinct .rdata locations
(0x00dc0490, 0x00dc0558, 0x00e326a0, 0x00e35088), so no unique class
key is recoverable from the exe. Exact edit (field 8 append):
"IDENTITY DEFECT — body shared by ≥4 class vtables; class key
unrecoverable; DO NOT FLIP pending coordinator identity decision."
Evidence: S2-RA-LOADSAVE-T2-3.

B14. ledger-G072 line 492, VA 00c1c2f0 (未実装) — VA itself wrong:
no RTTI accessor exists at 00c1c2f0 in the real exe (a large unrelated
ebp-frame function sits there); the real NiPSysEmitterCtlr RTTI
accessor is 0x00abbff0 → object 0x0116ebe0 {"NiPSysEmitterCtlr", base
chain NiPSysModifierCtlr → NiSingleInterpController → NiInterp-
Controller → NiTimeController → NiObject}. Do NOT re-key to 0xabbff0:
that VA already has a row (ledger-G351 line 172, staging symbol
FUN_00dfb560, verdict 現代化層) — consolidation is a coordinator
decision. Exact edit (field 8 append): ledger-defect annotation per
S2-ARB-PARTICLE-RTTI. Evidence: S2-ARB-PARTICLE-RTTI (SETTLED-LEDGER-
WRONG) + STEP2-STATUS Window-13 note + this lane's cross-ledger check.

B15. F4 wrapper/core LABEL discrepancies ×2 (annotation items,
discrepancy recorded, NOT resolved — neither side is proven wrong):
(i) ledger-G016 line 209, VA 00674500: the scalar-deleting wrapper is
symbol-named SleepWaitMenu (its own symbol: ?FUN_00674500@SleepWait-
Menu@…) and calls core dtor 0x00bfd0f0, whose own row ledger-S024
line 421 is keyed ??1QMenu (~QMenuItemList trace; "Menu" family).
(ii) ledger-G061 line 26, VA 005b4800: wrapper symbol-named
NiControllerSequence, calls core dtor 0x005b3a10, whose row
ledger-S012 line 351 has RTTI owner BSTempEffectParticle (per FAM4
binary census). Exact edit (field 8 append on each WRAPPER row):
"F4 LABEL NOTE — wrapper named <X>; core dtor row <ledger:line> keyed
<Y>; discrepancy recorded by S2-GEN-F4-CENSUS, unresolved." Evidence:
S2-GEN-FAM4-PREP §3 + S2-GEN-F4-CENSUS "F4-0" section + this lane's
ledger reads of all four rows.

B16. ledger-S025 key hygiene (GEN-THUNK-PREP D5): 28 rows share the
key '-' (5 scope DATA rows + 23 port-only rows — by design, listed so
the repair pass does not "fix" them into VAs); and line 844's
現代化層 row is keyed `00c00d1f` WITHOUT the `0x` prefix used
everywhere else. Exact edit (line 844 only): field 1 `00c00d1f` →
`0x00c00d1f`. Count-neutral. Evidence: PREP-REPORT §5 D5 + this lane's
count (28 '-' rows verified).

=====================================================================
## GROUP C — classification changes (COUNT-CHANGING; coordinator
## adjudication of 2026-12-05 already on record for C1; C2/C3 are the
## same-shape sweep the adjudication ordered)

Common shape (binary-proven): body = exactly 10 bytes
`B9 <obj imm32> E9 <rel32>` = `mov ecx, obj; jmp target`, forwarding
into a per-class one-time init/term-pair registration accessor
(counter++; first call only registers (init,term) with the shared
registry helper; returns `this` unchanged) — byte-identical shape to
ledger-S026 line 309 (0x00ca74f0), which the step-1 audit classified
現代化層. This lane re-ran the byte sweep over S025–S028 (own script):
S025 = 103 thunk rows (101 → 0x008a8440, 1 → 0x00abab70, 1 →
0x007fbee0, all 未実装); S026 = 1 (line 309, already 現代化層);
S027 = 4; S028 = 203 (199 already 現代化層). No E9-only or FF25
thunks exist among S025–S028 work rows (swept, zero hits).

C1. ledger-S025 — the 103 G-C rows (all 関数がない未実装, all already
carry the STEP2-COORDINATOR-NOTE in field 8). Proposed edit (per row):
field 5 関数がない未実装 → 現代化層. Full per-row list (line + VA +
object + target) in the TSV (103 rows) and in
S2-GEN-THUNK-9-STATUS.md candidate table. Census impact: work queue
−103 （未実装 −103); 現代化層 +103; 合格 unchanged; total rows
unchanged. Evidence: S2-GEN-THUNK-9 (opcode census 103/103; targets
0x008a8440 ×101 / 0x00abab70 ×1 / 0x007fbee0 ×1 are one template; the
latter two targets are themselves 現代化層 in G042/G063) + coordinator
adjudication (STEP2-STATUS 2026-12-05 ~14:31) + this lane's sweep
reproducing 103/103 exactly.

C2. ledger-S027 lines 1172–1175 — 4 rows, all 未実装, all
`mov ecx, obj; jmp 0x008a8440`: 0x00cde220 (obj 0x010739bc),
0x00cdf350 (obj 0x01073b28), 0x00cdf8f0 (obj 0x01073bfc), 0x00cdfac0
(obj 0x01073ce0) — the object array continues S025/S026's population.
Proposed edit (per row): field 5 → 現代化層. Census impact: work
queue −4; 現代化層 +4. Evidence: GEN-THUNK-9 §"S027 has 4 further
rows" + this lane's byte sweep (exact 4, in TSV).

C3. ledger-S028 — 3 qualifying exceptions among 199 already-現代化層
same-shape rows: line 280 VA 0x00cef250 (obj 0x0107862c → 0x00abab70),
line 464 VA 0x00cf9ab0 (obj 0x0108c508 → 0x00abab70), line 524 VA
0x00cffd70 (obj 0x0108ed84 → 0x00854b50). For line 524 this lane
disassembled the target 0x00854b50 first-hand: it IS the same
registration-accessor template (counter global 0x01090568; first-call
push term 0x008547e0 / init 0x00854220; call 0x0089f800 — the sibling
of helper 0x0089f820; return this). Proposed edit (per row): field 5
→ 現代化層. Census impact: work queue −3; 現代化層 +3. Evidence:
GEN-THUNK-9 (named 0x00cef250/0x00cf9ab0 as the S028 exceptions) +
this lane's sweep + target disassembly.
GROUP C TOTAL: 110 rows; work queue −110; 現代化層 +110 (on the
Window-13 census basis: 未実装 27,569 → 27,459; 現代化層 51,013 →
51,123); 合格 and total row count unchanged.

=====================================================================
## GROUP D — new-row proposals (coverage gaps)

D1. NEW ROW for the real body at VA 0x00aaa050 =
BSMultiBoundNode::LoadBinary, described by NO row at its own VA (the
G072:66 row keyed there describes a different body — see B2).
Binary facts (S2-ARB-LOADSAVE-ABBC00 Q4, lane-disassembled): body =
push stream; call 0x0082db60 (NiNode::LoadBinary = NiAVObject::
LoadBinary 0x00826d00 + 2× ReadUnsignedInteger + `flags &= ~0x200000`
at +0x30); mov ecx, stream; call 0x0082b560 (ResetStreamState); ret 4.
Identity: RTTI TD 010663f4 (BSMultiBoundNode), vtable 00e8a05c; the
only vtable slot referencing 00aaa050 is at 00e8a0a8 (Load slot +0x4c).
Proposed row (insert into ledger-G072 adjacent to line 66 ONLY if B2
option (i) re-key is taken; otherwise the coordinator picks the home
ledger — the key 00aaa050 is occupied in G072 until then):
field 1 = 0x00aaa050; field 2 = ?LoadBinary@BSMultiBoundNode@@
QAEXAAVNiStream@@@Z (form per sibling rows); field 3 =
src/gamebryo2.2/corelibs/nimain/bsmultiboundnode.cpp (canon-file name
per the class's decomp home — coordinator to confirm against
f3_decomp); field 4 = -; field 5 = 関数がない未実装; field 6 =
`SIG void BSMultiBoundNode::LoadBinary(NiStream& stream) ; CALL
NiNode::LoadBinary(stream) ; CALL stream.ResetStreamState()`; field 7
= (step-1 style search note — to be generated by the applying lane);
field 8 = "NEW ROW per S2-ARB-LOADSAVE-ABBC00 coverage gap #2 via
S2-REPAIR-PREP D1: body previously mis-described by ledger-G072:66."
Census impact: +1 total row, +1 work row （未実装 +1) when added.

=====================================================================
## GROUP E — no-action items (with reasons) / already-applied

E1. S026 VA-offset (CA-38/CA-39): NO ACTION — do NOT "fix". The
ledger FUN VAs in ledger-S026 are the TRUE function entries (SEH
prologue verified at entry by disassembly, ret+int3 boundary before
the next function); the CA chain's working VA = entry + 0x20 (lands
on `mov dword ptr [esp+0xc], 0`) is a chain convention, not a ledger
error. CA-37's earlier "+0x20 offset" reading is superseded by the
CA-38 refinement, confirmed again by RA-F3BLK-CA-39 ("VA-convention —
CONFIRMED"). Also on record from CA-38: the stride break at S026
line 933 (two small non-Setting helpers, true entries 0x00cb5ea0 /
0x00cb5ec0, interleaved) — row identity stays pinned by object VA +
thunk order; no ledger edit. Evidence: STEP2-STATUS CA-38 entry;
S2-RA-F3BLK-CA-39-STATUS.md.

E2. ledger-G041 line 245, VA 00b09c90 (未実装): NO ACTION AVAILABLE.
Held UNIDENTIFIED: VTBL 0x00e967a8 has no COL. This lane re-checked
first-hand: dword at VTBL−4 (0x00e967a4) = 0x00726564 = ASCII "der\0"
string bytes, NOT a COL pointer (a COL pointer would address an
.rdata RTTI Complete Object Locator). No new identification evidence
found; the row stays held pending identification evidence, exactly as
FAM4-PREP §5 / DTORCORE records state. Evidence: FAM4-PREP §5 + this
lane's dword read.

E3. ledger-S016 line 320, VA 0x006d4180: NO LEDGER ACTION. The
identity conflict (decomp caller context claims a SaveGameManager
method) was SETTLED for the binary side by RA-GEN-ACC-1: body is
`mov eax,0x15; ret`, uses no `this`; all 8 call sites consume a plain
value; the ledger row itself is binary-correct (free-function symbol,
trace `RET 0x15`) and now 合格. The residual correction lives in the
decomp caller units / slice record, not in any ledger field.
Evidence: S2-GEN-ACC-1-IMPL + S2-RA-GEN-ACC-1 + S2-GEN-ACC-1R-IMPL
§"Ledger defects found".

E4. BESPOKE-8-PREP §5.3/§5.4: NO LEDGER ACTION. L492: the PREP's
class note was wrong, the ledger is fine (row correctly unflipped).
L264: not a mis-key — it is the family's seam helper row itself;
flagged so the repair pass does not "correct" it out of the family
table. Evidence: S2-BESPOKE-8-PREP §5 items 3–4.

E5. Already-applied annotations — VERIFY ONLY, no further edit:
VAMAP set (G060:11/12/13/368, G073:79, G072:57 — field 8 carries the
ARB text; this lane verified all six), ABBC00 set (G349:174 and
G072:66 — verified), G060 line 391 VA 008d0080 (the optional ARB
VERIFIED note incl. the constant-address correction
&DAT_011a9430 → exe 0x00f79348 is already appended; row 合格, trace
verified element-exact — verified by this lane), G060:272 008cab10
VA-MIS-TITLE annotation (applied; residual text edit is A15), S025
G-C field-8 coordinator notes ×103 (applied; the verdict change is
C1). Evidence: this lane's direct ledger reads 2026-12-06.

E6. ledger-S028 line 526, VA 0x00cffea0 (未実装): NO classification
change — explicitly EXCLUDED from C3. Its body matches the 10-byte
B9/E9 byte pattern (obj 0x0108ef00 → target 0x008474b0), but this
lane's disassembly of 0x008474b0 shows a substantive field-
initialisation body (writes constants at this+0x0/+0x4/+0x8/+0xc/
+0x10/+0x14/+0x18/+0x1c/+0x20…), NOT a registration accessor. Byte
shape alone does not make it G-C substrate; it needs individual
review if pursued. (In TSV as an E row so the sweep is auditable.)

E7. GEN-THUNK-PREP D3/D4 (S025 dual spellings of the onexit
registration / __cdecl marker; ctor args as literals vs DAT_
pointers) and PREP-F3BLK D6/D7: NO LEDGER ACTION — D3/D4 are
normalisation cosmetics with no semantic content; D6 (0x00405570
alignment padding) and D7 (S001 key hygiene: all 843 keys clean, no
duplicates, no '-' keys) are explicitly NOT ledger defects per their
own prep reports. (S001's D4 dual-naming is kept as optional item A7
only because a single callee name aids future greps.)

E8. GEN-S001-SL9-FIX note (wrong vtable value 0xdb466c for L34):
NO LEDGER ACTION — the wrong value appears only in the impl lane's
STATUS prose; grep of the port tree AND the ledger found no match.
Not a ledger defect. Evidence: S2-GEN-S001-SL9-FIX-STATUS.md line 78.

E9. ledger-G011 (RA-G011-L10): NO ACTION — the lane's trace-defect
statement is explicitly that the trace has NO defective element (two
presentational dialect notes only). Recorded here so the repair pass
does not manufacture a fix. Evidence: S2-RA-G011-L10-STATUS.md §62–63.

E10. NiExtraDataController::LoadBinary: NO NEW ROW NEEDED — the class
inherits the shared body 0x008d0e00, correctly carried at
ledger-G061 line 420 under NiPSysModifierCtlr::LoadBinary (both
vtables' Load slots point at 0x008d0e00; ARB-ABBC00 Q2/Q4). Recorded
to close the apparent gap.

=====================================================================
## Method / coverage notes
- STEP2-STATUS.md swept for all brief keywords (68 hit lines read);
  all 1,279 S2-*-STATUS.md files grep-swept for ledger-defect patterns
  (32 files with hits, each read in the relevant part); PREP-F3BLK,
  GEN-THUNK-PREP, PREP-ACCESSORS, FAM4, F4-CENSUS, both ARB-LOADSAVE,
  ARB-RTTI-GAP, ARB-PARTICLE-RTTI, BESPOKE-6/7/8, RA-LOADSAVE-T1/T2/T3,
  RECONCILE-LOADSAVE, GEN-ACC-1..5, CA-37/38/39/53 records all folded
  in above.
- First-hand binary work by this lane: B9/E9 thunk sweep over
  S025–S028 (103/1/4/203, exactly reproducing GEN-THUNK-9's counts);
  disassembly of targets 0x00854b50 (same template) and 0x008474b0
  (NOT the template); disassembly of 005b9530/005b9550 and 0061aa60;
  section+bytes+xref probes for all 14 family-#4 VAs and 0x00c6aca0;
  COL dword check at G041:245's VTBL−4; objdump verification of all 5
  PREP-ACCESSORS D1 bodies; current-state ledger reads for every
  named row (several brief items proved already-annotated — recorded
  as such rather than re-proposed).
- Items marked EVIDENCE-SECOND-HAND: A3, A4 (beyond named examples),
  A10 (full 522 list), A18, A20 (exact row list), B8. Each states its
  re-verification method in place.
- Nothing was edited outside this status file and the scratch dir.
