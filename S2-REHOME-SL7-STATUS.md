# S2-REHOME-SL7-IMPL — STATUS / DELIVERABLE

Lane: S2-REHOME-SL7-IMPL (PC implementation lane, OpenFallout3 STEP 2)
Started: 2026-12-05 18:09 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl7/
Spec: ~/workspace/openfallout3/S2-REHOME-SL7-ANALYSIS-STATUS.md (read fully; Q-ADJ-1 new-module route ACCEPTED by coordinator)

## Scope (Improvement #22 early-status lines)
- RE-HOME the 19 SL-7 flag/predicate rows (ledger-S001 lines 17, 19, 20, 21, 23, 24, 25, 56, 58, 84, 116, 117, 122, 123, 163, 164, 200, 201, 203) onto int6's lineage as a NEW module.
- Change = exactly TWO files on a fresh worktree:
  1. NEW `crates/fo3_gamebryo_core/src/flag_predicates.rs` — VERBATIM copy of w27 @ dde9279 (466 lines; expected SHA-256 f2228d2555261b982dac8e7cea41a249a8adb997293675c78614d929b3cea729 — to be re-verified from the PC tree by this lane).
  2. `crates/fo3_gamebryo_core/src/lib.rs` — exactly +1 line `pub mod flag_predicates;`, placed consistently with int6's existing module declarations.
