# S2-W2-IMGCONVERT-FIX1 lane status
- Lane: S2-W2-IMGCONVERT-FIX1 (two-site borrow fix). Worktree A:\Project\openfo3-s2-w30 (branch port/s2-w30), base e64824e verified (git log/status clean via PC SSH before edit).
- DONE 2026-12-05: commit **cfe59d4** (local only, no push), stacked on e64824e. Tree clean after commit.
- Change (only change): `crates/fo3_render/src/image_convert.rs`, in the palette-converter loop at the former lines 2356-2357 (the loop the verification lane S2-V-IMGCONVERT cited as `copy_levels_with_palette`; in the source this loop sits in `convert_mip_level`, which dispatches to `copy_levels_with_palette` as a helper — the two E0502 call sites are unique in the file and match the cited lines exactly):
  - Added before the mutable borrow: `let dest_width = dest.width(level);` and `let dest_height = dest.height(level);` (immediately after `let size = dest.size_in_bytes(level);`, before `dest.pixels.split_at_mut(...)`).
  - The `convert(...)` call now passes `dest_width` / `dest_height` instead of `dest.width(level)` / `dest.height(level)`.
  - Values and order of all other operations unchanged. Nothing else changed.
- Diff verified via `git diff` before commit: 1 file, 4 insertions, 2 deletions, exactly the hoist above. Added lines contain no decompiler identifiers (`dest_width`/`dest_height` are descriptive locals).
- No builds/tests run (per brief: a build/test-only re-run verifies; the S2-V-IMGCONVERT re-audit already PASSed and stands, scoped to this fix diff).
- Next: S2-V-IMGCONVERT re-run (build/test only) on cfe59d4.
