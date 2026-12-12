# S2-VV-46 STATUS — verify-while-integrating, wave 2 fresh audit
File: src/gamebryo2.2/corelibs/nisystem/nimemstream.cpp (ledger-G074.tsv lines 40-45)
Started: 2026-12-07 18:33 JST. Lane: VV-46 (VM).

## Setup
- RULES.md read. Ledger chunk: audit/chunks/ledger-G074.tsv, 6 rows for this file:
  5 in-scope drafted rows + 1 row (0089ffd0, scalar deleting destructor) already
  classified 現代化層 in the ledger — not one of the 5 audited rows.
- Draft located: step2-scratch-wv-res/drafted.tsv maps the 5 rows to draft
  functions in step2-scratch-wv-res/crate/src/:
  - 0089ffb0 -> wb1_b::MemStreamState::seek_relative
  - 008a00a0 -> wb1_b::MemStreamState::read
  - 008a0100 -> wb2_b::mem_stream_read_swap
  - 008a0010 -> wb3_b::mem_stream_write
  - 008a01c0 -> nb5_c::mem_stream_set_swap_mode
- Canon read in full: f3_decomp/src/gamebryo2.2/corelibs/nisystem/nimemstream.cpp
  (207 lines, all 5 bodies + callees FUN_00aa2ea0/FUN_00aa2f20 present).

## Progress
- Element-by-element comparison in progress.

## Clone
- git clone --local --branch wv-res from vm-drafts/wv-res (the on-disk repo
  carrying the drafts) into vv-46/clone; origin re-pointed at
  https://github.com/sofia-gros/OpenFallout3.git; git identity set.
- Clone draft files verified byte-identical to the step2-scratch-wv-res crate
  copies (diff clean on wb1_b/wb2_b/wb3_b/nb5_c).

## Element-by-element comparison (canon field map: buffer +0x10, position
## +0x14, used size +0x18, capacity +0x1c, read-only flag +0x20, read/write
## fn ptrs +0x8/+0xc — per ledger-G074 data row and canon structs)

### 0089ffb0 NiMemStream::FUN_00aa2d70 (relative seek) — (a) drafted-match
Canon: iValue = pos(+0x14) + iNumBytes (i32); IF iValue>=0 && iValue < cap(+0x1c)
(short-circuit in that order); ASN pos(+0x14)=iValue; ASN posCopy(+0x4)=iValue.
Draft wb1_b MemStreamState::seek_relative: value = position as i32 + delta;
if value>=0 && (value as u32) < size; position=value; position_copy=value.
Struct is #[repr(C)]: position_copy at +0x04, position at +0x14, bound field
at +0x1c — same slots, same condition order, same assignment order.
(Field at +0x1c is named `size` in the draft; it is canon's capacity slot.
Name only, trace identical.)

### 008a00a0 FUN_00aa2e60 (plain read) — (a) drafted-match
Canon: available = rayEnd(+0x18) - pos(+0x14); IF count>available count=available;
memmove(dest, bufStart+pos, count); pos += count; RET count.
Draft wb1_b MemStreamState::read: count clamped to `available` parameter
(caller supplies rayEnd-pos; the +0x18 slot is padding in this draft struct —
state-splitting draft convention), copy closure invoked with the clamped
count, position += count, returns count. Clamp -> copy -> advance -> return,
same order and operands.

### 008a0100 FUN_00aa2ec0 (swapping read) — (a) drafted-match
Canon: IF auiLength<=0 (unsigned, i.e. ==0) RET 0; uiAvailable = used(+0x18) -
pos(+0x14); uiCopied = min(auiLength, uiAvailable); memmove(buf, base+pos,
uiCopied); pos += uiCopied; SwapBufferBySizes(buf, auiLength /* FULL
requested length */, argA, argB); RET uiCopied.
Draft wb2_b mem_stream_read_swap: length==0 -> 0; available = size - pos
(size parameter = used size +0x18); copied = min; copy(buffer, stream+pos,
copied); *position += copied; swap(buffer, length /* full */, arg_a, arg_b);
RET copied. Every element in order, including the full-length swap argument.

### 008a0010 FUN_00aa2dd0 (write) — (a) drafted-match
Canon: IF readOnly(+0x20) RET 0; freeSpace = cap(+0x1c) - pos(+0x14);
IF numBytes > freeSpace: newSize = numBytes <= oldEnd+freeSpace ? oldEnd*2 :
(oldEnd-freeSpace)+numBytes; NiMalloc(newSize); memmove(new, old, used(+0x18));
NiFreeAlias(old); buffer=new; cap=newSize. Then memmove(buffer+pos, data,
numBytes); pos += numBytes; IF pos > used(+0x18) used = pos; RET numBytes.
(canon local oldStart is computed but never used — dead, no trace effect.)
Draft wb3_b mem_stream_write: closed flag (= read-only +0x20) -> 0;
free_space = capacity - pos; identical growth branch and formula; new buffer
copies exactly `length` (used +0x18) bytes; capacity = new_size; data copied
at pos; pos += num; length high-water update; RET num. Draft's fresh buffer
is zero-filled where canon's NiMalloc is uninitialized, but bytes beyond the
used size are never read by any canon function in this file (both reads clamp
to +0x18), so no observable trace difference.

### 008a01c0 NiMemStream::SetSwapMode — (a) drafted-match
Canon: IF bDoSwap: m_read(+0x8) = swap-read FUN_00aa2ec0; m_write(+0xc) =
swap-write FUN_00aa2f20. ELSE: m_read = plain-read FUN_00aa2e60; m_write =
plain-write FUN_00aa2ea0. Read assigned before write in both branches.
Draft nb5_c mem_stream_set_swap_mode: swap -> read_fn=1, write_fn=2 (the swap
pair); else read_fn=3, write_fn=4 (the plain pair); read assigned before
write in both branches. Pairing and order identical (ids are the draft's
abstract stand-ins for the function pointers).

### 0089ffd0 scalar deleting destructor — not audited (ledger: 現代化層)
CRT/compiler-generated wrapper; already classified modernization-layer in
ledger-G074. Not one of the 5 drafted rows; no draft exists for it.

## Fixes
None — all 5 rows are (a) drafted-match; no code changed, so no commit
(an empty commit would carry nothing). Holds: none.

## Tests
Scoped cargo tests running in vv-46/clone (fo3_physics: wb1_b, wb2_b;
fo3_gamebryo_core: wb3_b, nb5_c), flock-wrapped, private target dir.
Results (all exit 0, flock-wrapped, CARGO_BUILD_JOBS=2, private target,
deleted after the run):
- cargo test -p fo3_physics wb1_b: 2 passed, 0 failed (incl. seek_bounds,
  which exercises seek_relative at +5 in-range, +10 rejected at bound,
  -20 rejected below 0).
- cargo test -p fo3_physics wb2_b: 2 passed, 0 failed (module tests; the
  swap-read body itself has no dedicated unit test in the draft).
- cargo test -p fo3_gamebryo_core wb3_b: 4 passed, 0 failed (incl.
  mem_stream_grows: capacity 4->8 doubling branch, pos/length 4->7,
  bytes landed at offset 4).
- cargo test -p fo3_gamebryo_core nb5_c: 3 passed, 0 failed.

## Final
5/5 in-scope rows (a) drafted-match. 0 fixes, 0 holds, no commit (no code
changed). 6th ledger row for this file (0089ffd0) is 現代化層, out of scope.
DONE 2026-12-07.
