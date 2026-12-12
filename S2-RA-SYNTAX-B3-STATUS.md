# S2-RA-SYNTAX-B3 — independent element re-audit, SYNTAX-RECHECK class B3 (ResetStreamState version-gate, ×2) — VM, READ-ONLY

- Lane: S2-RA-SYNTAX-B3 (RA pool). Date: 2026-12-05. READ-ONLY audit: no commits, no ledger edits, no port edits.
- Standard: owner 2026-12-05 09:35 trace-not-syntax ruling — PASS only if every trace element (gate condition verbatim, evaluation order, branch targets incl. merged tails, gated side effects, constants) is proven trace-equal between BINARY and port. Binary is arbiter: `~/workspace/openfallout3/playercam-work/Fallout3.exe`, MD5 verified `cca1519163124089e768cfe336c416a5` (matches brief).
- Source record: S2-SYNTAX-RECHECK-1-STATUS.md class B3 (Window 22, STEP2-STATUS.md).
- Scratch/disassembly: `~/workspace/openfallout3/step2-scratch-ra-syntax-b3/` (dis2.txt, dis3.txt, dis4.txt, resolve*.py, vtab.py).

## Exact scope set (stated BEFORE auditing)

| # | Ledger | Line | Ledger VA (col 1) | Canon symbol (col 2) | Canon binary function | Port location (col 4) |
|---|---|---|---|---|---|---|
| B3-1 | ledger-G062.tsv | 52 | 008b01b0 | `?FUN_00a36190@FakeTransformController@@QAEXAAVNiStream@@@Z` | FUN_00a36190 (nitransformcontroller_o2_variant.cpp) | fo3_nif/src/blocks/animation.rs NiTransformController::read |
| B3-2 | ledger-G062.tsv | 102 | 008bb690 | `?FUN_00a44d20@@YGXPAUNiStream@@@Z` | FUN_00a44d20 (niviscontroller.cpp) | branch-p12-anim/crates/fo3_nif/src/blocks/animation.rs: NiVisController::read (NiSingleInterpController::read) |

Note: ledger col-1 VA is the ledger key (FNV-style, as elsewhere in this ledger family); the binary functions to disassemble are the FUN_ addresses in the canon symbols/traces (00a36190, 00a44d20), plus callees: base NiSingleInterpController::LoadBinary and NiStream::ResetStreamState.

## Stage log
- [x] Scope pinned from SYNTAX-RECHECK-1 record + ledger rows read verbatim.
- [x] f3_decomp whole-file context (nitransformcontroller_o2_variant.cpp, niviscontroller.cpp, nisingleinterpcontroller.cpp, nistream.cpp, niinterpcontroller.cpp).
- [x] Binary disassembly (capstone): both gate functions, every conditional-jump target, base LoadBinary, ResetStreamState body; version constant read from exe bytes.
- [x] Port bodies read whole (animation.rs in port-main and branch-p12-anim; particles.rs NiSingleInterpController::read / NiTimeController::read).
- [x] Per-row element enumeration + verdict (below).

## VA resolution (units.json is the bridge; @fnv names are NOT exe VAs)

- ledger-G062 line 52 VA **0x008b01b0** = units.json function {address 0x008b01b0, symbol `?FUN_00a36190@FakeTransformController@@QAEXAAVNiStream@@@Z`, size **34**}.
- ledger-G062 line 102 VA **0x008bb690** = units.json function {address 0x008bb690, symbol `?FUN_00a44d20@@YGXPAUNiStream@@@Z`, size **34**}.

## Binary evidence — the two gate bodies (34 bytes each, byte-shape identical)

B3-1 @ 0x008b01b0, raw `568b74240856e85525000081bed80000006800010a73078bcee892b3f7ff5ec20400`:

