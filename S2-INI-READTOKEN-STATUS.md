# S2-INI-READTOKEN-IMPL — ledger-G350 row 00dcc9c0 (ReadToken-caller wrapper)

Lane: S2-INI-READTOKEN-IMPL (PC implementation lane, OpenFallout3 STEP 2).
Started 2026-12-05. Scratch: step2-scratch-ini-readtoken/ (disasm2.py, this lane's
capstone harness). Exe: VM working copy
~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5
cca1519163124089e768cfe336c416a5 VERIFIED this lane (matches RA record).

## RESULT: STOPPED at task step (2) — dispatch target has NO port counterpart.
No code written, no tests run, no commit. Row stays NOT-IMPLEMENTED.
This is the task's prescribed stop, not a blockage: "if the target itself
has no port counterpart, STOP and report that dependency precisely (do not
invent a stub...)". Details below for the coordinator's decision.

## Stage lines
- [done] RA record + ledger-G350 row 290 read; canon body located in decomp.
- [done] Binary work: exe MD5 verified; wrapper/target real-VA hunt via
  f3_decomp build/units.json bindings + capstone (method per RA record for
  this scope's decomp-addressed rows).
- [done] Dispatch target identified (identity, signature, all call sites).
- [done] Port-counterpart search over the whole w08-lineage tree: NONE.
- [done] PC worktree check: A:\Project\openfo3-s2-w08 EXISTS, HEAD = 3d05053
  (exactly the BATCH-11 state the brief required), working tree clean.
  Nothing was edited there.
- [STOP] Implementation not attempted — target dependency missing (below).

## 1. The wrapper body — exact trace (canon)

Source: f3_decomp src/staging/blk_00dc0000_o2.cpp, namespace fnv_00dcc9c0,
lines 728-788 (read this lane). Ledger-G350 row 290 trace agrees verbatim.

```
S_00dcc9c0_Class* S_00dcc9c0_Class::FUN_00dcc9c0(S_00dcc9c0_Target* target) throw()
{
    S_00dcc9c0_StringBuf buf;          // local, default-constructed
    this->ReadToken(&buf);             // return value discarded
    target->FUN_00cb0c10(buf.m_data);  // return value discarded
    return this;
}                                      // buf destroyed on exit
```

Elements:
- Signature: __thiscall, one stack arg (target), ret 4 shape implied by the
  sibling TokenReader methods; returns `this`. NO conditionals, NO loops,
  NO other calls in the body.
- Buffer `S_00dcc9c0_StringBuf` layout (decomp struct, lines 748-765):
  `char* m_data` @0, `int m_iElementCount` @4, `int m_iCapacityState` @8,
  `unsigned int m_kStorage[32]` @0x0C — total 0x8C bytes; an hkArray<char>-
  shaped buffer with 0x80 bytes of inline storage. The dispatch passes
  `buf.m_data` — the buffer's data pointer, NOT the buffer object.
- Buffer destructor (in-struct, lines 756-764): sets m_iElementCount = 0;
  if `(m_iCapacityState & 0x80000000) == 0`, returns the heap block via the
  router allocator: `ReturnMemory(m_data, (m_iCapacityState & 0x3fffffff)
  * sizeof(char))`. (Runs after the dispatch, on scope exit; no observable
  effect on the target beyond the call itself.)
- ReadToken side: the port counterpart EXISTS — TokenReader::read_token
  (crates/fo3_ui/src/token_reader.rs, w08 lineage MD5
  63fb2d03e8921db2f0beced23155e931), flipped PASS as row 00dcc8e0 in
  BATCH-11. It appends the token + NUL into a caller-supplied Vec<u8>,
  which is exactly the `buf` role here.

## 2. Real exe VA hunt (RA method for this scope)

- Exe VA 0x00dcc9c0 itself is .rdata pointer-table data (RA-verified;
  c0d8ce00 d0d8ce00...), i.e. the row is decomp/FNV-addressed, not an exe VA.
- f3_decomp build/units.json (the VA-binding bridge) was searched three
  ways: (a) function symbols containing FUN_00dcc9c0 — NO binding exists;
  (b) the blk_00dc0000_o2.cpp unit's full 42-function list — the wrapper is
  not among them (siblings are: dcc180->0xa49c20, dcc5a0(seek)->0xa4a040,
  GetFloatValue->0xa4a060, ReadInt64->0xa4a290, ParseSignedInt->0xa4a2d0);
  (c) FUN_00cb0c10 as a symbol — bound ONLY as an unrelated name collision
  (?FUN_00cb0c10@ThunkSecondary@@UAEXXZ at 0x00922680, the G351
  modernisation-layer thunk).
- Exe bytes at 0x00cb0c10 are mid-function EH epilogue code
  (fs:[0] restore / ret), NOT the target function — the FNV address is not
  an exe VA for the target either.
- The real binary ReadToken body was located at exe VA 0x00a4a360
  (units-bound as TokIstream method taking TokString&, size 418; capstone
  this lane: local buffer init, call SkipWhitespace 0xa49c50, stream
  vtable+0x1c prepare(1), ReadChar 0x922ff0 loop — matches the canon
  ReadToken trace shape). BUT: a full .text scan found NO direct (E8)
  call site to 0x00a4a360 anywhere in the exe, and the address appears in
  NO vtable/data dword — so the wrapper's own real exe body could not be
  isolated/cross-proven in the binary. The canon body above is therefore
  carried by the decomp trace + ledger trace, which agree exactly (the
  same evidentiary basis on which this scope's sibling rows were flipped).

## 3. The dispatch target — identity

FUN_00cb0c10 is the string-pointer holder's assign-from-C-string method:
- blk_00ca0000_o2.cpp (lines 16635-16655): `void* SStringPtr::FUN_00cb0c10
  (const char* s)` — __thiscall on a one-pointer-field string holder,
  takes the C string, returns this.
- Same FNV callee at every other call site, always on a string member:
  hkaBone.m_name (ledger-G043 rows 00c7e3b0), ExternalLinkPair.memberName
  and .externalId (ledger-G158 row 00e2e040) — i.e. Havok-side string
  holders (hkStringPtr-shaped).
- It has NO ledger row of its own in the chunk set (checked: no
  `^00cb0c10` row in any ledger-G*.tsv) — it appears only as a callee.

## 4. Port counterpart of the target: NONE (the stop reason)

Whole-tree grep over the w08-lineage port tree (VM copy
step2-scratch-ck-ini-r/tree, all 14 crates, token_reader.rs MD5-verified
identical to the audited lineage):
- `StringPtr`, `hkString`, `TokString`, `string_ptr`, `StringHolder`:
  ZERO hits anywhere.
- `NiString*` hits are only NIF file-format records (NiStringPalette,
  NiStringExtraData in fo3_nif) — unrelated data structs, not the
  SStringPtr assign target.
- No type in the port offers an assign-from-C-string (&[u8]/&str data
  pointer) operation on a string-pointer holder. The Havok string layer
  (hkStringPtr and friends) has never been ported.

Therefore the wrapper cannot be implemented element-exactly: its second
and only effectful call has no port target to dispatch to. Per the brief,
no stub was invented and the row remains NOT-IMPLEMENTED.

## 5. Proposed seam (for the coordinator to decide)

1. First port the target itself: an hkStringPtr-shaped string holder with
   the FUN_00cb0c10 assign operation, in whichever crate owns the Havok
   string layer when that layer is ported (its own trace must be pinned
   from the binary at that time — the decomp staging body for 00cb0c10 is
   one of the synthetic-helper bodies, so the real VA/behaviour still
   needs a dedicated binary pass; it is NOT yet proven).
2. Then this wrapper is a small TokenReader method:
   `read_token_into(target: &mut <StringHolder>) -> &mut Self`
   { local Vec<u8> buf; self.read_token(&mut buf);
     target.assign(<buf's data as C string>); self }
   with a trace-pinning test (buffer contents incl. NUL terminator,
   dispatch argument identity, return-this).
3. Until step 1 exists, ledger-G350 row 00dcc9c0 stays pending /
   NOT-IMPLEMENTED with this dependency recorded.

## Bookkeeping
- No ledger edits (per brief). No PC files changed. No commit.
- Baseline/after test runs: not applicable — no edit was made (task step
  (4) is conditional on implementing).
DONE (stopped at the prescribed dependency gate).
