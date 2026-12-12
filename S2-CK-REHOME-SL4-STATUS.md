# S2-CK-REHOME-SL4 — STATUS: PASS ✅

- Lane: S2-CK-REHOME-SL4 (VM cargo-check)
- Target commit: 884193f60d1818e30f46f3c43f220830fe2e00bb
- PC worktree: A:\Project\openfo3-s2-w39 (branch port/s2-w39)
- Scope: REHOME-SL4-IMPL +634/−0 in crates/fo3_gamebryo_core/src/extra_data.rs (15 re-homed cast-compare rows + 22 new tests)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl4/ (tar, extracted tree/, cargo-check.log, target/)

## Step 1 — PC HEAD + blob (ssh-pc.sh, windowless)
- `git rev-parse HEAD` = **884193f60d1818e30f46f3c43f220830fe2e00bb** ✅ matches target
- `git log --oneline -2`: 884193f "S2 REHOME-SL4: re-home 15 cast-compare rows onto int6 extra-data model"; parent **6a98882** "S2 REHOME-SL3: …" ✅ matches stated parent
- `git ls-tree <commit> -- crates/fo3_gamebryo_core/src/extra_data.rs`:
  `100644 blob ccde88b1efc348f95811c56627ad8b6e9b1295ce`

## Step 2 — Archive on PC (`git archive -o` file form)
- File: A:\tmp\ck-sl4.tar
- Byte size: **15,298,560**
- SHA-256 (PC): **076B8DB5C486C3EA3F778485343E67F7FCF52873E3ECB9F86F3901D92D49DD69**

## Step 3 — scp to VM + verify
- scp with options inline+quoted (ProxyCommand/BatchMode/UserKnownHostsFile/-i written out on the command line, never in a variable); transfer completed before verification.
- VM copy: 15,298,560 bytes; SHA-256 **076b8db5c486c3ea3f778485343e67f7fcf52873e3ecb9f86f3901d92d49dd69** — **MATCH** ✅

## Step 4 — Extract + blob verify
- Extracted with system tar (no truncation).
- extra_data.rs: raw 473,876 bytes, 10,441 CRLF pairs; CRLF→LF-normalized blob SHA-1 = **ccde88b1efc348f95811c56627ad8b6e9b1295ce** — **MATCHES ls-tree blob** ✅

## Step 5 — cargo check (VM)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`, toolchain cargo/rustc **1.99.1** (58cf8f9c3) from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH.
- **Exit code: 0** ✅ — duration 24 s wall (cargo: 23.08 s). Log: step2-scratch-ck-rehome-sl4/cargo-check.log
- Warning census: **3 individual warnings total** across the check —
  - fo3_esm: 2 (records/image_space.rs:32 unused import `Read`; records/dial.rs:471 variable does not need to be mutable)
  - fo3_gamebryo_core: 1 (src/geometry.rs:907 value assigned to `world` is never read)
  - **extra_data.rs: 0 warnings** ✅ (file does not appear in the log at all; expected 0)

## Verdict: PASS
Commit 884193f verified end-to-end: HEAD/parent/blob on PC, archive hash chain PC→VM intact, extracted extra_data.rs blob-identical to the committed blob, and `cargo check -p fo3_gamebryo_core` exits 0 with no warnings in extra_data.rs. No code changes, no flips.
