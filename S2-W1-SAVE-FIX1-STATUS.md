# S2-W1-SAVE-FIX1 status — DONE, commit e98e8ac

Lane: S2-W1-SAVE-FIX1. Worktree A:\Project\openfo3-s2-w10 (branch port/s2-w10),
stacked on 52c553f. Local commit only, no push. NO builds/tests run in this
lane (per brief; the S2-V-SAVE re-run verifies the stacked HEAD).
File changed: crates/fo3_save/src/buffer.rs only (18 insertions, 2 deletions).
No tool result carrying project output was flagged during this lane.

## Per-item disposition

### 1. F2 (real regression) — FIXED: LoadBuffer::read_string len == 0 body-chunk skip
Canon verified FIRST (f3_decomp primary):
- String reader body, src/f3staging/f3blk_006e0000_o2.cpp (the SmallReadString
  reader, ledger-S017 row 006e07a0): Length() reads the u16 at the current
  position (position += 2), Delimiter() then consumes/verifies the spacer
  after the length chunk; the body memmove AND the second Delimiter() occur
  ONLY inside `if(length)`; when length == 0 it writes the terminator and
  returns immediately — NO body chunk is consumed.
- String writer body, same file (Serializer18, ledger-S017 row 006e1850):
  body written only `if(count)` — the pair the previous lane fixed on the
  writer side only.
Port fix: read_string now returns Ok(Vec::new()) immediately when the decoded
length is 0, without calling read_bytes(0) (which consumed one spacer byte
under the old always-body-chunk framing and desynced re-parse at
InvalidSpacer { offset: 23 }). The writer was NOT touched. Regression
assertion added to the existing string_length_wraps test: an empty string
written by SaveBuffer ([0, 0, SPACER]) reads back as empty and finish()
passes.

### 2. F1 (defective test) — FIXED: tagged_count_tag3_consumption test only
Canon verified FIRST: raw tagged-count decode body,
src/f3staging/f3blk_006c0000_o2.cpp (ledger-S017 row 006cd840): tag = first
byte & 3; switch has cases 0/1/2 only; for tag 3 the width/type stays 0, the
spacer test reads buffer[0] (the first byte itself), and it returns type+1 = 1
with the value unchanged, logging on a spacer mismatch.
Test defect: SPACER is 0x7C, whose low 2 bits are tag 0, not tag 3 — no byte
can be both tag 3 and 0x7C, so the old `decode_tagged_count(&[SPACER]) ==
(0, 1)` expectation was unreachable (the decoder correctly treated 0x7C as a
width-1 tag-0 value still needing its spacer byte → UnexpectedEof).
Corrected test: the genuine tag-3 byte 0x03 (low bits 3, not the spacer)
asserts Err(InvalidSpacer) — the second assertion's expectation, kept exactly
as the verifier confirmed; a new assertion documents that &[SPACER] alone is
tag 0 and yields Err(UnexpectedEof). The stream-read half of the test
(tag 3 → Ok(0), nothing consumed, remaining == 2) is unchanged. No production
code was changed for this item.

### 3. Escalated item 006e0750 (read_bytes log-and-continue) — GAP RECORDED, Err LEFT
Canon: chunk reader body, src/f3staging/f3blk_006e0000_o2.cpp (ledger-S017
row 006e0750): memcpy(out, data+offset, size); offset += size; on
data[offset] != 0x7C it only calls the log reporter and still executes
++offset — i.e. it consumes the bad spacer and CONTINUES, with no bounds
check and no error return. The log reporter itself
(src/f3staging/f3blk_006c0000_o2.cpp, ledger row 006cd570) forwards to a
global log object only when that object is non-null.
Gap: fo3_save has NO existing diagnostic/log sink to route this to —
searched all of crates/fo3_save/src/*.rs on the worktree (only hits for
'log' are the unrelated QuestLogEntry game data in payload.rs/state.rs) and
Cargo.toml declares only fo3_esm, fo3_script, thiserror, byteorder (no log /
tracing / diagnostics dependency or callback). Per the brief, no sink was
invented: LoadBuffer::read_bytes keeps returning Err(InvalidSpacer) on a
spacer mismatch (and Err(UnexpectedEof) on its bounds pre-check, which canon
also lacks). Implementing canon here requires a coordinator decision on
where the port-wide log sink lives; the byte/consumption difference is
exactly: canon consumes the bad spacer and continues, port aborts the read.

## Commit
- e98e8ac "fo3_save: read_string skips body chunk at length 0; fix tag-3 decode test (S2-W1-SAVE-FIX1)" on port/s2-w10, parent 52c553f, tree clean after commit.
- Scratch: ~/workspace/openfallout3/step2-scratch-save-fix1/ (buffer.rs, edit/search/commit scripts).
- Awaiting S2-V-SAVE re-run against e98e8ac (scoped check + fo3_save tests + real-save oracle).
