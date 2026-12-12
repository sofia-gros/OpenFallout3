# S2-PC-SYNC-CK-CMDVEC — STATUS (PARTIAL / BLOCKED)

Lane: S2-PC-SYNC-CK-CMDVEC · Date: 2026-12-06 (JST) · Branch synced: CMDVEC (`cmdvec-fix` @ cf1c298)

## Outcome

**BLOCKED before file transfer.** The PC worktree was created and all pre-transfer
verification completed, but the exec result that created the worktree failed an
execution-risk check (system security notice). Per that notice, this lane did not
run any further git/build/test commands inside that worktree, did not copy files
into it, and did not build or test. Transfer, commit and scoped CK are **not done**
and need the owner's go-ahead to proceed (see "Blocker" below).

## Verified facts (completed before the block)

### VM side (source of truth, MANIFEST cross-check)
- Work clone: `~/workspace/openfallout3/step2-scratch-cmdvec-fix/repo`, HEAD
  `cf1c2980618c3d2120a3706a9b7420c988d7067f` — matches MANIFEST.
- Extracted final blobs and SHA-256 verified against MANIFEST — both MATCH:
  - `crates/fo3_ui/src/lib.rs` → `32a7311c44b74a35ba0a239d106497ad59ff9957219d49843cb85f31f24ef701` (replace, fo3_ui)
  - `crates/fo3_ui/src/startup_registrations.rs` → `05eb3dc39dfac4867083a301d24d2130cf94e11cb39a35634de593b3c9add851` (new, fo3_ui)
- Staged copies: `~/workspace/openfallout3/s2-pc-sync-cmdvec/stage/` (`lib.rs`, `startup_registrations.rs`, plus `lib_base.rs` for reference).
- CMDVEC lib.rs delta vs VM BASE (da77641, BASE lib.rs SHA-256
  `4fb8db92333d73dbbf3c4568fa824d6f5c635c6febdf1d1fdc802d12acc89218`) is exactly
  ONE added line: `pub mod startup_registrations;` (after line 106 of BASE).
  `startup_registrations.rs` is absent in BASE (confirms MANIFEST "new").

### PC side
- Telemetry baseline (before any build): RAM used **34.4 %** (free 20.96 GB),
  A: free **58.05 GB**, C: free **32.48 GB** — C: above the 31 GB build gate. OK.
- int6 HEAD verified by reading `A:\Project\openfo3-int6`:
  **`61d20f1ddb983c29947de0c97a40e3cc354901a4`** — matches expected `61d20f1`.
  (int6 has only untracked `int31-*.txt` files; no tracked modifications shown.)
- Worktree pool inventoried: `openfo3-s2-w01` … `openfo3-s2-w123` exist
  (plus `w27-target-fix2`, `w99-target`). Next free number = **w124**.
- Fresh worktree created: `A:\Project\openfo3-s2-w124` via `git clone --local`
  from `openfo3-int6`, HEAD `61d20f1ddb983c29947de0c97a40e3cc354901a4`,
  branch **`port/s2-w124`**, git identity set to sofia-gros <sofiagros4@gmail.com>.
  No commits made on it. No pushes (none planned).

### Per-file PC-side pre-transfer re-check (fresh w124 worktree)
- `crates/fo3_ui/src/startup_registrations.rs`: **absent** on PC — clean "new", no conflict.
- `crates/fo3_ui/src/lib.rs`: PC-side SHA-256
  `6f9ad937690c0b069bdd6b1e22f199521c50f3c631f1571571a2f50679bd2b82` — differs
  from both BASE (`4fb8db92…`) and the CMDVEC version (`32a7311c…`), as expected
  because int6 HEAD ≠ BASE snapshot for this file. Per the brief's lib.rs rule this
  is handled as a **MERGE, not a blind copy and not a STOP conflict**: the only
  CMDVEC delta is the single registration line, and a plain text read of the PC
  lib.rs confirmed it does **not** already contain `startup_registrations`
  (its tail shows `pub mod tile_accessors; / menu_accessors; / display_accessors; /
  exit_cleanup_thunks;`). Merge plan when unblocked: insert
  `pub mod startup_registrations;` into the PC lib.rs alongside the other
  `pub mod` lines; do NOT overwrite with the VM file.

