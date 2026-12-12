# S2-RA-CK-OPADAPT-2 — STATUS (combined re-verification of OPADAPT fix 3560001) — FINAL

- Fix commit: 35600015cf1ad584947b0f362467ce58880598ce, parent impl d4c9e935d5b62fcec53026aaf4a3fbc7cefdd1c3
- Branch: port/s2-w117, PC worktree A:\Project\openfo3-s2-w117
- Checked: 2026-12-06 07:49–07:56 JST, VM fresh git-archive extraction. Verification only; no implementation, ledger, or STEP2-STATUS.md files edited.
- Authorization note: git/build/test on this project pre-authorized (owner 2026-11-26 / 2026-12-04); no execution-risk flag occurred.

## VERDICT: PASS

Both required checks hold exactly: (1) the fix is rename-only, and (2) the VM snapshot clean-check is clean with zero warnings in the files of interest and exactly 120/0 tests.

## 1. Rename-only audit (independent, auditor-produced)

PC-side (windowless ssh via ssh-pc.sh):
- `git rev-parse HEAD` = 35600015cf1ad584947b0f362467ce58880598ce ✓; branch port/s2-w117 ✓; tracked tree clean (`git status --porcelain --untracked-files=no` = no output) ✓
- `git show --stat 3560001` and `git diff --stat d4c9e93 3560001`: **1 file changed, 118 insertions / 118 deletions, only crates/fo3_script/src/opcode_adapters.rs** ✓
- Blob identity proving lib.rs untouched: ls-tree lib.rs blob = **78a2c2151231148d1cf69c00b53f353167bb7caa in BOTH d4c9e93 and 3560001** ✓ (opcode_adapters.rs blob changes 16288f92a0204b070789d9e0c7348245c35e2395 → 577ee50084936ba3d201306962808ba3788648c8)

File-level token audit (auditor's `audit.py`, run on the two git-archive extractions old=d4c9e93 / new=3560001, LF-normalized):
- opcode_adapters.rs: 1098 lines both sides, LF length 41861 both sides
- Normalizing every `SCRIPT_OPCODE_ADAPTER_[0-9A-Fa-f]+` token to upper case on both sides → **files identical** (`normalized_identical: True`); equivalently lower-case normalization identical, and replacing all descriptor tokens with a placeholder → **token streams identical** (`placeholder_stream_identical: True`). Therefore no value, logic, ordering, or test assertion changed anywhere outside descriptor-token case.
- Descriptor tokens: 156 occurrences both sides (78 definitions + 78 entry-function references), 78 distinct both sides; pairwise in-order comparison: every pair differs only by case (`tokens_pairwise_case_only: True`); 118 occurrences actually changed case (59 distinct names × 2 occurrences); the other 19 distinct suffixes are digits-only.
- Constant definitions: 78 distinct defs both sides, pairwise case-only, 59 changed, **all 78 new defs fully upper-case** (`all_new_defs_upper: True`)
- Changed lines: exactly 118 of 1098; every changed line becomes the new line by upper-casing its descriptor token (`all_diff_lines_case_only_descriptor: True`)
- lib.rs: LF-normalized contents byte-identical old vs new (1434 bytes) ✓

Diff-level audit (PC `git diff d4c9e93 3560001`, transferred as opadapt2.diff):
- `diff --git` headers: exactly 1 file (opcode_adapters.rs)
- 118 minus lines / 118 plus lines; after upper-casing descriptor tokens in the minus lines, **minus == plus exactly, in order** ✓

No non-rename change found anywhere. Impl lane's rename-only claim (S2-MECH-OPADAPT-FIX-STATUS.md) confirmed independently in full.

## 2. VM snapshot clean-check

### PC side
- HEAD / branch / clean: as above ✓
- `git ls-tree -r 3560001` count = **476**
- Archive: `git archive --format=tar` (uncompressed tar), 17,500,160 bytes, written to A:\tmp\ck-opadapt2.tar
- Archive SHA-256 (PC, certutil): **2c036206af4ef7ade7793ff86f9ac84980b1af33152c89901b96657128cebd97**

### Transfer / VM side
- Transferred by scp (inline quoted options) to ~/workspace/openfallout3/step2-scratch-ra-ck-opadapt-2/ck-opadapt2.tar
- VM SHA-256 of the same uncompressed tar archive: **2c036206af4ef7ade7793ff86f9ac84980b1af33152c89901b96657128cebd97** ✓ (matches PC)
- (Cross-check: the d4c9e93 archive made the same way hashes ea7c69fd625d78780e13f80b22ff69d526817c3d7fac4f98a67c8444577b1f27 on both PC and VM, identical to the previous CK lane's value.)
- Extracted file count = **476** ✓ (equals git ls-tree -r count)

### Blob identity (set comparison, assignment per ls-tree)
- ls-tree blob set for the two files of interest: { 577ee50084936ba3d201306962808ba3788648c8, 78a2c2151231148d1cf69c00b53f353167bb7caa } (per ls-tree: opcode_adapters.rs = 577ee500…, lib.rs = 78a2c215…)
- Extracted files are CRLF in the tar; LF-normalized `git hash-object` results:
  - opcode_adapters.rs → 577ee50084936ba3d201306962808ba3788648c8 ∈ set ✓ (matches its ls-tree assignment)
  - lib.rs → 78a2c2151231148d1cf69c00b53f353167bb7caa ∈ set ✓ (matches its ls-tree assignment)
  (Raw un-normalized hashes, for the record: opcode_adapters.rs 0d3d4c819fca019bd83f78ae7af3a3a2b73bca55, lib.rs 00ca5a9cb4bc7801dce84563cc6ca2fc53a5cae2 — differ only by CRLF.)

### Build / test (VM)
- All extracted file mtimes reset to NOW before building (touch, 2026-12-05 22:51 UTC).
- Environment: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ra-ck-opadapt-2/target, rustup 1.99.1 PATH (cargo 1.99.1, rustc 1.99.1).
- `cargo check` → exit 0 ✓
- `cargo check --tests` → exit 0 ✓
- `cargo test -p fo3_script` → exit 0; **120 passed / 0 failed** exactly ✓ (plus doc-tests 0/0)
- Warnings in files of interest: **opcode_adapters.rs: 0, lib.rs (fo3_script): 0** in check, check --tests, and test logs alike ✓ — no `non_upper_case_globals` anywhere (previous CK's 59 are gone), no `fo3_script generated warnings` summary in any log. The 78 `opcode_adapters` mentions in test.log are passing test names, not warnings. Pre-existing warnings elsewhere (e.g. fo3_esm ×2 in the test run) observed as expected, not failures.

## Scratch
- ~/workspace/openfallout3/step2-scratch-ra-ck-opadapt-2/ : audit.py, ck-opadapt2.tar, ck-opadapt-old.tar, opadapt2.diff, extract/, old/, target/, check.log, check-tests.log, test.log
- PC side effects: A:\tmp\ck-opadapt2.tar, A:\tmp\ck-opadapt-old.tar, A:\tmp\opadapt2.diff (plus the fix lane's earlier A:\tmp\opadapt_*.txt) left in A:\tmp scratch, outside the project tree. No source files touched, nothing committed.
