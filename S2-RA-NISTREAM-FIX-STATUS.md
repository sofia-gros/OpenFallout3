# S2-RA-NISTREAM-FIX — VM scoped independent element re-audit of the NISTREAM fix (READ-ONLY) — DONE

Lane: S2-RA-NISTREAM-FIX (VM, read-only; no code changes, no builds/tests, no flips).
HEAD audited: w13 @ **2030abe1acd52a287e7ac67a53fa88d59382478d** (verified via
ssh-pc.sh: `git log` shows 2030abe with parent 34c58c4, `git status --porcelain`
empty). Diff obtained read-only via PC git: exactly one file,
crates/fo3_nif/src/stream.rs, **+83 / −20** — matches the fix record.
Evidence: ledger-G069.tsv canon traces, f3_decomp nipath.cpp / nistream.cpp
bodies, and Fallout3.exe disassembly (objdump) as arbiter — this lane
independently disassembled the standardizer @0x8a0290, OpenFile @0x82a9e0
(incl. failure tail @0x82aa81), Save @0x82a0e0, SetStreamPath @0x82a540,
stand-in load @0x82aec0, GetObjectGroup @0x82a330, RegisterObjects @0x82a400,
add-name wrapper @0x82c410 and its add callee @0x82c230.

## Verdicts: PASS 7 / MISMATCH 0 / UNPROVEN 0

### 1. 0082a9e0 OpenFile — PASS (both elements)
- Standardizer element: see the shared-element proof under row 3.
- Failure-branch element: binary @0x82aa86 sets the field at this+0x3b8 to 1
  (native thread id), then strcpy_s of "Cannot open file." (string @0xe211a8)
  into the buffer at this+0x3bc with size 0x104, returns false, and touches no
  error code/message pair. Port: new NifStream fields `native_thread_id: u32`
  and `second_path_buffer: String` (0 / empty at construction); the Err branch
  sets native_thread_id = 1 and second_path_buffer =
  copy_file_path("Cannot open file.") (0x103 cap — the message is far shorter,
  so equivalent to the 0x104 strcpy_s), returns false, and the set_error call
  is gone from this branch. Every element matches. (The remaining OpenFile
  elements were PASS in S2-RA-NISTREAM-FULL and are untouched by the diff
  except through the standardizer.)

### 2. 0082aec0 NiStreamLoadStandIn load — PASS
- Its only MISMATCH element was the shared standardizer (binary @0x82aec0 body
  calls the standardizer @0x8a0290 twice, on the input path and on the copied
  path — exactly the port load_from_file's two call sites, lines 980/983).
  Fixed by the shared rewrite (row 3 proof). No other element changed.

### 3. 0082a540 SetStreamPath — PASS (shared standardizer proof for rows 1–3)
- Binary standardizer @0x8a0290, re-disassembled by this lane: null → return
  false; '/' (0x2f) → '\\' (0x5c) with changed = true; a separator is dropped
  when the previous character was a separator and the input index is > 1
  (`cmp $1, %edi; jbe` keeps index ≤ 1), also setting changed; the
  previous-separator flag updates only on a kept character; output
  NUL-terminated at the output length; returns changed. The f3_decomp
  nipath.cpp body @fnv 0x00aa2a00 agrees line for line.
- Port `standardize_file_path` (new shape): '/' → '\\' with changed = true;
  drop when is_separator && previous_was_separator && index > 1 (index is the
  input index, as in canon) with changed = true; previous-separator flag
  updated only in the keep branch; result rebuilt at the output length;
  returns changed. Element-for-element identical. (Byte-wise loop +
  from_utf8_lossy: the port's paths are Rust Strings, so every byte sequence
  reachable here is valid UTF-8 and lossy conversion is the identity on it.)
- SetStreamPath itself: binary @0x82a540 copies into the +0x4c0 buffer via
  CopyFilePath (0x104 dest / 0x103 count) then calls @0x8a0290, else zeroes
  the buffer — port set_stream_path does copy_file_path then standardize,
  else clear. Matches.

### 4. 0082a0e0 Save — PASS
- Canon (trace + decomp + binary @0x82a0e0): backing = stream; vtable slot 16
  call (@0x82a0ef: call [edx+0x40]); backing = 0 (@0x82a0f4: movl $0, +0x250);
  return result. Port `save_to_binary_stream`: backing = Some(stream);
  result = save_pipeline(); backing = None; return result. Matches.
- `save_to_memory` restructure checked element-by-element against its old
  shape: it now installs the memory stream itself, runs the same pipeline,
  and captures the stream with backing.take() (which is the clear), then
  returns (result, into_buffer, logical_size) — identical outputs to the old
  code, which relied on save_to_binary_stream leaving the slot filled. The
  pipeline itself never touches the backing slot except through the output
  accessor (grep-verified), so the take cannot come back empty on a path
  where the old code found a stream.

### 5. 0082a330 GetObjectGroup — PASS (seam judged NON-BLOCKING, below)
- Binary @0x82a330: mov base (+0xcc); mov [base + groupID*4]; ret — a single
  unconditional load. Port now indexes `object_groups.base[group_id]`
  directly: out-of-range panics (the panic-equivalent the FULL audit's
  correction prescribed), a present slot returns that group. The old
  Option/.get() guard is gone. All elements match subject to the seam.

### 6. 0082a400 RegisterObjects — PASS (seam judged NON-BLOCKING, below)
- Binary @0x82a400: loop over size (+0x228); per slot mov ecx, [base+edi*4];
  mov edx, [ecx]; call [edx+0x54] — RegisterStreamables invoked on every
  slot's object with no presence check. Port: loop 0..size, index base
  directly, clone the slot's object, call register_streamables. The old
  `if let Some` skip is gone. All elements match subject to the seam.

### 7. 0082c410 add-name wrapper — PASS (seam judged NON-BLOCKING, below)
- Binary @0x82c410 (wrapper, inlined Find): handle = arg's first dword; if
  handle == the shared empty handle (global @0xe207a8) → call add; else scan
  the names array (+0x238 base / +0x240 size) comparing stored handle
  pointers; found → return true without adding; scan exhausted → call add
  @0x82c230; return true (al = 1) on every path.
- Binary @0x82c230 (the add callee): handle == empty handle → return −1,
  store nothing; otherwise first-empty-slot reuse or append-with-grow —
  exactly the port's pre-existing `add` (u32::MAX = −1 for empty, unchanged
  by this diff, as the FULL record specifies it is the callee model only).
