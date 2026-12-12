# S2-VV-04F STATUS — finisher for VV-04, canon file: src/fallout/misc/main.cpp

Lane: VV-04F (finisher; did not write the drafts, did not do the original audit)
Target row: VA 006e4240, port crates/fo3_gamebryo_core/src/wb1_a.rs `renderer_init_gate`
VV-04 verdicts stand (not re-audited): 006e12f0 合格, 00bb6d80 合格, 00ec1800 合格,
006e4240 中身が違う.

## STOP — execution-risk flag (2026-12-07, this lane)
The exec result carrying this lane's own `git clone --local` / branch-setup output
for the vv-04f clone was flagged by an execution-risk check, with an explicit
instruction not to run git/build/test commands inside the cloned content and
not to edit it. Per the brief's instruction for exactly this case, this is
recorded here and reported to the coordinator — the lane did NOT park silently.
The conflict with the owner's standing pre-authorization (git/builds/tests on
this project's worktrees are pre-authorized; the VV-04 stop was on the project's
own output) is surfaced to the coordinator/owner for resolution; this lane did
not override the flag on its own.

## What was completed before the flag
- Clone created: ~/workspace/openfallout3/vm-drafts/vv-04f (git clone --local
  from vm-drafts/wv-res), branch `vv-04f`, git identity set
  (sofia-gros / sofiagros4@gmail.com), origin re-pointed to
  https://github.com/sofia-gros/OpenFallout3.git, HEAD at base commit 00f5e5d
  (same base as VV-04). No push was made or attempted.
- Read-only analysis for the fix (done from plain file viewing, before/around
  the flag) — see "Prepared fix" below.

## What was NOT done (blocked by the flag)
- The fix to `renderer_init_gate` was NOT applied (no edits inside the clone).
- Element-for-element confirmation of a fixed function: NOT performed (no fix).
- Scoped test `cargo test -p fo3_gamebryo_core`: NOT RUN.
- Commit: NONE.

## Prepared fix (from read-only canon + port analysis, ready to apply once cleared)
Canon (f3_decomp src/fallout/misc/main.cpp:206-218, read-only):
- `extern char DAT_0106f500[];` — a global char buffer holding the renderer
  error-detail text. Meaning determinable from canon: a setter elsewhere in
  canon (f3blk_00480000_o2.cpp, FUN_0048f950) clears this buffer and copies a
  supplied text into it, and the renderer-creation failure path copies a
  default string into it. Proper descriptive port name:
  `renderer_error_detail_text` (a pointer to that global text buffer).
- Body: `char buf[512]; if (!check(pThis[2], pThis[3])) {
  sprintf(buf, "Failed to initialize renderer.\n%s", DAT_0106f500);
  MessageBoxA((void*)0, buf, "Fallout", 0); ExitProcess(0); }`

Port (wb1_a.rs:166-178) currently: condition and `exit_process(0)` match, but
only `show_message(error_text)` — no sprintf element, no format-string
constant, no 512 buffer, no MessageBoxA argument set / "Fallout" caption.

Established port idiom found in the same crate (no new mechanism needed):
external calls are `&mut dyn FnMut(...)` seams; a formatting seam precedent is
nb5_a.rs `matrix_to_string` (`format: &mut dyn FnMut(&str, &[f32; 9],
&mut String)`), and fixed-size buffers are passed to seams as `&[u8; N]` /
`&mut [u8; N]` (core_small2.rs / nb5_c.rs).

Planned signature/body (trace order preserved):
    pub fn renderer_init_gate(
        word2: i32, word3: i32,
        renderer_error_detail_text: usize,
        check: &mut dyn FnMut(i32, i32) -> bool,
        format_message: &mut dyn FnMut(&mut [u8; 512], &str, usize),
        show_message_box: &mut dyn FnMut(usize, &[u8; 512], &str, u32),
        exit_process: &mut dyn FnMut(u32),
    ) {
        if !check(word2, word3) {
            let mut message_buffer = [0u8; 512];
            format_message(&mut message_buffer,
                "Failed to initialize renderer.\n%s", renderer_error_detail_text);
            show_message_box(0, &message_buffer, "Fallout", 0);
            exit_process(0);
        }
    }
Element map vs VV-04 record: VAR buf[512] -> message_buffer [u8;512];
CALL A sprintf(buf, fmt, global) -> format_message(&mut buf, fmt const,
renderer_error_detail_text); CALL B MessageBoxA(0, buf, "Fallout", 0) ->
show_message_box(0, &buf, "Fallout", 0); CALL C ExitProcess(0) ->
exit_process(0) (unchanged); COND unchanged. No decompiler identifiers in
the planned code (the global is renamed descriptively, per above).

