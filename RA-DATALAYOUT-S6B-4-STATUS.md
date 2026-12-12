# RA-DATALAYOUT-S6B-4 — STATUS (independent confirmation audit, READ-ONLY, VM-only)

Lane: RA-DATALAYOUT-S6B-4. Target: commit `542864d` (S6B-FIX3) on branch
`datalayout-s6b-draft`, audited in my own VM-local clone
~/workspace/openfallout3/ra-s6b4-scratch/work (`git clone --local` from
the S6b draft clone; HEAD verified = 542864dfa1774a0e0855e8684e1b39dd90ed02da).
The audited branch/worktree was never modified. PC untouched (owner
gaming — full PC ban respected). Scratch:
~/workspace/openfallout3/ra-s6b4-scratch/ (mycensus4.py, census4_out.txt,
sweep4.py, sweep4_out.txt/list, extract/gen re-run logs, cargo logs,
private CARGO_TARGET_DIR).
Note: an execution-risk flag was attached to the clone's git output;
per the lane brief's explicit owner pre-authorization for git/build/test
on this project's worktrees (and the standing AGENTS.md rule), the
audit continued.

## HEADLINE VERDICT: PASS — the Vec4 element is closed; DL-S6b is fully audit-clean

All four items PASS. The single element RA-DATALAYOUT-S6B-3 left open
is landed exactly as canon requires, the FIX3 diff is confined to it,
my independent census recounts 6,428 = 6,428 with dropped 0, and the
reproduction battery is exact.

## Item 1 — G304:3 Vec4 anonymous-struct slot: PASS

Canon verified by me directly in f3_decomp @
`f5bac1b54fc8fde16294c1d6779f27407d0a117b` (rev-parse checked),
src/havok/physics/internal/collide/gjk/continuous/hkpcontinuousgsk.cpp:193–201:

```
union Vec4
{
    __m128 v;
    struct
    {
        float x, y, z, w;
    };
};
```

Landed record (extract_out.txt, STRUCT idx=265, file 7; manifest
crates/fo3_physics/src/havok_filescope_g302_data.rs FILE_7_STRUCTS):

- Vec4 itself: size **16**, align **16** — unchanged from before the fix ✓
- field 1: `v` @0 size 16, type `__m128` ✓
- field 2 (the new slot): name `anonymous_struct`, **offset 0**,
  **size 16**, type string exactly
  `struct{float x; float y; float z; float w}` — member types float×4
  in canon order x, y, z, w ✓ (sub-offsets 0/4/8/12 follow from the
  type string; the block shares the union storage at 0, as canon's
  declarator-less block does)

Ledger trace faithfulness: ledger-G304.tsv's file-scope row for this
file states "STRUCT Vec4 (2 fields)" (verified by me in
~/workspace/openfallout3/audit/chunks/ledger-G304.tsv). Landed
nfields is now **2**, matching both the canon body's second member
slot and the trace count. (This row's trace count agrees with canon;
the slice's other trace-count disagreements are the recorded
canon-wins class — spot-verified by me for ScopedContext, G302:14:
trace says 2, canon body has exactly 1 field, landed 1.)

## Item 2 — FIX3 diff confinement: PASS

`git diff b25ef3d..542864d` read in full by me. Data changes are
exactly and only:

- extract_out.txt: the Vec4 STRUCT line (nfields 1→2; size/align
  unchanged), the one new FIELD line for the slot, and the TOTAL line
  (fields 6,427→**6,428**, known-offset 6,397→**6,398**; structs 643 /
  globals 204 / enums 0 unchanged).
- manifest: exactly one added line — the slot's FieldLayout in
  Vec4's field list.
- The only other change is the extractor grammar itself
  (extract_filescope.py +26/−5: anonymous inline definition with no
  trailing declarator emits one slot; named definitions with no
  declarator stay skipped). No other struct, field, or file touched.

## Item 3 — Independent census recount: PASS

My own census (mycensus4.py — fresh lineage: hand-written character
scanner for comments/strings, angle-bracket-aware block finder,
token-depth statement splitter, from-scratch declarator counter;
neither the fix lane's extractor nor RA-3's census was reused):

