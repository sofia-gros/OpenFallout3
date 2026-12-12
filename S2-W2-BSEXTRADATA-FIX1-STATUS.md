# S2-W2-BSEXTRADATA-FIX1 STATUS

Lane: S2-W2-BSEXTRADATA-FIX1 (values-only fix). State: **COMPLETE
(2026-12-05).** No builds/tests run (per brief; the commit makes the
S2-V-BSEXTRADATA verification entry ready).

## Applied (worktree A:\Project\openfo3-s2-w15, branch port/s2-w15)

File: `crates/fo3_gamebryo_core/src/extra_data.rs`
Commit: **525ac36** (on top of e941952), local only, no push.
Diff: 1 file, 19 insertions / 14 deletions.

1. `SHARED_FLOAT_DEFAULT` (line 20): `1.0` → **`-1.0`**. Placeholder /
   "not yet extracted" comment replaced with a provenance comment
   (resolved from the original executable's data section; evidence in
   the step-2 audit records; no decompiler identifiers used).
2. Lock thresholds: the caller-supplied `thresholds: &[i32; 5]`
   parameter was removed. New constant
   `LOCK_LEVEL_LIMITS: [i32; 5] = [0, 25, 50, 75, 100]` (with provenance
   comment noting no writes to the table exist in the original
   executable); `lock_level_category(value: i32)` now reads the
   constant, and its sole caller `LockData::is_not_equal_categorized`
   dropped the parameter to match. Nothing else changed.

## Type-0x28 disposition

The port does **not** model type 0x28 at all: no 0x28 class, typed
getter, or accessor exists in extra_data.rs (verified by full-file
search), so there is no separate 0x28 fallback placeholder to fix.
When a 0x28 getter is implemented it must fall back to
`SHARED_FLOAT_DEFAULT` (-1.0), per the RDATA lane's bonus observation
that the canon 0x28 getter reads the same shared global.

## Scratch

Edited file + pristine copy under
`~/workspace/openfallout3/step2-scratch-bsextradata-fix1/`
(`extra_data.rs`, `extra_data.rs.orig`).
