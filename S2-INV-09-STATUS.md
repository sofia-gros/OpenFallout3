# S2-INV-09 STATUS — NiSprintf destination-size semantics, PROVEN from the binary (手順⑦の②)

Lane: INV-09 (investigation only — no port code modified, no ledger flipped).
Date: 2026-12-07 (JST). Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe,
SHA-256 03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107.
ImageBase 0x400000, .text VA 0x401000 / file off 0x400. Key disassembly extracts: inv-09/evidence.txt.
Trigger: RA-51 MISMATCH on nicolor rows 0083f960 / 0083f9c0; RA-56 MISMATCH on niplane row 00833040.

## VERDICT (one paragraph)
NiSprintf (0x007ff7e0) is byte-for-byte the nisystem.inl wrapper RA-56 found in canon:
`if (!size) return 1; result = vsprintf_s(buffer, size, format, args); buffer[size-1] = 0; return result;`
The CRT callee in this binary is the statically linked VS2005-era secure bounded-vsnprintf chain,
whose OVERFLOW behaviour is exactly the vsprintf_s contract: **no truncated string is ever produced.**
If the formatted length L satisfies L ≤ size−1, the full text is stored, NUL at buffer[L], return L.
If L ≥ size (text + NUL does not fit), the CRT sets buffer[0] = 0 (empty string), sets errno = ERANGE,
invokes the invalid-parameter handler with (NULL,NULL,NULL,0,0), and would return −1 — and since
**no custom invalid-parameter handler is registered anywhere in the shipped binary (proven below)**,
the default disposition is _invoke_watson: **the process terminates; NiSprintf never returns.**
The overflow input class therefore has no canon output string at all.

## 1. The wrapper at 0x007ff7e0 (47 bytes, file off 0x3febe0) — byte evidence
Bytes: `56 8b 74 24 0c 85 f6 75 05 8d 46 01 5e c3 8b 4c 24 10 57 8b 7c 24 0c 8d 44 24 18
50 51 56 57 e8 ad 17 40 00 83 c4 10 c6 44 37 ff 00 5f 5e c3` (then cc padding).
Decode (cdecl; args buffer, size, format, ...):
- esi = size; `test esi,esi; jne main` — size==0: `lea eax,[esi+1]` → **return 1, no call, no writes**. Matches inl `if (!size) return 1;` exactly.
- edi = buffer, ecx = format, eax = &first vararg (va_list); pushes (buffer, size, format, va_list);
  `call 0xc00fb1`; `add esp,0x10`.
- `c6 44 37 ff 00` = `movb $0, -1(%edi,%esi)` → **buffer[size−1] = 0, unconditional**, after the call. Matches inl.
- eax (callee return) preserved through the movb → wrapper returns the callee's value.

## 2. The callee chain (all internal, statically linked CRT — no MSVCR*.dll in the import table)
Import DLL list (16 entries: COMCTL32, d3d9, XINPUT1_3, KERNEL32, USER32, GDI32, ADVAPI32, SHELL32,
ole32, d3dx9_38, WSOCK32, DINPUT8, WINMM, DSOUND, binkw32, libvorbisfile) contains NO CRT DLL → /MT static CRT, as units.json states.
- 0xc00fb1: bounded-vsnprintf entry — forwards (buffer, size, format, NULL locale, va_list) to 0xc00f2b.
- 0xc00f2b (_vsnprintf_l level): validates format≠NULL (else EINVAL + handler + −1); pushes the output
  routine pointer 0xc0e314 and calls the shared worker 0xc00e61. Post-processing of worker return:
  any negative → `mov [buffer], 0` (buffer[0]=0); return == −2 → errno=ERANGE (0x22), then
  `call 0xc01e67` (invalid-parameter dispatcher) with (0,0,0,0,0), then return −1.
- 0xc00e61 (worker): builds stream {ptr=buffer, cnt=min(size, INT_MAX), base=buffer, flag=0x42 (_IOWRT|_IOSTRG)},
  calls 0xc0e314 (__output_l). Then: retval≥0 and remaining cnt≥1 → NUL at current ptr, return retval;
  retval≥0 and cnt==0 (exact fill) → calls _flsbuf(0,stream)=0xc0d3fe, which for an _IOSTRG stream sets
  errno=ERANGE and returns −1 → falls into the negative path; negative path writes buffer[size−1]=0 and
  returns −1 if remaining cnt≥0, **−2 if cnt<0**.
- 0xc0e314 (__output_l) + store helper 0xc0e273 (write_char): per char, `dec stream.cnt; if negative →
  _flsbuf` → −1 → `chars_written |= −1` (latched −1); loops bail once chars_written==−1.
  So on truncation __output_l returns −1 with stream.cnt ≤ −1 → worker returns **−2** → handler path above.
  On exact fit (L == size) __output_l returns L with cnt==0 → _flsbuf path → also **−2**.
  On fit (L ≤ size−1) returns L, cnt ≥ 1 → NUL written at buffer[L].

