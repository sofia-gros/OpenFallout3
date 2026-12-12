# S2-RA-GEN-S001-SL7 — Independent element re-audit of GEN-S001-SL7 (flag/predicate rows)

Lane: S2-RA-GEN-S001-SL7 (VM-side, read-only, independent re-audit). No code changes, no ledger edits, no flips.
Target: commit **dde9279** on A:\Project\openfo3-s2-w27 (stacked on a865b3e), NEW module
`crates/fo3_gamebryo_core/src/flag_predicates.rs` + 1-line lib.rs registration; extra_data.rs untouched.
Binary arbiter: Fallout3.exe VM copy, MD5 **cca1519163124089e768cfe336c416a5** — verified at lane start.

## Fetch / provenance (verified)
- PC `git log` confirms HEAD dde9279 "S001 SL-7: plain flag/predicate rows (19 rows)…", parent a865b3e.
- `git archive -o A:\tmp\sl7-ra.tar dde9279` (2 files) → PC certutil SHA-256
  `607a3764b847d533b6e1fbd8ba42e089b35f74d883c60691b823ed44ab6eda27`; scp copy SHA-256 **identical**.
  flag_predicates.rs SHA-256 f2228d2555261b982dac8e7cea41a249a8adb997293675c78614d929b3cea729 (466 lines).
- PC `git diff a865b3e dde9279 --stat`: exactly 2 files, **467 insertions, 0 deletions**; lib.rs diff is
  exactly `+pub mod flag_predicates;` (line 219). extra_data.rs untouched — confirmed.
- Own disassembly: capstone listings for all 19 bodies + 3 R12 bodies + chain-sum + its 2 callees,
  in `step2-scratch-ra-gen-s001-sl7/dis.txt` (script `disasm_ra.py`).

