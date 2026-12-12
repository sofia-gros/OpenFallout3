# S2-HKSTRINGPTR-PREP — Havok string-pointer holder assign-from-C-string: real VA + behaviour

Lane: S2-HKSTRINGPTR-PREP (VM-side binary investigation, OpenFallout3 STEP 2).
Started 2026-12-05 20:18 JST. Read-only: no code, no commits, no ledger edits.
Scratch: ~/workspace/openfallout3/step2-scratch-hkstringptr-prep/
(disx.py capstone harness, xref.py, scan scripts inline).
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5
cca1519163124089e768cfe336c416a5 — VERIFIED this lane (matches brief).

## HEADLINE RESULT
- The holder's TU-mate helpers ARE pinned to real VAs and byte-verified
  (strdup 0x00923640, strndup 0x00923680, strlen/strcpy/CopyIfNonEmpty,
  heap alloc 0x008f6f60 / heap free 0x008f6f90, default-ctor body
  0x0063bf80). Full traces in §2.
- The assign-from-C-string itself (FNV FUN_00cb0c10) has NO isolable
  out-of-line body in the exe. This is a positive finding, not a search
  failure: exhaustive shape scans (§3) prove no function in the binary
  implements "free old + strdup into [this+0]" for a 1-dword holder, and
  the one binary-verified caller (FUN_00c7e3b0, real body @0x8e7130)
  performs the name assignment as a PLAIN POINTER STORE with no call.
  The assign is inlined as a store (possibly ICF-folded with identical
  1-dword setters); there is no unique VA to pin. Details + the exact
  remaining gap in §3.
- Ledger census (§4): the assign/copy-assign/set-len/helper FNVs have
  NO ledger rows of their own anywhere. The holder's TU operations that
  DO have subject rows are the 20 rows of ledger-G087 — all already
  classified 現代化層 (modernisation layer).

## Stage lines
- [done] Background status read; exe MD5 verified.
- [done] Callers located in decomp; units.json bindings mined.
- [done] TU-mate helpers disassembled + traces derived (ctor, strdup,
      strndup, strlen/strcpy/copy, heap alloc/free).
- [done] Assign hunt: caller-body verification (FUN_00c7e3b0 @0x8e7130)
      + exhaustive function-shape scans over function_index.json.
- [done] Ledger census across all chunks + FUNCTION-INVENTORY.
- [done] Slice proposal (§5).

## 1. The holder (layout)
- One dword field only: `const char* m_stringAndFlags` (decomp views:
  `ExternalLinkString { unsigned int tagged; }` in hkresourcehandle.cpp;
  `Se5b160_StrPtr { const char* m_pcText; }` in blk_00e40000_o2.cpp;
  `hkStringPtrE462 { char* m_pcText; }` in hkpgravitygun.cpp).
- `cString()` = stored value & ~1u (decomp Se5b160_StrPtr, in-struct
  body): bit0 of the stored pointer is a flag, masked off on read.
  This is the ONLY flag operation verified anywhere for this holder.
- No small-string/inline case: the field is a bare pointer; there is no
  capacity/length field and no inline buffer in any decomp view.

## 2. Verified real VAs + element traces (binary-read this lane)

### 2a. Default construction — FNV FUN_00cb0a60, real VA 0x0063bf80 (11 bytes)
units.json binding: `??0FUN_00cb0a60@@QAE@XZ` in
src/havok/common/base/container/string/hkstringptr.cpp (also ledger-G087
line 16). Byte-verified body:
```
mov eax, ecx            ; this
mov ecx, [0x00e207a8]   ; shared global dword
mov [eax], ecx          ; field = global
ret
```
Trace: field := dword_at(0x00e207a8). That address lies in .rdata
between the "%g)" format string and "ExtraData"; its file content is
0x00000000 (four zero bytes — the "" location), and NO instruction
anywhere in the exe writes to it (searched A3 / C7 05 / 89 0d/15/1d/
35/3d forms — zero hits; .rdata is read-only at runtime anyway).
⇒ Default holder value = 0 (null pointer, flag bit clear);
cString() of a default holder = NULL.
CAVEAT (identity strength): an 11-byte "field := global dword" body is
generic — the same global 0x00e207a8 is also loaded by a Gamebryo
refcounted-string class (functions at 0x422920 / 0x422950, which
compare against it and free ptr−8). The units byte-match proves this
exe function matches the decomp hkstringptr.cpp ctor body; it does not
by itself prove class identity. The trace element (field := 0) is
unaffected: every candidate class sharing this body defaults to 0.

