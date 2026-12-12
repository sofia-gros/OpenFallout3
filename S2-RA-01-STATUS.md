# S2-RA-01 STATUS — INDEPENDENT RE-AUDIT, canon file src/fallout/misc/main.cpp, row VA 006e4240

Lane: RA-01 (independent re-audit; did NOT implement the code under judgement,
did not do the VV-04 audit or the VV-04F2 fix)
Final form under judgement: clone ~/workspace/openfallout3/vm-drafts/vv-04f,
commit b914cfe (verified: HEAD = b914cfe2798557539636fc0706d3c1d7ca7a82d4,
working tree clean), file crates/fo3_gamebryo_core/src/wb1_a.rs,
function renderer_init_gate (lines 166-185).
Canon source: ~/workspace/openfallout3/f3_decomp/src/fallout/misc/main.cpp,
function body at lines 209-218 (read directly).
Ledger: ~/workspace/openfallout3/audit/chunks/ledger-G049.tsv line 4,
row VA 006e4240 (canon trace read from the ledger row itself).

## Why this re-audit exists
The earlier flip of this row was reverted because its only confirmation was
by the implementer lane (VV-04F2). This lane is the independent judge of the
final form. No code edited, no commits made by this lane.

## Element-v1 record — canon side (ledger trace + canon source body, 1:1)
- SIG: void return, fastcall, single argument int* pThis (pointer to int array).
- VAR-1: char buf[512] — local 512-byte char buffer, declared at function top.
- COND-1: if ( ! check_fn(pThis[2], pThis[3]) ) — the check call is evaluated
  first with argument pThis[2], then pThis[3]; its result is negated; the
  body runs only when the check returns false. No else branch.
- CALL-A (inside COND-1, first): sprintf(buf, "Failed to initialize renderer.\n%s", error_detail_global)
  — writes into buf; format constant is exactly
  "Failed to initialize renderer.\n%s" (newline escape, then %s);
  the %s argument is the global error-detail char buffer.
- CALL-B (second): MessageBoxA((void*)0, buf, "Fallout", 0)
  — argument set in order: parent handle 0, text = buf, caption = "Fallout",
  type flags = 0.
- CALL-C (third): ExitProcess(0) — exit code constant 0.
- No return value, no statements outside COND-1, no further calls.
  Call order: check -> (on failure) A -> B -> C.
(Note: the canon header comment above the body mentions a helper in the
formatting step, but the body itself passes the global buffer directly as
the %s argument; the body governs, and the ledger trace agrees with the body.)

## Element-v1 record — port side (final form, wb1_a.rs:166-185)
- SIG: pub fn renderer_init_gate(word2: i32, word3: i32,
  renderer_error_detail_text: usize, check, format_message, show_message_box,
  exit_process) -> () — void return; pThis[2]/pThis[3] carried as word2/word3
  in the same order; the global error-detail buffer carried as
  renderer_error_detail_text (descriptive name, no decompiler identifier).
  External calls are FnMut seams, the established idiom of this crate/file.
- VAR-1: let mut message_buffer = [0u8; 512] — 512-byte buffer.
- COND-1: if !check(word2, word3) — check evaluated with word2 then word3,
  result negated, body only on false. No else branch.
- CALL-A: format_message(&mut message_buffer,
  "Failed to initialize renderer.\n%s", renderer_error_detail_text)
  — same target buffer, same format constant (Rust "\n" escape = newline,
  then %s), same source (the error-detail global, by descriptive name).
- CALL-B: show_message_box(0, &message_buffer, "Fallout", 0)
  — all four arguments in order: 0, buffer, "Fallout" caption, 0.
- CALL-C: exit_process(0) — constant 0.
- Nothing outside the if, no return value. Call order A -> B -> C preserved.

## Element-by-element comparison
- SIG / return: MATCH (void both sides; operands pThis[2], pThis[3] supplied
  in order as word2, word3).
- VAR-1 (512-byte buffer): MATCH on size and role. Two surface differences
  examined and judged NOT trace differences: (a) the port declares the
  buffer inside the if-block while canon declares it at function top — the
  canon declaration has no computation or side effect, and the buffer is
  used only inside the branch on both sides; (b) the port zero-initializes
  ([0u8; 512]) while canon leaves it uninitialized — the formatting call
  writes the string plus terminator before any read, and the message-box
  call reads only up to that terminator, so no observable value differs.
- COND-1 (condition evaluation and order): MATCH — same call, same argument
  order (index 2 then index 3), same negation, same branch polarity, no else.
- CALL-A (sprintf element): MATCH — same destination buffer, format constant
  identical character for character ("Failed to initialize renderer." +
  newline + "%s"), %s source is the same global error-detail text.
- CALL-B (MessageBoxA argument set): MATCH — (0, buffer, "Fallout", 0),
  all four arguments, same order, same constants, caption "Fallout" present.
- CALL-C (ExitProcess): MATCH — argument 0.
- Sequence / side effects: MATCH — check, then on failure format, message
  box, exit; no additional or missing statements on either side; no
  iteration on either side (count 0 both).
- Constants census: 512 (buffer), format string, "Fallout", 0 (handle),
  0 (flags), 0 (exit code) — all present and equal on the port side.

## Decompiler-identifier grep (this lane, measured)
grep -nE 'FUN_|DAT_|Cls_|param_[0-9]|unk[0-9]' on wb1_a.rs: 0 hits
(grep exit 1, no matches). No decompiler identifiers in the port file.
Also grepped the whole crate tree for other references to
renderer_init_gate: none outside its definition (no stale callers).

## Scoped test (this lane, run in the clone, measured 2026-12-07)
flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
CARGO_TARGET_DIR=<clone>/target_priv_ra01 (private; cargo taken from the
rustup toolchain bin dir, as cargo is not on this shell's PATH),
cargo test -p fo3_gamebryo_core:
- lib tests: 1063 passed; 0 failed; 0 ignored.
- doc-tests: 0 passed; 0 failed.
target_priv_ra01 deleted after the run; clone working tree verified clean,
HEAD still b914cfe. This independently reproduces the implementer lane's
reported count (1063 green) — same number, obtained by this lane's own run.

## Verdict: PASS (合格)
Row VA 006e4240, canon src/fallout/misc/main.cpp vs final form
renderer_init_gate at vv-04f commit b914cfe: full element 1:1 match.
Every canon element has exactly one port counterpart and no port element
lacks a canon counterpart:
- condition: check(pThis[2], pThis[3]) negated, same operand order — MATCH
- sprintf element: format into the 512-byte buffer with the identical
  format constant "Failed to initialize renderer.\n%s" and the same
  error-detail global as %s source — MATCH
- 512-byte buffer — MATCH (declaration placement / zero-init judged
  non-trace differences, reasoning recorded above)
- MessageBoxA argument set (0, buffer, "Fallout", 0), caption included — MATCH
- ExitProcess(0), call order A -> B -> C, no else, no extra statements — MATCH
Scoped test green by this lane's own run. UNPROVEN-MARKER GATE conditions
for a re-flip are met from this lane's side: (a) element-level re-audit by
an independent lane = this record, (b) scoped test measured green,
(c) judge (RA-01) is neither the implementer (VV-04F2) nor the original
auditor (VV-04). The ledger flip itself is the coordinator's step; this
lane touched no ledger, no code, and made no commit.
