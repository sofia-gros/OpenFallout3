# S2-CORR-03 STATUS — re-examination of 4 flipped rows in the NiSprintf overflow-termination class (手順⑦の②)

Lane: CORR-03 (independent re-audit only — no ledger flips, no code fixes).
Date: 2026-12-07 (JST). Basis: S2-SCAN-01-STATUS.md (flagged rows), S2-INV-09-STATUS.md
(byte-proven contract: bounded-sprintf overflow ⇒ invalid-parameter handler, no custom
handler in the binary ⇒ process termination; fits iff L ≤ size−1; coordinator ruling:
overflow is modelled as std::process::abort() at the same decision point).
Owner pre-authorization noted (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39).
Coordinator notice 2026-12-07 18:56: the new 「バグ修正済み」 special classification does
NOT apply to these 4 rows (owner: the abort() reproduction IS possible) — verdicts below
use only REPRODUCED / NOT REPRODUCED / BOUND INERT. No execution-risk stop occurred.
Port code read from the CURRENT integrated tree: PC A:\Project\openfo3-integrate
(session-0 SSH, scoped single-directory searches only). Scratch: corr-03/.

## VERDICT TABLE

| # | row | file | canon size | worst case L | reachable? | port on overflow | VERDICT |
|---|-----|------|-----------|--------------|-----------|------------------|---------|
| F1 | 00823bc0 | src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp | strlen(name)+128 | P+136 | YES | returns full string | **NOT REPRODUCED — false pass** |
| F2 | 00824920 | src/gamebryo2.2/corelibs/nimain/niobjectnet.cpp | fixed 6 | 7 | YES | returns full string | **NOT REPRODUCED — false pass** |
| F3 | 008f9fc0 | src/fallout_shared/tesobjectrefr_o2_variant.cpp | fixed 128 | ≤ 85 (proven cap) | NO | returns full string (bound not modelled, but unreachable) | **BOUND INERT — flip stands** |
| F4 | 0084fdb0 | src/gamebryo2.2/corelibs/nimain/niskinpartition.cpp | fixed 32 | 32 at extreme witness | YES (formal, extreme) | returns full string | **NOT REPRODUCED — false pass (formal; extreme witness, see note)** |

## F1 — 00823bc0, nimatrix3.cpp — NOT REPRODUCED
- Canon arithmetic (independently re-derived): format `%s = ((%g,%g,%g),(%g,%g,%g),(%g,%g,%g))`;
  literal skeleton = 19 chars (" = ((" 5 + 6 inner commas + 2×"),(" 6 + "))" 2); each %g of a
  finite f32 ≤ 13 chars (RA-56). L = P + 19 + Σ%g ≤ P + 136. size = P + 128, fits iff L ≤ P+127.
  Overflow iff Σ%g ≥ 109. Witness: all nine entries = −9.99999e+037 (13 chars each, Σ=117)
  ⇒ L = P+136 ≥ size for every P. SCAN-01's arithmetic CONFIRMED. Overflow REACHABLE on
  defined inputs (any name, incl. empty; the nine matrix entries are ordinary f32 data).
- Port code (integrated tree): crates/fo3_gamebryo_core/src/b050_matrix3.rs,
  `pub fn matrix_to_string` — a single unbounded `format!("{} = (({},{},{}),({},{},{}),({},{},{}))", …)`
  over its own %g renderer (which does emit the 13-char form, e.g. "-9.99999e+037").
  No size computation, no length check, no abort anywhere in the function.
  On the witness input the port returns the full P+136-char string; canon terminates the
  process and returns nothing. ⇒ The flip is a FALSE PASS.
- File completion: YES, depended. nimatrix3.cpp is a completed file (15/15, MG-24 /
  STEP2-STATUS; GAP-1 in SCAN-01 §4). Reverting this row un-completes the file.

## F2 — 00824920, niobjectnet.cpp — NOT REPRODUCED
- Canon arithmetic (re-derived): stack buffer pcSuffix[6]; format "ED%03d" of the unsigned
  short extra-data count. %03d is a MINIMUM width: value 0–999 ⇒ 3 digits, L=5 (fits);
  1000–9999 ⇒ 4 digits, L=6 ≥ size 6 (overflow); 10000–65535 ⇒ L=7 (overflow).
  Overflow iff count ≥ 1000 — an ordinary defined state (an object carrying ≥1000 extra
  data entries, then adding one unnamed entry). SCAN-01 CONFIRMED. REACHABLE.
