# S2-RA-SHADOWSCENE-FIX-LIGHTCOLOR status — VM independent re-audit (READ-ONLY)

- Lane: S2-RA-SHADOWSCENE-FIX-LIGHTCOLOR (VM only, read-only; no code edits, no ledger edits, no commits)
- Scope: commit a7794a5 on port/s2-w25 (worktree A:\Project\openfo3-s2-w25; parent = audited HEAD 51dd050cfc1da50dfbfec704657913e098949a75)
- Rows: ledger-G008 line 81 (VA 00ae50f0, shadow-scene ctor) and line 44 (VA 00ae1460, sun assignment)
- Prior proof: S2-RA-SHADOWSCENE-PEND proved every element exact EXCEPT default light colour: BSS NiColor at binary VA 0x108f450 is (0,0,0) at every read, port used [1.0,1.0,1.0]. Fix: DEFAULT_LIGHT_COLOR -> [0.0,0.0,0.0] + doc comment (1 file, +4/-3). Fix record: S2-SHADOWSCENE-FIX-LIGHTCOLOR-STATUS.md
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe — MD5 verified cca1519163124089e768cfe336c416a5 (matches brief)
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-shadowscene-fix/ (git-show.txt, diff.txt, use-sites.txt, shadow_scene_a7794a5.rs, ctor-disasm.txt, sun-disasm.txt)

## Audited identities
- Fix commit: a7794a54b8f4768afad1865d768cce6db819344b (short a7794a5), parent verified = 51dd050cfc1da50dfbfec704657913e098949a75 (git rev-parse a7794a5~1). HEAD of w25 worktree = a7794a5, tree clean at audit time.
- File: crates/fo3_render/src/shadow_scene.rs — blob before baed1cf34f627f264f0f0b310828714f70e9ec6d -> after a33a66e98e594d55648c1fdfaf5c868842c6f5a8. 1 file, 4 insertions / 3 deletions.

## 2. Diff exactness — PASS (exact)
git show a7794a5 = ONE hunk only (@@ -15,9 +15,10 @@, at the constant definition, lines 15-21):
- removed doc lines "its runtime value is set by static initialisation outside this unit" and `pub const DEFAULT_LIGHT_COLOR: [f32; 3] = [1.0, 1.0, 1.0];`
- added doc lines "that global lives in uninitialised storage and is never written, so it reads as zero on every use" and `pub const DEFAULT_LIGHT_COLOR: [f32; 3] = [0.0, 0.0, 0.0];`
Nothing else in the commit. Both functions (ctor `new()` and sun `set_sun_light`) are outside the hunk and therefore byte-untouched vs 51dd050 — their remaining elements, proven exact at 51dd050 by S2-RA-SHADOWSCENE-PEND, are unchanged.

## 3. Use sites — PASS (all resolve to corrected value, no surviving old copy)
git grep DEFAULT_LIGHT_COLOR at a7794a5 (whole tree) = exactly 5 hits, all in shadow_scene.rs:
- :21 definition = [0.0, 0.0, 0.0]
- :1824 ctor `new()`: default_light_data.ambient = DEFAULT_LIGHT_COLOR
- :1825 ctor `new()`: default_light_data.diffuse = DEFAULT_LIGHT_COLOR
- :1909 sun `set_sun_light` None branch: data.ambient = DEFAULT_LIGHT_COLOR
- :1910 sun `set_sun_light` None branch: data.diffuse = DEFAULT_LIGHT_COLOR
Context read confirms :1824-25 is the ctor's wrapped default light and :1909-10 is the None-branch fresh default directional light — exactly the two rows' paths. No other DEFAULT_LIGHT* symbol exists. git grep -F "1.0,1.0,1.0" at a7794a5 over the whole tree = no hits; grep of the full post-fix shadow_scene.rs for "[1.0" = no hits. LightData::new defaults ambient/diffuse to [0.0;3] (lines 230-231), consistent, not a competing [1,1,1] copy. No surviving copy of the old default on either row's path.

## 4. Independent BSS spot-proof — PASS (own verification, not inherited)
- MD5 of exe verified: cca1519163124089e768cfe336c416a5.
- PE section table parsed directly from the file (image base 0x400000): .data VA 0xf46000, raw size 0x126800 -> file-backed end VA 0x106c800; virtual size 0x23579c -> virtual end 0x117b79c. 0x108f450 lies at .data offset 0x149450, past raw size 0x126800 and inside virtual size -> BSS, loader-zeroed. Matches PEND's numbers exactly.
- Own objdump of the two functions:
  - ctor at 0xae50f0: loads at 0xae5384/0xae5390/0xae539c from 0x108f450/454/458 -> stored to object +0xc8/+0xcc/+0xd0 (first triple), and at 0xae53ae/0xae53c0/0xae53cc from 0x108f450/454/458 -> +0xd4/+0xd8/+0xdc (second triple). Exactly PEND's cited sites @0xae5384 + @0xae53ae (ambient and diffuse).
  - sun assignment at 0xae1460: loads at 0xae14ff/0xae150a/0xae1516 from 0x108f450/454/458 -> +0xc8/+0xcc/+0xd0, and at 0xae152f/0xae153b/0xae1547 -> +0xd4/+0xd8/+0xdc. Exactly PEND's cited sites @0xae14ff + @0xae152f.
  All references in both functions are loads (mov addr,%reg), none are stores to 0x108f450.
- Scope note: the "no writer anywhere in the binary" element is inherited from PEND's exhaustive xref sweep (141 refs, zero stores, zero lea, push-callees all readers) — this lane spot-verified the load-bearing facts it was tasked to (read sites + BSS location), it did not re-run the full-binary sweep. No other element is unproven.

## 5. Naming grep on the diff — PASS
grep of the full diff for FUN_ / DAT_ / Cls_ / GlobalObjectO2 / canon addresses (108f450, ae50f0, ae1460): none found in code or comments. (The VAs appear only in the commit subject line, which is not code/comments.) The new doc comment states the BSS fact in plain words with no address.

## Verdicts
- ledger-G008 line 81 (00ae50f0, ctor): **PASS** — all elements element-exact at 51dd050 (PEND) and byte-untouched by this commit except the shared constant; the one differing element (default light ambient+diffuse) now = canon (0,0,0) via DEFAULT_LIGHT_COLOR at :1824-1825.
- ledger-G008 line 44 (00ae1460, sun assignment): **PASS** — same: all other elements exact at 51dd050 and untouched; the None-branch default light ambient+diffuse now = canon (0,0,0) via DEFAULT_LIGHT_COLOR at :1909-1910.
- Unproven elements: none within scope (writer-exclusion inherited from PEND as noted in §4, not re-swept by design of this spot-audit).

- S2-RA-SHADOWSCENE-FIX-LIGHTCOLOR done (VM, read-only; no flips by this lane).
