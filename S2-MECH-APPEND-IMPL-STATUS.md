# S2-MECH-APPEND-IMPL — STATUS

## ⚠ PC-DOWN-BLOCKED (manager notice 2026-12-06 07:55 JST)
Owner's PC crashed during gaming; SSH unreachable. All PC access stopped per
emergency instruction. No commits made. No test results claimed (the baseline
cargo test launched on the PC before the crash is UNVERIFIED/FAILED — its log
could not be read back). Resume point: when the coordinator confirms the PC is
back, redo/verify the steps in "Remaining checklist" below from the drafted
files in the lane scratch.

Last updated: 2026-12-06 ~07:56 JST (VM-side only from here until PC returns).

## Verified state (VM-side, complete)
- Exe md5 verified: cca1519163124089e768cfe336c416a5 ✓ (p12-3-scratch/Fallout3.exe)
- **Binary re-verification: 59/59 APPEND rows PASS, zero rejects.**
  Independent capstone re-disassembly (scratch `verify.py` →
  `verified_rows.json`): every row is exactly 27 instructions on the single
  skeleton; call order per row = [lead, 0x847b50 copy, 0x555790 SetSize,
  0x5b3880 SetAt]; offsets +8/+0xa/+0xe present; `ret 4`; descriptor global
  matches traces.tsv; each descriptor's CRT thunk (2 pushes + call 0x7bb010)
  gives STRVA whose .rdata bytes match traces.tsv `string_hex` byte-exactly;
  thunk parent push matches `strings_by_global.json` arg1 for all 58 globals.
- Helpers re-disassembled in full (scratch `helper_*.txt`):
  - 0x847b50 copy: strlen loop; alloc len+9 via 0x89e810; bounded copy via
    0x7ff7e0 (dest,size,format,src; final byte NUL) — semantics as SPEC.
  - 0x555790 SetSize: new==capacity no-op; new<size nulls [new,size)
    decrementing +0xc per non-null, size=new; capacity=new (u16 store);
    new==0 → buffer pointer 0 + free old, no alloc; else alloc 4*new(u16),
    copy size elements, zero-fill [size,capacity), free old.
  - 0x5b3880 SetAt: index>=size → size=index+1 (u16), count+1 iff value
    non-null, always stores; index<size → count ±1 only when null-ness
    changes, always stores.
  - 0x7bb010 ctor: this[0]=arg1(string), this[1]=arg2(parent), ret 8.
- **SetSize/SetAt dispatch check (task instruction):** ledger rows at
  0x00555790 / 0x005b3880 exist in ledger-G353 but are classified 現代化層
  (modernization layer), NOT work rows — SPEC note confirmed. However no
  port model with their exact semantics exists in fo3_gamebryo_core at base
  (grep: only unrelated set_size models in skin_partition.rs). Therefore
  their exact semantics ARE modelled in Slice A substrate of the draft
  (as substrate only; they are not counted among the 61 rows).
- **Name descriptors:** 57 of 58 already exist as `RttiObject` statics in
  `crates/fo3_gamebryo_core/src/rtti_objects.rs` at base, and every one's
  name AND base (parent) match the binary thunk data exactly (scratch
  `check_rtti.py`: 57/57 match, 0 mismatches). The one missing descriptor,
  0x117a5e8 "NiRenderTargetGroup" (parent 0x108ed88 = NiObject, thunk
  0xd86540), is defined inside the new module itself in the draft, so
  rtti_objects.rs and its 429-entry table stay untouched.

## PC-side state before the crash (for resume; treat as unverified where noted)
- Worktree A:\Project\openfo3-s2-w121 WAS created before the crash notice:
  `git clone --local` from A:\Project\openfo3-int6, branch port/s2-w121,
  HEAD 61d20f1ddb983c29947de0c97a40e3cc354901a4, working tree clean (0
  changes), git identity set (sofia-gros <sofiagros4@gmail.com>), origin
  re-pointed to https://github.com/sofia-gros/OpenFallout3.git (same URL as
  int6's origin). Never pushed.
