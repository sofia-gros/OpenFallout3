# S2-RA-TJ-2 — Independent re-audit of TJ-FIX 72e8414 — STATUS
Lane: S2-RA-TJ-2 | Subject: 72e8414c287467b0133d8ddc8a0abb5ee1416de9 on port/s2-w119 (base e1aef79)
Auditor did NOT write the fix. Standard: RULES.md 100% element-level vs canon binary.
Started: 2026-12-06 07:52 JST | Updated: 2026-12-06 07:56 JST

## OVERALL: NO FULL VERDICT YET — Checks 1–3 PASS; Checks 4–5 PARTIAL.
## Two items are BLOCKED-PC-DOWN (owner PC crashed 07:55 JST, SSH unreachable;
## all PC access stopped on manager notice). Per the task's verdict rules a
## full PASS requires all of 1–5, so PASS is NOT issued. The blocked items
## are NOT done and are NOT claimed. Awaiting coordinator recovery notice;
## on PC recovery only the two blocked items remain to run.

## Check 1 — THE 4 ROWS: PASS (VM-side, complete)
- Canon exe MD5 verified on VM: cca1519163124089e768cfe336c416a5 ✓
  (~/workspace/openfallout3/p12-3-scratch/Fallout3.exe).
- My OWN extraction (step2-scratch-ra-tj-2/extract_mine.py: manual byte-level
  x86 decode written for this audit, no disassembler library; population VAs
  + slice labels only from thunkjmp_rows.tsv, all semantics from exe bytes):
  all 4 bodies are exactly `8b4c2404 e9<rel32>` = mov ecx,[esp+4]; jmp target:
  0x0096ce70→0x0096cac0 (8b4c2404 e947fcffff), 0x009b4a70→0x009b4a40
  (e9c7ffffff), 0x009d62f0→0x009e45a0 (e9a7e20000), 0x009f7b80→0x0090c1b0
  (e92746f1ff) — all four claimed targets exact.
- Full-family counts from my extraction: 152 Plain / 58 Adjustor /
  39 Member / 4 StackArg; slices 79/73/58/43; 243 distinct targets; 0 anomalies.
