# S2-HKSTRINGPTR-IMPL — Havok string-pointer holder + ReadToken-caller wrapper

Lane: S2-HKSTRINGPTR-IMPL (PC implementation lane, OpenFallout3 STEP 2).
Started 2026-12-05 20:29 JST. Worktree: A:\Project\openfo3-s2-w08 (branch port/s2-w08).
Scratch: ~/workspace/openfallout3/step2-scratch-hkstringptr-impl/
Canon: S2-HKSTRINGPTR-PREP-STATUS.md (holder traces, proven-negative assign analysis,
§5 slice proposal) + S2-RA-INI-PEND-STATUS.md + S2-INI-READTOKEN-STATUS.md (wrapper trace).

## Stage lines
- [done] Prep + RA-INI-PEND + INI-READTOKEN records read.
- [done] PC worktree verified: HEAD 3d05053a38542e47386b02a9362c0ef4f70cc0dd
  ("fo3_ui: regenerate INI census golden..."), branch port/s2-w08, clean tree.
  Matches the records exactly.
- [done] Port code inspected: TokenReader::read_token(&mut Vec<u8>) appends
  token + NUL (the flipped ReadToken); modules registered as `pub mod x;`
  + re-exports in crates/fo3_ui/src/lib.rs. The whole port tree uses NO
  unsafe / raw-pointer deref anywhere (grep-verified this lane).
- [done] Baseline: cargo test -p fo3_ui on PC before editing:
  42 passed / 0 failed (39 unit + 1 + 2 integration + 0 doc).
- [done] Implemented: new module crates/fo3_ui/src/hk_string_ptr.rs
  (holder type + the wrapper as a TokenReader method in the same file,
  per prep §5), registered in lib.rs (`pub mod hk_string_ptr;` +
  `pub use hk_string_ptr::HkStringPtr;`, exactly +2 lines).
  File SHA-256 verified identical on VM and PC after scp:
  ded2f8dd7b723a5d4d19ab77589a0a3e5338a16422063549ec0f3d37ff587beb.
- [done] Post-edit tests (PC, CARGO_BUILD_JOBS=2, private target dir
  A:\tmp\cargo-hkstringptr-impl, windowless): 50 passed / 0 failed
  (47 unit + 1 + 2 + 0). Delta vs baseline = +8, exactly the new tests,
  all passing:
  hk_string_ptr::tests::default_holder_is_empty,
  assign_stores_the_exact_pointer, assign_returns_the_holder_itself,
  flag_bit_is_masked_on_read, copy_assign_stores_the_masked_pointer,
  reassign_replaces_the_stored_pointer,
  read_token_output_is_the_token_plus_nul,
  read_token_into_dispatches_and_returns_the_reader.
  No new warnings (only the pre-existing fo3_esm warnings, also in
  baseline).
- [done] COMMITTED locally on port/s2-w08:
  fb163ae61267fba0fa4811835be499ac050092e3
  "fo3_ui: add non-owning C-string pointer holder and token-reader
  dispatch wrapper" — 2 files changed, 175 insertions. Tree clean
  after commit. No push (local only, per brief).

## Element-fidelity notes / what the tests pin
- Default = null (prep §2a); assign = plain store, exact pointer
  identity, returns self (§3a); flag = bit0 of the stored value,
  masked on read only (§1, §5 iii); copy-assign stores the source's
  masked pointer (§3d); re-assign replaces with no release (§3a/c —
  no Drop impl exists, matching canon's absence of a release body).
- Wrapper: default-constructed local buffer -> read_token fills it
  (token + NUL, pinned directly) -> target.assign(buffer data
  pointer) -> returns this reader (pinned by reading the NEXT token
  through the returned reference); target transitions null -> non-null.
- NOT pinned by a test (named, not papered over): the CONTENT behind
  the pointer the wrapper dispatches cannot be read back after the
  call in safe Rust — the local buffer is dropped on exit exactly as
  canon destroys its local buffer, and the crate is unsafe-free, so
  no deref of the stored pointer occurs anywhere. The content chain
  is instead pinned by composition: read_token's output bytes are
  pinned (token + NUL), assign's pointer identity is pinned, and the
  wrapper's three steps are the literal code sequence. This mirrors
  the prep §5 test (vi) except its "token bytes land in the target"
  clause, which is established by that composition rather than by a
  post-call dereference.
- The prep §3 REMAINING GAP stands as recorded there (store form
  proven at the one locatable call site, inferred for Havok-side
  callers); this lane implemented the coordinator-accepted store
  semantics per the brief. No element was silently dropped: set-with-
  length and the copying helpers were explicitly out of scope (prep
  §5.1; the helpers are modernisation-layer material with their own
  rows, not re-ported).

## Proven traces to implement (from prep)
- Holder: single stored value; default = empty/none (stored dword is permanently 0).
- cString read = stored value with low flag bit masked off; ONLY verified flag op.
- Assign-from-C-string: plain store of the pointer as-is, return self; no copy,
  no alloc, no free (proven at the one locatable call site + exhaustive negative scan).
- Copy-assign: store of the source's masked cString() value.
- No release/destructor body exists (non-owning holder) — none will be invented.
- Wrapper: default-construct a token buffer; call this->ReadToken(&buf);
  target->assign(buf data); return this; no conditionals.

## Modelling decisions (documented against the prep's traces)
- Holder field = the stored pointer VALUE itself (`*const u8`), never
  dereferenced by the holder: storing/comparing/masking a pointer value is
  safe Rust, so the crate's no-unsafe convention holds, while every
  observable element is preserved exactly — pointer identity on assign
  (prep §5 test ii), the bit0 flag carried inside the stored value and
  masked on read (prep §1/§5 test iii), copy-assign storing the source's
  MASKED pointer (prep §3d). An owned-copy model was rejected: it would
  break pointer identity and the aliasing the plain store implies.
- The flag is NOT modelled as a separate bool: in canon the flag is bit0
  of the stored pointer itself; a separate bool could not represent
  "stored value = source | 1" nor reproduce cString() = stored & !1 for
  an arbitrary stored value. Carrying the raw value reproduces both.
- Default = null pointer (prep §2a: the stored dword is permanently 0).
- No Drop/release impl: none exists in canon (prep §3c) — none invented.
- Wrapper buffer = a default-constructed Vec<u8>, the exact role the
  RA/INI records assign to it for the port's ReadToken (which appends
  token + NUL into a caller-supplied Vec). The wrapper stores the
  buffer's data pointer into the target and returns self, in canon's
  order, with no conditionals. Like canon (whose local buffer is
  destroyed on exit), the port buffer is dropped on exit — the holder
  is non-owning in both. No leak/forget is introduced: no computed
  value in the trace differs, and inventing an ownership transfer
  would add behaviour canon does not have.

## Bookkeeping
- No ledger edits. Local commits only, no pushes.
