# S2-CK-REHOME-BESPOKE-5-XD Status

## Verdict: PASS

- Lane: S2-CK-REHOME-BESPOKE-5-XD (VM-side cargo check, independent)
- Full commit hash: 2dd77e6a070cf041de74f89da0e50ab5210eedd3
- Branch (PC worktree A:\Project\openfo3-s2-w54): port/s2-w54
- Parent context: int6 @ 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5
- PC verification: HEAD == 2dd77e6a070cf041de74f89da0e50ab5210eedd3, branch port/s2-w54, clean tree (git status --porcelain empty)
- git show --stat: exactly 1 file changed, 16 insertions(+), 0 deletions
  - crates/fo3_gamebryo_core/src/extra_data.rs | 16 ++++++++++++++++
- Impl lane live run: 279 passed / 0 failed (this lane is the independent VM check; cargo check only, per brief)

## Archive / transfer / blob verification

- Archive created on PC: `git -c core.autocrlf=false archive -o A:\tmp\s2ck-rhb5xd.tar 2dd77e6a070cf041de74f89da0e50ab5210eedd3` (FILE form, no pipeline)
- PC SHA-256 (certutil): fc257b2e7d6050a3e687c15cdd7b8e8964c187abedea32deb98187fb1fc594a1
- VM SHA-256 after scp (single file, inline quoted options): fc257b2e7d6050a3e687c15cdd7b8e8964c187abedea32deb98187fb1fc594a1 — MATCH
- Tar size: 15,247,360 bytes
- Extraction: Python tarfile per-member route (next()/extractfile(), 64 KiB chunked reads, per-member length checks) — 456 files, all lengths verified
- Blob verification: PC `git ls-tree HEAD crates/fo3_gamebryo_core/src/extra_data.rs` = 08d5d9f13fbfd7c368ede17992cb88d884e01208
  - Method: git-blob SHA-1 = sha1("blob <len>\0" + content) computed on the VM-extracted file
  - VM extracted file git-blob SHA-1 (500,030 bytes) = 08d5d9f13fbfd7c368ede17992cb88d884e01208 — MATCH

## Cargo check (VM, flock rule)

- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo 1.99.1 / rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH
- Exit code: 0
- Duration: 46.50s (Finished dev profile)
- Warning count: 3 warnings total — fo3_esm: 2 warnings; fo3_gamebryo_core: 1 warning (cargo summary lines verbatim: "`fo3_esm` (lib) generated 2 warnings", "`fo3_gamebryo_core` (lib) generated 1 warning")
- Warnings in changed file (extra_data.rs): NONE — no warning in the log references extra_data.rs (grep of the full log for "extra_data" returned no hits)
- Other warnings (pre-existing, unrelated files):
  - fo3_esm: unused import `Read`; variable does not need to be mutable
  - fo3_gamebryo_core: value assigned to `world` never read, geometry.rs:907
- Log: ~/workspace/openfallout3/step2-scratch-ck-rhb5xd/cargo-check.log

## Scratch

- ~/workspace/openfallout3/step2-scratch-ck-rhb5xd/ (tar, extract.py, tree/, cargo-check.log, target/)
- No commits, no pushes made; local verification only.
- Flags: none. No tool result was flagged.