### 2b. Copy helper (strdup) — FNV FUN_00cb1160, real VA 0x00923640 (59 bytes)
units-bound in hkstringptr.cpp; byte-verified, matches the decomp
"community match, verified" body instruction for instruction:
```
push esi; push edi
edi = arg0 (text)                       ; __cdecl (const char*, void* unused)
push edi; call 0x009233f0               ; strlen(text)   [FNV FUN_00cb10d0]
esi = eax + 1                           ; size = strlen+1
eax = [0x010f3170]; push eax
call [0x00d9b080]                       ; TlsGetValue(tlsIndex) -> thread heap
push 0x16; push esi; ecx = heap
call 0x008f6f60                         ; heap->alloc(size, class 0x16)
esi = result
push edi; push esi; call 0x009233b0     ; strcpy(result, text) [FNV FUN_00cb1090]
return esi
```
Elements: NO null check on text (null → strlen(null)); NO flag bit set
on the result (plain owned heap pointer returned); allocator is the
per-thread Havok heap from TLS slot [0x010f3170], alloc method
0x008f6f60(thiscall heap; args size, memoryClass=0x16), copy via
0x009233b0 (strcpy, includes terminating NUL).

### 2c. Bounded copy helper (strndup) — FNV FUN_00cb11b0, real VA 0x00923680 (76 bytes)
units-bound in hkstringptr.cpp (fnv_00cb11b0 namespace); byte-verified:
```
length = strlen(arg0)                   ; call 0x009233f0
if (length > maxLen) length = maxLen    ; signed compare (jle)
heap = TlsGetValue([0x010f3170])        ; via [0x00d9b080]
buf = heap->alloc(0x008f6f60)(length+1, 0x16)
CopyIfNonEmpty(0x009233d0)(buf, src, length)   ; copies only if length!=0
buf[length] = 0
return buf
```
Allocator call arguments identical in shape to 2b (class 0x16).
CRITICAL: this function has ZERO callers in the whole exe — no E8
call and no E9 tail-jump references it (full .text scan this lane).
The set-with-length variant (FNV FUN_00cb0c50) therefore has no
out-of-line presence either.

### 2d. Heap free counterpart — real VA 0x008f6f90
Identified from verified call sites: the font function at 0xa59c90
allocates (0x80, class 0x16) via 0x8f6f60 and releases the buffer via
`heap->0x8f6f90(ptr)` (thiscall, heap in ecx, one stack arg = pointer).
Field-setter functions at 0xa49b80 / 0xa80190 also use it (see §3).

### 2e. TU-mate string primitives (units-bound, ledger-G087 rows)
- strlen  FNV FUN_00cb10d0 @ 0x009233f0 (19 B) — calls CRT strlen.
- strcpy  FNV FUN_00cb1090 @ 0x009233b0 (29 B) — byte loop incl. NUL.
- CopyIfNonEmpty @ 0x009233d0 (18 B) — if (count) memcpy-core(count).

## 3. The assign-from-C-string (FNV FUN_00cb0c10): evidence + gap

Decomp shape (synthetic, blk_00ca0000_o2.cpp 16647-16655): thiscall
(this, const char* s) → calls helper FUN_00cb0b10(self, s, −1) →
returns this. Siblings on the same helper: copy-assign FUN_00cb0c30
(other.cString(), −1) and set-with-len FUN_00cb0c50 (s, len).

Binary hunt, in order:
1. units.json: no binding for FUN_00cb0c10 / 0c30 / 0c50 / 0b10 as
   hkStringPtr operations (only hit is the unrelated G351 name
   collision `?FUN_00cb0c10@ThunkSecondary@@UAEXXZ` @0x00922680, a
   no-arg virtual thunk — NOT this assign). Exe bytes at the FNV
   address 0x00cb0c10 are mid-function EH epilogue (per INI lane).
2. Caller verification — hkaBone caller FUN_00c7e3b0 IS located in the
   binary at real VA 0x8e7130, proven by four independent anchors:
   (i) `if (!root) return;` with root at this+0x58; (ii) call to
   units-bound FUN_00c802d0 @0x8f1d20 with payload taken at [eax+8];
   (iii) call to units-bound FUN_00c7b4f0 @0x8e5520 with (this,
   payload, &records, &map); (iv) skeleton-holder check
   [this+0x2a4]+0xc == 0 before building, and afterwards the decomp's
   exact record-free idiom `Deallocate((char*)r − r[−1])` via
   0x86ba60 on manager 0x1090a78.
   In that real body, the per-bone name step is NOT a call: the loop
   takes record->[0] (the name char*), allocates an 8-byte node from
   the thread heap freelist (bucket heap+0x40, fallback
   0x8f6800(1, 0x3b)), stores node->[0] = name, node byte [4] = 1, and
   stores the node pointer into the names array. NO assign call, NO
   FUN_00cb1410 pool call. ⇒ For this caller the decomp's
   `bone.m_name.FUN_00cb0c10(FUN_00cb1410(name))` is a semantic gloss,
   not the binary's call structure; this caller cannot yield the
   assign's VA. (The 8-byte {ptr, flag=1} node is a Fallout-side
   skeleton structure, not the Havok holder itself.)