- Base ancestry VERIFIED before crash: 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c
  is an ancestor of 61d20f1 (INT-40 tip; merge-base --is-ancestor exit 0).
- Baseline `cargo test -p fo3_gamebryo_core` (CARGO_TARGET_DIR=target-w121,
  log A:\tmp\w121-baseline.log on PC): launched, result UNVERIFIED — PC
  crashed before the log could be read. Must be re-read or re-run on resume.
- No files were copied into the worktree; no code changes on the PC; no commits.

## Drafted implementation (VM lane scratch, NOT on PC, NOT committed)
Lane scratch: ~/workspace/openfallout3/step2-scratch-mech-append-impl/
- `viewer_string_appends.rs` — THE implementation draft (3,672 lines,
  202 #[test]s). Ready to scp to
  `crates/fo3_gamebryo_core/src/viewer_string_appends.rs` on resume.
  Contents:
  - Slice A substrate: `construct_name_descriptor` (ctor row 0x7bb010,
    ledger-G068), `copy_viewer_string` + `CopiedViewerString`
    {allocation_size = len+9, text} (copy row 0x847b50, ledger-G070),
    `ViewerStringArray` (header +0, buffer +4, capacity u16 +8, size u16
    +0xa, non_null_count u16 +0xc, grow_by u16 +0xe) with exact
    `set_size`/`set_at` models, `append_viewer_string` (copy → grow-if-full
    → set_at core), `NiStreamLocal` (array header at stream +0),
    `NI_RENDER_TARGET_GROUP_RTTI` (the 1 missing descriptor).
  - Slice B: 27 row functions; Slice C: 29; Slice D: 3 (stream). Each row
    function takes the array/stream plus `lead: &mut dyn FnMut(...)`,
    calls lead first, then appends its descriptor's name — matching the
    binary order (lead → copy → size/capacity read → grow → SetAt).
    Slice counts verified B=27 / C=29 / D=3 against the SPEC.
  - Tests (202): per row ×3 (content with byte-exact hex literal from
    traces.tsv + allocation len+9 + before/after contents; grow boundary
    size==capacity → capacity=size+grow_by, count+1, zero-fill; no-grow
    buffer-pointer identity), substrate ×21 (copy empty/1-char/typical/
    independence; ctor both fields ×2; descriptor checks ×2; set_size
    noop/grow/shrink-nulling/shrink-mixed/to-zero/from-zero; set_at all
    six branches), in-family chain ×4 (0x00ad27f0 root chains:
    ModifierFloat→InitialRotSpeedVar, ModifierBool→ModifierActive,
    Point3Interp→LightColor, float-chain order).
  - No decompiler identifiers (FUN_/DAT_/Cls_/param_) in the draft
    (grep-verified); class RTTI names used as canon identifiers.
- `verify.py` / `verified_rows.json` — binary re-verification script+output.
- `check_rtti.py`, `generate.py`, `gen_rust.py`, `gen_rows.json` — tooling.
- `helper_*.txt` — full helper disassemblies.
- `w121/crates/fo3_gamebryo_core/` — VM mirror of the base crate src
  (read-only reference copy taken before the crash).

## Remaining checklist (resume when PC is back)
- [ ] Confirm worktree A:\Project\openfo3-s2-w121 still at 61d20f1, clean;
      re-read or re-run the baseline test and record exact counts.
- [ ] Register module in lib.rs: add `pub mod viewer_string_appends;`
      (edit on VM, scp with inline quoted options, SHA-256 verify).
- [ ] scp viewer_string_appends.rs into the worktree (hash-verify).
- [ ] Scoped test: cargo test -p fo3_gamebryo_core (private
      CARGO_TARGET_DIR=target-w121); record before/after counts; require
      zero warnings in touched files.
- [ ] Commit per slice or when green; record every commit hash + row list
      immediately. Do NOT push. Do NOT flip ledger rows. Do NOT edit
      STEP2-STATUS.md.

## Rejects
None. All 59 rows + 2 substrate rows matched the binary exactly.
Warnings in touched files: not yet measurable (no build run to completion).
Commits: none.