```
008b01b0  push esi
008b01b1  mov  esi, [esp+8]              ; esi = NiStream*
008b01b5  push esi
008b01b6  call 0x008b2710                ; base NiSingleInterpController::LoadBinary (units-bound)
008b01bb  cmp  dword [esi+0xd8], 0x0a010068   ; gate: m_uiNifVersion, imm bytes 68 00 01 0a from exe
008b01c5  jae  0x008b01ce                ; unsigned >= -> merged tail (skip)
008b01c7  mov  ecx, esi
008b01c9  call 0x0082b560                ; NiStream::ResetStreamState (units symbols map: ?ResetStreamState@NiStream@@QAEXXZ @ 0x0082b560)
008b01ce  pop  esi                       ; <- merged tail, both branches converge here
008b01cf  ret  4
```

B3-2 @ 0x008bb690, raw `568b74240856e86557010081bed80000006800010a73078bcee8b2fef6ff5ec20400`: identical except base call target **0x008d0e00** and ResetStreamState call rel32 (same target 0x0082b560); gate at 0x008bb69b (same cmp imm 0x0a010068), `jae 0x008bb6ae` = its merged tail (pop esi; ret 4).

Gate elements (both rows): **(E1)** base LoadBinary call FIRST; **(E2)** then load of u32 at [stream+0xD8] (m_uiNifVersion — f3_decomp niviscontroller.cpp NiStream struct: `m_uiNifVersion // +0xd8`); **(E3)** unsigned compare vs constant **0x0A010068** (read from exe immediate bytes, not from decomp text); **(E4)** if version < 0x0A010068: call ResetStreamState; **(E5)** merged tail pop/ret 4 — every conditional-jump target disassembled.

## Gated side effect — ResetStreamState @ 0x0082b560 (units size 107, fully disassembled, dis3.txt)

It is NOT a no-op and NOT a pure state clear. Trace: esi = loader [stream+0x24C]; calls loader read-proc [esi+8] with size 4 / count 1 into a stack u32; **adds returned byte count to loader position [esi+4] (consumes 4 stream bytes)**; then appends the read u32 to the stream's link array at [stream+0x254] (data ptr +0x254, count +0x25C, capacity +0x258): if count == capacity (`jne 0x82b5b5` skips), Reserve via call 0x008cde60 with capacity*2 (`jbe 0x82b5a8` → 1 when capacity 0; `jmp 0x82b5ad` merge) — all internal jump targets disassembled; then stores value at [data + count*4], count++. Matches f3_decomp nistream.cpp FUN_00a645b0 body (read 4-byte value, grow array, append). **Gated effect = +4 bytes consumed from the underlying stream + one u32 appended to the stream link array + possible array reallocation.**

## Base bodies (all jump targets disassembled, dis3.txt)

