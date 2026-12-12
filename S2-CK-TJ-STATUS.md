# S2-CK-TJ — Clean-check of TJ-FIX snapshot — STATUS
Lane: S2-CK-TJ | Subject: TJ-FIX 72e8414c287467b0133d8ddc8a0abb5ee1416de9 (port/s2-w119)
File under check: crates/fo3_ui/src/thunk_forwarding.rs
Expected committed sha256: 0392697493b871d5b28418e235833ca513214af4c911f0abe183348902377fdb (per RA-TJ-2 / RA-TJ-2-FIN)
Started: 2026-12-06 08:20 JST

## Plan
1. On PC (windowless ssh, light git only): git archive 72e8414 (uncompressed tar, default form in this programme) from A:\Project\openfo3-s2-w119, transfer to VM, record SHA-256.
2. Extract on VM; verify extracted file count == git ls-tree -r count of commit; verify extracted thunk_forwarding.rs byte-identical to committed blob.
3. Reset ALL extracted files' mtimes to NOW (stale-binary trap), build on VM under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, rustup 1.99.1 on PATH: cargo test -p fo3_ui. Expect 285 passed / 0 failed, zero warnings in thunk_forwarding.rs.
4. Verdict: PASS requires byte-identity + exact counts + zero touched-file warnings.

## Progress
- 08:20 JST: lane started; read RA-TJ-2 + RA-TJ-2-FIN (concluded PASS 253/253, PC repro 285/0, both mutations bite).
- VM rust: rustup toolchain 1.99.1-x86_64-unknown-linux-gnu present at ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (cargo/rustc there).
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-tj/
- Next: PC git archive.
- 08:21 JST: PC HEAD == 72e8414c287467b0133d8ddc8a0abb5ee1416de9; git ls-tree -r count = 476 entries.
- PC archive: git archive --format=tar (uncompressed tar) -o A:\tmp\ck-tj-72e8414.tar 72e8414; PC-side SHA-256 = 7fc816b699cfa7adcccdc50238530313298ee9d00d7f7312b681eb9da87fa292; size 17,582,080 bytes.
- PC committed blob: git rev-parse 72e8414:crates/fo3_ui/src/thunk_forwarding.rs = b974f741ecd4cd79f407a5753d826b0ecb410095; blob content SHA-256 (git show > file, certutil) = 0392697493b871d5b28418e235833ca513214af4c911f0abe183348902377fdb — matches RA-TJ-2 audited hash exactly.
- Transfer to VM in progress (scp, options inline+quoted).
- 08:22 JST: VM archive SHA-256 == PC SHA-256 (7fc816b6..., 17,582,080 B) — transfer intact.
- Extraction #1: 476 files == git ls-tree -r count 476 ✓ (tar -tf non-dir entries also 476).
- FINDING (archive tooling, not snapshot divergence): extracted thunk_forwarding.rs = 125,940 B, sha256 62693b42f6b6c13bea119bba13c09ac0a7b988aa858150645cb50012a51d9e6e, CRLF on all 2,022 lines. Committed blob is 123,918 B. Difference is exactly 2,022 bytes = one CR per line: the PC's git (core.autocrlf=true, verified) applied LF->CRLF text conversion during `git archive`. LF-normalising the extracted file yields 123,918 B with sha256 0392697493b871... — exactly the audited hash. No content byte other than the added CRs differs.
- Remedy within scope (no code change): re-archive on PC with `git -c core.autocrlf=false archive` so the archive carries raw blob bytes, then re-verify byte-identity strictly on that extraction.
- 08:23 JST: Raw archive (git -c core.autocrlf=false archive --format=tar, uncompressed): PC SHA-256 d99fd4177905fe8d4f221d770400cee66d491f28d8e419da28ea6503b7414668, 17,295,360 B; VM copy SHA-256 identical after scp transfer.
- Extraction #2 (extract-raw): 476 files == ls-tree count 476 ✓. thunk_forwarding.rs = 123,918 B, sha256 0392697493b871d5b28418e235833ca513214af4c911f0abe183348902377fdb, cmp byte-identical to the committed blob file fetched from PC (git show 72e8414:... , same sha256) ✓✓.
- All extracted files' mtimes reset to NOW (find -exec touch {} +) before build.
- Next: VM cargo test -p fo3_ui under flock, private target dir.

