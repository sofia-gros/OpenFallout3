# S2-W2-NISTREAM-FIX3 — fix the 1 remaining NISTREAM compile error (E0308, stream.rs:1132)

Lane: S2-W2-NISTREAM-FIX3 (implementation fix, code only; NO builds/tests
run in this lane — a CK re-run + scoped re-audit confirmation are
dispatched by the coordinator).
Worktree: A:\Project\openfo3-s2-w13, branch port/s2-w13.
Base: c7f8635ca71a472fe766afab9b690eec33691f35 (verified clean on the PC
before the edit; the scp'd stream.rs SHA-256 9F4DEA90… matched the
S2-RA-NISTREAM-R record for c7f8635 exactly).

## The error (from S2-CK-BATCH-A-STATUS.md, NISTREAM section)

Exactly 1 remaining error — the previously unlocated 6th S2-V-NISTREAM
error; the other 5 verifier errors are already fixed in c7f8635:

```
error[E0308]: mismatched types
    --> crates/fo3_nif/src/stream.rs:1132:53
1132 |             let object = self.top_level_objects.get(index).cloned();
     |                                                 ^^^^^ expected `usize`, found `u32`
note: method defined at stream.rs:387 — pub fn get(&self, index: usize)
```

## Site analysis (read before writing)

`save_top_level_objects` (stream.rs:1128–1135 at c7f8635):

```rust
let count = self.top_level_objects.size as u32;
self.output().write_u32(count);
for index in 0..count {
    let object = self.top_level_objects.get(index).cloned();   // line 1132
    self.write_object_link(object.as_ref());
}
```

- `top_level_objects` is a `LargeArray<SharedObject>` whose `size`
  field is `usize` (stream.rs:319). `count` is the `u32` wire copy of
  that size, written to the backing stream first; the loop then ranges
  over `0..count`, so `index` is `u32`, while `LargeArray::get` takes
  `usize` (stream.rs:387).
- The file's own established idiom for exactly this conversion at
  `.get(...)` call sites is `as usize`: stream.rs:1016 / 1026
  (`loaded_objects.get(link_id as usize)`), 1482
  (`fixed_strings.get(id as usize)`), 1547, 1648.

## The fix (purely mechanical, 1 line)

Commit **34c58c4bddb7555cea53701938673dfd9641294c** (stacked on c7f8635,
local only, no push). Exact diff:

```diff
--- a/crates/fo3_nif/src/stream.rs
+++ b/crates/fo3_nif/src/stream.rs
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

(1 file changed, 1 insertion / 1 deletion; line endings preserved —
git diff on the PC shows exactly this one line.)

## Why it is semantics-preserving (so the S2-RA-NISTREAM-R PASS stands)

- The change touches nothing the re-audit covered: no pipeline order,
  no callee body, no constant, no written value changes. The only
  edited expression is the index argument of one `.get` call inside
  `save_top_level_objects`.
- `u32 as usize` is a lossless widening on every target where `usize`
  is at least 32 bits: the numeric value of the index is identical for
  every iteration. The loop bound (`0..count`, the same `u32` count
  that is written to the stream), the iteration order (ascending), the
  object fetched at each step, and the `write_object_link` call that
  follows are all unchanged. Index meaning is unchanged: it remains
  the ordinal position in the top-level object list.
- Unlike the compiler's suggested `try_into().unwrap()`, the `as`
  cast introduces no panic path; it is also the form the same file
  already uses at its other `.get` sites (cited above).
- Naming: zero decompiler identifiers in the diff (the added line
  contains none; a whole-file grep for FUN_ / DAT_ / Cls_ / fnv_ /
  g_ui / GlobalObject also returns nothing).

## Not done (by design)

No builds or tests were run in this lane. Whether fo3_nif now compiles
clean and the nistream rows flip is for the coordinator's CK re-run +
scoped re-audit confirmation on 34c58c4. No execution-risk flag
interrupted this lane.
