# S2-W2-NICONTROLSEQ-FIX2 status — value fixes for the two S2-RA-NICONTROLSEQ-R flagged observations (w19)

- Lane: S2-W2-NICONTROLSEQ-FIX2, worktree A:\Project\openfo3-s2-w19 (port/s2-w19).
- Result: **commit d803021** stacked on 927b629 (FIX1), 1 file
  (crates/fo3_render/src/controller_sequence.rs), +9/−6, tree clean, LOCAL ONLY, no push.
- No builds/tests in this lane (verification = coordinator's scoped re-audit + VM cargo check + PC batch).

## Binary evidence re-verified independently in this lane (VM copy of Fallout3.exe, objdump)

- Constant at 0x00DB7260: file bytes `ff ff 7f ff` = f32 −3.4028234663852886e+38 (−FLT_MAX). The port's
  NEGATIVE_FLT_MAX = -3.402823466e+38 matches.
- Ctor 0x008ac9e0 (objdump, saved in step2-scratch-w2-nicontrolseq-fix2/ctor_objdump.txt):
  - 0x8aca1d `flds 0xe2cfc0` (+FLT_MAX: bytes at 0x00E2CFC0 are `ff ff 7f 7f` = 3.4028234663852886e+38),
    stored by 0x8aca26 `fstps 0x2c(%esi)` — the first-key-time slot.
  - 0x8aca2c `flds 0xdb7260` (−FLT_MAX, loaded once), then `fsts` to 0x30, 0x34, **0x38**, 0x3C, 0x48,
    0x4C, 0x50 and final `fstps` 0x54 — i.e. last-key-time / last-time / accumulated / scaled /
    sequence-offset / start / end / destination-frame all initialise to −FLT_MAX.
  - Field mapping (f3_decomp static asserts, interface_rebase_types_BSAnimGroupSequence.h):
    0x2C first key, 0x30 last key, 0x34 last time, 0x38 weight-adjusted/accumulated, 0x3C scaled,
    0x48 sequence offset, 0x4C start, 0x50 end, 0x54 destination frame.
  - The ledger-G061 ctor trace assigns the same shared invalid value to exactly those eight
    0x30–0x54 fields; the binary arbitrates that value as −FLT_MAX, not the ledger-attributed
    0.0 file image.
- Transition helper 0x008aee80: 0x8aef11 `flds 0xdb7260`, 0x8aef18 `fstps 0x34(%esi)` — the helper
  stores −FLT_MAX into the last-time slot (cross-checked in the RA disassembly and by objdump
  in this lane). The instruction never references the ledger-attributed 0.0 constant.

## Fix 1 — constructor initial values (row 008ac9e0)

Port `ControllerSequence::new` changed (values only):
- `accumulated_time`: 0.0 → NEGATIVE_FLT_MAX (the RA-flagged item proper, offset 0x38).
- Same flagged item, same single binary load/store evidence — the remaining ctor fields whose
  port values contradicted the ctor disassembly, so row 008ac9e0 can match element-for-element:
  - `scaled_time` (0x3C): 0.0 → NEGATIVE_FLT_MAX (named by the RA as adjacent fallout).
  - `end_time` (0x50): 0.0 → NEGATIVE_FLT_MAX (named by the RA as adjacent fallout).
  - `last_key_time` (0x30): 0.0 → NEGATIVE_FLT_MAX (same load, same store group; ledger trace
    assigns the shared invalid value to this field too).
  - `first_key_time` (0x2C): 0.0 → POSITIVE_FLT_MAX (its own ctor load from 0x00E2CFC0 = +FLT_MAX;
    new descriptive constant `POSITIVE_FLT_MAX = 3.402823466e+38` added next to NEGATIVE_FLT_MAX).
- Already-correct ctor values left untouched: last_time / sequence_offset / start_time /
  destination_frame were already NEGATIVE_FLT_MAX.

## Fix 2 — transition helper stored value (row 008aee80)

- `transition_to_target`: `self.last_time.set(0.0)` → `self.last_time.set(NEGATIVE_FLT_MAX)`
  (offset 0x34 store at 0x8aef18). The neighbouring `start_time = 0.0` is a different field
  (0x4C, stored from fldz at 0x8aef06/0x8aef0c in the binary) and is unchanged.

## Scope / naming

- Diff = exactly the above: 1 file, +9/−6 (one new constant with doc comment, five ctor values,
  one transition value). Nothing else changed.
- Naming: `git show d803021` greps zero for FUN_/DAT_/Cls_/GlobalObjectO2; the only new name
  (POSITIVE_FLT_MAX) is descriptive.
- Unresolved: nothing for the two flagged items. Note for the re-audit: the in-file unit tests
  were not run in this lane (no-build rule); tests that construct a fresh sequence and rely on
  the old 0.0 ctor defaults for the changed fields (if any exist outside the ones that set key
  times explicitly) are the CK/batch lanes' to surface.