- **FOUND 6,428 = LANDED 6,428, dropped 0.**
- Per-struct field-name lists identical for **all 643 landed
  structs** (643 matched, 0 unmatched) against my parse of the canon
  bodies. Five initial mismatches were adjudicated one by one and
  were all defects in my first-pass parser, not in the landed data:
  template-parameter phantoms (`template <class T> struct
  S_00cb5d00_Array`, `S00daac40_RayArgument`, `MergeArray`), a `::`
  scope name misread as a bitfield (`hkpMoppCode::CodeInfo
  m_codeInfo`), and a statement-splitter bug at declarator tails
  (Scratch). Each fix was verified against the canon text.
- Exactly **1 memberless anonymous block inside a selected block**
  in the whole slice: Vec4's (now landed as the slot). No other.
- Completeness sweep (sweep4.py): every trace-named type name in all
  23 rows has a landed struct in its file (**0 name-level gaps**),
  and per-name landed counts are ≥ the trace entry counts for every
  name (**0 count gaps** — no dropped duplicate blocks). The 936
  canon blocks with no landed struct are all trace-unnamed
  (out-of-selection stand-ins/locals), consistent with RA-S6B-3's
  individual adjudication.

## Item 4 — Reproduction: PASS

- Extractor re-run (committed 542864d code, my clone): exit 0,
  extract_out.txt md5 `54c969a85b8a4b854aa59b3d9dab6af5` before and
  after — **byte-identical**; its summary line independently prints
  structs=643 fields=6428 known=6398, files 23/23.
- Generator re-run: manifest md5 `05709b49368c9ac4f80d5bef1acb1208`
  unchanged, working tree clean — **byte-identical**.
- Tests (VM, `flock -w 1800 ~/workspace/.cargo-build.lock`,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in my scratch):
  `cargo test -p fo3_physics` → **exit 0; 46 passed, 0 failed**
  (43 lib + 1 + 2), including the manifest-vs-extractor full
  element-diff test.
- Warnings: fresh `cargo check -p fo3_physics` exit 0; **0 warnings
  point at the touched files** (havok_filescope_g302_data.rs,
  lib.rs). The crate's 5 warnings are the pre-existing ones in
  untouched mopp/assembler.rs (3) and mopp/splitter.rs (2); the
  remaining warnings are in dependency crates.

## Flip-eligible count (23 DL-S6b rows)

**13 of 23 rows are fully landed (flip-eligible); 10 are partially
held**, with verified-genuine hold reasons (recounted by me from the
committed extract_out.txt data lines):

- Fully landed (13): G302:9, G302:19, **G304:3** (Vec4 element now
  closed by FIX3 — this audit), G304:5, G305:5, G306:7, G307:4,
  G308:4, G309:3, G310:9, G310:12, G311:8, G312:3.
- Partially held (10):
  - Element holds — 30 fields at offset −1 / 8 structs at size −1
    (canon type is a stand-in/local/header type whose size is not
    determinable from the 23 canon files): G302:17 (8 fields / 1
    struct), G302:43 (8 / 2), G302:45 (8 / 2), G305:8 (4 / 1),
    G306:4 (2 / 2).
  - Trace-enumeration truncation — the row trace enumerates at most
    40 types while claiming more, so the un-enumerated types are
    unnamed in the trace and cannot be selected under this slice's
    method: G302:14 (151 claimed), G302:43 (254), G302:45 (196),
    G303:3 (81), G308:41 (147), G308:43 (118), G312:22 (77).
  - (G302:43 and G302:45 carry both hold classes.)

## Overall verdict

**PASS on all four items.** G304:3's Vec4 anonymous-struct slot
matches canon exactly (offset 0, size 16, type string
`struct{float x; float y; float z; float w}`, Vec4 unchanged at
16/align 16, trace 2-field count now faithfully represented); the
FIX3 diff touches only that record plus census totals; the
independent census recounts 6,428 = 6,428, dropped 0, across all
643 structs; tests 46/0, touched-file warnings 0, re-runs
byte-identical. DL-S6b has no remaining unlanded element: **13/23
rows fully landed and flip-eligible, 10/23 partially held** for the
named, verified-genuine reasons above.
