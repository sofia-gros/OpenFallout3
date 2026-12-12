# S2-W2-IMAGESPACE-FIX1 STATUS

Lane: S2-W2-IMAGESPACE-FIX1 (fix lane, one-line compile fix — no builds/tests
per brief; the build/test re-run follows separately, and the S2-V-IMAGESPACE
re-audit already PASSed and stands).
Worktree: A:\Project\openfo3-s2-w20 (branch port/s2-w20), stacked on 81fc12f.
Spec: S2-V-IMAGESPACE-STATUS.md (E0204 at
crates/fo3_render/src/image_space_manager.rs:307).

State: **COMPLETE — committed locally, no push, no builds/tests.**

## Copy-reliance check (done BEFORE the change)

Grepped the whole fo3_render crate for `DepthOfFieldEffectParams` and for
the holding field `depth_of_field_effect`:

- Type-name occurrences: definition (line 307), `impl Default` (319),
  inherent `impl` (334), the field declaration
  `pub depth_of_field_effect: DepthOfFieldEffectParams` (899),
  construction via `DepthOfFieldEffectParams::default()` (966), and the
  lib.rs re-export (lib.rs:49). No other use sites.
- Field occurrences: only in-place field access and method calls on
  `self.depth_of_field_effect` (set_strength / set_distance / set_range /
  mask_constant assignment / set_mode / select_object_mode_channels /
  select_default_mode_channels at lines 1446–1454). The similarly named
  scalar fields (depth_of_field_effect_strength/distance/range) are f32s,
  unrelated.
- **Result: NO use site relies on `DepthOfFieldEffectParams` being `Copy`**
  (no by-value assignment, pass, or return of the struct anywhere in the
  crate). The change was applied without touching any call site.

## Change

Commit: **16ae7d7** — "STEP2 imagespacemanager fix: drop Copy from
DepthOfFieldEffectParams derive (E0204, holds Vec-backed BoolArray)"
(1 file, 1 insertion, 1 deletion).

- `crates/fo3_render/src/image_space_manager.rs` line 306:
  `#[derive(Clone, Copy, Debug)]` → `#[derive(Clone, Debug)]`
  (`Clone` kept, `Debug` kept). Nothing else changed — verified by
  `git diff` before commit: exactly that one line.

## Notes

- Editing method: ASCII-only PowerShell scripts staged at
  A:\Project\openfo3-re\staging\{inspect-imagespace,inspect-uses,fix-imagespace}.ps1
  (exact-match, count-checked replacement); scratch copies kept in
  ~/workspace/openfallout3/step2-scratch-imagespace-fix1/.
- Git status after commit: clean. Local commit only, NO push.
- Next step (coordinator): build/test-only re-run of S2-V-IMAGESPACE
  (cargo check/test -p fo3_render on w20 @ 16ae7d7); rows flip on that
  PASS — the re-audit need not repeat.
- STEP2-STATUS.md per-file state section updated with one line.
