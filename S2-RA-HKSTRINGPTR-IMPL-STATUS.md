# S2-RA-HKSTRINGPTR-IMPL — independent re-audit of hkStringPtr holder + wrapper (G350:290)

Lane: S2-RA-HKSTRINGPTR-IMPL (VM-side, read-only). Done 2026-12-05.
Scope: commit fb163ae61267fba0fa4811835be499ac050092e3 on port/s2-w08,
parent 3d05053a38542e47386b02a9362c0ef4f70cc0dd (verified via git log -1 %H_%P).
Files: crates/fo3_ui/src/hk_string_ptr.rs (new, 173 lines) + lib.rs (+2).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-hkstringptr/ (diff.txt, token_reader_parent.txt)

## VERDICT: PASS — ledger-G350 line 290 (00dcc9c0)

## Blob identity (verified this lane)
- git show fb163ae fetched fresh via PC SSH; stat = 2 files, 175 insertions.
- hk_string_ptr.rs SHA-256 (certutil on PC from git show) =
  ded2f8dd7b723a5d4d19ab77589a0a3e5338a16422063549ec0f3d37ff587beb —
  identical to the impl record's VM/PC hash. Blob index a2fd311 in diff.

## Per-element verdicts

### Holder semantics vs prep traces — PASS (every element)
- Single stored value: struct has exactly one field `stored: *const u8`. PASS.
- Default = null: new() stores ptr::null(); Default delegates to new().
  Matches prep §2a (field := dword at 0x00e207a8, permanently 0). PASS.
- assign = plain store as-is, returns self, NO copy/alloc/free:
  `self.stored = text; self` (&mut Self). Two statements, nothing else. PASS.
- c_string() = stored & !1: `(self.stored as usize & !1) as *const u8`.
  This is the ONLY flag operation in the file: assign does not mask,
  new does not set, assign_from goes through c_string(). PASS.
- Copy-assign stores source's MASKED pointer: assign_from stores
  other.c_string(). Matches prep §3d. PASS.
- No release/destructor invented: no `impl Drop` in the diff (grep = 0),
  matching prep §3c (no canon release body exists). PASS.
- No SSO/inline case: no buffer/capacity/length field anywhere. PASS
  (prep §1: bare pointer only).

### Unsafe-free pointer-value model — PASS
- Zero `unsafe` in added lines (grep = 0); the holder never dereferences
  `stored` — it only stores, copies, integer-masks and returns it.
- Observational identity for THIS row's consumers: the only consumer is
  the wrapper, whose sole use is assign(buffer.as_ptr()) plus c_string()
  reads in tests. Every operation the holder performs (store verbatim,
  mask on read, masked copy) is a pure function of the pointer VALUE, so
  carrying the value without dereferencing is observationally identical
  to canon for every proven operation; no consumer of this row reads
  through the holder within the row's trace.
- Owned-copy rejection VERIFIED against prep: prep §5 test (ii) requires
  assign to return the exact source pointer from c_string(). An owned
  copy would store a fresh allocation address != source, breaking
  pointer identity and the aliasing the plain store implies, and would
  introduce alloc/free steps the prep §3 negative scan proved absent.
  The impl lane's reasoning is correct.

### Wrapper (00dcc9c0) vs RA-INI-PEND / INI-READTOKEN trace — PASS
Canon sequence (INI-READTOKEN §1): local StringBuf default-constructed;
this->ReadToken(&buf); target->assign(buf.m_data); return this; buf
destroyed on exit; NO conditionals.
Port `read_token_into(&mut self, target: &mut HkStringPtr) -> &mut Self`:
1. `let mut buffer: Vec<u8> = Vec::new();` — default-constructed local
   buffer; Vec<u8> is the port's established StringBuf equivalent for
   this seam (INI-READTOKEN §5 seam proposal, adopted by prep §5):
   read_token's flipped port signature takes exactly &mut Vec<u8> in
   the buf role. The 0x8C inline-storage layout is internal to canon's
   buffer; the row's observable element is "fresh empty local buffer
   whose data pointer is dispatched", which this reproduces. PASS.