- Port model (source read of the committed file, sha256
  0392697493b871d5b28418e235833ca513214af4c911f0abe183348902377fdb — matches
  the fix lane's recorded final-file hash): the 4 rows are ThunkShape::StackArg
  imm=4 with the same targets; transformed_receiver StackArg arm returns the
  stack_arg input independent of receiver and member object.
- Per-row tests (source-verified): stackarg_row_0096ce70 / _009b4a70 /
  _009d62f0 / _009f7b80 _loads_stack_argument_not_member each set member slot 4
  = 0xbadc0de4 while STACK_ARG = 0x57ac4604, assert receiver_out == STACK_ARG
  and != 0xbadc0de4, via forward_one, via the per-row fn, and with member=None
  (still loads). A model reading [receiver+4] would fail these by construction.
  (Execution of these tests is part of blocked Check 5.)

## Check 2 — SEAM CORRECTNESS for StackArg: PASS (source-level)
- My own textual diff base→fix (thunk_base.rs vs thunk_fix.rs, both fetched
  from the PC worktree/git before the outage): the ONLY seam changes are the
  added `stack_arg: u32` parameter threaded through transformed_receiver /
  forward_one / forward_chain / the thunk_forwarder_fn! macro / the
  THUNK_FORWARDER_FUNCTIONS fn-pointer type, plus the one new match arm
  `ThunkShape::StackArg => stack_arg`. The Plain / Adjustor / Member arms are
  textually unchanged; the other shapes' behaviour is undisturbed.
- Chains: from MY binary extraction, the 13 chain rows are 12 plain + 1 member
  (0x00798b00); NO chain contains a StackArg row as source or target, so chain
  composition involving StackArg never arises in the canon family.
  forward_chain re-passing the same stack_arg at each hop is therefore
  unobservable here (and semantically it is the entry [esp+4] word, constant
  across hops by the seam contract).
- Note (not a divergence): the StackArg arm ignores spec.immediate; sound
  because the seam contract defines the stack_arg input as the word at entry
  [esp+4] and all 4 canon rows encode displacement exactly 4 (verified from
  bytes). No other StackArg displacement exists in the family.

## Check 3 — 249-ROW INVARIANCE: PASS (VM-side, complete)
- My own parse/diff (step2-scratch-ra-tj-2/compare.py) of the THUNK_FORWARDERS
  table region in e1aef79 vs 72e8414: exactly 4 differing entries — the 4 FAIL
  VAs, each differing ONLY in the shape field (Member→StackArg; address,
  immediate 4, target, slice Tj4 all identical). The other 249 entries are
  identical. Row order/addresses unchanged; the 253 per-row fn invocations
  are the same set in the same order in both versions.

## Check 4 — EXPECTED-TABLE INDEPENDENCE: PARTIAL
- PASS part: the test module's hardcoded EXPECTED table (253 rows) compared
  entry-by-entry against MY OWN binary extraction (compare.py): 253/253 match
  on (address, shape, immediate, target, slice); shape counts 152/58/39/4 ✓.
  The fix's THUNK_FORWARDERS also matches my extraction 253/253. Census code
  (source read) is genuinely de-self-referenced: census_slice computes the
  expected receiver_out from the EXPECTED row, table_matches_independent_
  expected zips table vs EXPECTED, the old self-referential expected_out()
  helper is gone (confirmed in the diff), and probe_object slot 4 =
  0xa5000004 != STACK_ARG 0x57ac4604, so the TJ-4 census itself distinguishes
  [esp+4] from [ecx+4].
- BLOCKED-PC-DOWN part: my own mutation experiments (swap targets of two
  same-shape rows in the PORT table; flip 0x0096ce70 StackArg→Member) were
  NOT run. They need a Rust build; the VM has no rustc/cargo (verified:
  `rustc: command not found`, no mise/cargo installs on the VM), and the PC
  is unreachable. NOT done, NOT claimed. (The fix lane's own mutation claim
  in S2-MECH-TJ-FIX-STATUS.md remains independently unverified by me.)

## Check 5 — HYGIENE + COUNTS: PARTIAL
- PASS part (verified from git objects fetched before the outage):
  lib.rs untouched by the fix — git show e1aef79:lib.rs and
  72e8414:lib.rs are byte-identical (diff empty), the worktree lib.rs matches
  the 72e8414 blob, and `git show --stat 72e8414` = exactly 1 file
  (thunk_forwarding.rs, +501/−84). No decompiler identifiers in
  thunk_forwarding.rs: grep for FUN_/Ghidra/f3m_/DAT_/param_N/UNUSED = 0 hits.
- BLOCKED-PC-DOWN part: reproduction of `cargo test -p fo3_ui` (expected
  285 passed / 0 failed) and the zero-warnings-in-thunk_forwarding.rs build
  confirmation were NOT completed. A baseline run with a private
  CARGO_TARGET_DIR (A:\tmp\ra-tj2-target) was in flight over SSH when the PC
  went down at 07:55 JST; no result was received and no further PC access
  has been attempted since the stop notice. NOT done, NOT claimed.

## Outstanding on PC recovery (only these)
(a) cargo test -p fo3_ui on the PC worktree (private CARGO_TARGET_DIR):
    expect 285/0 and no warnings attributable to thunk_forwarding.rs.
(b) Mutation experiments on a scratch copy of the PC working file:
    swap targets of 0x00401850 <-> 0x00425d70 in THUNK_FORWARDERS only ->
    a test must fail; flip 0x0096ce70 StackArg->Member in THUNK_FORWARDERS
    only -> a test must fail; restore and re-verify sha256 03926974...
If both pass, Checks 4–5 complete and the overall verdict becomes PASS.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-tj-2/ (extract_mine.py,
my_rows.json, compare.py, thunk_fix.rs, thunk_base.rs, lib_fix.rs,
lib_fix_git.rs, lib_base.rs). No implementation, ledger or STEP2-STATUS
edits made. No PC access attempted after the 07:55 stop notice.
