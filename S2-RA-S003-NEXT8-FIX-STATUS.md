# S2-RA-S003-NEXT8-FIX — independent re-audit (READ-ONLY)

- Auditor: VM subagent, read-only. No builds, no tests, no flips, no worktree modification.
- Target: A:\Project\openfo3-s2-w01 @ ab4f03fee76d542f9e18dc423d523bf4b1d4f6f1 (branch port/s2-w01), parent verified via PC git `git log -1 --format=%P`: 7a179ab2d8476606ef88fd22608b7f2a52a0a1f3 (whose own parent is 4f47a33). Worktree clean at audit time (git status --porcelain empty, HEAD = ab4f03f).
- Row in scope: 00456f20 only (leveled-list save).
- Evidence: my own objdump disassembly of the VM Fallout3.exe copy (~/workspace/openfallout3/playercam-work/Fallout3.exe; PE image base 0x400000, .text RVA 0x1000 / raw 0x400, VA 0x456f20 at file offset 0x56320), instruction bytes identical to the prior RA's disassembly of the same function; PC git diff/show/ls-tree read-only. Scratch: ~/workspace/openfallout3/step2-scratch-ra-s003-next8-fix/ (dis.py, code_456f20.bin, mydis_456f20.txt).

## Verdict

| row | verdict |
|---|---|
| 00456f20 | **PASS** |

## (1) Binary arbitration — done independently by this auditor

Disassembly of 00456f20, entry-record construction (all addresses are Fallout3.exe VAs):

- 0x456f82 `mov eax,[esi]` — entry's form pointer; 0x456f84 `mov eax,[eax+0x0c]` — the form's ID dword.
- 0x456f87 `mov cx, WORD PTR [esi+0x6]` — **count word** (entry +0x06).
- 0x456f8b `mov di, WORD PTR [esi+0x4]` — **level word** (entry +0x04).
- Stores (esp at store time): 0x456f93 `mov [esp+0x0c],cx` (count), 0x456f8f `mov [esp+0x10],eax` (form ID), 0x456f98 `mov [esp+0x14],di` (level).
- Swap branch: cmpb at 0x456f7b against byte 0x106dd0e; if zero, 0x456f9d `je 0x456fba` skips the swap. When set, the swap byte-swaps each field **in its own slot** and re-stores to the same slots (bswap eax → [esp+0x10] at 0x456fa3; swapped count dx → [esp+0x0c] at 0x456fae; swapped level cx → [esp+0x14] at 0x456fb5) — layout unchanged by swapping. A matching restore follows the write call (0x456fce onward).
- Write call setup: 0x456fba `push $0xc` (record size 12; the single intervening push), then 0x456fbc `lea edx,[esp+0x10]`. After that push, esp has dropped 4, so edx = store-time esp + 0x10 − 4 = **store-time esp + 0x0c** = record base. edx and tag 0x4f4c564c ('LVLO') are pushed and 0x4548c0 is called at 0x456fc6.

True record layout (offsets from record base = store-time esp+0x0c):

- **count word at record +0** (0x0c − 0x0c)
- **form ID dword at record +4** (0x10 − 0x0c)
- **level word at record +8** (0x14 − 0x0c)

This confirms the S2-RA-S003-NEXT8 finding 1 and the fix lane's stated basis exactly. The pre-fix port (level at +0, count at +8) was indeed swapped.

## (2) Fixed port code vs the binary, element-for-element

`save_list` in crates/fo3_esm/src/leveled_list.rs at ab4f03f (read via PC `git show`):

- `record[0..2].copy_from_slice(&count_word.to_le_bytes())` — count at +0 ✓
- `record[4..8].copy_from_slice(&form_id.to_le_bytes())` — form ID at +4 ✓ (form_id is `entry.form.unwrap().form_id`, the form's ID)
- `record[8..10].copy_from_slice(&level_word.to_le_bytes())` — level at +8 ✓
- Record is `[0u8; 12]`, written via `buffer.write_chunk(0x4f4c_564c, &record)` ('LVLO', 12 bytes) — matches push $0xc + call 0x4548c0.
- All other elements of 00456f20 are present and **unchanged by this diff** (they are outside the diff hunk, see §3): chance byte via `write_byte_chunk(0x444c_564c, chance_none)` ('LVLD'), flags byte via `write_byte_chunk(0x464c_564c, flags)` ('LVLF'), chance global's form ID via `write_chunk_value(0x474c_564c, form_id)` ('LVLG') when held, swap handling (`if buffer.swap_bytes { form_id/level_word/count_word = swap_bytes() }` before the record build — the binary's swap-before-write; the port's restore-after is implicit since its variables are per-iteration copies, same observable bytes), null entry stops the walk (`let Some(entry) = node else { break }`), extra saved after its record (`if let Some(extra) = entry.extra { extra.save() }`). These were all verified matching by S2-RA-S003-NEXT8 and this diff does not touch any of them.

## (3) Byte-untouched confirmation

PC git, parent 7a179ab → fix ab4f03f:

- `git diff --stat`: **1 file changed, 2 insertions, 2 deletions**; `--numstat`: `2 2 crates/fo3_esm/src/leveled_list.rs`; `--name-only`: only that file.
- The diff is a **single hunk** in `save_list` containing exactly the two word-write swaps:
  - `record[0..2]`: `level_word` → `count_word`
  - `record[8..10]`: `count_word` → `level_word`
  - The intervening `record[4..8]` form-ID line is context, unchanged.
- Blob IDs (PC `git ls-tree`): model_component.rs 35cf4c5596a4976f4f4245ad9e9b92d46865b068 and lib.rs 15b32f233c6c9cb3fc737589715ad4a5a0bc588b are **identical** at parent and fix; leveled_list.rs changes only 8fdab9c8917310013ff51692f4c36bc3d7934d18 → 1510aaef05bf1d9ae9b29ce5a9f6ea1f7a30c9cd (matching the fix lane's recorded committed blob).
- Therefore every other NEXT8 function is byte-identical to the parent: in particular the 19 rows flipped at parent 7a179ab by BATCH-37 (00456a00, 00456ba0, 00456e80, 00457020, 00457a00, 00457aa0, 00457af0, 00457b20, 00457b40, 00457c30, 00457c90, 00457cc0, 00457d30, 00457d60, 00457d90, 00457e10, 00458090, 004583e0, 00458460) and the remaining NEXT8 rows (00457250, 00457b70, 00457bb0, 004580f0) — none of their code is in the hunk, and the two files carrying the model-family rows are blob-identical.

## Summary

00456f20: **PASS**. The binary's true layout is count @ record+0, form ID @ +4, level @ +8 (stores from 0x456f87 onward; record base recovered through the single `push $0xc` before `lea edx,[esp+0x10]` at 0x456fbc). The fix at ab4f03f writes exactly that layout, element-for-element, and the diff touches nothing outside the two swapped word writes in `save_list` — all other NEXT8 code, including the 19 BATCH-37-flipped rows, is byte-identical to parent 7a179ab. No builds/tests run by this auditor (per brief); the flip decision for 00456f20 rests with the coordinator.
