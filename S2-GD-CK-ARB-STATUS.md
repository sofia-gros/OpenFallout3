# S2-GD-CK-ARB STATUS — arbitration: hk_string_ptr failures at 9d56345
Started: 2026-12-06 07:29 JST (subagent)
Snapshot: 9d563450baa2167eb971a8fde6c154924dc498d4, base 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c
Scratch: ~/workspace/openfallout3/step2-scratch-gd-ck-arb/ (logs: base-hk.log, base-full.log, tip-hk-repeat1.log, tip-hk-repeat2.log)
Status: COMPLETE

## VERDICT: (a) PRE-EXISTING ENVIRONMENT-SENSITIVE — NOT a G-D regression
The same two tests fail identically at the BASE commit in the VM environment; the G-D delta touches nothing that can affect hk_string_ptr; the suite is green on PC (237/0, two independent runs per CK-GD facts).

## 1. Assertion-mechanism analysis (hk_string_ptr.rs, identical at base and tip)
Implementation:
- `assign(text)` stores the pointer exactly: `self.stored = text`.
- `c_string()` reads back WITH the flag bit removed: `(self.stored as usize & !1) as *const u8`.
So `c_string() == p` holds **iff p is even**. There is no other way for these tests to pass or fail.

Failing tests:
- `assign_stores_the_exact_pointer` (:96): `let text = b"bone_name\0"; holder.assign(text.as_ptr()); assert_eq!(holder.c_string(), text.as_ptr());` — asserts the UNMASKED round-trip.
- `reassign_replaces_the_stored_pointer` (:142, the FIRST-pointer assert): same unmasked assertion for `b"first\0"`.

Why the result is environment-dependent:
- A byte-string literal `b"...\0"` is `&[u8; N]` with alignment **1**. Rust/LLVM give no even-alignment guarantee; its address parity is decided by static (.rodata) placement — linker, target format (ELF vs PE), and the exact set/order of statics in the binary.
- On the VM (Linux/ELF) build those two literals land at ODD addresses, so the (by-design) flag mask clears the low bit and the read-back is exactly 1 less: every observed failure is left=even, right=odd, diff exactly 1 (tip: …e90/…e91 and …1f6/…1f7; base: …ade/…adf and …ef6/…ef7).
- On the PC (Windows/PE) build the same literals happen to land at even addresses, so the mask is a no-op and the tests pass (237/0, two independent PC runs).
- Internal proof it is placement, not logic: the sibling test `assign_returns_the_holder_itself` makes the same unmasked assertion for `b"abc\0"` and PASSES on the VM (that literal happened to be even), while `flag_bit_is_masked_on_read` and `copy_assign_stores_the_masked_pointer` — which correctly pre-mask with `& !1` before asserting — pass in both environments. If assign/c_string logic were broken, the masked tests and the even-literal test would fail too.
- Conclusion: the two tests encode a false assumption (unmasked round-trip of an alignment-1 pointer through a flag-masking read). They are buggy/environment-sensitive tests, pre-existing; the implementation behaves exactly as its documented canon semantics (flag in low bit, masked on read).

## 2. Ancestry / delta verification (PC, A:\Project\openfo3-s2-w112, windowless SSH)
- `git merge-base --is-ancestor 6a0fa42 9d56345` → exit 0; rev-list count in range = exactly **2 commits** (9edef18 GEN-THUNK G-D, 9d56345 GD3_SPECIAL vtable fix).
- `git diff --stat 6a0fa42..9d56345`: ONLY `crates/fo3_ui/src/exit_cleanup_thunks.rs` (+1382) and `crates/fo3_ui/src/lib.rs` (+1). Nothing else.
- hk_string_ptr.rs blob is IDENTICAL at both commits: `a2fd31181af451add73223c97716b390cc216bca`. On the VM the extracted file SHA-256 is also identical base vs tip: b35fa59ef4c7ba8741629b43c56ed56dc34ef8fda7bf91e84a72e02785ddcaaa.

## 3. Baseline measurement — BASE 6a0fa42 on the VM
- Archive: `git archive --format=tar` on PC → A:\tmp\s2-gd-ck-arb-base-6a0fa42.tar; PC SHA-256 52385A6CE7BA5F0F5EE40C43B568C41FB11AFA5C6AFF7B0C688A3B74692F6461, size 17,459,200; VM SHA-256 52385a6ce7ba5f0f5ee40c43b568c41fb11afa5c6aff7b0c688a3b74692f6461, size 17,459,200 — MATCH. Extracted files 475 == PC `git ls-tree -r` count 475. All mtimes reset (touch).
- Run conditions: rustc/cargo 1.99.1 (toolchain bin), `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-gd-ck-arb/target-base.
- Filtered: `cargo test -p fo3_ui hk_string_ptr` → exit 101, **6 passed / 2 failed** — the SAME two tests, same lines (:96, :142), same off-by-one (left …ade / right …adf; left …ef6 / right …ef7). (base-hk.log)
- Full: `cargo test -p fo3_ui` → exit 101, **218 passed / 2 failed / 220 total**. (base-full.log)
- Arithmetic vs tip on VM (232/2/234): 220 + 14 = 234 and 218 + 14 = 232 — the delta is exactly the 14 new exit_cleanup_thunks tests, all passing. Failure set is unchanged: {assign_stores_the_exact_pointer, reassign_replaces_the_stored_pointer} at both commits.

## 4. Repeatability — TIP 9d56345 on the VM (two additional fresh-process runs by this lane)
- Run 1: 6 passed / 2 failed, left/right …be90/…be91 and …a1f6/…a1f7. (tip-hk-repeat1.log)
- Run 2: 6 passed / 2 failed, left/right …0e90/…0e91 and …f1f6/…f1f7. (tip-hk-repeat2.log)
- Deterministic in this environment: ASLR changes only the high bits; the low bits (…e90/…e91, …1f6/…1f7) are identical across every tip run including CK-GD's original two runs, because the load base is page-aligned and the literals' .rodata offsets are fixed per binary. It is a stable placement property of the Linux build, not flakiness and not a heisenbug.

## 5. Bottom line
- CK-GD's FAIL was correct under its exact-count protocol (237/0 required, VM measured 232/2), but the 2 failures are **pre-existing, environment-sensitive test defects** in hk_string_ptr.rs, present and failing identically at base 6a0fa42 on Linux, and passing on Windows where the literals are even-aligned by placement.
- The G-D change (9edef18 + 9d56345) introduces **no regression**: hk_string_ptr.rs is byte-identical, the delta touches only exit_cleanup_thunks.rs + one lib.rs line, and all 14 new tests pass.
- Recommended follow-up (NOT done here — no port code edited by this lane): fix the two tests the same way the passing masked tests already do — assert against `text.as_ptr() as usize & !1`, or use an explicitly even-aligned fixture — in a separate lane; until then, VM-side exact-count gates for fo3_ui will keep tripping on these two tests while PC gates stay green.