- SCOPE LIMIT: SL-7 content ONLY (file as of dde9279). The SL-8 extension (5781ee3, +380 lines on w27's same file) must NOT ride along — copying @ dde9279 guarantees this.
- Verbatim means verbatim: no renames, no "improvements", NO Q-ADJ-2 test additions (brief mandates the pure verbatim port). Disclosures D-SL7-1/2/3 preserved identically; RA weaknesses W1–W3 carry over with the file.
- No ledger edits, no flips (batch lane re-points after RA + CK). Local commit only — NO push, no GitHub writes.

## Baseline
- Worktree to create: A:\Project\openfo3-s2-w42 = LOCAL clone of A:\Project\openfo3-int6 @ ba5800b6788139501347c110f84dfc5fdc4688bd, branch port/s2-w42, git identity sofia-gros <sofiagros4@gmail.com>, private target dir A:\tmp\s2t-w42.
- int6 @ ba5800b does NOT contain flag_predicates.rs (per analysis census).
- Expected test delta: baseline crate total MEASURED at base HEAD before editing (brief states 169 post-INT-21) + 11 SL-7 tests → expected 180 passed / 0 failed.

## Stage log
- [x] Stage 0: early status written (this file); analysis read fully.
- [x] Stage 1: PC telemetry: FreeRAM 16.6 GB; A: free 92.49 GB; C: free 32.98 GB (both ≥30 GB ✓). int6 HEAD == ba5800b6788139501347c110f84dfc5fdc4688bd, `git status --porcelain` empty (clean ✓). w27 source @ dde9279: blob SHA-1 940629c28e99821b1e69c6a070a61cd79021fe31, 466 lines ✓ (SHA-256 of content verified after transfer, Stage 4).
- [x] Stage 2: w42 created via `git clone --local` of A:\Project\openfo3-int6; identity set (sofia-gros <sofiagros4@gmail.com>); branch port/s2-w42 @ ba5800b6788139501347c110f84dfc5fdc4688bd; HEAD verified == ba5800b, tree clean ✓.
  - FLAG NOTE (per brief): the Stage-2 exec result (this project's own git clone/log/status output from the owner's PC) was flagged by an execution-risk check. Per the owner's pre-authorization in the brief and the standing rule of 2026-11-26, this is noted here and the lane CONTINUES.
- [x] Stage 3: baseline `cargo test -p fo3_gamebryo_core` at base HEAD ba5800b (CARGO_TARGET_DIR=A:\tmp\s2t-w42, CARGO_BUILD_JOBS=3): **169 passed / 0 failed** ✓ (matches brief's post-INT-21 baseline; log A:\tmp\w42-baseline.log on PC).
- [x] Stage 4: file transferred via cmd-redirection of `git show dde9279:crates/fo3_gamebryo_core/src/flag_predicates.rs` from the w27 worktree (binary-safe route per brief). Identity proof (see §File-hash identity proof below): byte-identical to the w27 @ dde9279 git blob. lib.rs: exactly +1 line `pub mod flag_predicates;` appended after the trailing port-module group (after line 240 `pub mod facegen_accessors;`), preserving the file's CRLF convention; `git diff --stat` = lib.rs 1 insertion, plus the new untracked file. No other file touched.
- [x] Stage 5: process-list check before commit-phase runs: NO cargo/rustc processes running anywhere on the PC (Improvement #19 hardening ✓). Scoped `cargo check -p fo3_gamebryo_core` OK + `cargo test -p fo3_gamebryo_core` (CARGO_TARGET_DIR=A:\tmp\s2t-w42, CARGO_BUILD_JOBS=3; log A:\tmp\w42-impl.log): **180 passed / 0 failed** = baseline 169 + 11 exactly ✓. Telemetry before run: FreeRAM 16.53 GB, A: 90.93 GB, C: 32.95 GB; after run: FreeRAM 16.64 GB, A: 90.85 GB, C: 32.95 GB (all ≥30 GB ✓). All 11 SL-7 test names present and ok (listed in §Results).
- [x] Stage 6: COMMITTED (local only, no push): **d695f6e82b77fe5b42ea5f86eef7b929ff059aef** on branch port/s2-w42 (worktree A:\Project\openfo3-s2-w42). Committed blob of flag_predicates.rs @ HEAD = `940629c28e99821b1e69c6a070a61cd79021fe31` — identical to w27 @ dde9279's blob ✓. w42 tree clean after commit. int6 verified UNTOUCHED at the end: HEAD still ba5800b6788139501347c110f84dfc5fdc4688bd, status clean ✓.

## File-hash identity proof (Stage 4, measured on PC)
- w27 blob @ dde9279 (`git rev-parse dde9279:crates/fo3_gamebryo_core/src/flag_predicates.rs`): git blob id `940629c28e99821b1e69c6a070a61cd79021fe31`, size 17,064 bytes, 466 lines.
- Transferred w42 file: `git hash-object` = `940629c28e99821b1e69c6a070a61cd79021fe31` (identical blob id), size 17,064 bytes, SHA-256 (certutil) = `473c2209b6d810a9afcbfb3e8dfa9133dec97078c118b2a6197dc7a0fc53f862`.
- Cross-check: `git cat-file blob 940629c2…` extracted raw from w27 → SHA-256 `473c2209…f862`, 17,064 bytes — identical to the transferred file. The blob is LF-only (no CRLF pairs present).
- **Hash-form note (FLAGGED, fully explained — not a content deviation):** the analysis/RA hash `f2228d2555261b982dac8e7cea41a249a8adb997293675c78614d929b3cea729` is the SHA-256 of the **CRLF form** of this same content: expanding the blob's LF→CRLF (17,530 bytes) yields exactly `f2228d25…729` (measured on PC this lane). The RA lane's copy was evidently the CRLF working-tree form (Windows checkout). The canonical repo content — the blob that will be committed on int6's lineage — is the LF form transferred here via the brief-prescribed `git show` route; content is identical, only the line-ending encoding of the hashed copy differs. The fresh RA should compare blob identity (940629c2…) or hash with this note in hand.

## Results
- **Commit: d695f6e82b77fe5b42ea5f86eef7b929ff059aef** (branch port/s2-w42, worktree A:\Project\openfo3-s2-w42, base ba5800b6788139501347c110f84dfc5fdc4688bd; local only, NO push).
- Diff stat: 2 files changed, 467 insertions(+), 0 deletions(-) — NEW `crates/fo3_gamebryo_core/src/flag_predicates.rs` (+466) and `crates/fo3_gamebryo_core/src/lib.rs` (+1, `pub mod flag_predicates;`). No other file, body, struct, or test modified. SL-8 content (5781ee3) did NOT ride along — the file is the dde9279 blob, proven by blob identity.
- Implemented rows (19, all re-homed onto this commit as evidence basis, pending RA + CK + batch re-point): ledger-S001 lines 17, 19, 20, 21, 23, 24, 25, 56, 58, 84, 116, 117, 122, 123, 163, 164, 200, 201, 203 — via DwordFlagSet::flag_bit_6/17/25/30 (R5), InvertedFlagByteBc::inverted_bit_0 + set_inverted_bit_0 (R13/R28), InvertedFlagByteA0::inverted_bit_0 + set_inverted_bit_0 (R13/R28), ByteFlagsAt28::inverted_bit_0/bit_5/bit_6 (R13/R14), ByteFlagAt80::bit_2 (R14), free fn dword_index_3_is_positive (R15), CounterAtAc::is_positive/is_negative (R15/R35), CounterAtA8::is_positive/is_negative (R15/R35), ChainedFlagRef::dword_at_0_gated_by_holder_bit_8 / dword_at_8_gated_by_holder_bit_7 (R30). Disclosures D-SL7-1/2/3 preserved identically (verbatim port); RA weaknesses W1–W3 carry over with the file (no Q-ADJ-2 additions — brief mandated strictly verbatim).
- Test evidence: baseline @ ba5800b = 169 passed / 0 failed (A:\tmp\w42-baseline.log); after = **180 passed / 0 failed** (A:\tmp\w42-impl.log), delta +11 exactly. The 11 SL-7 tests, all `ok`:
  1. flag_predicates::tests::byte_flag_at_80_reads_bit_2_only
  2. flag_predicates::tests::byte_flags_at_28_bits_5_and_6_are_independent
  3. flag_predicates::tests::chained_flag_ref_gates_each_value_on_its_own_holder_bit
  4. flag_predicates::tests::dword_flag_set_ignores_neighbouring_bits
  5. flag_predicates::tests::dword_flag_set_reads_each_of_the_four_bits
  6. flag_predicates::tests::dword_index_3_sign_test_reads_the_fourth_dword
  7. flag_predicates::tests::inverted_bit_0_reads_only_the_stored_bit_0_inverted
  8. flag_predicates::tests::inverted_setter_a0_round_trips_through_the_getter
  9. flag_predicates::tests::inverted_setter_bc_stores_the_complement_of_its_argument
  10. flag_predicates::tests::sign_tests_at_a8_share_the_same_elements
  11. flag_predicates::tests::sign_tests_distinguish_positive_negative_and_zero
  (Name-list basis: the ported file is blob-identical to w27 @ dde9279, so these are definitionally the SL-7 IMPL record's 11 tests; count delta +11 matches exactly — no name-list discrepancy to diagnose.)
- No ledger edits, no flips made by this lane (batch lane re-points after fresh RA + CK, per the analysis's re-point statement, with <REHOME-SL7 commit> = d695f6e82b77fe5b42ea5f86eef7b929ff059aef, branch port/s2-w42, base int6 post-INT-21 HEAD ba5800b6788139501347c110f84dfc5fdc4688bd).

## Flags / deviations
- FLAG 1 (execution-risk notice, Stage 2): the exec result carrying this project's own git clone/log/status output from the owner's PC was flagged by an execution-risk check. Per the brief's owner pre-authorization (2026-11-26 standing instruction; 2026-12-04 direct order) and the AGENTS.md rule for the project's own output, it was noted and the lane CONTINUED. No other result was flagged.
- FLAG 2 (hash-form, Stage 4 — explained, NOT a content deviation): the analysis/RA SHA-256 `f2228d25…729` describes the CRLF working-tree form of the file; the git blob @ dde9279 is LF (SHA-256 `473c2209…f862`). Both hashes were reproduced on PC from the same blob this lane (see §File-hash identity proof). The committed blob on int6's lineage is byte-identical to w27's (blob id 940629c2…). The fresh RA must use blob identity or the LF hash, with this note — the RA scope's "SHA-256 f2228d25…729" wording needs this encoding caveat when applied to the repo blob.
- No other deviations. No PC failures (all SSH calls succeeded; Improvement #26 not triggered). No ledger edits, no flips, no pushes.