## R28 POLARITY SETTLEMENT (binary arbitrates — analysis defect CONFIRMED)
Both setter bodies are byte-identical in shape:
```
0x401870 (L24): cmp byte[esp+4],0 ; jne 0x401881
                fall-through (arg==0): or  byte[ecx+0xbc],1   ; ret 4
                0x401881 (arg!=0):     and byte[ecx+0xbc],0xfe ; ret 4
0x405e10 (L164): same with +0xa0, jne target 0x405e21 = the AND 0xfe branch.
```
**arg≠0 CLEARS stored bit 0; arg==0 SETS it.** PAIRS-ANALYSIS §2 R28 ("jne jumps to the OR branch —
arg!=0 sets the bit") is **reversed / wrong**; the IMPL's ANALYSIS DEFECT finding is correct, the ledger
traces (L24/L164: `IF(!enabled) flags|=1 ELSE flags&=0xfe`) agree with the binary, and the implementation
(`apply_inverted_bit_0`: enabled→`&=0xFE`, else `|=1`) matches the binary exactly. Getter-after-set returns
the argument itself, consistent with the R13 inverted getter on the same bytes.

## Per-row verdicts (all bodies disassembled by this lane; binary evidence quoted)

| Ledger | VA | Row | Binary (own disassembly) | Impl | Verdict |
|---|---|---|---|---|---|
| L17 | 0x4017e0 | R5 bit 6 | `mov eax,[ecx+8]; shr eax,6; and al,1; ret` | `flag_bit_6` (>>6)&1 u8 | **PASS** |
| L19 | 0x401800 | R5 bit 17 | same, shr 0x11 | `flag_bit_17` | **PASS** |
| L20 | 0x401810 | R5 bit 25 | same, shr 0x19 | `flag_bit_25` | **PASS** |
| L21 | 0x401820 | R5 bit 30 | same, shr 0x1e | `flag_bit_30` | **PASS** |
| L23 | 0x401860 | R13 +0xbc inv b0 | `movzx eax,byte[ecx+0xbc]; not al; and eax,1; ret` | `InvertedFlagByteBc::inverted_bit_0` (!b&1) u32 | **PASS** |
| L163 | 0x405e00 | R13 +0xa0 inv b0 | same, +0xa0 | `InvertedFlagByteA0::inverted_bit_0` u32 | **PASS** |
| L203 | 0x408d70 | R13 +0x28 inv b0 | same, +0x28 (4-byte movzx form) | `ByteFlagsAt28::inverted_bit_0` i32 | **PASS** |
| L25 | 0x401890 | R14 +0x80 bit 2 | `movzx eax,byte[ecx+0x80]; shr eax,2; and eax,1` | `ByteFlagAt80::bit_2` u32 | **PASS** |
| L200 | 0x408ce0 | R14 +0x28 bit 5 | same, +0x28 shr 5 | `ByteFlagsAt28::bit_5` i32 | **PASS** |
| L201 | 0x408cf0 | R14 +0x28 bit 6 | same, +0x28 shr 6 | `ByteFlagsAt28::bit_6` i32 | **PASS** |
| L24 | 0x401870 | R28 setter +0xbc | see settlement above | `set_inverted_bit_0` (Bc) | **PASS** |
| L164 | 0x405e10 | R28 setter +0xa0 | see settlement above | `set_inverted_bit_0` (A0) | **PASS** |
| L84 | 0x403250 | R15 idx3 >0 | `xor eax,eax; cmp dword[ecx+0xc],eax; setg al; ret` | `dword_index_3_is_positive` (values[3]>0) i32 | **PASS** |
| L116 | 0x404590 | R15 +0xac >0 | same shape, +0xac, setg | `CounterAtAc::is_positive` i32 | **PASS** |
| L122 | 0x404650 | R15 +0xa8 >0 | same shape, +0xa8, setg | `CounterAtA8::is_positive` bool (ledger SIG is bool) | **PASS** |
| L117 | 0x4045a0 | R35 +0xac <0 | same shape, +0xac, **setl** | `CounterAtAc::is_negative` i32 | **PASS** |
| L123 | 0x404660 | R35 +0xa8 <0 | same shape, +0xa8, **setl** | `CounterAtA8::is_negative` i32 | **PASS** |
| L56 | 0x4022f0 | R30 bit8→+0 | `eax=[ecx+0x14]; edx=[eax+0x58]; shr edx,8; test dl,1; je→mov eax,[ecx]; else xor eax,eax` | `dword_at_0_gated_by_holder_bit_8` i32 | **PASS** |
| L58 | 0x402330 | R30 bit7→+8 | same, shr 7, je→`mov eax,[ecx+8]` | `dword_at_8_gated_by_holder_bit_7` u32 | **PASS** |

Element notes per group:
- R5: logical shr of the +8 dword, only bit tested; no gating/other fields. Canon `and al,1` leaves upper
  EAX as shr residue, but every R5 ledger SIG is bool (L17) or unsigned char (L19–L21) — the defined
  return width is AL only, value 0/1; impl u8 matches exactly (see D-SL7-2).
- R13: `not al` then `and eax,1` — only stored bit 0 matters, higher stored bits provably irrelevant;
  impl `(!byte & 1)` is the same element. Return widths per SIG (uint/uint/int) matched by u32/u32/i32.
- R14: non-inverted, `and eax,1` full-width 0/1; widths per SIG matched (u32 for L25 uint, i32 for L200/L201 int).
- R15/R35 sign tests: signed compare against 0 (`cmp dword,0` + setg/setl after `xor eax,eax`).
  Zero → 0 on BOTH setg and setl; negative → setg 0 / setl 1; i32::MIN is negative, MAX positive.
  Impl Rust `>0` / `<0` on i32 reproduces this exactly, including zero and MIN/MAX edges.
- R30 chain: holder pointer at owner +0x14 dereferenced unconditionally; gate dword at holder +0x58;
  bit 8 gates owner dword +0 only, bit 7 gates owner dword +8 only (independence verified in bytes —
  separate bodies, separate shr counts 8/7, separate return loads [ecx] vs [ecx+8]); gated → 0, else the
  raw dword. Impl matches, including the signed reinterpretation for L56 (SIG int; test plants
  0xFFFF_FFFF → −1). L58's SIG is void* — the body returns the raw +8 dword; the model returns it as a
  u32 value, bit-identical on this 32-bit target; no pointer identity/arithmetic is claimed by the row.

**Result: 19 / 19 PASS, 0 FAIL.**

## Exclusion judgement — R12 (L13 / L146 / L160): CONFIRMED, exclusion correct
All three bodies disassembled by this lane, identical shape:
```
L13  0x401630: test byte[ecx+0x80],1; je → mov dword[esp+4],0; jmp 0x4036d0
               else fild dword[ecx+0x7c]; ret 4
L146 0x405550: test byte[ecx+0x1c],1; je → arg=0; jmp 0x4036d0 ; else fild dword[ecx+0x18]; ret 4
L160 0x405ce0: test byte[ecx+0x64],1; je → arg=0; jmp 0x4036d0 ; else fild dword[ecx+0x60]; ret 4
```
Chain-sum at **0x4036d0 (ledger line 97, itself 関数がない未実装)** disassembled: returns 0.0 only when
[this+8]==0 && [this+4]==0; otherwise walks the [this+8] chain, per node checks the holder flag
(+0x14 → +0x58, shr 0x16 &1) and **calls 0x402710 (ledger line 63, 未実装)** accumulating a float sum,
then post-processes: sum<0 → 0.0, else **calls 0x401f30 (ledger line 44, 未実装)** and returns its result.
Ledger lines 44/63/97 all verified 未実装 in the canonical ledger-S001.tsv in this lane.
Therefore on the flag-clear path the R12 return value is **entirely** the chain-sum function's result,
which itself depends on two further unimplemented rows. The rows are **not element-faithfully
implementable yet**; implementing only the flag-set fild branch would be a false half-port. Exclusion
(22 → 19) is correct and binary-grounded.

## Disclosure judgements
- **D-SL7-1 (R30 holder modelled as its +0x58 flag dword; null-holder fault not represented) —
  NON-BLOCKING.** Reasons: both R30 bodies (and the same chase in chain-sum 0x4036d0 and the neighbouring
  body at 0x402310) dereference the holder with **no null check anywhere in canon**, so a null holder has
  no defined return value in the original — it faults. Under the owner's standing rule (2026-12-05),
  undefined behaviour is outside the 100% match target. Reachability of a null holder cannot be proven
  either way from these bodies, but it does not matter: on every defined path the model's stored
  holder_flags reproduces the gate element exactly (bits, independence, returned dwords all verified).
  Modelled item named: the pointer chase itself and the null case are **modelled / not element-proven**
  — disclosed, with no defined behaviour left unrepresented.
- **D-SL7-2 (return widths) — NON-BLOCKING.** Reasons: verified against ledger SIGs and bytes for every
  row. R5's canon `and al,1` makes only AL meaningful and its SIGs are bool/unsigned char, so the unified
  u8 loses nothing (values 0/1 identical). All other rows' impl widths match their own SIGs
  (R13 u32/u32/i32, R14 u32/i32/i32, sign tests i32 except L122 bool — impl returns bool there, setters
  void, L56 i32 per int SIG, L58 u32 for the raw dword under a void* SIG). No row's binary returns a
  wider meaningful value than the model carries.
- **D-SL7-3 (owner structs store only touched fields, offsets in docs) — NON-BLOCKING.** Reasons: this
  lane verified that each of the 19 bodies touches **exactly** the field(s) its model struct stores and
  no other owner field (single dword / single byte / holder +0x58 + own +0,+8 for R30). There is no
  observability gap *for these rows*: the rows' complete element set is the modelled fields. The ledger
  SIGs name distinct canon owner classes per group, so separate small structs (incl. separate Bc/A0
  structs for two distinct owners with the same shape) are the faithful placement; the new-module
  placement (not extra_data.rs) is correct because none of these rows are ExtraDataList methods.

## Naming / address grep (on the fetched +467 lines)
flag_predicates.rs: **no** decompiler identifiers (FUN_ / DAT_ / Cls_ / GlobalObjectO2 — grep clean),
**no canon VAs** in code or docs. The only hex in the new file is struct field offsets in doc comments
(+0x8, +0x14, +0x58, +0xBC, +0xA0, +0x80, +0x28, +0xAC, +0xA8, +0xC — field documentation, the landed
convention, not addresses) and test constants (0xFE mask, planted values). lib.rs change is the single
registration line only; the two FormID hex comments grep hits in lib.rs are pre-existing lines outside
this commit's diff. **Clean.**

## Test audit (11 new tests in source — count verified by grep: 11 `#[test]`)
The 151-total / 140-baseline run result (151 passed, 0 failed) is **recorded from the IMPL status, not
independently re-run in this lane** (read-only lane; tree lives on the PC) — recorded-not-claimed.
Discrimination, from source:
- R5: per-bit set/clear for all 4 bits **plus** neighbouring-bit plants (±1 around each target) and
  all-ones — an off-by-one shift fails. Strong.
- R13 getters: stored 0x00/0x01/0xFE/0xFF/0x02/0x80 across all three owners — proves inversion and
  higher-bit irrelevance. Strong.
- R28 setters: complement of argument asserted on the stored byte, other-bit preservation (0xA0 base,
  Bc), getter round-trip on both owners. Strong.
- R14: 0xFB plant (all bits but bit 2) for +0x80; bits 5/6 independence + neighbour plant 0x90 (bits 4,7)
  for +0x28. Strong.
- Sign tests: +1/−1/0 discrimination, zero gives 0 on both predicates, i32::MIN negative / MAX positive
  (catches an unsigned-compare implementation). Strong for CounterAtAc and the index-3 function
  (index discrimination planted: [9,9,9,−1] → 0).
- R30: gate independence in both directions, both-clear passthrough incl. 0xFFFF_FFFF → −1 (signed cast)
  and 0x8000_0000, neighbouring holder bits 9/6 planted as non-gating. Strong.
Named weaknesses (non-blocking):
- W1: CounterAtA8's own tests plant only 7/0/−7 — no MIN/MAX edge for the A8 owner specifically
  (the Ac tests prove the shared pattern; A8's code is a separate copy of the same `>0`/`<0` elements).
- W2: the A0 setter test starts from 0x00, so other-bit preservation for the A0 owner is covered only
  via the shared `apply_inverted_bit_0` helper + the Bc preservation test, not directly on A0.
- W3: `dword_index_3_is_positive` takes a slice and would panic on len<4; canon reads [ecx+0xc]
  unconditionally. The precondition is a modelling surface of the free-function form — no test or doc
  states it. No binary element is misrepresented for any in-domain input.

## Placement judgement
New module `flag_predicates.rs` in fo3_gamebryo_core with per-owner small structs: **correct**.
These are free predicates/setters on distinct non-ExtraDataList owner classes (ledger SIGs), the brief's
scoped-test crate is fo3_gamebryo_core, and extra_data.rs is verified untouched by the commit diff.

## VERDICT
**19/19 PASS. 0 FAIL.** R28 polarity settled from the bytes: arg≠0 CLEARS bit 0 (analysis §2 R28 is
reversed; IMPL followed the binary — correct). R12 exclusion (3 rows) confirmed binary-grounded.
Disclosures D-SL7-1/2/3 all NON-BLOCKING with reasons above; the only modelled / not element-proven
items are the D-SL7-1 null-holder fault path (canon-undefined, out of target) and the recorded-not-claimed
test-run total (151) taken from the IMPL record. Test weaknesses W1–W3 named, none blocking.
Residual risk: none identified beyond W1–W3 and the D-SL7-1 modelled item.
