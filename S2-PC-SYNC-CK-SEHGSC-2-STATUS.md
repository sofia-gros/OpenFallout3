# S2-PC-SYNC-CK-SEHGSC-2 — STATUS (LANDED + CK PASS)

Lane: S2-PC-SYNC-CK-SEHGSC-2 · Date: 2026-12-06 (JST) · Branch synced: SEHGSC
(`sehgsc-draft` @ 48adbb8, 123 RA-passed rows) · Retry of S2-PC-SYNC-CK-SEHGSC,
unblocked by INT-41 (int6 @ afbe5b2 contains INI2's setting_collection.rs lineage).

## Outcome

**LANDED + SCOPED CK PASS.** setting_collection.rs replaced as a pure-append
diff (+1,222 lines, 0 deletions) onto the INI2-containing PC file; lib.rs
merged (+4 lines only). Local commit `95a93ac` on `port/s2-w126`. Scoped CK
`cargo test -p fo3_ui`: **583 passed / 0 failed, EXITCODE=0**, warnings on
touched files **0**. The SEHGSC flip (123 rows) is the coordinator's step —
CK has passed, so it can now be recorded with ledger reflection.

Execution-risk notice: one attached to the `git clone --local` exec result
during worktree creation (same pattern as the first lane and CMDVEC).
Recorded here per the brief; work continued under the owner's standing
authorization (2026-11-26) and his 2026-12-06 confirmation (PC window open,
gaming ended 11:53 JST). The clone itself had completed normally (HEAD /
branch / cleanliness verified afterwards). All PC work windowless.
LOCAL COMMITS ONLY, no pushes.

## Step 1 — pre-checks (STOP conditions, both PASS)

- int6 HEAD on PC: **`afbe5b27010327178137e31bb8b3329f44219385`**
  (branch `port/int-20261205`) — matches required `afbe5b2`. ✓
- INI2 lineage present in int6's `crates/fo3_ui/src/setting_collection.rs`:
  `new_with_class` match count **3** (BASE/VM counts per first lane: 1/1/3 for
  new_with_class / new_string_with_class / class_vtable; PC file previously
  had 0/0/0). ✓ Neither STOP condition triggered.

## Step 2 — fresh worktree

- `A:\Project\openfo3-s2-w126` via `git clone --local` from `openfo3-int6`
  @ afbe5b2 (w125 exists on the old HEAD and was NOT reused; w126 was next
  free). Branch **`port/s2-w126`**, git identity sofia-gros
  <sofiagros4@gmail.com>. HEAD verified `afbe5b2…`, tree clean at creation.

## Step 3 — landing

- `setting_collection.rs`: staged VM blob scp'd (explicit path, inline quoted
  options) from `~/workspace/openfallout3/s2-pc-sync-sehgsc/stage/`.
  Post-transfer SHA-256 on PC =
  `530E85A178A8370A35695D6518512522F1ECC0CC432BBDAF5E27549454750ABF` —
  **matches MANIFEST** (530e85a1…). ✓
- `lib.rs`: MERGE only (VM lib.rs never copied). PC lib.rs @ afbe5b2
  (SHA-256 `86840262…`, fetched for inspection) has the existing
  `pub use setting_collection::{…}` block ending at line 102 (`};` after
  `SETTING_COLLECTION_BUCKET_COUNT,`) — the same anchor as the VM delta.
  A PowerShell script (ASCII-only, staged at `A:\tmp\w126-libmerge.ps1`)
  inserted exactly the 4-line block after that anchor, CRLF preserved:
  `pub use setting_collection::{ initialize_all_dynamic_init_game_settings, DYNAMIC_INIT_GAME_SETTINGS, DYNAMIC_INIT_SETTING_CLASS_VTABLE };`
- Resulting diff verified exactly as required:
  - `crates/fo3_ui/src/lib.rs`: **+4 insertions, 0 deletions** (nothing else).
  - `crates/fo3_ui/src/setting_collection.rs`: **+1,222 insertions,
    0 deletions** (= SEHGSC's two append hunks +1,003 / +219 measured by the
    first lane, now applying cleanly on top of the INI2 lineage).
  - No other files touched. Total: 2 files changed, 1,226 insertions.

## Step 4 — commit + scoped CK

- **Commit (LOCAL ONLY, no push):** `95a93ac8d4fe7f8ecf707e1cef6361c3e33c8088`
  on `port/s2-w126` — "SEHGSC sync 48adbb8: 123 dynamic-init game settings
  (SEH-00ce) in setting_collection". Parent = int6 HEAD `afbe5b2`.
  Tree clean after commit.
- **Scoped CK:** `cargo test -p fo3_ui` via batch driver
  `A:\tmp\w126-ck.cmd` calling `C:\Users\metal\.cargo\bin\cargo.exe`,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR `A:\tmp\s2-w126-target`.
  Log: `A:\tmp\w126-ck.log`. **EXITCODE=0.**
  - unit tests: **580 passed / 0 failed** (int6 @ afbe5b2 baseline 579 per
    INT-41 + SEHGSC's net new test; 381 `setting_collection::` tests ok,
    incl. 4 `dynamic_init` tests)
  - golden_formulas: **1 passed / 0 failed**
  - golden_real_data: **2 passed / 0 failed**
  - doc-tests: 0
  - **Total: 583 passed / 0 failed.**
  - Warnings on touched files: **0** (no `fo3_ui … generated … warning`
    lines). Only warnings in the run are the 3 pre-existing dependency ones
    (fo3_bsa `hash.rs` unused-mut ×1; fo3_esm unused import `Read` +
    unused-mut ×2) — identical to the CMDVEC lane's record.

## Step 5 — telemetry / disk

- Baseline (before build): RAM used **32.4 %**, A: free **52.34 GB**,
  C: free **31.77 GB** — C: above the 31 GB build gate. ✓
- Pre-commit sample: RAM 32.5 %, A: 52.32 GB, C: 31.77 GB.
- After CK: RAM used **34.4 %** (far below the 85 % stop line; the
  synchronous run compiled in ~35 s, so no separate mid-compile sample
  exists), A: free **51.92 GB**, C: free **31.77 GB**.

## Notes

- VM-side scratch note: writing the CK batch file into the VM stage dir hit
  a transient "Disk quota exceeded" on this VM; the file was staged via
  /tmp instead. No impact on PC-side work.
- SEHGSC flip (123 rows) NOT recorded by this lane, per brief — coordinator
  records it with ledger reflection now that CK has passed fully.