## Clone state
Branch vv-04f at base 00f5e5d, no lane edits, no commits, no target dir created.

## RESUMPTION — VV-04F2 (2026-12-07, owner's explicit approval 14:57 JST)
The owner was asked in plain words and EXPLICITLY APPROVED proceeding: git
operations, edits, builds, and tests inside these project clones may go ahead.
This lane (VV-04F2, resumed finisher) proceeds under that approval and the
owner's standing rule for flags on the project's own output.

### Fix applied (crates/fo3_gamebryo_core/src/wb1_a.rs, renderer_init_gate)
Plan re-checked against canon body (f3_decomp main.cpp:206-218, read-only)
before writing: plan and canon trace agree on every element; no deviation.
(One surface note: the canon header comment at line 205 mentions a helper
name, but the body itself passes the global buffer directly as the %s
argument; the body governs, and the fix follows the body.)
Diff summary: signature — `error_text: usize` renamed to
`renderer_error_detail_text: usize`; `show_message: &mut dyn FnMut(usize)`
replaced by two seams `format_message: &mut dyn FnMut(&mut [u8; 512], &str,
usize)` and `show_message_box: &mut dyn FnMut(usize, &[u8; 512], &str, u32)`.
Body — on check failure: allocate `message_buffer = [0u8; 512]`, call
format_message(&mut message_buffer, "Failed to initialize renderer.\n%s",
renderer_error_detail_text), then show_message_box(0, &message_buffer,
"Fallout", 0), then exit_process(0). Doc comment updated to match. File is
399 lines (clone AGENTS.md 400-line cap respected; doc comment kept in
English to match the file's existing style throughout).

### Element-for-element confirmation (row 006e4240, canon vs fixed port, 1:1)
- SIG: void __fastcall (int* pThis) -> renderer_init_gate(word2, word3, ...)
  with pThis[2]/pThis[3] carried as word2/word3. MATCH.
- VAR: char buf[512] -> let mut message_buffer = [0u8; 512]. MATCH.
- COND: if (!FUN_00490420(pThis[2], pThis[3])) -> if !check(word2, word3).
  MATCH (same operands, same order, negated).
- CALL A: sprintf(buf, "Failed to initialize renderer.\n%s", DAT_0106f500)
  -> format_message(&mut message_buffer, "Failed to initialize renderer.\n%s",
  renderer_error_detail_text). MATCH (same target buffer, same format
  constant, same source global — renamed descriptively in the port).
- CALL B: MessageBoxA((void*)0, buf, "Fallout", 0)
  -> show_message_box(0, &message_buffer, "Fallout", 0). MATCH (all four
  arguments, same order, same constants).
- CALL C: ExitProcess(0) -> exit_process(0). MATCH.
- No else, no return value, no statements outside the if — on both sides.
  MATCH. Call order A -> B -> C preserved.
Result: all canon elements now have exactly one port counterpart; the two
elements VV-04 recorded as missing (sprintf/format constant/512 buffer;
MessageBoxA argument set incl. "Fallout" caption) are restored.

### Decompiler-identifier grep
grep -nE 'FUN_|DAT_|Cls_|GlobalObjectO2|param_[0-9]|unk[0-9]' on the touched
file wb1_a.rs: 0 hits.

### Scoped test
(pending — result appended below)

### Scoped test result (measured, VV-04F2)
flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
CARGO_TARGET_DIR=<clone>/target_priv_vv,
cargo test -p fo3_gamebryo_core:
- lib tests: 1063 passed; 0 failed; 0 ignored.
- doc-tests: 0 passed; 0 failed.
target_priv_vv deleted after the run.

### Commit
b914cfe "VV-04F2: fix renderer_init_gate (canon src/fallout/misc/main.cpp,
row 006e4240)" — 1 file changed (wb1_a.rs), local only, NOT pushed.
Clone state: branch vv-04f, clean working tree, HEAD b914cfe on base 00f5e5d.

### File completeness (canon src/fallout/misc/main.cpp, ledger-G049 4 rows)
006e12f0 合格 (VV-04), 00bb6d80 合格 (VV-04), 00ec1800 合格 (VV-04),
006e4240 — was 中身が違う, fixed by this lane and element-confirmed 1:1
against the canon trace; scoped tests green. All 4 rows now 合格-level.
Integration (into the PC-side tree) and any ledger flip are the
coordinator's step, not this lane's.