3. Exhaustive shape scans over f3_decomp build/function_index.json
   (all indexed function starts, capstone, this lane):
   - Every indexed function ≤400 B that calls strdup 0x923640 or
     strndup 0x923680: exactly 11 — 0x56b7c0, 0x933760, 0x93c520,
     0x943180, 0x9b2f10, 0xa29500, 0xa297f0, 0xa484b0, 0xa49b80,
     0xa4a7b0, 0xa80190. All identified as other operations (map
     inserts, data-object field sets, Tok array duplication, name
     formatting). The only thiscall/ret-4 free-old+strdup functions
     are 0xa49b80 (field at this+0x14) and 0xa80190 (field at
     this+0x8): they free the old field UNCONDITIONALLY via
     heap->free 0x8f6f90 (no null check, no flag test — freeing the
     default/null or a literal would go straight to the heap free)
     and store strdup(s) at a NON-ZERO field offset. Neither is a
     1-dword holder at offset 0, and neither masks/tests bit0.
   - Every indexed function ≤240 B that calls heap-free 0x8f6f90 AND
     tests/masks bit0 (`test reg,1` or `and reg,0xfffffffe`): ZERO.
   - Class-0x16 allocations (push 0x16 before call 0x8f6f60) occur at
     exactly 3 sites in the exe: strdup, strndup, and the font
     function 0xa59c90. No fourth (helper) allocation site exists.
   - strndup 0x923680: zero E8/E9 callers in the entire .text.
CONCLUSION: no out-of-line function in the shipped binary implements
a copying/freeing assign for this holder. The assign's observable
behaviour at the verified call site is a plain pointer store of the
source pointer (no copy, no allocation, no free of the old value).
The out-of-line FUN_00cb0c10 was either inlined at every call site in
exactly that store form, or ICF-folded with other identical 1-dword
pointer setters — in both cases NO unique real VA exists to pin, and
none is guessed here.
REMAINING GAP (precise): the ExternalLinkPair caller
(ExternalLinkHandle::FUN_00e2e040, ledger-G158) and the hkError /
mouse-spring / gravity-gun callers could not be isolated to real VAs
(their TUs bind only unrelated functions in units.json), so the store
form is proven for the skeleton caller and inferred — not proven —
for the Havok-side callers. Closing this gap needs a Ghidra-grade
pass over the hkresourcehandle TU (e.g. anchoring on the
hkArray<ExternalLinkPair> resize + pair placement-construction), or a
coordinator ruling accepting the store semantics.

### Traces for the four requested operations
(a) assign-from-C-string: [this+0] := s (plain store; returns this).
    No allocator call, no conditional, no free of the old value, no
    copy — proven at call site 0x8e7130 (name field), inferred for
    the holder proper (gap above). Null/empty: storing NULL or ""
    is indistinguishable in this form (pointer stored verbatim);
    cString() afterwards returns the stored pointer & ~1.
(b) default construction: [this+0] := 0 (trace §2a, byte-verified).
(c) destruction/release: NO out-of-line release body exists for this
    holder in any decomp view (no dtor is declared for ExternalLink-
    String / hkStringPtrE462 / Se5b160_StrPtr), and the §3 scans find
    no flag-tested heap-free function. Consistent with (a): a
    non-owning holder has nothing to release. The owned buffers made
    by the §2b/2c helpers are released by their owners via
    heap->free 0x8f6f90(ptr) — that is the only verified free.
(d) copy-assign from holder (FNV FUN_00cb0c30): decomp forwards
    other.cString() (i.e. other field & ~1) into the same assign;
    under the proven store semantics this is [this+0] :=
    (other field & ~1). No separate binary body isolable (same gap).