## Build on VM (extract-raw, mtimes reset to NOW, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-tj/target-ck-tj, rustc/cargo 1.99.1)
Logs: step2-scratch-ck-tj/cargo-test.log (plain run), cargo-test-nofailfast.log (--no-fail-fast run).
- Plain `cargo test -p fo3_ui`: exit 101; lib suite 280 passed / 2 failed, cargo stopped before other suites.
- `--no-fail-fast` (for complete counts): lib 280/2, golden_formulas 1/0, golden_real_data 2/0, doc-tests 0/0.
  TOTAL measured on VM = 283 passed / 2 failed (285 tests total) — NOT the expected 285/0.
- thunk_forwarding: all 62 thunk_forwarding::tests passed, 0 failed ✓.
- Warnings: ZERO in thunk_forwarding.rs (0 mentions of the file path in either log; no warning attributable to it) ✓. Only warnings in the run are the same pre-existing other-crate ones RA-TJ-2-FIN saw on PC: fo3_bsa lib 1 warning, fo3_esm lib 2 warnings.

## The 2 failures — root cause (deterministic, unrelated to TJ-FIX)
Both in crates/fo3_ui/src/hk_string_ptr.rs (a file TJ-FIX did not touch; 72e8414 changed exactly 1 file):
- hk_string_ptr::tests::assign_stores_the_exact_pointer (hk_string_ptr.rs:96)
- hk_string_ptr::tests::reassign_replaces_the_stored_pointer (hk_string_ptr.rs:142)
Same 2 failures in both VM runs (deterministic). In each, left == right - 1:
e.g. run1 left 0x5d1f81066662 vs right 0x5d1f81066663; run2 left 0x59faefb4d352 vs (odd) right.
Mechanism, from the source: HkStringPtr::c_string() masks bit 0 (`stored & !1`), and these
two tests assert c_string() equals the exact unmasked pointer of a byte-string literal
(b"bone_name\0" / b"first\0"/b"second\0"). They therefore pass only when that literal's
address happens to be even. In the VM Linux test binary the literals land at odd
addresses, so the masked read-back is exactly 1 less and the assertions fail. On the
PC Windows binary (RA-TJ-2-FIN) the addresses were even, giving 285/0. This is a
platform/link-layout-dependent test in an untouched file, not a snapshot difference:
the snapshot itself is byte-identical to the audited one (above), and every
thunk_forwarding test passes.

## VERDICT: NOT PASS under the stated criteria — precise failure on ONE criterion
- Byte-identity: PASS (476/476 files; thunk_forwarding.rs sha256 0392697493b871d5b28418e235833ca513214af4c911f0abe183348902377fdb, cmp-identical to committed blob b974f741ecd4cd79f407a5753d826b0ecb410095; archive SHA-256s recorded above: default-autocrlf tar 7fc816b699cfa7adcccdc50238530313298ee9d00d7f7312b681eb9da87fa292, raw tar d99fd4177905fe8d4f221d770400cee66d491f28d8e419da28ea6503b7414668, VM copies match PC hashes).
- Zero warnings in touched file: PASS.
- Exact counts 285/0: FAIL on the VM — measured 283 passed / 2 failed, both failures being the address-parity-dependent hk_string_ptr tests in an untouched file, explained above. The TJ-FIX subject matter itself reproduces perfectly (62/62 thunk_forwarding tests, incl. all 4 StackArg rows and the census).
No implementation, ledger, or STEP2-STATUS.md edits were made. Scratch only under step2-scratch-ck-tj/.