- Port code (integrated tree): crates/fo3_gamebryo_core/src/extra_data_net.rs,
  `add_extra_data` (lines ~840–852): `format!("{}ED{:03}", &class[..prefix_len], self.extra_data.len() as u16)`
  into an unbounded String, then interned as the name. No bound, no abort. For count=1000
  the port happily produces "…ED1000"; canon terminates inside the suffix formatting.
  ⇒ The flip is a FALSE PASS.
- File completion: YES, depended. niobjectnet.cpp is a completed, state-(b) integrated
  file (SCAN-01 §4 GAP-2; STEP2-STATUS (b) list). Reverting this row un-completes the file.

## F3 — 008f9fc0, tesobjectrefr_o2_variant.cpp — BOUND INERT (flip stands)
- Canon arithmetic: stack buf size 0x80=128; format `"%s: 0x%8X"`; L = len(name) + 4 + 8.
  Overflow iff len(name) ≥ 116. SCAN-01's formula is correct, but its class-B
  ("unbounded %s") reachability does NOT hold for the shipped binary — refuted by census:
  the %s is an NiRTTI m_pcName, i.e. one of the fixed class-name string literals compiled
  into the binary. I extracted all ASCII strings (43,030) from the same-hash exe copy
  (corr-03/exe_strings.txt): the longest identifier-shaped string anywhere in the image
  is 73 chars, and the longest class-name-shaped string (Ni*/TES*/BS*/bhk*/hk* prefixes)
  is 68 chars. No name ≥ 116 exists in the binary; worst-case L ≤ 73 + 12 = 85 ≤ 127,
  margin ≥ 42 chars. Overflow is UNREACHABLE on any input the canon binary can produce.
- Port code (integrated tree): crates/fo3_physics/src/refr_runtime.rs:351 —
  `let buf = format!("{}: 0x{:8X}", type_name, shape_id);` unbounded heap String; the
  0x80 bound is indeed not modelled (its judge, S2-RA-TESOBJREFR-FIX-DEBUGSTR, disclosed
  exactly this, but under the since-disproven truncation premise). Because canon can
  never reach the overflow, the port's output matches canon on ALL reachable inputs.
  ⇒ BOUND INERT; the flip STANDS. (Caveat for the coordinator: this verdict rests on the
  closed-world fact that RTTI names are literals in this binary — no code DLLs are loaded;
  if a future row's %s came from file/runtime data, this census argument would not transfer.)
- File completion: NO. tesobjectrefr_o2_variant.cpp is not in the completed set
  (4 rows still 未実装, SCAN-01 §4); this row's flip did not complete the file.

## F4 — 0084fdb0, niskinpartition.cpp — NOT REPRODUCED (formal; extreme witness)
- Canon arithmetic (re-derived): stack acTemp[32]; format "Partition %d = %d bones";
  literals = 19 ("Partition " 10 + " = " 3 + " bones" 6); L = 19 + d(i) + d(boneCount),
  boneCount a ushort (≤5 digits), i an int partition index. Overflow iff d(i)+d(bones) ≥ 13.
  Minimal witness: i = 10,000,000 (8 digits) with boneCount = 10,000 (5 digits) ⇒ L = 32 ≥ 32.
  Formally REACHABLE on defined inputs (a skin-partition set with ≥10,000,001 partitions
  whose 10,000,001st has ≥10,000 bones is a constructible object state), but practically
  implausible — no real asset approaches it. SCAN-01's arithmetic CONFIRMED.
- Port code (integrated tree): crates/fo3_gamebryo_core/src/skin_partition.rs
  (lines ~1860–1868, the viewer-string builder): `strings.push(format!("Partition {} = {} bones", i, self.partitions[i].num_bones))`
  — unbounded String, no size check, no abort. On the witness state the port returns the
  32-char string; canon terminates. ⇒ Strictly NOT REPRODUCED: the flip is a false pass
  under the same standard applied to F1/F2. The coordinator may weigh the extreme-witness
  nature when sequencing the correction, but the verdict itself is not softened.
- File completion: NO. niskinpartition.cpp is not in the completed set (1 row still
  未実装, SCAN-01 §4); this row's flip did not complete the file.

## Bottom line for the coordinator
- False passes confirmed: F1 00823bc0 (nimatrix3.cpp — completed file), F2 00824920
  (niobjectnet.cpp — completed file), F4 0084fdb0 (niskinpartition.cpp — file not completed;
  formal/extreme witness only).
- Flip stands: F3 008f9fc0 — BOUND INERT by whole-binary string census (max RTTI-name
  length 73 < 116 threshold); SCAN-01's unbounded-%s classification refuted for this row.
- No port code in any of the four rows models the abort() termination; F1/F2/F4 differ
  from canon exactly on their overflow input classes. This lane flipped nothing and
  modified no code, per brief.
