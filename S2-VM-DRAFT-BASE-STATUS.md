# S2-VM-DRAFT-BASE — Shared VM-local draft base repo — STATUS
Lane: S2-VM-DRAFT-BASE | Started: 2026-12-06 08:35 JST
Subject: Create ~/workspace/openfallout3/vm-drafts/BASE/ as a git repo whose root commit is the byte-verified snapshot tree of INI2 commit 8cd9ea5c669f2a2a6a2e47fa0d570b39cbdb8a7f (archive SHA-256 4b4d9a37af62242ff22b6f290af5c9c4c5cf9cf88d10faf2977f7ee0b8f5ea95).

## Plan
1. Locate CK-INI2 extraction under ~/workspace/openfallout3/step2-scratch-ck-ini2/ (per S2-CK-INI2-STATUS.md).
2. Verify completeness: 481 source files; setting_collection.rs SHA-256 == 15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477. Exclude any target/ build directory.
3. Create vm-drafts/BASE/, copy source tree, git init, identity sofia-gros <sofiagros4@gmail.com>, ONE root commit naming source snapshot. Add VM-DRAFT-BASE.md README in repo root.
4. Verify: git ls-tree -r count == extraction source count; git status clean; record root commit hash.
5. No PC, ledger, or STEP2-STATUS.md touches. No key material.

## Progress
- 08:35 JST: lane started; read S2-CK-INI2-STATUS.md (extraction clean, 481 files, setting_collection.rs byte-identical).
- Extraction located: ~/workspace/openfallout3/step2-scratch-ck-ini2/extract/ ; archive at step2-scratch-ck-ini2/ck-ini2-8cd9ea5.tar, VM sha256sum == 4b4d9a37af62242ff22b6f290af5c9c4c5cf9cf88d10faf2977f7ee0b8f5ea95 ✓.
- Measured nuance 1: extraction dir holds 482 files on disk, not 481 — the extra file is extract/Cargo.lock, which is NOT in the archive (tar -tf = 481 entries) and is gitignored in the snapshot; it is a cargo-build-generated artifact from CK-INI2's VM test run, not snapshot content. Excluded from the copy.
- Measured nuance 2: snapshot file docs/scene.log is tracked in the original despite matching *.log in .gitignore; in a fresh git init it needed `git add -f` to be staged. Force-added.
- Copy: tar-pipe of the extraction excluding ./target and ./Cargo.lock (no target/ dir existed inside extract/; 0 found in BASE). Copy file list == archive file list exactly (diff empty), and cmp byte-compare of all 481 files against the extraction: ok=481 bad=0.
- setting_collection.rs in BASE: SHA-256 15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477 ✓, cmp-identical to CK-INI2's committed-blob copy ✓.
- Added VM-DRAFT-BASE.md (repo-root README: VM-local draft base, tree == 8cd9ea5 snapshot, drafts branch from it, PC sync is file-level during PC windows).
- git init -b main; identity sofia-gros <sofiagros4@gmail.com> (verified in .git/config after commit). Note: the local git wrapper dropped the core.autocrlf=false entry into a config.untrusted backup (removed after verification); Linux default is false and the committed blob proof below shows no conversion occurred.

## VERDICT: DONE — BASE repo ready
- Repo: ~/workspace/openfallout3/vm-drafts/BASE/ (branch main, exactly 1 commit)
- Root commit: da77641cf698fe9289a6333d83c8ab726a6182ca
  - Message: "VM draft base: snapshot tree of INI2 commit 8cd9ea5c669f2a2a6a2e47fa0d570b39cbdb8a7f" (+ body naming the archive form and SHA-256 4b4d9a37af62242ff22b6f290af5c9c4c5cf9cf88d10faf2977f7ee0b8f5ea95)
  - Author: sofia-gros <sofiagros4@gmail.com>
- Verification:
  - git ls-tree -r HEAD count = 482 = 481 snapshot files + 1 added VM-DRAFT-BASE.md (diff of committed list vs archive list = only VM-DRAFT-BASE.md).
  - setting_collection.rs committed blob id = 6524932fa4214e60441c392632a6d3bb224cf118 — identical to the original 8cd9ea5 blob id recorded by CK-INI2; git show | sha256sum == 15b37b8f...e638477 ✓.
  - git status: clean (nothing to commit, working tree clean).
- No PC access, no ledger edits, no STEP2-STATUS.md edits, no implementation work. No key material touched.
