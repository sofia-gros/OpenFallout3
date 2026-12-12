# S2-RA-TESOBJREFR-FIX-DEBUGSTR — Independent element re-audit

## Scope (stated before auditing)
- Exactly one row: ledger-G051.tsv line 96, VA 008f9fc0, `collect_world_object_debug_strings` in `crates/fo3_physics/src/refr_runtime.rs`.
- Prior verdict: RA-TESOBJREFR-PEND returned FAIL on ONE element: canon appends a debug string of the form `Shape = <name>: 0x<addr>` built via MakeDebugLine; the port pushed the buffer alone.
- Fix under audit: commit eadebd7 on branch port/s2-w23 (worktree A:\Project\openfo3-s2-w23), lane S2-TESOBJREFR-FIX-DEBUGSTR.
- Job: read-only element re-audit vs (a) ledger-G051 line 96 canon trace, (b) real binary Fallout3.exe disassembly at VA 008f9fc0 via capstone. Binary arbitrates disagreements.
- Regression check: fix commit touched ONLY this function's behaviour in that file.
- Naming grep: no decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2), no canon addresses in port code/comments.
- No code edits, no ledger edits, no commits. (None made.)

## Identity audited
- Commit: eadebd7077d4ba6c07088783625fd4bca036f43d (parent b835b87), branch port/s2-w23.
- `crates/fo3_physics/src/refr_runtime.rs` blob at eadebd7: 70d53979c4c168f2622e17de9c93df0501c138f7 (parent blob f1a3c11).
- New test blob: `crates/fo3_physics/tests/world_object_debug_strings_test.rs` = 3f21e50bd436af61866ad0181fd7a6091f15c9af.
- Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 verified = cca1519163124089e768cfe336c416a5 (matches brief). ImageBase 0x400000; function file offset 0x4f93c0. Disassembly saved in ~/workspace/openfallout3/step2-scratch-ra-tesobjrefr-fix/ (dis.txt, strings scripts).

## Canon evidence from the binary (008f9fc0)
- Order: call 0x8f80d0 (BaseDebugInfo, arr) → MakeDebugHeader (0x847b50; format `--- %s ---` at 0xe235b0, arg = global at [0x10f31dc]) + array Add → DebugHelper ctor 0x8f6540 with value (body ? body-field : 0; null/short-circuit chain at 8fa01f–8fa036), Fill unconditional → guarded shape block.
- Shape guard chain (8fa044–8fa061): this ≠ 0 → body = [this+8] ≠ 0 → shape = *(body+0x10) ≠ 0 → niShape = [shape+8] (userData) ≠ 0.
- Name/address (8fa063–8fa07f): niShape vtable slot +8 (GetRTTI) called, name = [RTTI+0] (m_pcName); sprintf wrapper 0x403230 with buf size 0x80, format at 0xe34360 = bytes `%s: 0x%8X`, args (name, niShape pointer itself).
- Composition (8fa084–8fa08e): MakeDebugLine (0x847e70) called with label pointer 0xdf4350 = bytes `Shape`, and buf. MakeDebugLine disassembly verified: format at 0xe23618 = `%s = %s`, label argument first, buf second, allocation len(label)+len(buf)+4 — i.e. it returns `Shape = <buf>`. Result appended to the same array (grow-if-full + insert-at-count sequence, 8fa093–8fa0bc). Function returns void (ret 4).
- Ledger-G051 line 96 canon trace agrees with the binary on every point above; no disagreement to arbitrate.

## Element-by-element audit of the fixed port function
| # | Element | Canon (binary) | Port at eadebd7 | Verdict |
|---|---------|----------------|-----------------|---------|
| 1 | Call/append order | base info → header → helper Fill → guarded shape line | `base_debug_info(strings)` → `strings.push(header_line)` → `fill_body_debug(...)` → guarded push | PASS |
| 2 | The fix: shape-line composition | MakeDebugLine("Shape", buf) with `%s = %s` → `Shape = <buf>` | `let buf = format!("{}: 0x{:8X}", type_name, shape_id); strings.push(format!("Shape = {buf}"));` | PASS — pre-fix pushed buf alone; fix is exactly the canon composition |
| 3 | Buffer format string | `%s: 0x%8X` (exact bytes at 0xe34360) | `{}: 0x{:8X}` — Rust `{:8X}` = min-width 8, space-padded, uppercase hex, same output (e.g. 0x1a2b → `    1A2B`) | PASS |
| 4 | Name source | niShape->GetRTTI()->m_pcName | caller-supplied `type_name: &str` (pre-existing abstraction, unchanged by fix) | PASS within disclosed modelling (see below) |
| 5 | Address value/format | niShape pointer itself under `%8X` | caller-supplied `shape_id: usize` under `{:8X}` | PASS within disclosed modelling |
| 6 | Inclusion/exclusion | line only if this/body/shape/userData all non-null; other 3 appends unconditional | line only if `Option` is `Some`; other 3 appends unconditional | PASS (observable outcome identical; guard chain collapsed — see modelling note) |
| 7 | Accumulation/return | appends to caller's array, void return | pushes onto caller's `&mut Vec<String>`, returns `()` | PASS |
| 8 | Header line | MakeDebugHeader(g_debugHeaderName), `--- %s ---` | caller-supplied `header_line: String` (pre-existing abstraction, unchanged by fix) | Modelled — not part of this fix; not re-proven here |

## Modelled / unproven elements — stated explicitly, not softened
- The port function is a closure/parameter abstraction of canon's object-graph walk (pre-existing, NOT introduced or changed by this fix): canon's this→body→shape→userData null-chain is collapsed into one caller-supplied `Option<(&str, usize)>`; the RTTI name and the niShape pointer arrive as parameters; the header string and the helper value likewise arrive as parameters. Within that abstraction every observable element of this row matches canon, but the traversal itself is modelled, not re-implemented in this function.
- Canon's sprintf buffer is a fixed 0x80-byte buffer (truncation bound at 127 chars + NUL); the port uses an unbounded heap `String`. No observable difference for any formatted line shorter than 128 bytes (all RTTI names), but the bound is not reproduced.
- The new test file was not executed by this read-only lane; its expected literal `Shape = bhkBoxShape: 0x    1A2B` was verified against `%8X`/`{:8X}` semantics statically.

## Regression check — PASS
`git show --stat eadebd7`: 2 files only — refr_runtime.rs (6 lines: this function's doc comment + the 2-line code change above) and the new test file (50 lines). No other function in the file changed; no other flipped row's trace is affected.

## Naming grep — FAIL (one hit, in the added test file only)
- Full diff of eadebd7 grepped for FUN_/DAT_/Cls_/GlobalObjectO2: no hits anywhere.
- Canon addresses: the changed lines of refr_runtime.rs are clean. BUT the new test file's doc comment contains a canon address: `//! \`collect_world_object_debug_strings\` (canon VA 008f9fc0): base info` — this violates the no-canon-addresses-in-port-code/comments rule as specified for this audit.

## Verdict
**FAIL — narrowly scoped.** Every canon-trace element of ledger-G051 line 96, including the MakeDebugLine `Shape = <name>: 0x<addr>` composition that was the sole prior FAIL element, now matches the binary exactly (element table above: PASS on all functional elements; regression check PASS). The single failing check is the naming/address grep: the fix commit's new test file carries the canon VA `008f9fc0` in a doc comment. Removing that address from the test file comment makes this commit a full PASS with no code change.