2. `self.read_token(&mut buffer);` — calls the EXISTING port read_token.
   Verified from parent 3d05053 token_reader.rs (fetched this lane):
   the full flipped implementation (skip_whitespace, prepare(1),
   read_char loop over {0x20,9,0x0d,0x0a}, reset, append token + NUL,
   return self) — NOT a stub; unchanged by this commit. PASS.
3. `target.assign(buffer.as_ptr());` — the buffer's data pointer,
   not the buffer object. Matches buf.m_data. PASS.
4. `self` returned. PASS.
- NO conditionals/loops/other calls in the wrapper body: 3 statements
  in canon's exact order. PASS.
- Local drop-on-exit as a trace element: the Vec is dropped when the
  function exits, after the dispatch — the same position in the trace
  as canon's local StringBuf destruction on scope exit (INI-READTOKEN
  §1: destructor runs after dispatch, no observable effect on the
  target beyond the call). In both, the non-owning target is left
  holding a pointer whose storage the local owned. Match. PASS.

### Named unpinned element (byte content behind dispatched pointer) — composition GENUINELY PROVES the row
- At the dispatch instant, the bytes behind buffer.as_ptr() are exactly
  read_token's output: pinned directly by the new test
  read_token_output_is_the_token_plus_nul (b"alpha\0" for input
  "  alpha beta") and by the flipped read_token itself.
- Assign's pointer identity is pinned (assign_stores_the_exact_pointer).
- The wrapper body is the literal 3-step sequence with no intervening
  mutation, so at the moment of assign the target receives the pointer
  to those exact bytes — by construction in the source, not inference.
- What cannot be read back is content AFTER the call returns, but that
  is not part of this row's observable behaviour: canon likewise
  destroys its local buffer on exit, so post-return dereference is
  outside the trace in both. No real gap remains for this row.

### Prep §3 gap — does NOT attach to this row
- The §3 gap is: store form proven at the skeleton call site (0x8e7130),
  inferred for Havok-side callers (ExternalLinkPair/G158, hkError,
  mouse-spring, gravity-gun) whose bodies could not be isolated.
- This row's call context is the INI/token-reader side: its own trace
  (decomp + ledger agreeing, INI-READTOKEN §1) directly specifies the
  wrapper sequence and the dispatch of buf.m_data into the holder
  assign; it does not depend on any Havok-side caller's behaviour.
- The assign semantics it relies on are additionally covered by prep
  §3's binary-wide negative evidence (no out-of-line free-old+strdup
  1-dword-holder assign exists anywhere in the exe), not only by the
  skeleton site. The gap remains a caveat for the Havok-side caller
  rows (e.g. G158), not for G350:290.

## NAMING GREP over the whole diff — CLEAN
- Added lines grepped for FUN_ / DAT_ / Cls_ / GlobalObjectO2: NONE.
- Added lines grepped for canon VAs / hex VA-like literals (0x...,
  00cb0c10, 00dcc9c0, 00e207a8): NONE. (The only hex-like token in
  code is the mask `!1`, not an address.)

## TRIPWIRE — CONFIRMED from the diff
- Exactly 8 new #[test] functions in hk_string_ptr.rs, names matching
  the impl record verbatim: default_holder_is_empty,
  assign_stores_the_exact_pointer, assign_returns_the_holder_itself,
  flag_bit_is_masked_on_read, copy_assign_stores_the_masked_pointer,
  reassign_replaces_the_stored_pointer,
  read_token_output_is_the_token_plus_nul,
  read_token_into_dispatches_and_returns_the_reader.
- 8 new unit tests = impl record's fo3_ui 42/0 -> 50/0 delta
  (unit 39 -> 47, integration counts unchanged). Consistent.
  (Tests themselves were run by the impl lane on PC; this read-only
  lane verified the count/names from the diff, per brief.)

## Bookkeeping
- No code changes, no ledger edits, no commits by this lane. Read-only.
DONE.
