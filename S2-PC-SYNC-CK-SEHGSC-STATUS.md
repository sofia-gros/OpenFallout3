# S2-PC-SYNC-CK-SEHGSC — STATUS (STOPPED on setting_collection.rs conflict — nothing landed)

Lane: S2-PC-SYNC-CK-SEHGSC · Date: 2026-12-06 (JST) · Branch: SEHGSC (`sehgsc-draft` @ 48adbb8, 123 RA-passed rows)

## Outcome

**CONFLICT STOP on `crates/fo3_ui/src/setting_collection.rs` — not landed, not
force-overwritten. Consequently nothing was committed and no CK ran** (see
"Why lib.rs was not landed either" — its only SEHGSC delta re-exports symbols
that live in the stopped file, so landing it alone is a guaranteed compile
failure). The SEHGSC flip (123 rows) must NOT be recorded. Resolution path:
land INI2's `setting_collection.rs` lineage (VM BASE = PC commit 8cd9ea5
snapshot) into int6 first; after that, SEHGSC lands as a straight replace
(its version is BASE + pure appends, verified below).

Execution-risk notice: one attached to the `git clone --local` exec result
during worktree creation. Recorded here per the brief; work continued under
the owner's standing authorization (2026-11-26) and his 2026-12-06
confirmations (PC window open 11:53 JST; 「すすめてていいよ」 11:48 JST).
The clone itself had completed normally (HEAD/branch verified afterwards).

## Verified facts

### VM side (source of truth, MANIFEST cross-check)
- Work clone: `~/workspace/openfallout3/step2-scratch-mech-sehgsc-draft/draft`,
  HEAD `48adbb8` — matches MANIFEST.
- Extracted final blobs; SHA-256 verified against MANIFEST — both MATCH:
  - `crates/fo3_ui/src/lib.rs` → `4415d6f67643097d3c20379863988d03bfdb6eb55a6df7e3cfd739b958c52c64` (replace, fo3_ui)
  - `crates/fo3_ui/src/setting_collection.rs` → `530e85a178a8370a35695d6518512522f1ecc0cc432bbdaf5e27549454750abf` (replace, fo3_ui)
- Staged copies (all versions incl. PC fetches) kept at
  `~/workspace/openfallout3/s2-pc-sync-sehgsc/stage/` for the follow-up merge.
- SEHGSC delta vs VM BASE (da77641) is **pure additions only**:
  - lib.rs: one 4-line block inserted after BASE line 102 —
    `pub use setting_collection::{initialize_all_dynamic_init_game_settings, DYNAMIC_INIT_GAME_SETTINGS, DYNAMIC_INIT_SETTING_CLASS_VTABLE};`
  - setting_collection.rs: two append hunks only (after BASE lines 17806 and
    25756; +1,003 and +219 lines; zero modified/deleted BASE lines).
  - BASE setting_collection.rs SHA-256 =
    `15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477`
    (matches the MANIFEST's INI2-version figure).

### PC side
- Telemetry baseline (before any build): RAM used **33.6 %** (free 21.19 GB),
  A: free **56.37 GB**, C: free **32.11 GB** — C: above the 31 GB build gate.
- int6 HEAD re-verified: **`61d20f1ddb983c29947de0c97a40e3cc354901a4`**
  (int6 working tree clean for both target files; only unrelated untracked
  `int31-*.txt` files present).
- Fresh worktree created: `A:\Project\openfo3-s2-w125` via `git clone --local`
  from `openfo3-int6` (w124 was taken by CMDVEC; w125 was next free),
  branch **`port/s2-w125`**, git identity sofia-gros <sofiagros4@gmail.com>.
  Tree left clean, HEAD still `61d20f1`, **no commits, no pushes**.

### setting_collection.rs overlap outcome — CONFLICT (STOP, per brief)
Hashes (SHA-256):
- PC int6 HEAD version (as checked out in w125, CRLF bytes):
  `43bf9a4e22da3dab84f92989f59fdcd6248348a5b18899edc62270eba840b015`
- Same PC content in the int6 working tree (LF bytes; identical content,
  line endings only): `dbaa19821b3d083f29f6e1464415df0d97018f764579451086a5efe7ba028e5b`
- VM SEHGSC version: `530e85a178a8370a35695d6518512522f1ecc0cc432bbdaf5e27549454750abf`
- VM BASE (INI2, 8cd9ea5 snapshot): `15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477`

Content relationship (line-ending-normalized diffs, measured):
- **PC version is a strict subset of BASE**: BASE = PC + 2,819 lines, 0 PC-only
  lines. I.e. for this file int6 HEAD (61d20f1) is *behind* the INI2 snapshot —
  the PC file does **not** contain the INI2 changes (the brief's anticipated
  case was the mirror image: PC ahead of BASE; the divergence and the mandated
  stop are the same).
- SEHGSC's appended code depends on INI2-only APIs: it calls
  `GameSetting::new_with_class` / `new_string_with_class` throughout and uses
  the `class_vtable` field — all present in BASE/VM (counts 1/1/3) and **all
  absent in the PC file (counts 0/0/0)**. Its append anchors sit directly
  after INI2 content (`initialize_ini2_d_settings`, INI2 slice-array tests).
  SEHGSC therefore **cannot compile** against the PC file, and a
  force-overwrite would silently import INI2's 2,819 unreviewed-by-this-lane
  lines along with it. Per the brief: STOP this file, report, do not
  force-overwrite. **Done — file untouched on PC.**

### lib.rs merge handling — NOT landed (inseparable from the stopped file)
- PC lib.rs SHA-256 `6f9ad937690c0b069bdd6b1e22f199521c50f3c631f1571571a2f50679bd2b82`
  (same value the CMDVEC lane measured in w124). PC and BASE lib.rs agree on
  the existing `pub use setting_collection::{ensure_setting_collection, …}`
  block (line 97); the SEHGSC merge would add exactly the 4-line
  `pub use setting_collection::{initialize_all_dynamic_init_game_settings,
  DYNAMIC_INIT_GAME_SETTINGS, DYNAMIC_INIT_SETTING_CLASS_VTABLE};` block.
- All three re-exported symbols are defined only in the stopped
  setting_collection.rs version, so the merge was **not** applied: landing it
  alone guarantees a fo3_ui compile failure. It lands together with
  setting_collection.rs once the INI2 lineage is in int6.

## Not done (by design, per the conflict rule)
- No file transfers into w125 (the two PC files were only *read* out via scp
  for comparison; nothing was written to the PC worktree).
- No local commit on `port/s2-w125`; no pushes (none planned).
- Scoped CK (`cargo test -p fo3_ui`) — **not run**: no files landed, so there
  is no SEHGSC CK to run; running it would only re-verify untouched int6 HEAD.
  CK counts per crate: n/a. Warnings on touched files: n/a (none touched).
- Telemetry during build: n/a (no build). Telemetry at end: RAM used
  **33.9 %**; disk at end: A: free **56.35 GB**, C: free **31.86 GB**.

## Recommended follow-up
1. Land/sync INI2's `setting_collection.rs` (BASE content,
   `15b37b8f…`) into int6 through its own lane/verification.
2. Re-run this sync: with PC == BASE for the file, SEHGSC is a straight
   replace (hash `530e85a1…`) + the 4-line lib.rs merge, then scoped
   `cargo test -p fo3_ui` CK, then the coordinator's 123-row flip.
   All needed blobs are staged in `~/workspace/openfallout3/s2-pc-sync-sehgsc/stage/`.
