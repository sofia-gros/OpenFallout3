# S2-RA-TESCORE-R re-audit status (w14, fix commit 1b77ea7, NEW PROTOCOL: re-audit only, no builds)

- 2026-12-05: scoped re-audit of TESCORE-FIX1 complete. Diff pulled
  from the PC worktree A:\Project\openfo3-s2-w14 @ 1b77ea7 (stacked on
  26ddce4) and audited hunk-by-hunk against canon (f3_decomp bodies,
  S003 ledger traces) and the binary (Fallout3.exe bytes extracted
  read-only from A:\Project\openfo3-re\bin\Fallout3.exe; PE .text
  rawptr 0x400, VA 0x1000, disassembled locally with Capstone).
  Build/test NOT re-run in this lane (new protocol); the original
  audit's scoped build/test PASS (117/117, S2-V-TESCORE-STATUS.md)
  stands on record for the coordinator's batch verification.

## Per-item verdicts

1. **004510d0 copy_fields un-rotation (+ caller 004511e0) — PASS.**
   Port order is now aggression, assistance, confidence, energy,
   responsibility, mood (copy + notify only inside the source < 8
   guard), aggroRadiusBehavior, aggroRadius, services, teaches (copy
   only when ≤ 13, notify either way), maxTrainingLevel, with owner
   notify (flag 8) after every field — element-exact vs the canon
   body (offset sequence +04, +12, +05, +06, +07, +08 guarded <8,
   +13, +14, +0C, +10 guarded ≤13, +11) under the binary-arbitrated
   layout (+12 assistance, +08 mood, +13 aggroRadiusBehavior) proven
   by the original verifier from compare 00450aa0. Caller 004511e0
   only delegates to copy_fields and copies the package list through
   its seam; no positional assumption of its own — consistent,
   unchanged, PASS.
2. **00456390 FullName save tag — PASS.** Port now passes the literal
   0x4C4C5546 to the chunk-writer seam. Canon body passes exactly
   that literal; binary spot-check in this lane: the immediate bytes
   46 55 4c 4c ("FULL" little-endian) are present inside 00456390's
   range in Fallout3.exe. The other components' multichar tags are
   untouched, as canon has them.
3. **00449210 open_file version-fixup tail — FAIL (see Arbitration
   A).** The tail elements themselves are all present and in canon's
   order (condition chunk_type != 0x52444548 && version != 2.0 →
   version = 0.85 → re-open with force=false → return its result;
   binary tail at 0x44952b–0x449568 matches the decomp body exactly).
   The single deviation is the apply-once cap, and Arbitration A
   shows it is NOT behaviourally identical in one precisely named
   reachable state. Under the 100% rule the row cannot flip on this
   element; the deviation is disclosed in the code comment and in
   the fix lane's status.
4. **00449580 load_header flag byte-3 — PASS.** Port now does
   `file_flags |= byte3 << 24` and consumes the source byte
   (`current_record.flags &= 0x00ff_ffff`), matching canon
   (`top = flag3 << 24; flag3 = 0; flags |= top`) element-for-element.
   Header doc comment updated to match.
