# S2-W3-S003-NEXT31-FIX lane status

- Lane: S2-W3-S003-NEXT31-FIX — repair the ONE element error RA-NEXT31 found in NEXT31 slice: row 0044fd40 (setup_actor_from_owner), world-gate polarity inverted.
- Scope ONLY: the 0044fd40 function + its test in tagged_holders.rs. Canon: the virtual-call block runs when the world global is absent OR its check call returns false. Port currently runs the block when seam `world_ready()` returns true (exact opposite), doc says "when the world call reports the world ready", and its test binds world_ready = || true expecting the virtual calls to run (enshrining test). Fix: redefine the seam so true = the canon combined condition (world absent OR check fails), or invert at the call site; fix doc comment and test binding accordingly. NOTHING else in the row, no other row.
- Target: PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01, stacked on the NEXT30-FIX commit (IN FLIGHT — read from S2-W3-S003-NEXT30-FIX-STATUS.md once it records its hash).
- Base state: NEXT30-FIX COMMITTED during this lane's preparation: **ce22b15bdf59ca7869d677bae248c7cd14c82005** on port/s2-w01, stacked on f52db91 (recorded in its status file; PC HEAD verified == ce22b15, branch port/s2-w01, porcelain empty). NEXT30-FIX test counts: lib 307/0, integration 37/0, doc 0, total 344 — so MY expected counts stand: lib 307/0, integration 37/0, doc 0, total 344 (this fix corrects the existing 0044fd40 test in place, adds no tests).
- Baseline at f52db91: fo3_esm lib 307/0 + integration 37/0. NEXT30-FIX expected counts (per its status): lib 307/0, integration 37/0 (it fixes 2 existing tests, adds none). MY expected counts (stated BEFORE running): lib 307/0 (fixing the existing 0044fd40 test binding, no new tests), integration 37/0, doc 0 — to be re-confirmed against the NEXT30-FIX commit's actual counts before running.
- Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (to verify).
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp inline+quoted; scratch under ~/workspace/openfallout3/step2-scratch-next31-fix/ only. No ledger flips.
- Stages:
  - [x] Read RA + impl + NEXT30-FIX status; early status written
  - [x] Verify exe MD5 + binary instruction sequence at the world gate myself — DONE: MD5 cca1519163124089e768cfe336c416a5 matches. Own objdump (dis_setup_actor.txt in scratch): at 0x44fdea `mov ecx,[0x1079858]` (world global); `test ecx,ecx; je 0x44fdfd` → global null falls INTO the virtual-call block at 0x44fdfd; else `call 0x40a110; test al,al; jne 0x44fe2f` → check true SKIPS the block. Block runs iff global absent OR check returns false — RA verdict confirmed exactly.
  - [x] Fix shape prepared from NEXT31 scratch (impl_block.rs / tests_block.rs, identical to committed f52db91 content for this row): (1) rename seam param `world_ready` → `world_gate_open`; (2) doc comment: replace "When the world call (a supplied call) reports the world ready" with gate wording — the block runs when the world object is absent or its readiness check fails; (3) test `actor_setup_runs_the_full_sequence`: binding stays `|| true`, now meaning gate-open, so the expected log (first/second virtual calls run) is canon-correct; add a clarifying comment at the binding. No other lines touched. NEXT30-FIX touches different functions (scale_references, ensure_object), so this context is unaffected by its commit.
  - [ ] Apply the fix to the tree extraction once NEXT30-FIX commits
  - [x] WAIT done: PC HEAD == ce22b15bdf59ca7869d677bae248c7cd14c82005 + tree clean verified before touching the PC tree. Archive extracted on VM (SHA-256 CFAA2E4F57123FF90D475FA00D39CC6B14BA60052AAFAF7F4A27576953BBF106, PC hash matched after scp). Edits applied to the extraction: doc gate wording, seam rename world_ready → world_gate_open (param + call site), clarifying comment at the test's gate binding. Local diff vs pristine ce22b15 extraction: ONLY tagged_holders.rs, ONLY those 4 hunks — NEXT30-FIX's changes byte-identical.
  - [x] VM test — flock -w 1800, CARGO_BUILD_JOBS=2, private target in this lane's scratch, cargo/rustc 1.99.1: lib **307 passed / 0 failed**, integration 9+1+6+8+5+6+2 = **37 passed / 0 failed**, doc 0. Total 344 — exact match with the expectation recorded before the run.
  - [x] PC transfer, SHA verify, process check before commit, local commit, record hash immediately — DONE (see Commit below).

## Fix applied (row 0044fd40 only, tagged_holders.rs)
- Seam renamed `world_ready` → `world_gate_open` (parameter + call site in setup_actor_from_owner); the block now reads as running when the gate call reports the gate open.
- Doc comment corrected: the virtual-call block runs when "the world object absent, or present with its readiness check failing" — the canon combined condition (!global || !check()).
- Test `actor_setup_runs_the_full_sequence`: binding stays `|| true`, now gate-open, with a clarifying comment; its expected log (first/second virtual calls run) is now canon-correct instead of enshrining the inverted predicate.
- Nothing else in the row touched; no other row touched. PC git diff before commit: 1 file, +10/−5, exactly these hunks; NEXT30-FIX's files byte-identical to ce22b15.
- PC process check immediately before commit: one cargo.exe (PID 29896, `cargo test -p fo3_esm`, started 13:24:18) running, but w01 has no target directory — it is not building against w01 (same situation NEXT31's lane recorded); proceeded.

## Test results (VM, ce22b15 extraction + the one edited file)
Expectation recorded BEFORE the run: lib 307/0, integration 37/0, doc 0, total 344.
Run: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in this lane's scratch, cargo/rustc 1.99.1, cargo test -p fo3_esm:
- lib: **307 passed / 0 failed** — matches.
- integration: 9+1+6+8+5+6+2 = **37 passed / 0 failed** — matches.
- doc-tests: 0. Total 344 passed / 0 failed.
- Naming check: changed lines contain no decompiler identifiers and no canon addresses.

## Commit
- **57a9ca7afdc9d2f256d75063a8cfef36ab37f1c6** on port/s2-w01 (stacked on NEXT30-FIX ce22b15bdf59ca7869d677bae248c7cd14c82005), 1 file changed, 10 insertions, 5 deletions. Fixed row: 0044fd40 (setup_actor_from_owner world-gate polarity). Local commit only, NO push. Tree clean after commit. No ledger flips (scoped RA + CK + batch follow).
