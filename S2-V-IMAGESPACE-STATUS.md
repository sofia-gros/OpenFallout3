# S2-V-IMAGESPACE STATUS — verification of S2-W2-IMAGESPACE (w20)

- Target: commit 81fc12f on A:\Project\openfo3-s2-w20 (branch port/s2-w20)
- Canon file: src/bsshader/imagespacemanager.cpp (ledger-G008: 13 divergent +
  37 missing = 50 rows in scope; 9 further rows are modernization-layer and
  out of scope) + 1 data row (compiled-in defaults, global 011ff940)
- Port: crates/fo3_render/src/image_space_manager.rs (new, 1839 lines) +
  crates/fo3_render/src/lib.rs registration. Diff scope confirmed: those
  2 files only.

## Verdict: NOT flipped — re-audit PASS, scoped build FAIL

### Independent element re-audit (vs f3_decomp imagespacemanager.cpp read in
full + ledger-G008 traces + types-header field offsets): PASS, all 50 rows
+ the defaults data row

- Defaults data row: write_compiled_in_defaults reproduces every canon
  assignment in canon order (first[0]=0.5, [1]=7, [3..5]=1, [6]=2.25,
  [7]=0.225, [8]=1, [9]=[10]=0, [11]=[12]=1.5, [13]=1, [2]=1 written last;
  second 0.03/0.7/0.2 with [2] before [1]; third 0.5/0.5/0.02; fourth
  [3]=2.5 then 0.21/0.5/0.78; colour set in canon order) and first[14] is
  never written, exactly as canon.
- Accumulation core: BeginParamModifiers seeding (alpha = blended
  colour[7], rgb = colour[4..6] x alpha) and zeroing order/fields match;
  the memset covers both modifier blocks (canon array is [2], 304 bytes).
  Tint/fade: max-alpha track, in-place premultiply, add — exact. Weather
  tint/fade: plain component add — exact.
- Blur shells verified against header offsets: raise-highest -> field at
  0x25c = double-vision strength; weather blur add -> 0x260; raise-blur ->
  0x2f0 menu-background blend value; add-blur -> 0x2f4 blend target;
  raise weather double-vision -> 0x264; add double-vision -> 0x268
  additional value. All match.
- Radial-blur setter (store-all only when strength exceeds) and DOF setter
  (mode > 2 -> object flag + mode -= 3; crossed storage mask <- distance,
  distance <- range, range <- mask) exact. Weather DOF (blend flag cleared,
  adds, unreduced target mode) exact.
- Weather blend (the large Derived body): per-word fold multiply-by-block0
  then add-block1 over first(15)/second(3)/colour(12) with the canon
  `x -= (x - folded)` write-back; then partial-render/fade alpha publish,
  weather blur -> double-vision raise, additional -> weather double-vision
  raise, weather radial-blur full copy on raise, DOF raise with range
  forced to 0.0 (canon quirk, reproduced), motion-blur raise from blend
  target. Exact.
- Finalize: normalise tint/fade by alpha when > 0, restore alpha from the
  tracked maxima, write colour words 4..7 / 8..11, publish both
  double-vision globals, push radial-blur / DOF (SetDistance receives the
  mask-constant field, SetRange the distance field, mask constant receives
  the range field — canon crossing preserved) / depth-radial-blur /
  motion-blur params in canon order. Exact.
- Parameter operation (divergent row): mode -> word mapping matches canon
  byte offsets (mode 0 -> +0x50 = second set, mode 1 -> +0x14 = first set,
  mode 3 -> +0x78 = colour set, relative to the block at +0x14); fold loop
  (t reset per iteration, multiply then add) and
  `word = word - (word - t) * weight` exact. One disclosed modelling
  difference: canon dereferences a null pointer for other modes (UB);
  the port returns without writing. No valid-mode behaviour differs.
- Projection: w sign/abs, inverse-w, in-range-or-not-behind condition,
  z += radius re-projection, radius = 0.5 * projected distance capped at
  0.5, behind+outside fallback radius 0.3, viewport mapping, y-flip,
  0..1 clamps, behind-camera x snap to 0/1 — exact. Camera distance pair
  stores the same length twice — exact. Projected radial-blur wrapper:
  the canon stack aliasing (&a5+1 == the slot the projection writes the
  radius into) confirms the port's reading (start/down-start each raised
  by the projected radius) — exact. Distance effect forwards the computed
  distance as both DOF bounds with duration as mask constant — exact.
- Support bodies: header endian swap (15 / 3 / 3 / skip 4 / 12 / last)
  exact; bool-array SetAt counting exact; reset-modifier-pair (block0 = 1,
  block1 = 0 over first/second/colour, third/fourth untouched) exact
  against the offset arithmetic; priority request (strict >, all fields
  stored) exact; DOF/DRB effect setters incl. SetDistance
  radius = max(range, distance) near/far derivation and mode weights
  (a: modes 0/1, b: modes 0/2) exact; mode-channel selections
  (default T,T,T,F / object T,T,F,T) exact; cached-entry clear (companion
  first, per-entry release, remove-all only when non-empty) exact;
  base-block load (source at +0xb0 first, then +0xac, else compiled-in
  defaults; both double-vision globals zeroed on every path) exact;
  effect setup / is-active / shutdown-all / end-of-frame scan exact;
  partial-screen geometry parameters (width x2, height x-2, texcoords =
  raw width/height, name "Interface Effect Partial Screen Trishape")
  exact; shader-object texture-array sizes 5 / 2 / 4 exact; small global
  setters (depth channel pair, feature flag) exact; one-time init state
  (tint (0,0,0,0.3), rect u 0..1 / v 1..0, current texture cleared) exact.
- Boundary spot-checks (2 of the lane's substrate claims):
  1. D3D render-state writes — CONFIRMED substrate: the canon scan-pass
     body only obtains the current D3D render-state group and writes
     states (0x34,1), (0x38,7), (0x39,0x80), (0x37,1); no game-visible
     state or math. The port models exactly those state values, with the
     lazy group creation re-checked before each write as in canon.
  2. TLS — CONFIRMED substrate: the 0x27 context guards in the
     parameter-operation and weather-blend bodies (and the init body's
     TLS alloc-state guard) only save/set/restore an allocator/thread
     context value around pure math; no game-visible state. The port
     drops the guard and keeps the math, as the lane recorded.
- Naming: `git show` diff greps clean — no FUN_/DAT_/Cls_ or other
  decompiler identifiers in the new file or the lib.rs registration
  (code or comments).

### Scoped build+test (PC, windowless): FAIL

- Disk before build: A: 120.71 GB free / C: 32.65 GB free (floor 30 GB OK).
- CARGO_TARGET_DIR=A:\tmp\s2t-w20 (private), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- `cargo check -p fo3_render`: CHECK_EXIT=101 — one error:
  E0204 at crates/fo3_render/src/image_space_manager.rs:307 —
  `DepthOfFieldEffectParams` derives `Copy` but contains `BoolArray`
  (which owns a Vec), so `Copy` cannot be implemented.
- `cargo test -p fo3_render`: TEST_EXIT=101 — same E0204 compile error;
  0 tests ran.

### Disposition

- Rows stay divergent/missing (NOT flipped to verified-PASS in
  STEP2-STATUS.md). The re-audit half is fully PASS, so a fix lane only
  needs the one-line derive correction (drop `Copy` from
  DepthOfFieldEffectParams — it is the only Copy-derived struct holding
  the Vec-backed BoolArray) plus a build/test re-run of this lane.
- S2-V-IMAGESPACE done; verification slot released.