## 4. Ledger census (all chunks grepped this lane)
Subject rows for the holder / its TU operations:
- ledger-G087, 20 data rows (file lines 2–21), ALL already classified
  現代化層: hkstring.cpp rows 004b20a0, 005435a0, 008bd180, 008bd190,
  008bd1a0, 008bd500, 008bdc40, 008bdc50, 008bdc60, 00923280
  (Vsnprintf), 009233b0 (strcpy), 009233d0 (CopyIfNonEmpty),
  009233f0 (strlen), 00923430 (ConvertToFloat); hkstringptr.cpp rows
  0063bf80 (ctor FUN_00cb0a60), 00923640 (strdup FUN_00cb1160),
  00923680 (strndup FUN_00cb11b0), 00943620 (writer FUN_00cc0080),
  00943710 (sink FUN_00cc01c0); hkstringbuf.cpp row 009236d0
  (StringBuf printf FUN_00d61d00).
- NO row anywhere has the assign (00cb0c10), copy-assign (00cb0c30),
  set-with-len (00cb0c50), or the shared helper (00cb0b10) as its
  subject — grep over every ledger-G*.tsv confirms they appear only
  as callee mentions (below). FUNCTION-INVENTORY.tsv likewise lists
  only the 17 container/string rows above (lines 31701–31717).
Callee-mention rows (holder NOT the subject):
- ledger-G043: row 00c7e3b0 ×2 (nood + rtm variants), NOT-IMPLEMENTED
  — the skeleton-build caller (§3.2; its name step is a plain store
  in the binary).
- ledger-G158: row 00e2e040 (ExternalLinkHandle), 現代化層 — assigns
  memberName + externalId.
- ledger-G350: row 290, 00dcc9c0 (the blocked wrapper), NOT-IMPLEMENTED.
- ledger-G351: row 0056be50 mentions FUN_00cb0c10 only as an unrelated
  no-arg ThunkSecondary name collision — NOT this assign.
Incidental mentions (not operations): ledger-G273 line 5 (hkStringPtr
as a member type inside hkpAction layout, data-difference row);
ledger-G162 line 33 + a G350 file-data row (hkStringPtr as an
hkClass type-code name, 0x21).
CENSUS COUNT: 20 subject rows (all G087, all modernisation-layer);
0 subject rows for the assign family itself; 4 callee-mention rows
(G043 ×2, G158, G350) + 1 name-collision row (G351).

## 5. Slice proposal (for the coordinator / impl lane)
1. What the G350 unblock actually needs: the wrapper 00dcc9c0's port
   form (per S2-INI-READTOKEN-STATUS §5) is a TokenReader method that
   hands the token buffer's data pointer to the holder's assign. The
   holder slice therefore needs ONLY: the 1-dword holder type, its
   default (= 0), cString() (& ~1), and assign-from-C-string as the
   plain store proven in §3 — a very small type with NO allocator
   involvement. The copying helpers (§2b/2c) already have G087
   modernisation-layer rows and should NOT be re-ported by this
   slice.
2. Placement: the only in-scope (flipped/consuming) side is
   TokenReader in crates/fo3_ui (token_reader.rs). Recommend
   `crates/fo3_ui/src/hk_string_ptr.rs` for this unblock slice
   (holder type + the wrapper method on TokenReader), rather than a
   new Havok crate: the other consumers (G043 skeleton build,
   G158 ExternalLinkHandle) are NOT-IMPLEMENTED / modernisation-layer
   respectively, so no shared-crate consumer exists yet. If the
   coordinator prefers the Havok home up front, the fallback is a
   module in fo3_gamebryo_core — but nothing there references the
   holder today.
3. Expected test shape (trace-pinning, mirroring the token_reader
   tests): (i) default holder reads back null via cString();
   (ii) assign stores pointer identity — cString() returns the exact
   source pointer for an even-aligned source; (iii) assign of a
   source whose bit0 is set returns source & ~1 from cString()
   (flag-mask element); (iv) re-assign overwrites with no allocator
   interaction (by construction in the port type); (v) copy-assign
   from a second holder yields the source's masked pointer;
   (vi) the G350 wrapper test: token bytes incl. NUL land in the
   buffer, the dispatch argument is the buffer's data pointer, and
   the method returns `this`.
4. Decision the coordinator must make explicit: accepting the
   plain-store assign semantics (proven at the one locatable call
   site + the negative scan evidence) vs. keeping G350 row 00dcc9c0
   blocked pending the hkresourcehandle-TU pass named in §3. Note
   the tension: the holder's whole TU (G087) was ruled
   modernisation-layer, while the G350 wrapper's other half
   (ReadToken 00dcc8e0) was flipped PASS as in-scope — the wrapper
   row's classification should be settled in the same ruling.

## Bookkeeping
- No code written, no commits, no ledger edits (per brief).
- All binary claims above were read from the MD5-verified exe this
  lane; decomp bodies were used only as leads and are flagged
  synthetic where they are.
DONE.
