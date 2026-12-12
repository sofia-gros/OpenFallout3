# S2-DATALAYOUT-S6C-DRAFT2 — STATUS (in progress)

Lane: S2-DATALAYOUT-S6C-DRAFT2 (VM only, PC untouched — owner gaming, PC builds/tests banned).
Authorization: owner's direct go-ahead 2026-12-06 11:48 JST ("すすめてていいよ") for git commits + flock-scoped cargo check/test in VM draft trees. Execution-risk notices on project output: cite this approval and CONTINUE (owner standing instruction 2026-11-26).

Worktree: ~/workspace/openfallout3/step2-scratch-datalayout-s6c-draft/work, branch `datalayout-s6c-draft` @ da77641, verified clean, git identity sofia-gros / sofiagros4@gmail.com ✓.
Exe MD5 to assert: `cca1519163124089e768cfe336c416a5`.

## Membership — DL-S6c (fixed, stated before landing)
12 rows: G083:5, G083:6, G091:17, G345:99, G345:101, G345:210, G345:308, G345:349, G345:410, S021:515, S022:498, G349:409.
Reconciliation: S6a 53 + S6b 23 + S6c 12 = 88 = DL-FILESCOPE-GENERIC total ✓ (per predecessor STATUS; G349:409 is the DL-RESIDUAL residual row).

## Row families (from traces, identification only)
- Layout rows (canon struct bodies): G083:5 (hkaragdollinstance.cpp), G083:6 (variant file), G091:17 (hkmatrix3/4/6, hkrotation, hktransform).
- Globals rows (extern declarations in staging canon files; VA+type is the canon data; G345 traces carry a verified VALUE-EXTRACTION BLOCKER: staging VAs do not map to writable sections of the shipped PE): G345:99, G345:101, G345:210, G345:308, G345:349, G345:410, S021:515, S022:498, G349:409.

## Census coverage definition (stated BEFORE counting, per brief)
Text-level field census over the SELECTED canon blocks of the layout rows, counting EVERY declarator form: plain/comma-listed fields; arrays of any dimension/length form (decimal, hex, identifier, scoped identifier, constant-expression lengths — constant expressions EVALUATED); function-pointer members; ::-scoped, template, elaborated (`class T*`) types; qualifier-prefixed fields (mutable/const/volatile stripped; __declspec(align(N)) PRESERVED and applied incl. MSVC tail rounding); bitfields (same-type consecutive bitfields share allocation units of the declared type size); declarators following nested type definitions (`union {…} name;`, `struct Info {…} m_info;`); members of anonymous unions/structs WITH a declarator; members of declarator-less anonymous unions/structs (members of the enclosing block recursively; block takes largest member size/alignment); a slot record for an anonymous block only when it carries a declarator name; multiple-base class blocks. Globals census: every extern/global declaration data line in the extractor output for the globals rows. Census counts from DATA ROWS ONLY (headers excluded). Completeness proof: census declared == landed, dropped 0; any disagreement = slice not done.

## Progress
- [x] Inventory: clone/branch/identity verified; RULES + predecessor STATUS + SPEC read; 12 traces read.
- [x] Extractor built/run: adapted from S6b's final extractor + hardened grammar (see below). Re-run byte-identical: extract_out.txt md5 `8b2afc865ce3def539aa1cfef62920c6` ✓✓.
- [x] Independent census: declared 684 = landed 684, dropped 0, 0 mismatched structs (census.py, own grammar).
- [x] Port module generated: `crates/fo3_physics/src/filescope_staging_data.rs` (2,900 lines, generated table — S1/S3/S5/S6a precedent vs the 400-line guideline), registered in lib.rs. Generator re-run byte-identical (md5 `0ec3f5b753557b694aec22a180a13067`) ✓. Decompiler identifiers in port code: 0 (grep FUN_/DAT_ = 0 hits).
- [x] Scoped cargo test under flock: `cargo test -p fo3_physics` exit 0 — **47 passed, 0 failed** (44 lib + 1 + 2 across the crate's test binaries). New DL-S6c tests (4, all ok): manifest-vs-extractor element diff (every field of every struct incl. bits, every global's VA/name/type/init_bytes, every enum value), RagdollInstance literals (size 48, offsets 0/4/6/8/20/32/44), Pose32 literals (size 32, align 16, 8 fields), Matrix43 literals (size 64, align 16, 16 float fields).
- [x] Warnings: **0 in all touched files** (filescope_staging_data.rs, lib.rs — grep of a fresh `cargo check -p fo3_physics` output); 11 pre-existing warnings in untouched files left as-is.
- [x] Commit (see final report).

## Per-row outcome (12/12 accounted; all landed as manifest, holds are sub-elements)
| row | structs | fields | known-offset | globals | size−1 structs |
|---|---:|---:|---:|---:|---:|
| G083:5 | 5 | 22 | 22 | 14 | 0 |
| G083:6 | 4 | 24 | 24 | 18 | 0 |
| G091:17 | 16 | 75 | 75 | 21 | 0 |
| G345:99 | 6 | 1 | 1 | 63 | 0 |
| G345:101 | 1 | 0 | 0 | 46 | 0 |
| G345:210 | 12 | 5 | 4 | 73 | 1 |
| G345:308 | 5 | 3 | 3 | 107 | 0 |
| G345:349 | 5 | 175 | 175 | 36 | 0 |
| G345:410 | 7 | 76 | 76 | 81 | 0 |
| S021:515 | 7 | 25 | 25 | 267 | 0 |
| S022:498 | 48 | 278 | 223 | 142 | 10 |
| G349:409 | 1 | 0 | 0 | 314 | 0 |
| **total** | **117** | **684** | **628** | **1,182** | **11** |

