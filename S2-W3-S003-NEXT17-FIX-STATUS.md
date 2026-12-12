# S2-W3-S003-NEXT17-FIX lane status — COMPLETE

- Task: fix the one RA-rejected row of NEXT17 — 0044e680 dual sound resolve source-fetch placement in crates/fo3_esm/src/actor_flags.rs (w01, branch port/s2-w01). Scope held: ONLY the e680 function + its tests.
- OWNER PRE-AUTHORIZATION: git, builds and tests on this project's own worktrees via the PC SSH helper pre-authorized, including reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. Key material off-limits; scp options inline and quoted throughout. No tool result was flagged.

## Base
- NEXT18 landed during polling: base = **3d9753bd433bd525d830b89be1387a9ed5874f91** (S003 NEXT18, parent be6681f) on port/s2-w01; HEAD + clean tree verified on PC before editing.
- NOTE: NEXT18's status file carries no final report / suite counts (it ends at binary arbitration), so the baseline was measured directly by this lane (below) rather than taken from NEXT18's report.

## The fix (canon: RA binary re-derivation 0x0044e686–0x0044e6a4; ledger trace and f3_decomp agree)
In `DualSoundComponent::resolve` — the owner file source is now computed AT ENTRY, gated only on owner presence:
- Before:
  ```rust
  let mut source = 0;
  if self.pickup_sound != 0 {
      source = host.owner_source(owner);
      let mut form_id = self.pickup_sound;
      ...
  ```
- After:
  ```rust
  let source = if owner.is_some() {
      host.owner_source(owner)
  } else {
      0
  };
  if self.pickup_sound != 0 {
      let mut form_id = self.pickup_sound;
      ...
  ```
- The putdown path already reused `source`; it now receives the owner's real source even when pickup == 0. Doc comment on `resolve` updated to state the entry fetch. All other e680 elements untouched (RA-verified byte-exact).
- Installed file SHA-256 ff604bc06a6e8d6b2bad679f5589306436d8e3911ea1cd77309ba543142b4e60 — PC certutil hash matched the VM staging copy before commit; diff = 1 file, 44 insertions / 11 deletions.

## Corrected test (expectations FROM CANON, never from the buggy code)
- NEW test `dual_sound_resolve_zero_first_with_owner_uses_owner_source`: pickup == 0, putdown == 0x200, owner = Some(0x77). Canon (fetch at entry gated on owner presence) => source getter called exactly once with Some(0x77), and the putdown fixup receives the owner's source 0x5eed (the buggy code passed 0). Asserts source_calls == [Some(0x77)], fixup_sources == [0x5eed], lookups == [0x201], and the named-owner putdown report for the fixed-up ID.
- Existing test `dual_sound_resolve_unknown_owner_and_zero_first` (owner = None): assertions unchanged (canon and old code coincide there — no owner means source 0 and no getter call), but its comment was corrected: it previously claimed the source is unfetched *because the first field is zero*; the canon reason is the absent owner.
- Existing test `dual_sound_resolve_reports_named_owner` unchanged and still passes (fetch once, both fixups on the owner's source).

## VM full-suite counts (git-archive route, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dirs, cargo/rustc 1.99.1)
- Baseline at base 3d9753b (measured by this lane): lib **172 passed / 0 failed**; integration 9+1+6+8+5+6+2 = 37 passed / 0 failed; doc-tests 0. Total 209 passed / 0 failed.
- After fix at 1e5326c: lib **173 passed / 0 failed** (baseline + exactly the 1 new test; all three dual_sound tests ok by name); integration 9+1+6+8+5+6+2 = 37 passed / 0 failed; doc-tests 0. Total 210 passed / 0 failed. Like-for-like multiset match.

## Commit
- **1e5326ca55e5f505ad8014971f972ec9acf22f94** on port/s2-w01 (parent 3d9753b), local only, no push: "S003 NEXT17 fix: fetch dual sound owner source at resolve entry (0044e680)". Clean tree after commit.
- HARDENING honoured: a PC cargo.exe (PID 22012, BATCH-NEXT17 build) was running against the tree when first checked; the commit waited until cargo/rustc had exited, and HEAD/status were re-verified clean immediately before committing.
- NO ledger flip: 0044e680 flips only after a scoped RA of this fix + its own batch evidence.
