# S2-W3-S003-NEXT12-FIX status

Lane: fix 0045d9e0 + 0045da70 in crates/fo3_esm/src/animation_state.rs
Worktree: PC A:\Project\openfo3-s2-w01, branch port/s2-w01, base 428cfaea3cd4bbd06d0a8a119070c539f69dca73
Started: 2026-12-05 05:50 JST

## Plan
- Verify current file / the two functions on PC, check helper sharing (blast radius).
- Verify canon disassembly reasoning myself (prefix comparison bounds the read).
- Edit only the byte-read element in the two rows: `.get(length).copied().unwrap_or(0)`.
- Diff-review staged script, commit locally on PC, verify blob IDs vs VM originals.
- VM cargo check via git archive route. No PC builds/tests. No ledger flips. No pushes.

## Progress
- Read RA status: divergence proven, fix shape prescribed.
- PC inspection: HEAD = 428cfaea3cd4bbd06d0a8a119070c539f69dca73, branch port/s2-w01, clean tree. PC SHA-256 of animation_state.rs matches the VM copy byte-for-byte (bce6e02f...).
- Own disassembly verification (objdump of VM Fallout3.exe, saved in scratch disasm-d9e0.txt / disasm-da70.txt):
  - 0045d9e0: strlen loop over string at 0xdbe198; .rdata bytes at 0xdbe198 = "a:\0" (own PE read). Per entry: null text skipped, _strnicmp(text, "a:", length) == 0 gate at 0x45da35/3d, then at 0x45da57 `movsbl (%esi,%ecx,1),%edx` — UNCONDITIONAL read of text[length] — then tolower call. No bounds check between the compare and the read.
  - 0045da70: *timeOut = 0.0 first; sequence at +0xe0+index*4; duration +0x3c; table +0x20; length = strlen(supplied prefix); per key: _strnicmp == 0 gate, then time >= duration gate, then *timeOut written, then at 0x45db32 `movsbl (%edi,%edx,1),%eax` — UNCONDITIONAL read of name[length] — then tolower call.
- Blast radius: the two indexing sites (lines 332, 417 of the base file) are the ONLY uses of direct `[length]` indexing in the file. The shared helpers `prefix_matches_case_insensitive` and `lower_of_signed_byte` are called ONLY from these two functions (grep: call sites at 331/332 and 411/417 only) — no flipped row uses them. The fix edits the two call-site expressions inline and touches no helper, so flipped rows' behaviour provably cannot change.

## Input-coverage reasoning (why `.get(length).copied().unwrap_or(0)` covers every input)
The read is reached only when the prefix comparison succeeded over `length = strlen(prefix)` bytes.
- Text/name LONGER than prefix: index `length` is in bounds; `.get(length)` returns the same byte the old indexing returned, and canon reads that same real byte. Identical.
- Text/name EXACTLY equal to prefix (length == text length): canon's byte at [length] is the C string's NUL terminator, so canon returns tolower(0) = 0. `.get(length)` returns None -> unwrap_or(0) -> lower_of_signed_byte(0) = 0. Identical (this was the panic case).
- Text/name SHORTER than prefix: UNREACHABLE at the read, in both. Canon: _strnicmp compares up to `length` bytes; at the first position past the short string's end its byte is 0 (its terminator), while the prefix byte at that position is non-zero (every prefix byte in [0, length) is non-zero by definition of strlen), and case-folding a non-zero byte never yields 0, so _strnicmp != 0 and the read is never executed. Port: `prefix_matches_case_insensitive` returns false when text.len() < length (explicit guard), so the read is never executed. Identical.
- Empty prefix: both rows return 0 before the loop (canon: strlen == 0 -> early return; port: `length == 0` check). Identical.
Therefore `.get(length).copied().unwrap_or(0)` differs from the old indexing on exactly the one reachable divergent input (exact-equal) and there yields canon's exact result; on all other reachable inputs it is byte-identical to the old code.

## Diff (exactly 2 lines, both in animation_state.rs)
- Line 332 (TextHolder::prefixed_character): `text.as_bytes()[length]` -> `text.as_bytes().get(length).copied().unwrap_or(0)`
- Line 417 (SequenceSet::prefixed_key_character): `name.as_bytes()[length]` -> `name.as_bytes().get(length).copied().unwrap_or(0)`
No other lines changed; no comments changed. Naming grep on the diff (`FUN_|DAT_|Cls_|GlobalObjectO2`): **zero matches**.

## Landing
- Staged via A:\Project\openfo3-re\staging (animation_state-s003-next12-fix.rs + ASCII-only stage/commit PS scripts); PC-side staged SHA-256 = 3780a2047c3eb27c304a26e84a43cb4af6ade3adb6aa49225307a891ccaec460, identical to the VM edited file. PC `git diff` reviewed before commit: exactly the 2 lines above, 1 file.
- **Commit: 57500dc8836f3912f64733d167d57faf9da1e28c** on port/s2-w01, stacked on base 428cfaea3cd4bbd06d0a8a119070c539f69dca73. Local only, NO push. PC worktree clean after commit.
- Blob verification: PC `git ls-tree` of the commit gives blob **7d4dd190a597d8b4dc5c4cdeb48f50ecf365ba2b** for animation_state.rs; VM `git hash-object` of my edited original = 7d4dd190a597... — match. (Base blob fc73bb4d9616... also matches the RA record.) The git-archive tar (SHA-256 631537d388ba700f0ccf821975de9677efe8095f1e1ae12aa852827ac5b729db, PC == VM) carries CRLF-converted text; after stripping CRs the extracted file hashes to the same blob 7d4dd190... and SHA-256 3780a204..., so archive content is byte-identical modulo that conversion.

## VM verification (no PC builds/tests run)
- Route: PC git archive of 57500dc -> single tar -> scp -> SHA-256 verified -> extracted under step2-scratch-s003-next12-fix/verify.
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/verify-target cargo check -p fo3_esm` with toolchain 1.99.1 (rustup toolchain dir on PATH).
- **Result: exit 0.** Warnings: exactly the 2 pre-existing baseline warnings — records/image_space.rs unused import `Read`, records/dial.rs unused `mut`. No new warnings, nothing from animation_state.rs.
- No ledger rows flipped by this lane.

## Verdict
DONE. Both NOT-PASS rows fixed with the prescribed `.get(length).copied().unwrap_or(0)` read; ready for re-audit / BATCH flip by the owning lane.