- Port: new `find` returns −1 for the empty string before scanning (the
  empty-handle guard), else the first slot whose stored string equals the
  value, else −1; new `add_name` calls add only when find == −1 and returns
  true unconditionally. Wrapper structure, dedup, empty behaviour and the
  unconditional true all match, subject to the seam.

## Seam judgements (explicit, per brief)

- **Expect-panic on empty in-range slots (0082a400) — NON-BLOCKING.**
  Canon does not survive an empty slot either: RegisterObjects dereferences
  the stored pointer inside the loop (@0x82a416–0x82a41b: mov ecx,[slot];
  mov edx,[ecx]; call [edx+0x54]), so a null slot is an in-function access
  violation in canon. The port's expect panic is the crash-equivalent: on
  every input where canon completes, the port completes identically, and on
  an empty slot both fail loudly instead of proceeding. No successful
  behaviour diverges.
- **Expect-panic on empty in-range slots (0082a330) — NON-BLOCKING, with the
  residual named.** Canon returns the stored pointer itself, so an empty
  slot yields a null return rather than a crash inside this function (its
  one canon caller, ReadGroup @0x00a5d610, stores that pointer via
  SetGroup). The port returns &ObjectGroup — a type that cannot express
  null — over the same Option-slot LargeArray representation every flipped
  group row stands on (slot 0 is empty by design in both models). The FULL
  audit's correction for this row prescribed exactly this shape (direct
  index, no Option guard, panic-equivalent), and the fix implements it
  verbatim. The residual: a hypothetical caller that null-checks the return
  and continues would diverge — but no caller of get_object_group exists
  anywhere in the port tree at 2030abe (git grep over crates: only the
  definition), and for every non-empty slot the returned group is identical.
  Judged non-blocking on those stated grounds, not waved through.
- **String-value find comparison (0082c410) — NON-BLOCKING.** Canon compares
  interned string handles by pointer. The binary shows the handles are
  refcounted interned string objects (callee @0x82c230 stores the handle
  pointer into the slot and manipulates the refcount header at handle−8;
  wrapper @0x82c410 compares stored pointers): in the canon fixed-string
  system, identical text has one canonical handle, so pointer equality and
  text equality coincide on every reachable input. The port's
  FixedStringTable stores values, not handles — the pre-existing
  representation the flipped fixed-string rows already stand on — and value
  equality is the exact translation of handle equality under interning.
  First-match index semantics also agree (both scans return the first hit).

## Flipped-row safety check (independent of the fix lane's claim)

Diff hunks touch only: standardize_file_path, FixedStringTable::find /
add_name (both new), two additive NifStream fields + their construction,
open_file's failure branch, save_to_memory / save_to_binary_stream,
get_object_group, register_objects. Verified by git grep over the whole
crates tree at 2030abe:
- standardize_file_path call sites are exactly lines 955/958 (open_file),
  980/983 (load_from_file), 1030 (set_stream_path) — the three MISMATCH rows
  and nothing else; no flipped row's behaviour changes through it.
- get_object_group, register_objects, add_name, save_to_memory and
  save_to_binary_stream have **no callers anywhere in the crates tree**
  outside their own definitions in stream.rs; find's only caller is
  add_name. The two new NifStream fields are read/written only in the
  constructor and open_file.
- FixedStringTable::add is byte-identical in old and new files (the diff
  only inserts find/add_name after it).
**Conclusion: no flipped row's behaviour changed by this commit.** The fix
record's overlap claim is independently CONFIRMED.

## Naming grep

Decompiler identifiers (FUN_ / DAT_ / Cls_ / GlobalObjectO2) over the full
diff 34c58c4..2030abe: **ZERO hits**.

## Build/test evidence statement

This lane ran no builds/tests (read-only brief). The PASS list below becomes
flip-eligible only when the coordinator's PC batch at 2030abe + VM check
complete the chain, per the brief.

## Exact PASS list (coordinator's future flip scope)

**0082a9e0, 0082aec0, 0082a540, 0082a0e0, 0082a330, 0082a400, 0082c410**
(7 rows — all 7 fixed rows PASS; MISMATCH 0, UNPROVEN 0).
