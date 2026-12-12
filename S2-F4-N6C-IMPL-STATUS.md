# S2-F4-N6C-IMPL — Status

Lane: implement slice N6-C (11 rows) element-exact, PC worktree A:\Project\openfo3-s2-w110, branch port/s2-w110, base 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (post-INT-39).

## Verified state
- [x] SPEC.md §3 read (11 rows, ~+35 tests)
- [x] int6 HEAD verified == 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c before cloning
- [x] Worktree created (git clone --local from A:\Project\openfo3-int6), branch port/s2-w110, git identity sofia-gros <sofiagros4@gmail.com> set, origin re-pointed to GitHub URL, NEVER pushed
- [x] Binary dumps examined per row (N5-PREP disasm files for all 11 VAs, full bodies read)
- [x] Existing idioms examined (small_single_dtors.rs TESObject body, bst_queue_dtors.rs checked-release pattern, fo3_gamebryo_core lib.rs)
- [x] New module written: crates/fo3_gamebryo_core/src/misc_single_dtors.rs (new file), registered in lib.rs with a single added line at EOF (`pub mod misc_single_dtors;` — git diff confirms exactly 1 insertion, no other existing file touched)
- [x] Scoped tests green on PC (private CARGO_TARGET_DIR=target-w110, light build, windowless): **881 passed, 0 failed** = 843 pre-existing (post-INT-39 core count, as expected) + **38 new** tests in misc_single_dtors
- [x] Committed on port/s2-w110 — see Commit section below

## Commit
- **414673fb936541107e9db7deb8d9843f02879920** — "Port N6-C misc single destructors (11 rows)", 2 files changed, 2412 insertions (misc_single_dtors.rs new + lib.rs 1 line). Parent = 6a0fa42 (verified by git log). target-w110/ left untracked, not committed.

## Rows implemented (ledger, line, VA) — all 11, element traces from the binary dumps
- C-1 ledger-S004.tsv, 82, 004a3410 BGSAddonNode dtor variant 1: tables 0xdc3bcc / +0x30=0xdc3ba4; if TES singleton present → shared hook (this); member hook (this+0x30); TESObject body hook (this) last.
- C-2 ledger-S004.tsv, 91, 004a39f0 BGSAddonNode dtor variant 2: sibling hook (this) FIRST (before any store); member hook (this+0x30); tables 0xdc3bcc/0xdc3ba4; [+0x50]=0xffffffff; byte [+0x04]=0x58; [+0x54]=[+0x58]=[+0x5c]=0. No base tail call. (Neither variant takes a deleting-flag argument in the dump — both are plain thiscall bodies; the scalar/vector distinction is not in these bodies, recorded here.)
- C-3 ledger-G012.tsv, 9, 0046da70 BGSPrimitive: table 0xdbf074; shape hook (this); checked releases of members +0x2c, +0x28, +0x24 in that order.
- C-4 ledger-S009.tsv, 216, 00549a90 BGSRagdoll: tables 0xde21ec / +0x18=0xde21c8; part hook (this); string at +0x11c free-if-nonnull then stores [+0x11c]=0, word[+0x122]=0, word[+0x120]=0; part hooks this+0xf4, +0xd0, +0x90; array member +0x80 table=0xde216c, if data [+0x84] non-null → array destroy (member, data) then zero +0x84,+0x8c,+0x88 (zeroing INSIDE the branch); shared hook (this+0x18); TESForm base (this) last.
- C-5 ledger-S010.tsv, 150, 005697f0 CellMopp: table 0xde7094; global counter [0x1072784] -= 1 (caller-supplied &mut u32, plain subtract, wraps); mopp hook (this); shared hook (this+8); sub-table +0x08=0xde7084; if data [+0x0c] non-null → vector deleting iterator (data, size 4, count=word at data-4, deleter word 0x424aa0) then free(data-4); table=0xdb7764; InterlockedDecrement on shared global address 0x108ed80 (hook).
- C-6 ledger-G011.tsv, 67, 00464240 AnimSequenceMultiple: table 0xdbe448; if list ptr [+0x04] non-null: walk nodes (head = *list): per node — copy target name ([target+8]) into 0x104 local buffer, checked-release target, sequence hook (registry global value, 1, buffer); advance node=[node+0]; then listener base (list ptr) + free(list ptr); table=0xdbdfe0 always stored last.
- C-7 ledger-S021.tsv, 108, 00aa5c70 MessageHandler: table 0xe89930; registry lookup (result block, registry addr 0x116d5a0): if ret==0 && result[0]==0x46 && result[1]==ret → unregister(0x116d5a0); if global current-handler == this → global=0 (caller-supplied &mut usize); critical-section delete (this) last.
- C-8 ledger-S023.tsv, 183, 00bc91b0 Archive: tables 0xea8264 / +0x158=0xea8258; member hooks A(this), B(this,0), C(this); DeleteCriticalSection(this+0x19c); [+0x158]=0xdb7764; InterlockedDecrement(0x108ed80); BSFile base hook (this) last.
- C-9 ledger-S023.tsv, 552, 00bdc3f0 FutBinaryFileC: table 0xea90d4; file-base hook (this) FIRST; string at +0x24 (len +0x34, cap +0x38) teardown, then string at +0x08 (len +0x18, cap +0x1c): if cap>=0x10 free(ptr); cap=0x0f; len=0; lowest byte of ptr slot=0.
- C-10 ledger-G021.tsv, 363, 007dfab0 ActorMover: table 0xe1e764; mover hook (this); [+0x44]=0xdc4dc0; checked releases: member +0x30 with item=member+0x14, then +0x20 (item=member), then +0x1c (item=member).
- C-11 ledger-G022.tsv, 178, 007ee840 PatrolActorPackageData: table 0xe1f59c; gated step (TES singleton byte +0x5a9 == 0, caller-supplied u8; index [+0x34] <u bound [+0x24]; element=array[index] non-null; element+0x40 non-null) → shared hook (element+0x40, 0); array release #1 via member's current-table entry (member=this+0x1c, data=[+0x20]; if non-null: destroy then zero +0x20,+0x28,+0x24); [+0x04]=4, [+0x10]=[+0x14]=[+0x18]=0; [+0x1c]=0xdd8fd0; array release #2 via table entry (re-reads data — normally already zeroed, pinned by test); table=0xdfeae0 last.