5. **00459100 / 00459510 texture empty-name — PASS.** add_texture no
   longer rejects an empty name; only the zero-texture guard remains.
   Canon guards only a null name pointer (unrepresentable for the
   port's string slice, noted in the doc comment) and a zero value,
   so empty-name entries with a nonzero texture are now added and
   carried by the 00459510 copy, as canon does.

## Arbitration A — 00449210 open_file tail recursion: NOT identical

**Verdict: apply-once is NOT behaviourally identical for every
reachable state. Divergent state: the tail condition true at the
first evaluation — refreshed chunk tag (+0x258) != 0x52444548
("HEDR") AND header.version != 2.0. In that state canon's literal
recursion never terminates (unbounded self-recursion), while the
port applies the re-open once and returns its result.**

Evidence (binary + decomp):
- Binary tail of 00449210 (0x4494ff–0x449568, disassembled this
  lane): fileSize re-read; if mode == 0 call 00446f80; call
  00448e80(mode == 0); cmp [this+0x258], 0x52444548 → equal exits
  true; fld [this+0x3dc], fcomp qword [0xdbafa0] (2.0) → equal
  exits true; else [this+0x3dc] = [0xdbaf98] (0.85f) and a literal
  recursive call 00449210(path, filename, mode, false) whose result
  is returned. Exactly the decomp body — no extra guard, no
  iteration cap in the binary.
- The re-entry refresh cannot change the outcome. 00448e80 (111
  bytes, disassembled this lane): if the stream (+0x10) is non-null
  it seeks to 0 via vtable +0x14; zeroes +0x264/+0x268/+0x26c and
  the 24 record-header bytes +0x240..+0x257; if its bool argument
  is true it calls 00448cc0, which (record type == 0) re-reads the
  record header (00447470) and the chunk header (00448030),
  re-deriving the tag at +0x258 from the same file bytes. It never
  writes version (+0x3dc), and for mode != 0 (argument false) it
  does not touch the tag at all. 00446f80 (mode-0 pre-refresh,
  decomp body) seeks to 0 and reads the record header into the
  record-header buffer; it writes neither +0x258 nor +0x3dc.
- Therefore on re-entry both condition operands are identical to
  the first evaluation: version is still the just-assigned 0.85
  (!= 2.0), and the tag is either re-derived to the same non-HEDR
  value (mode 0) or left untouched (mode != 0). The condition
  fires again, identically, forever. There is no reachable state
  in which the second evaluation exits where the first did not.
- Concrete reachable sub-states: (a) read mode (mode 0) on a file
  that opens successfully but whose first chunk is not HEDR, or
  whose record/chunk header cannot be read (empty/truncated file
  leaves the tag 0), with version != 2.0 — including the fresh-file
  ctor default 0.94, since at ctor time open_file runs before
  load_header sets the version from HEDR; (b) write mode
  (mode != 0) with the entry tag != HEDR (0 for a fresh file; the
  refresh never reads a chunk header in write mode) and
  version != 2.0.
- Confinement note for the coordinator: in the divergent state
  canon produces no result at all (it recurses until stack
  exhaustion), so the port's apply-once deviates only where canon
  has no defined outcome; for every state in which canon returns,
  the port is identical (condition false → true; the tail never
  fires twice productively). Accepting the disclosed apply-once
  modelling is a coordinator/owner judgement; under the strict
  100% rule this element is not a PASS.

## Arbitration B — build_file_list membership scope: port matches canon; original note RETIRED

**Verdict: the from-current-node reading is correct; the port is
right and the original verifier summary ("canon tests membership
over the whole list") was wrong. The original mismatch note on
00442330's hoisting search scope is retired.**

Evidence (byte-identical decomp bodies in the f3m_00442330 unit of
f3blk_00440000_o2.cpp):
- The hoisting loop walks `list` from the head node by node and,
  for a master file, calls `list->IsInList(master)`,
  `list->FUN_00421610(master)` (remove) and `list->AddHead(master)`
  on the CURRENT node, staying on that node when a move occurs
  (re-evaluating the inserted master) — exactly the port's shape.
- `IsInList` body: `for (FileList* node = this; node; node =
  node->GetNext()) if (node->GetItem() == file) return true;` —
  the walk starts at `this`, the current node, not at the list
  head. `FUN_00421610` (remove) likewise walks from `this`.
- Residual on record (not part of the arbitrated scope question,
  already disclosed by the fix lane): canon tests the resolved
  master pointer; the port searches by master name from the
  current index — observable only with duplicate file names in
  the list.

## Naming check

- Grep for FUN_/DAT_/Cls_ over the fix diff's added lines = zero.
  Added comments use descriptive wording only (the 0x4C4C5546
  provenance comment, the mood-guard correction, the open_file
  tail disclosure). PASS.

## Disposition

- Rows 004510d0, 004511e0, 00456390, 00449580, 00459100, 00459510:
  element PASS — flippable on the coordinator's batch build/test.
- Row 00449210: stays unflipped — tail present but apply-once is a
  disclosed deviation in the Arbitration-A divergent state (canon
  non-terminating there).
- Row 00442330: the hoisting membership-scope mismatch note is
  retired by Arbitration B (port matches canon); the name-vs-pointer
  identity residual stays on record for the flip decision.
- Diagnostic items 00447d60 / 0044ab80: out of scope per brief,
  still blocked on the diagnostics-sink decision — untouched.
- S2-RA-TESCORE-R done.
