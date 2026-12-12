# S2-W3-S003-NEXT8-FIX — Status

Lane: scoped fix for ledger-S003 row 00456f20 (leveled-list save record layout).
Worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01.
Base HEAD: 7a179ab2d8476606ef88fd22608b7f2a52a0a1f3 (clean at start).
Fix commit (local only, no push): **ab4f03fee76d542f9e18dc423d523bf4b1d4f6f1** — "Fix leveled list save record layout: count at +0, level at +8" (sofia-gros <sofiagros4@gmail.com>).

## Binary verification (done by this lane, independently of the RA)

Disassembly of Fallout3.exe (VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, objdump) at 0x456f20:

- 0x456f87: `mov cx, WORD PTR [esi+0x6]` — count word (entry +0x06)
- 0x456f8b: `mov di, WORD PTR [esi+0x4]` — level word (entry +0x04)
- 0x456f84: form ID loaded via entry form +0x0C
- 0x456f8f: form ID stored to [esp+0x10]
- 0x456f93: count word stored to [esp+0x0c]
- 0x456f98: level word stored to [esp+0x14]
- 0x456fba: `push 0xc` (the single intervening push), then 0x456fbc `lea edx,[esp+0x10]` = store-time esp+0x0C = record base passed to the write call 0x4548c0.

True record layout: **count word at record +0, form ID dword at record +4, level word at record +8.** The RA finding (S2-RA-S003-NEXT8-STATUS.md finding 1) is CONFIRMED. The port wrote level at +0 and count at +8 — swapped.

## The fix (minimal, 2 lines)

File: crates/fo3_esm/src/leveled_list.rs, `save_list` (the 00456f20 port):

```diff
-            record[0..2].copy_from_slice(&level_word.to_le_bytes());
+            record[0..2].copy_from_slice(&count_word.to_le_bytes());
             record[4..8].copy_from_slice(&form_id.to_le_bytes());
-            record[8..10].copy_from_slice(&count_word.to_le_bytes());
+            record[8..10].copy_from_slice(&level_word.to_le_bytes());
```

1 file changed, 2 insertions, 2 deletions. Nothing else touched. Swap-byte handling, tags, global, extra and null-stop were already verified matching by the RA and were not modified.

## Shared-path check

The 12-byte record is built inline in `save_list` only — no other code constructs this record. The shared helper it calls, `RecordSaveBuffer::write_chunk` (form_core.rs:412), is a generic tag+length+payload writer that carries whatever payload the caller built; it imposes no field layout. Every other `write_chunk` caller was checked:

- form_core.rs internal callers (402, 420, 687, 693, 706, 712, 739): single values, dword/word arrays (element order is the caller's array order), and the caller-supplied DATA payload — none builds a leveled entry record.
- full_name.rs:105: name characters + terminating zero ('FULL').
- model_component.rs:432: name characters + terminating zero.

No other row's code shares the defective write path; the defect was local to `save_list`.

## Commit verification

- `git rev-parse HEAD:crates/fo3_esm/src/leveled_list.rs` = 1510aaef05bf1d9ae9b29ce5a9f6ea1f7a30c9cd
- `git hash-object` of `git show HEAD:...` output = 1510aaef05bf1d9ae9b29ce5a9f6ea1f7a30c9cd
- `git hash-object` of the working file = 1510aaef05bf1d9ae9b29ce5a9f6ea1f7a30c9cd

Committed blob matches the working file. Worktree clean after commit.

## VM cargo check

- PC `git archive` of ab4f03f → single tar, SHA-256 on PC (certutil): ba50e56686e8be03326c4b60ab7aa03c5825ae9cbd2575e0e74d25aa4380cba4; SHA-256 after scp to VM scratch: identical.
- Extracted under ~/workspace/openfallout3/step2-scratch-s003-next8-fix/tree; archived leveled_list.rs confirmed to carry the fix (count at record[0..2], level at record[8..10]).
- `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm` (cargo/rustc 1.99.1 from the rustup toolchain dir): **PASS** (exit 0, Finished in 19.44s). Only 2 pre-existing warnings in unrelated files (records/image_space.rs unused import, records/dial.rs unused mut).
- No PC build/test was run (per brief).

## Scope compliance

- No ledger rows flipped (00456f20 flip is the coordinator's decision; this fix makes it flippable on the merits).
- 004580f0 / 00457250 (現代化層) untouched; 00457b70 / 00457bb0 untouched (no deduplication of model_component.rs — integration-lane concern).
- Local commit only; no pushes, no GitHub writes.