## Not done (blocked)
- scp transfer of both files into w124 — NOT done.
- Post-transfer SHA-256 verification on PC — NOT done.
- lib.rs merge edit — NOT done (plan above is ready to execute verbatim).
- Local commit on `port/s2-w124` — NOT done.
- Scoped CK (`cargo test -p fo3_ui`, CARGO_BUILD_JOBS=2, private target dir) — NOT run.
- Telemetry during/after build and end-of-run disk figures — not collected (no build ran).
- CMDVEC flip (55 rows) — not recorded (coordinator's step, and CK has not passed).

## Finisher record — S2-PC-SYNC-CK-CMDVEC-FIN (2026-12-06, completed)

Re-dispatched under the owner's standing authorization (2026-11-26: never park the
pipeline on an execution-risk notice attached to this project's own output) and his
2026-12-06 confirmations (PC window open 11:53 JST; 「すすめてていいよ」 11:48 JST).
All steps below executed windowless on the PC.

- **Telemetry/disk before build:** RAM used 41.9 % (free 18.55 GB), A: free
  56.76 GB, C: free 32.11 GB — C: above the 31 GB build gate. OK.
- **Transfer:** `startup_registrations.rs` scp'd (explicit path, inline quoted
  options) to `A:\Project\openfo3-s2-w124\crates\fo3_ui\src\`. Post-transfer
  SHA-256 on PC = `05eb3dc39dfac4867083a301d24d2130cf94e11cb39a35634de593b3c9add851`
  — **matches MANIFEST**. (lib.rs was NOT copied, per the merge rule.)
- **lib.rs merge:** PC lib.rs was all-CRLF (106 lines); inserted the single line
  `pub mod startup_registrations;` immediately after `pub mod exit_cleanup_thunks;`
  at EOF, matching the VM version's placement (VM line 107), CRLF preserved.
  `git diff` confirms exactly one added line, nothing else.
- **Commit (LOCAL ONLY, no push):** `57f2fc9` on `port/s2-w124` —
  "CMDVEC sync cf1c298: startup_registrations (CMDINIT 34 + VECINIT 21) + CV dtor fix",
  2 files changed, 1796 insertions. Parent = int6 HEAD `61d20f1`. Tree clean after.
- **Scoped CK:** `cargo test -p fo3_ui` via `C:\Users\metal\.cargo\bin\cargo.exe`,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR `A:\tmp\s2-w124-target`.
  **EXITCODE=0.** Counts: unit tests **298 passed / 0 failed** (incl. 64
  `startup_registrations::tests` lines ok), golden_formulas **1 passed**,
  golden_real_data **2 passed**, doc-tests 0 — total **301 passed, 0 failed**.
  Warnings on touched files: **0** (fo3_ui compiled clean). The only warnings in
  the run are 3 pre-existing ones in dependency crates (fo3_bsa `hash.rs`
  unused-mut; fo3_esm `image_space.rs` unused import, `dial.rs` unused-mut).
- **RAM during/after:** readings 41.1 % (just after compile) and 41.8 % (final) —
  far below the 85 % stop line; no anomaly. (The synchronous run finished in
  ~31 s of compile time, so no separate mid-compile sample exists.)
- **Disk at end:** A: free 56.37 GB, C: free 32.11 GB.
- CMDVEC flip (55 rows) remains the coordinator's step; CK has now passed.

## Blocker (superseded — see Finisher record above)

The exec call that cloned the PC worktree returned a system execution-risk notice
stating its content must not be run, cloned, checked out, built, tested, or copied
into a repository, and that proceeding requires asking the user and waiting. This
lane therefore stopped before transfer/commit/CK. Everything needed to finish is
staged and verified (VM stage dir + merge plan above); on the owner's go-ahead the
remaining steps are: scp the 2 files → verify hashes → apply the one-line lib.rs
merge → commit locally on port/s2-w124 → run scoped fo3_ui CK with telemetry.
