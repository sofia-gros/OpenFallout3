# S2-W2-NICONTROLSEQ-FIX3 status — E0277 compile fix on w19 NICONTROLSEQ stack

Lane: S2-W2-NICONTROLSEQ-FIX3 (implementation fix lane, code only;
NO project builds/tests run in this lane — a CK re-run is dispatched
by the coordinator).
Worktree: A:\Project\openfo3-s2-w19, branch port/s2-w19.
Base: d803021277b9627dbf32f4d6882048144987d7f7 (verified on PC:
`git rev-parse HEAD` = d803021…, branch port/s2-w19, tree clean
before the edit).
Crate / file: fo3_render, crates/fo3_render/src/controller_sequence.rs.

State: **DONE 2026-12-05 — fix committed locally, commit
0e2fde92150a62a51bc1a4a2ebd1c6647d37afa1** (stacked on d803021;
identity sofia-gros <sofiagros4@gmail.com>; local commit only,
no push). PC `git status --porcelain` empty after the commit.

## The recorded error (from S2-CK-NICONTROLSEQ-STATUS.md)

```
error[E0277]: the size for values of type `Self` cannot be known at compilation time
  --> crates/fo3_render/src/controller_sequence.rs:90:9
90 |         self
   |         ^^^^ doesn't have a size known at compile-time
   = note: required for the cast from `&Self` to `&(dyn std::any::Any + 'static)`
help: consider further restricting `Self`
89 |     fn as_any(&self) -> &dyn Any where Self: Sized {
```

Site verified against the actual code before editing: trait
`RefCounted: Any` (line 62), default method at lines 89–91:

```rust
    /// Any としての参照（ダウンキャスト用）。
    fn as_any(&self) -> &dyn Any {
        self
    }
```

## Audit of implementors and callers (whole file, before editing)

- Implementors of `RefCounted` in the file (7): GenericObject (137),
  InterpolatorObject (176), ControllerObject (250),
  BlendInterpolatorObject (333), TextKeyData (384), AnimNote (422),
  ControllerSequence (2064). **None of them overrides `as_any`** —
  the trait default is the only implementation.
- Callers of `as_any` in the file (2, and a grep over the whole
  crate tree in the CK scratch extraction found no others):
  - line 187, `InterpolatorObject::is_same_as`:
    `other.as_any().downcast_ref::<InterpolatorObject>()`
  - line 261, `ControllerObject::is_same_as`:
    `other.as_any().downcast_ref::<ControllerObject>()`
  In both, the receiver `other` is a `&dyn RefCounted` trait object.

## Why the sizedness bound alone is NOT sufficient

The brief's expected shape (add `where Self: Sized` to the default
method) fixes the recorded error at line 89–90, but a method with a
`Self: Sized` bound **cannot be invoked on a trait object**, so the
bound alone would turn the two call sites above into new compile
errors ("the `as_any` method cannot be invoked on a trait object").
This was verified with a minimal standalone Rust language probe
(rustc 1.99.1, VM scratch, not a project build/test): the bound-only
shape fails exactly at `&dyn RefCounted` receivers; the combined
shape below compiles and runs with identical downcast results
(same-type → match, different-type → no match).

## The fix (exact diff, +3/−3, 1 file)

```diff
@@ -86,7 +86,7 @@ pub trait RefCounted: Any {
         self.object_id() == other.object_id()
     }
     /// Any としての参照（ダウンキャスト用）。
-    fn as_any(&self) -> &dyn Any {
+    fn as_any(&self) -> &dyn Any where Self: Sized {
         self
     }
     /// クローン処理のフック（原典の ProcessClone 呼び出し点）。
@@ -184,7 +184,7 @@ impl RefCounted for InterpolatorObject {
         self.destroyed.set(true);
     }
     fn is_same_as(&self, other: &dyn RefCounted) -> bool {
-        if let Some(other) = other.as_any().downcast_ref::<InterpolatorObject>() {
+        if let Some(other) = (other as &dyn Any).downcast_ref::<InterpolatorObject>() {
             self.content_key == other.content_key
         } else {
             false
@@ -258,7 +258,7 @@ impl RefCounted for ControllerObject {
         self.destroyed.set(true);
     }
     fn is_same_as(&self, other: &dyn RefCounted) -> bool {
-        if let Some(other) = other.as_any().downcast_ref::<ControllerObject>() {
+        if let Some(other) = (other as &dyn Any).downcast_ref::<ControllerObject>() {
             self.content_key == other.content_key
         } else {
             false
```

(Diff as shown by `git diff` on the PC worktree before committing,
and reproduced identically by a line-ending-normalised diff against
the CK scratch tree at d803021.)

## Why this is behaviour-preserving

- The default body is unchanged (`self`); the bound only restricts
  the default method to sized (concrete) receivers, which is the
  only way it was ever instantiated: all 7 implementors are concrete
  sized structs, and no code outside this file calls `as_any`.
- The two changed call sites previously obtained, via the default
  method, the receiver's `&dyn Any` carrying its concrete type.
  `(other as &dyn Any)` is a supertrait upcast (`RefCounted: Any`)
  that produces exactly the same `&dyn Any` — same concrete type,
  same reference — so `downcast_ref::<InterpolatorObject>()` /
  `downcast_ref::<ControllerObject>()` return the identical
  `Some`/`None` results, and the `content_key` comparisons in both
  `is_same_as` overrides are untouched.
- No canon-mapped element is touched: no function body logic,
  constant, field, condition, or call order changes. The changed
  lines are the trait plumbing only. `as_any` remains available and
  unchanged for concrete receivers.
- Naming: grep of the diff's added lines for decompiler identifiers
  (FUN_…, DAT_…, Cls_…, GlobalObjectO2…, ??__E…) = zero matches.

## Not done in this lane (by design)

- No project build/test was run. The coordinator's CK re-run
  (`cargo check -p fo3_render --all-targets` on the new HEAD
  0e2fde9) is the compile verdict for this fix.
- The FIX2 caveat (in-file unit tests never run on the new ctor
  defaults) is unaffected by this change and remains for the PC
  batch, exactly as recorded in S2-CK-NICONTROLSEQ-STATUS.md.
- Row 008aee80's default-duration item (FIX4 scope, per the
  coordinator note on S2-RA-NICONTROLSEQ-R2) is untouched.

Scratch: ~/workspace/openfallout3/step2-scratch-fix3-nicontrolseq/
(edited file copy + the language-semantics probe source).