## Binary-vs-SPEC disagreements (binary governed, per task)
- SPEC §3 intro says "No global writes except C-8's single clear" — the binary shows the conditional clear is in C-7 MessageHandler ([0x116d6c4], only when it equals this), and Archive (C-8) has NO global write; its final global-touching step is InterlockedDecrement on 0x108ed80. §3's own C-7 row agrees with the binary. Implemented per binary.
- SPEC C-7 trace omits the lookup/unregister gate structure (lookup returns status; unregister only on ret==0 && word0==0x46 && word1==0) — implemented from the dump.
- SPEC C-11 trace ("call 0x413560 + indirect calls") understates the body: the gated element step, two array releases and the field stores above are all in the dump and implemented.
- SPEC C-5 trace lists "0x86ba60" generically: the dump's free receives data-4 (the vector buffer base), implemented as such.

## TEST-PIN gate
Every conditional store/call exercised in a non-no-op observable state: singleton present/absent (C-1); string free/null + array destroy/null incl. zeroing-inside-branch (C-4); data null/non-null + counter wrap (C-5); list null / head null / 2 nodes with count-to-zero and count-surviving targets (C-6); lookup match / word mismatch / status nonzero + global equal/different (C-7); both string capacity branches + mixed + boundary 0x10 (C-9); all three release sites in all branches (C-3, C-10); gate flag/index/element branches + second-release-dead behaviour (C-11). No in-principle-impossibility items.

## BLAST-RADIUS (shared helper `checked_release`, used by ≥2 rows)
Helper verified against the binary at EVERY call site (decrement at item+4, delete on item only when decrement returns 0):
- C-3 sites ×3: item = member ptr unchanged (+0x2c, +0x28, +0x24) — pinned by order/zero tests. PASS.
- C-6 loop site ×1: item = node target ptr unchanged — pinned by 2-node test (decref addresses = target+4). PASS.
- C-10 sites ×3: site 1 item = member+0x14 (count at member+0x18) — pinned by dedicated test; sites 2–3 item = member ptr unchanged — pinned by order test. PASS.
Internal string-teardown helper (FutBinaryFileC ×2 sites): same shape at both sites, differing only in member offsets — pinned per string by mixed-capacity test. PASS.

## Test counts (exact)
- cargo test -p fo3_gamebryo_core (PC, CARGO_TARGET_DIR=target-w110): **881 passed; 0 failed** (843 pre-existing + 38 new misc_single_dtors tests). New tests per row: C-1 ×3, C-2 ×3, C-3 ×3, C-4 ×4, C-5 ×3, C-6 ×4, C-7 ×3, C-8 ×3, C-9 ×3, C-10 ×4, C-11 ×5 = 38.
- No decompiler identifiers (FUN_/DAT_/Cls_/param_) in the new module (grep-verified). No warnings attributable to the new module.
- File transfer: module edited on VM, scp'd with inline quoted options, SHA-256 verified on PC at each revision (final 5c9cb220…f594 matches both sides).

## Notes
- Execution-risk flag on the git clone/checkout tool output (mojibake stderr from git itself, project's own git output): noted here per governing authorization (owner 2026-11-26) and lane CONTINUED — not parked.
- No ledger rows flipped. STEP2-STATUS.md not edited. No existing modules modified (lib.rs +1 line only).
