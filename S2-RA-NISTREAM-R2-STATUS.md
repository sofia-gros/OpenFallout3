# S2-RA-NISTREAM-R2 — scoped re-audit confirmation of NISTREAM-FIX3 (34c58c4) — CONFIRMED

Lane: S2-RA-NISTREAM-R2 (VM, re-audit only; NO builds/tests run, no
flips — per assignment). Target: worktree A:\Project\openfo3-s2-w13 @
**34c58c4bddb7555cea53701938673dfd9641294c**, crate fo3_nif.
Question: does the one-line FIX3 change preserve every element covered
by the S2-RA-NISTREAM-R PASS at the previous HEAD c7f8635
(S2-RA-NISTREAM-R-STATUS.md: D1 load pipeline, D2 save pipeline, the 5
compile-error fixes, naming)?

## Verdict: CONFIRMED — the S2-RA-NISTREAM-R PASS stands for 34c58c4

## Evidence (independent, not taken from the fix lane's record)

Sources used, cited per the assignment:
1. PC read-only git via ssh-pc.sh on A:\Project\openfo3-s2-w13:
   - HEAD = 34c58c4bddb7555cea53701938673dfd9641294c, tree clean
     (`git status --porcelain` empty).
   - `git show --format=%H%n%P 34c58c4` — parent is exactly
     c7f8635ca71a472fe766afab9b690eec33691f35 (the PASS HEAD).
   - `git diff --name-only c7f8635 34c58c4` = exactly one file:
     crates/fo3_nif/src/stream.rs.
   - `git diff c7f8635 34c58c4` = 1 file, 1 insertion / 1 deletion,
     the single hunk at stream.rs:1129–1135 (see below).
2. The fix lane's staged copy
   (~/workspace/openfallout3/step2-scratch-nistream-fix3/stream.rs,
   SHA-256 20d6758ca5a466e2f884f73800eb9e9510070ef9759cdbab368d89adb3a4264f)
   diffed on the VM against the FIX2 staged copy
   (step2-scratch-nistream-fix2/stream.rs, SHA-256
   9f4dea90f0846e6469c4ebf619aa0f7b7c012428d16165a451c3825dae088d51 —
   the hash the S2-RA-NISTREAM-R record itself verified for c7f8635):
   the staged diff is byte-for-byte the same single hunk as the PC
   git diff. Both routes agree; the change at the new HEAD is exactly
   the recorded one.

## The change (exactly the recorded one-line change)

```diff
@@ -1129,7 +1129,7 @@ impl NifStream {
         let count = self.top_level_objects.size as u32;
         self.output().write_u32(count);
         for index in 0..count {
-            let object = self.top_level_objects.get(index).cloned();
+            let object = self.top_level_objects.get(index as usize).cloned();
             self.write_object_link(object.as_ref());
         }
     }
```

This matches the diff recorded in S2-W2-NISTREAM-FIX3-STATUS.md
character-for-character (same file, same hunk context, same
removed/added lines).

## Preservation checks

- **Index values unchanged**: the only edited expression is the index
  argument of one `LargeArray::get` call in `save_top_level_objects`.
  `index` is the `u32` loop variable; `u32 as usize` is a lossless
  widening on every target where `usize` is at least 32 bits, so the
  numeric index is identical at every iteration. Verified in the new
  file: `LargeArray::get` takes `index: usize` (stream.rs:387) and
  `top_level_objects.size` is `usize` (stream.rs:319) — the cast is
  exactly the conversion the callee requires, and it is the file's
  established `.get(...)` idiom.
- **Index meaning / order unchanged**: `index` remains the ordinal
  position in the top-level object list; the loop still runs
  ascending over the same range.
- **Loop bound unchanged**: `for index in 0..count` is untouched, and
  `count` is still `self.top_level_objects.size as u32`, still written
  to the backing stream first via `self.output().write_u32(count)` on
  the line above the loop (context lines verified identical in the
  new file, stream.rs:1128–1135).
- **Call sequence unchanged**: per iteration, still
  `top_level_objects.get(...).cloned()` followed by
  `self.write_object_link(object.as_ref())` — same callee, same
  `.cloned()`, same following call, no added/removed/reordered calls.
  The cast introduces no panic path (unlike `try_into().unwrap()`).
- **Nothing else changed**: the c7f8635..34c58c4 diff contains no
  other file and no other hunk, so every element the
  S2-RA-NISTREAM-R PASS covered — D1 (load pipeline /
  clear_top_level_objects), D2 (save pipeline order incl. write_data
  and the final save_objects clear; `save_top_level_objects` itself
  sits in that pipeline with its body semantics preserved per above),
  and the 5 compile-error fixes (Rc::as_ptr identity keys ×2,
  read_len hoist, write_header hoists ×2) — is byte-identical at the
  new HEAD to what was audited.
- **Naming**: grep of the diff's added line for
  FUN_ / DAT_ / Cls_ / fnv_ / g_ui / GlobalObject = zero matches; the
  same grep over the whole new stream.rs = zero matches.

## Caveat (unchanged from the PASS record, not a discrepancy)

This lane ran no builds/tests by assignment. That FIX3 resolves the
E0308 at stream.rs:1132 (the 6th error, located by S2-CK-BATCH-A) is
type-evident from the callee signature, but whether fo3_nif compiles
clean and the nistream rows flip still rests on the coordinator's CK
re-run / batch build-test on 34c58c4. No rows were flipped by this
lane. No execution-risk flag interrupted this lane.