- **0x008b2710 NiSingleInterpController::LoadBinary** (units size 93): call 0x008a8500 (NiInterpController::LoadBinary); `cmp [esi+0xd8], 0x0a010068; jb 0x8b2768` (merged tail) — interpolator read happens ONLY when version >= 0x0A010068: call 0x0082b5d0 (reads a u32 link index via the same loader-read prologue; -1 → 0, else loaded-object array [stream+0x1F0][index] — dis4.txt), then refcounted assignment to [this+0x34] (old-value InterlockedDecrement/DeleteThis branches `je 0x8b2767`, `je/jne 0x8b2756`, merge at 0x8b2767 → tail 0x8b2768). Confirms f3_decomp nisingleinterpcontroller.cpp (`if (stream.version >= 0x0a010068) { DeserializeObject … }`).
- **0x008d0e00 (B3-2's base; units-bound `?LoadBinary@NiPSysModifierCtlr@@UAEXAAVNiStream@@@Z`, size 52)**: call 0x008b2710, then a SECOND version gate: `cmp [edi+0xd8], 0x14010001; jae 0x8d0e2a` → call 0x0082bee0 (string-table-entry read: loader-reads a u32 index, resolves via string table — dis4.txt); fallthrough (<) → call 0x0082bf90 (fixed-string read); both paths merge to pop/ret 4 tails (0x8d0e25 / after 0x8d0e2a). This reads a name string at this+0x38. (Body 0x008bb690 is vtable-referenced by other NiSingleInterpController-derived controllers — RTTI TD names found at its vtable slots include BSFrustumFOVController and NiPSysModifierFloatCtlr — consistent with a shared LoadBinary shape; the executed bytes at the ledger VA are as disassembled regardless.)

## Port evidence

- B3-1: `NiTransformController::read` (identical text in port-main and branch-p12-anim animation.rs): reads next_controller i32, flags u16, frequency/phase/start/stop f32, target i32, **interpolator i32 unconditionally**. Signature `read<R: Read>(reader: &mut R)` — **no version value is passed in at all**; no comparison, no conditional, no extra read, no link-array append anywhere in the function.
- B3-2: `NiVisController::read` (branch-p12-anim only; absent from port-main) = `NiSingleInterpController::read` = NiTimeController::read (7 fields) + **interpolator i32 unconditionally** (particles.rs). Same: no version parameter, no gate, no name-string read.
- FO3 stream version 20.2.0.7 = **0x14020007** ≥ 0x0A010068 (and ≥ 0x14010001): on FO3-version inputs canon's outer gate is not taken and the base interpolator gate is taken, so parsed fields/stream position agree with the port for B3-1 — agreement is **input-conditional**, exactly as the original ledger record said.

## Verdicts

### B3-1 (ledger-G062.tsv line 52, VA 008b01b0) — **FAIL** (mismatch stands; SYNTAX-RECHECK exclusion was correct)
Named differing elements:
- **G1 — gate condition evaluation absent in port.** Canon evaluates [stream+0xD8] unsigned-< 0x0A010068 AFTER the base load (E2/E3, order proven). Port evaluates nothing — it cannot: its read takes no version argument. A condition evaluation is a trace element under the 09:35 ruling; its absence is not a syntactic-vehicle difference.
- **G2 — gated side effect absent in port.** For version < 0x0A010068 canon calls ResetStreamState, which consumes 4 bytes from the underlying stream and appends that u32 to the stream link array (with conditional Reserve growth). Port has no such consumption or append on any input.
- **G3 — complementary base-gate divergence on the same inputs.** For version < 0x0A010068 canon's base (0x008b2710, `jb` gate) does NOT read the interpolator, while the port reads interpolator i32 unconditionally. On pre-0x0A010068 streams the two traces consume different byte sequences in both directions (canon: reset-read 4 bytes, no interpolator; port: interpolator 4 bytes, no reset read) and produce different stream state.
- Equivalence holds only for version ≥ 0x0A010068. A missing conditional branch whose taken path has real side effects is the branch/early-exit trap named in the ruling — **not** form-only. No PASS, no unproven markers used.

### B3-2 (ledger-G062.tsv line 102, VA 008bb690) — **FAIL** (mismatch stands; SYNTAX-RECHECK exclusion was correct)
- **G1, G2, G3 apply identically** (same gate bytes, same ResetStreamState target; base 0x008d0e00 delegates to 0x008b2710 first, so G3 applies transitively).
- **G4 — additional binary-proven element beyond the ledger's recorded canon trace.** The body at the ledger VA calls base 0x008d0e00, which additionally reads a name string at this+0x38 under a second gate (version vs 0x14010001; on FO3 streams the ≥ path, call 0x0082bee0, consumes a u32 string-table index). The port's NiVisController::read reads no name string on any path. So per the binary body at the row's VA, B3-2 does not agree with the port even on FO3-version stream consumption. Caveat recorded: if the VA binding itself is ever re-keyed (cf. prior ARB VA-mis-binding repairs), G4 is a ledger-repair question — but the B3 gate verdict (FAIL via G1–G3) does not depend on G4.

## Bottom line
**0 of 2 PASS. Both rows genuinely differ in trace, not merely in syntactic form.** The version gate's condition, its post-base evaluation order, and its gated side effects (4-byte stream consumption + link-array append) are all binary-proven, and none exists in the port. The 09:35 ruling does not flip either row; the SYNTAX-RECHECK-1 B3 exclusion is confirmed by fresh binary work. No ledger edits made (read-only lane).

S2-RA-SYNTAX-B3 done.