(Per-row numbers generated from the committed extract_out.txt, data lines only. S022's 48 structs are the trace-named CSpeedTreeRT ×21 / Alloc ×26 / W474Tree ×1 stand-in blocks the decomp file re-declares per region — same-name duplicate handling as S6a/S6b.)

## Held sub-elements (named, not counted as diffs)
- **56 fields with offset −1** (of 684): canon type is a stand-in/local/header type whose size cannot be determined from the 16 canon files (S022:498: 55, G345:210: 1). Field name/type/array-length are transcribed; offset and the sizes of **11 structs** containing such fields are recorded as −1.
- **Staging globals' initial values (all G345/S022/G349 rows + most others)**: held-named per the audit's verified VALUE-EXTRACTION BLOCKER — the staging VAs (0x011f4xxx–0x011f9xxx, 0x011c5fxx, 0x0117xxxx, 0x012685xx) do not map to any writable section of the shipped PE (they fall in .rsrc or the .data BSS tail), and the vtable VAs lie in the BSS tail; the decomp text gives declarations and VA identities only, no initializers. Landed: VA + declared type for all 1,182 globals. Where a VA DOES map into .data/.rdata raw (21 globals in the Havok files, S021's DAT_00f72598/DAT_00f73220 et al.), init_bytes (first 16 bytes) are landed from the exe.
- **G345:101**: variant file declares the same extern set as G345:99's main file (verified in canon text); landed as its own file entry (46 globals, 1 struct) — no additional file-scope data of its own, exactly as its trace states.
- Per SPEC §2.1 modernisation handling: Havok layouts superseded by the modern physics path are still recorded as manifests — recording is the deliverable for all 12 rows.

## Element census (counted from extractor data lines only)
- Elements: 684 fields + 117 struct sizes + 1,182 globals + 1 enum / 2 enum values = **1,985**.
- Before: 1,985 differing (all absent in the BASE port).
- After: **0 differing** among transcribed elements, proven by the test suite above (the manifest test re-reads the committed extractor output and element-diffs every field of every record — all fields, incl. bit widths — plus every global and enum value).
- Completeness proof (independent census.py, own declarator grammar, definition stated above before counting): **declared 684 = landed 684, dropped 0, 0 mismatched structs**.
- Held elements (named above, not counted as diffs): 56 field offsets, 11 struct sizes, staging globals' initial values.

## Extractor hardening over the S6b base (each item = a brief-mandated declarator form)
- __declspec(align(N)) PRESERVED as MSALIGN(N) marker and applied (block + field level, incl. tail rounding): Pose32 32B/align16 ✓, Matrix43 64B/align16 ✓.
- Bitfields: width captured; same-type consecutive bitfields share allocation units of the declared type's size in compute().
- Constant-expression array lengths EVALUATED (literals, identifiers from #define/enum/const-int in the same file, scoped identifiers, arithmetic) via arr_len_eval; unresolvable → arr=None hold (offset −1), never dropped.
- Function-pointer members parsed (`ret (*name)(args)` → 4-byte field).
- Declarator-less anonymous unions/structs FLATTENED into the enclosing block in compute() (members are enclosing members, recursively; union members share the block offset; block takes largest member size/alignment); a slot record only for anonymous blocks WITH a declarator (the S6b-FIX3 slot-for-memberless behaviour was reversed for this slice per the brief's census definition).
- Multiple-base class blocks: base list parsed, bases laid in declaration order; scoped bases resolve by last component.
- Template instantiations resolve to the template block's layout before the pointer test (first run sized hkArray_ce24<ReferenceObject*> as 4 via the `*` inside <>; fixed → 12; RagdollInstance_ce24 now size 48, offsets 0/4/6/8/20/32/44 = trace-exact).
- Prose-trace selection guarded: name_key applied to both sides, keys <4 chars or stand-in prefixes (FUN/DAT/Cls/S) never key-match (first run: trace token FUN_00ba8140 keyed to "FUN" and swept in 99 blocks of f3blk_00ba0000_o2.cpp).
- Global-type block selection restricted to trace-named globals of rows with no name-selected block (lands S021's CornerVec/Color; file-wide application swept in 540 structs and was rejected).
- File-scope statics named by the trace captured (G345:99 ms_pStringTable).
- Globals carry init_bytes (first 16 bytes) only when the VA maps into the shipped exe's .data/.rdata raw range; staging VAs in .rsrc/BSS emit bytes=- (the audit's VALUE-EXTRACTION BLOCKER). S021 verification: DAT_00f72598 bytes = float3 (1.0,0,0) axis basis ✓; DAT_00f73220 = four 1.0 floats ✓.

## Scan bounding statement
No disassembly scan is performed by this slice. Every landed value comes from canon source (a) (struct bodies and extern/static declarations in the rows' canon decomp files) per SPEC §2.1 priority, plus raw exe bytes for the init_bytes of globals whose VA maps into .data/.rdata. (Any scan, had one been used, would have been bounded by the next VA of the GLOBAL function set harvested from the whole canon tree — never by the target file's own VAs alone. The extractor header records TEXT_SCAN none.)