Resulting semantics for NiSprintf(dest, size, fmt, ...), size > 0, L = formatted length:
- L ≤ size−1: dest = full formatted text; NUL at dest[L] (worker's write; NiSprintf's dest[size−1]=0 lands beyond it, invisible); return L.
- L ≥ size: dest[0] = 0 (empty); errno = ERANGE; invalid-parameter handler invoked with all-NULL args;
  NiSprintf also writes dest[size−1]=0; would return −1 **if** a permissive handler let execution continue.
  There is NO input for which a truncated prefix is returned. (A genuine output error with cnt≥0 would
  return −1 without the handler; unreachable for these call sites' format strings — %s of a C string,
  %5.3f / %g of floats, which always produce output, incl. MSVC's 1.#INF-style renderings.)

## 3. Invalid-parameter handler registration — DEFINITIVE: none
- Dispatcher 0xc01e67 (_invalid_parameter): pushes the dword stored at **0x1179af8** (the CRT handler
  slot), passes it through the checked-call helper 0xc0c00d; if the result is 0 → `push 2; call 0xc0f5da;
  jmp 0xc01d6b` = _invoke_watson body (builds exception/context records, calls the fault-report API) →
  process termination. If non-zero it tail-jumps to the handler with the original 5 args.
- Whole-.text scan (full objdump of the shipped exe): the slot 0x1179af8 is referenced by EXACTLY TWO
  instructions — the dispatcher's read (0xc01e6a) and ONE store at 0xc01d65.
- The store is the whole 10-byte CRT setter 0xc01d61 (`mov eax,[esp+4]; mov [0x1179af8],eax; ret`).
  It is called from EXACTLY ONE site: 0xc06b62, inside the CRT fan-out initializer 0xc06b4d, which passes
  one CRT-computed value (result of 0xc0c004(), the checked-call helper applied to 0) to ALL sibling CRT
  handler setters (purecall/new/terminate/unexpected family + this one). 0xc06b4d is itself called from
  exactly one site, 0xc0c426, inside the CRT's pointer-encoding lazy-init routine. No game/unit code
  anywhere in the image calls the setter or touches the slot; canon tree likewise has no
  _set_invalid_parameter_handler (RA-56's grep). The slot's on-disk initial value is 0x37c63614
  (a CRT-encoded sentinel, not a code pointer into game code).
- CONCLUSION: the shipped binary registers NO custom handler. On overflow the default VS2005
  disposition applies: _invoke_watson → the process terminates. The "permissive handler → empty
  string" branch is unreachable in this binary; it is recorded only because the CRT code contains it.

## 4. Corrected capacity arithmetic (fits condition is L ≤ size−1; prefix counts INSIDE the size)
- nicolor 0083f960 NiColor::GetFormattedString: call site 0x83f9a4 byte-confirmed — edi = strlen(prefix)+0x22
  is BOTH the _NiMalloc size (call 0x89e810) and the NiSprintf size arg; format at 0xe22f8c =
  "%s = (%5.3f,%5.3f,%5.3f)". size = uiLen+34 → fits iff L ≤ uiLen+33, i.e. **at most 33 chars beyond the
  prefix** (RA-51's 33 CONFIRMED — as a fits bound, not a truncation length). Beyond-prefix minimum is 22
  (7 skeleton + 3×5), spare 11. RA-51's witness (r=g=b=12345.678, prefix "") gives L=34 ≥ size=34 →
  canon does NOT return a 33-char string: buffer emptied + handler → process terminates.
- nicolor 0083f9c0 RgbaColor::ToString: call site 0x83fa0b byte-confirmed — edi = strlen+0x24; format at
  0xe22fa8 = "%s = (%5.3f,%5.3f,%5.3f,%5.3f)". size = uiLen+36 → fits iff L ≤ uiLen+35, i.e. **at most 35
  chars beyond the prefix** (RA-51's 35 CONFIRMED, same correction). Minimum beyond prefix 28
  (8 skeleton + 4×5), spare 7. RA-51's witness (123.456 ×4, prefix "") gives L=36 ≥ size=36 → same handler path.
- niplane 00833040: call site 0x83308a byte-confirmed — `call 0x7ff7e0`, the SAME NiSprintf (answers
  RA-56's question 4 from the binary: yes, identical callee). edi = strlen(prefix)+0x38 is both alloc and
  size; format at 0xe218f4 = "(%g,%g,%g), %g". size = prefix_len+56 → fits iff L ≤ prefix_len+55.
  RA-56's worst case L=58 → overflow for prefix_len ∈ {0,1,2} → same disposition: handler → termination.
- All three callers ignore NiSprintf's return value and return the buffer pointer (byte-checked at all
  three sites) — consistent with the fits case being the only case that ever returns in practice.

## 5. What this means for the fix lanes (modelling guidance, not a verdict change)
- Do NOT implement "truncate to size−1 chars": canon never produces a truncated string.
- Fits case (L ≤ size−1): return the full formatted string — the current port already matches here.
- Overflow case (L ≥ size): canon behaviour is process termination via the invalid-parameter handler
  (default _invoke_watson; no custom handler exists in the binary). There is no canon result string to
  reproduce; how the port models a canon process-abort for this input class (e.g. panic/abort) is a
  coordinator decision. The empty-string outcome would require a permissive handler that this binary
  does not register, so empty-string modelling would NOT match the shipped canon either.
- RA-51's and RA-56's MISMATCH verdicts stand and are strengthened: the port returns the full text on
  inputs where canon terminates the process.

## Provenance / limits
- Everything above is from the VM copy of Fallout3.exe (hash in header); the PC original was not
  cross-checked — not needed, as every claim is internal to this one binary image. Scratch + evidence
  extracts in ~/workspace/openfallout3/inv-09/ (evidence.txt, sections.txt, pe_headers.txt, output_l.asm).
- The CRT functions are identified by behaviour/structure (static /MT CRT, no symbol table in the exe);
  names like _vsnprintf_l/__output_l/_flsbuf are the standard CRT names for these byte-proven roles.
  The observable contract stated in §2/§3 does not depend on the naming.
