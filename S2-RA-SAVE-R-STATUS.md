# S2-RA-SAVE-R re-audit — SAVE-FIX1 commit e98e8ac (w10, on 52c553f)

Lane: S2-RA-SAVE-R, 2026-12-05 JST. NEW PROTOCOL: VM re-audit only, no
builds run by this lane. Scope: ONLY the elements changed by e98e8ac
(crates/fo3_save/src/buffer.rs only, 18 insertions / 2 deletions —
verified via `git show --stat` and full diff read over read-only PC
SSH). Canon evidence read directly from f3_decomp on this VM.
No tool result carrying project output was flagged during this lane.

## Brief discrepancies (flagged, did not block the audit)

1. The brief named the fix status file S2-W2-SAVE-FIX1-STATUS.md; the
   file on disk is S2-W1-SAVE-FIX1-STATUS.md (lane S2-W1-SAVE-FIX1).
   That is the file audited against.
2. The brief described F1 as "the corrected tag-3 test now exercises
   the real pack_size_class(3) → 4-byte path … canon's size class
   table". That does not match the fix: e98e8ac contains NO
   pack_size_class change or test, and canon's size-class function
   FUN_006cd5d0 (f3blk_006c0000_o2.cpp:2942) returns only 0 / 1 / 2
   (<=0xff → 0, <=0xffff → 1, else 2) — a size class 3 is never
   produced, and the length width comes from the FUN_006cd5f0 table
   lookup (dword_F6CD90[type]). The F1 of record in S2-V-SAVE-STATUS.md
   is the tagged-count width-tag-3 decode test, and that is what
   e98e8ac corrected; it is audited as F1 below. If a pack_size_class(3)
   item was intended, it is not in this commit.

## F2 — read_string len == 0 body-chunk skip — PASS

Canon reader, read directly from f3_decomp
(src/f3staging/f3blk_006e0000_o2.cpp:16512-16513, FUN_006e07a0,
SmallReadString reader, ledger-S017): Length() reads the u16 at the
current position (position += 2); Delimiter() then checks/consumes the
spacer; the body memmove AND the second Delimiter() occur ONLY inside
`if(length)`; when length == 0 it writes the terminator and returns —
no body chunk is consumed. Canon writer (006e1850, fixed in 52c553f):
body written only `if(count)`. The pair is symmetric: no body chunk on
either side at length 0.

Port fix (buffer.rs read_string): after read_u16 — which is
read_bytes(2) = 2 length bytes + spacer verify/consume, exactly
canon's Length()+Delimiter() consumption — len == 0 now returns
Ok(Vec::new()) immediately, without read_bytes(0) (which under the old
code consumed one spacer byte and desynced re-parse). The len != 0
path is unchanged: read_bytes(len) = body + spacer, matching canon's
memmove + second Delimiter(). All read_string callers (header.rs,
file.rs string table) share this one implementation, so the alignment
is uniform, as canon's single reader is. Regression assertion added to
string_length_wraps genuinely exercises the fixed path: write_string
(b"") = [0, 0, SPACER] reads back empty and finish() passes (the
pre-fix reader would have failed on this 3-byte buffer). Writer not
touched. Element-for-element match with canon: PASS.

## F1 — tagged_count_tag3_consumption test correction — PASS

Canon raw decode, read directly from f3_decomp
(src/f3staging/f3blk_006c0000_o2.cpp:6470-6513, FUN_006cd840,
ledger-S017): size = buffer[0] & 3; switch has cases 0/1/2 only; for
tag 3, type stays 0, the spacer test reads buffer[type] = buffer[0]
itself, a mismatch only logs via FUN_006cd570, and it returns
type + 1 = 1 with the value unchanged.

Corrected test vs the port decoder (decode_tagged_count, buffer.rs):
- &[0x03] (genuine tag-3 byte): decoder's tag-3 arm — bytes[0] !=
  SPACER → Err(InvalidSpacer { offset: 0 }). Test asserts exactly
  this. The only delta vs canon is Err instead of log-and-return
  (0, 1) — that is the already-escalated SAVELOAD log-sink item,
  explicitly excluded from this verdict.
- &[SPACER] (0x7C): 0x7C & 3 = 0 → width 1, needs width + 1 = 2 bytes,
  has 1 → Err(UnexpectedEof { offset: 0, needed: 1 }). Test asserts
  Err(UnexpectedEof) — matches the decoder exactly, and documents why
  the old Ok((0,1)) expectation was unreachable (no byte is both
  tag 3 and 0x7C).
- Stream half unchanged: read_tagged_count on [0x03, 0x7C] → Ok(0),
  remaining == 2 (tag 3 consumes nothing) — canon-exact per the first
  verification.
The defective stale-golden expectation is gone; the test now exercises
the real tag-3 and tag-0-EOF decoder arms. No production code changed
for this item. PASS.

## Naming check on the fix diff — PASS

No new identifiers introduced. Changed items keep their existing
names (LoadBuffer::read_string, tagged_count_tag3_consumption,
string_length_wraps); referenced names (SPACER, SaveError::
InvalidSpacer, SaveError::UnexpectedEof, Vec::new) are spelled
exactly as defined. Added doc comments follow the file's existing
Japanese comment style and describe the canon reader/writer pairing
accurately. Commit message names both changes accurately.

## Open gap — NOT judged (per brief)

006e0750 read_bytes log-and-continue / no diagnostics sink in fo3_save:
unchanged by e98e8ac (read_bytes untouched in the diff); stays open
for the coordinator decision on a port-wide log sink.

## Verdict

**PASS** — both scoped elements of e98e8ac (F2 reader alignment, F1
test correction) match canon element-for-element; naming clean; no
mismatches in scope. Caveat: this is a source/diff-level re-audit
under the new protocol (no builds); the scoped test re-run
(cargo check/test -p fo3_save + real-save oracle) belongs to the
S2-V-SAVE re-run on e98e8ac. The 10/10 real-save byte-identical oracle
from the first verification stands and is unaffected (F2 does not fire
on real data). Scratch:
~/workspace/openfallout3/step2-scratch-ra-save-r/ (fix diff, buffer.rs
and record.rs snapshots).
