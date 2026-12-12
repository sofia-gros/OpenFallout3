# S2-HKSTRINGPTR-TESTFIX — STATUS (COMPLETE)

Lane: S2-HKSTRINGPTR-TESTFIX (VM only, PC untouched — owner gaming ban respected).
Task: apply the adjudicated one-line test-side fix to `hk_string_ptr::tests::assign_returns_the_holder_itself`
in the fo3_ui crate, per RA-DATALAYOUT-S4-2-STATUS.md item 8 (adjudication UPHELD: port code correct,
test asserts unmasked pointer equality; fix = compare against the masked value).
Owner pre-authorization: git operations, builds and tests on this project's worktrees are pre-approved.
No execution-risk stops were hit. No key material touched.

## Worktree
- Local clone (never network): `git clone --local ~/workspace/openfallout3/vm-drafts/BASE
  ~/workspace/openfallout3/step2-scratch-hkstringptr-testfix/work`, base commit da77641.
- Branch `hkstringptr-testfix`; git identity sofia-gros / sofiagros4@gmail.com set immediately.
- **Commit: d0cbbbb** on top of da77641. Local only, no push.
  This commit syncs to the PC tree at the next PC window like other VM work.

## Pre-edit state check (verified, not assumed)
In this BASE lineage the fix was **NOT** already present: line 108 of
crates/fo3_ui/src/hk_string_ptr.rs read
`assert_eq!(holder.c_string(), text.as_ptr());` (unmasked). The sibling tests in the same
file (`assign_stores_the_exact_pointer`, `flag_bit_is_masked_on_read`,
`copy_assign_stores_the_masked_pointer`, `reassign_replaces_the_stored_pointer`) already
used the masked form. (The PC-side HK-TESTFIX fix is not in this VM BASE lineage.)

## The fix — exact diff (test-side only, one line)
```
@@ crates/fo3_ui/src/hk_string_ptr.rs, in mod tests, fn assign_returns_the_holder_itself
-        assert_eq!(holder.c_string(), text.as_ptr());
+        assert_eq!(holder.c_string() as usize, text.as_ptr() as usize & !1);
```
This is exactly the adjudicated shape from RA-DATALAYOUT-S4-2 item 8, identical in form to
the sibling test directly above it in the same file.

## Production-code-unchanged proof
`git diff` / `git show --stat`: 1 file changed, 1 insertion(+), 1 deletion(-). The single
changed line is inside `#[cfg(test)] mod tests` (file line 108; the tests module starts at
line ~78). All non-test code in hk_string_ptr.rs — and every other file in the tree — is
byte-identical to base da77641.

## Same-file parity-defect scan (report-only beyond the adjudicated fix)
Every other `c_string()` comparison in the file was checked:
- Lines 86/88/170 compare against `ptr::null()`: masking is the identity on 0, so no
  parity dependence.
- Line 180 is `assert_ne!(…, ptr::null())` on a real Vec buffer pointer: masking can only
  clear bit 0 and cannot make a real allocation null; not the same defect.
- All remaining pointer comparisons already use the masked `& !1` / pre-masked `even` form.
**No further instances of the identical parity defect exist in this file.** Nothing else
was changed.

## Tests (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
## private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-hkstringptr-testfix/target,
## rustup 1.99.1 toolchain PATH)
- `cargo test -p fo3_ui --lib`: **450 passed / 0 failed** (final committed state).
- hk_string_ptr module: **8 passed / 0 failed**, including the fixed
  `assign_returns_the_holder_itself`.
- Warnings: none in fo3_ui or hk_string_ptr.rs. (Pre-existing warnings in the untouched
  dependency crates fo3_bsa / fo3_esm remain, as before; zero warnings introduced.)

## Parity-independence evidence
A temporary probe test (run, then removed before commit — not in d0cbbbb) exercised the
real `HkStringPtr` with a deliberately **odd** assigned pointer (offset chosen into a
static buffer so the pointer's low bit is set, asserted odd in the probe):
- the pre-fix assertion form fails there: `holder.c_string() != raw` held (masked read
  differs from the raw odd pointer) — this is exactly the layout-dependent failure mode;
- the fixed form holds: `holder.c_string() as usize == raw as usize & !1`.
Algebraically the fixed assertion compares `stored & !1` (the documented read) against
`ptr & !1`, so the low bit of the literal's address cancels on both sides and parity can
no longer affect the outcome. Probe result: 1 passed / 0 failed.
