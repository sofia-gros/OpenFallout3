# S2-V-SAVE verification — commit 52c553f (w10, port/s2-w10), lane S2-W1-SAVE

Verifier: S2-V-SAVE, 2026-12-05 JST. Protocol: independent element re-audit
FIRST (diff vs ledger-S016/S017 traces + decomp bodies), then scoped PC
build/test. PC disk before build: A: 135,843,835,904 B free / C:
35,071,885,312 B free (both above the 30 GB floor). CARGO_TARGET_DIR=
A:\tmp\s2t-w10 (private), CARGO_BUILD_JOBS=6.

## Re-audit verdict per numbered item

1. **Width-tag 3 consumption (006cd840 raw / 006e08a0 stream) — PASS**
   (byte/consumption elements). Raw decode: tags 0/1/2 widths 1/2/4,
   value = LE >> 2, spacer tested IN the function at bytes[width],
   consumption = width + 1 (spacer included). Tag 3: value 0, and the
   spacer test reads bytes[0] (type stays 0) — port returns
   Err(InvalidSpacer) for a tag-3 byte; canon logs and returns 1. That
   log-vs-Err difference is the already-escalated SAVELOAD log-sink item,
   NOT judged here. Stream read: tag 3 → Ok(0) consuming NOTHING
   (pos unchanged, test asserts remaining == 2); tags 0/1/2 read via
   read_bytes(width) (width + spacer). Overflow encode: raw form
   (006cd7b0) writes ONLY the spacer ([SPACER] for value >= 0x40000000);
   append/backpatch forms write nothing. Thresholds 0x40 / 0x4000 /
   0x40000000 and (value<<2)|0/1/2 encodings exact.
2. **write_string u16 wrap (006e1850) — writer element PASS, commit
   INCOMPLETE (see failure F2).** Port: len = s.len() as u16 (truncating
   wrap, was saturating), length chunk written, body chunk ONLY when
   len != 0, body = first len bytes. Matches the canon trace element for
   element, including the 65536→0 no-body edge.
3. **Backpatch machinery (006e16c0/006e16e0/006e14e0/006e15f0) — PASS.**
   write_bytes_at: positioned write + spacer, zero-fill growth, record
   counter increments ONLY when offset == current end (canon's
   offset == m_uiPosition condition). open_gap: tail shift + lengthen
   (gap bytes zero-filled; canon leaves them uninitialised and the
   following positioned write covers the whole gap — no observable
   difference). begin_count_placeholder: returns current offset, writes
   '#' (0x23) + spacer via the append path (counter increments, as
   canon's write at the current position does). write_tagged_count_at:
   1-byte form overwrites in place; 2-byte form open_gap(a2, 1) first;
   4-byte form open_gap(a2, 3) first; overflow writes nothing and the
   placeholder remains. All match the traces.
4. **pack_size_class (006e1c10) — PASS.** (existing & 0x3F) |
   (size_class << 6), exact formula; ChangeRecord::write routes through
   it (output identical to the previous masking form). The canon body's
   separate header value-conversion call is outside the named flags
   element (lane-noted, not judged).

## Scoped build/test (PC, windowless)

- `cargo check -p fo3_save`: **PASS** (CHECK_EXIT=0).
- `cargo test -p fo3_save`: **FAIL** (TEST_EXIT=101). Lib unittests:
  14 passed / 1 failed. Integration (run separately,
  `cargo test -p fo3_save --test roundtrip`): 4 passed / 1 failed.

### F1 — defective test expectation in the lane's own new test (NOT a code defect)
`buffer::tests::tagged_count_tag3_consumption` panicked at buffer.rs:438:
`called Result::unwrap() on an Err value: UnexpectedEof { offset: 0, needed: 1 }`.
The test asserts `decode_tagged_count(&[SPACER]) == (0, 1)`, but SPACER
is 0x7C whose low 2 bits are tag **0**, not tag 3 — the decoder correctly
treats it as a width-1 value (0x7C>>2) that still needs its spacer byte
and reports EOF on the 1-byte input. No byte can be both tag 3 and equal
to 0x7C, so the raw tag-3 Ok((0,1)) expectation is unreachable as
written. For a genuine tag-3 input (0x03) the code returns
Err(InvalidSpacer) — the same test's second assertion — consistent with
the port's spacer convention and with canon modulo the escalated
log-vs-Err item. Judged as a wrong test, not wrong code (stale-golden
pattern, cf. BARTER).

### F2 — REAL regression: writer fixed to canon, paired reader not updated
Pre-existing integration test `minimal_save_byte_roundtrip` FAILED:
`parse minimal save: InvalidSpacer { offset: 23, found: 0 }`
(roundtrip.rs:123). Cause: the commit's canon write_string emits NO
body chunk when the wrapped length is 0, but the unchanged
`LoadBuffer::read_string` still unconditionally calls read_bytes(len),
which for len == 0 consumes one spacer byte — the framing of the OLD
always-body-chunk writer. A save containing an empty string (the
minimal synthetic save has default/empty header strings) therefore
desyncs on re-parse. The writer element itself is canon-exact (item 2);
the commit is incomplete because the reader half of the same framing
pair still encodes the old behaviour. This is a code-side fix (reader
must not consume a body chunk when len == 0, matching the canon
writer), not a test-data fix: the test's expectation (a written save
re-parses) is correct.

## Real-save differential oracle (Phase-6 fixtures)

`cargo run -p fo3_save --example verify_real_saves -- A:\Project\openfo3-saveverify\staging`
(the 10 real .fos copies from SAVE-VERIFY): **10/10 PARSE OK, 10/10
ROUNDTRIP PASS (byte-identical), 0 parse fails, 0 roundtrip fails**
(REALSAVES_EXIT=0). No regression on real data — the real saves'
write_string positions carry non-empty strings, so F2 does not fire
there. This does NOT rescue the flip: the scoped suite is red.
Port-written-save loading in the original game remains the owner's
pending judgement (not claimed).

## Outcome

**NOT flipped to verified-PASS.** Re-audit: items 1, 3, 4 PASS;
item 2 writer PASS but commit incomplete (F2). Tests: check PASS,
test FAIL (F1 defective lane test + F2 real regression). Needs a fix
lane: (a) correct read_string to skip the body chunk when len == 0;
(b) fix the tag3 test's raw-form expectation (use a genuine tag-3 byte
and the port's Err convention, or drop the unreachable Ok assertion).
Then re-run S2-V-SAVE. The two escalated items (006e0750 log-and-
continue; SAVELOAD log reporter) were not flipped or judged, per brief.
No code or test data was changed by this verifier.
