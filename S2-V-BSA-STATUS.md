# S2-V-BSA verification status

Lane: S2-V-BSA (verification, Step C protocol). Target: commit d009b0a
on A:\Project\openfo3-s2-w09 (branch port/s2-w09) — BSA canon name hash
+ extension-flag table (implementation lane S2-W1-BSA).

## Verdict: PASS

Scope of this PASS — exactly these ledger-S023 rows:
- 00bccb20 (BSA filename hash body) — was 関数あるが中身が違う → verified-PASS
- 00bccca0 (directory/file hash split body) — was 関数あるが中身が違う → verified-PASS
- 01069244 (extension code table, data row) — was データ差異 → verified-PASS

NOT covered (not claimed by the diff, confirmed untouched): the S023
archive lookup/open rows 00bc95f0 / 00bc97a0 / 00bcb240 / 00bcb7c0 and
the remaining S023 rows (facegen rows, AFEvent data row). They stay in
their audit state for a later BSA archive lane.

## Independent element re-audit (against canon, done FIRST)

Canon sources read directly: ledger-S023.tsv traces for the 3 rows;
f3_decomp bodies in f3blk_00bc0000_o2.cpp (name hash @0x00bccb20,
dir/file split @0x00bccca0); audit/rdata-values.md item 10 for the
table bytes. PC files at d009b0a verified byte-identical (SHA-256) to
the copies audited: hash.rs d5f86ab9…, lib.rs 75505333….

1. Name hash — every element matches:
   - byte layout: byte0=last char, byte1=second-last, byte2=length,
     byte3=first char, bytes4..8=middle hash (u32) — as canon.
   - first char lowercased first; if 0 → return all-zero immediately,
     extension NOT processed (port: same early return).
   - middle loop only when name[1] and name[2] both non-zero; step is
     exactly c + (h<<6) + (h<<16) − h in wrapping u32 (port hash_step);
     count starts at 3 and increments per hashed char; after the loop
     second_last = lower(p[0]), last = lower(p[1]).
   - short-name branches: length 2 (last = lower(name[1]),
     second_last = 0) and length 1 (last = first, second_last = 0).
   - extension: lowercased into a 16-byte buffer while its hash is
     accumulated with the same step, then ADDED (wrapping) to the name
     hash — port identical. No '/'→'\\' substitution anywhere (port
     test asserts generate_hash("a/b") != generate_hash("a\\b")).
2. Independent recomputation: the verifier's own transliteration of
   the canon C++ body (step2-scratch-v-bsa/verify_hash.py, written from
   the decomp text, not from the lane's model.py) reproduced ALL 13
   expected values asserted in the port's unit tests, incl.:
   - ("file", ".adp") = 0x8c617ba8e604ec65 (flag bits 0x80008000 over
     the no-flag base, per ledger implied table)
   - ("10mmpistol", ".nif") = 0xa686a5a7310aef6c; (".NIF") identical
   - ("file", .nif/.kf/.dds/.wav/.ogg/"") all match; ("", ".nif") = 0;
     "a"/"ab"/"abc" short-name values match.
   Extra verifier-chosen cases (x+.adp, AbC+.WAV, a+.kf) agree between
   the verifier's model and the lane's independent model.
3. Extension-flag table — port EXTENSION_CODES has exactly the 6 canon
   entries in index order: [0]="" code 0x00000000, [1]".nif"
   0x66696e2e, [2]".kf" 0x00666b2e, [3]".dds" 0x7364642e, [4]".wav"
   0x7661772e, [5]".adp" 0x7064612e — no invented, no missing entries.
   Flag application is canon's byte-wise wrapping ADD of
   (i<<5)&0x80 → first, (i<<6)&0x80 → last, (i<<7)&0x80 → second_last,
   first match breaks — port identical. Implied packed flags by index
   (0 / 0x8000 / 0x80 / 0x8080 / 0x80000000 / 0x80008000) match the
   ledger's implied table, .adp = 0x80008000 confirmed numerically.
4. Dir/file split (00bccca0): port split_path = drive (2 chars when
   [1]==':') / directory (through the last '\\' or '/') / file name /
   extension (last '.' of the final component); file hash from
   name+ext; directory string = drive+directory, "." substituted when
   empty, exactly one trailing '\\' stripped, hashed with NO extension
   — all canon elements present. hash_directory_and_file is the
   canon-shaped entry; hash_folder/hash_filename rebuilt on the same
   preparation.
5. Scope: diff = crates/fo3_bsa/src/hash.rs (rewritten) +
   crates/fo3_bsa/src/lib.rs (one line: export hash_directory_and_file)
   only. reader.rs / archive open / lookup untouched; the commit does
   not claim the lookup/open rows. No other BSA behaviour changed.
6. Naming rule: grep for FUN_/DAT_/Cls_ over crates/fo3_bsa/src/*.rs at
   d009b0a = zero hits (code and comments).

Unproven edges (disclosed by the lane, confirmed, not blocking these
rows): the canon lowercase helper's body is outside the canon file —
ASCII lowercase assumed (matches the ledger trace description; bytes
≥0x80 unchanged under both readings); canon's fixed split buffers
(drive 16 / dir 260 / fname 260 / ext 16) overflow-failure semantics
are not emulated (component sizes beyond those buffers).

## Scoped build + test (PC, windowless, after re-audit)

- Disk gate first: A: 125.8 GB free / C: 32.66 GB free — both ≥30 GB.
- CARGO_TARGET_DIR=A:\tmp\s2t-w09 (private), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- cargo check -p fo3_bsa -p fo3_vfs -p fo3_render -p fo3_ui
  -p fo3_testbed -p fo3_viewer (fo3_bsa + all direct dependents):
  PASS (CHECK_EXIT=0, warnings only, pre-existing).
- cargo test (same package set): PASS (TEST_EXIT=0) —
  144 passed / 0 failed / 2 ignored across 15 test binaries:
  fo3_bsa 4/4 (incl. the 4 new hash tests), fo3_vfs 8/8,
  fo3_render 42/42, fo3_ui 36/36 (golden suites pass in this tree),
  fo3_testbed 0, fo3_viewer 54 passed + 1 ignored (+1 doc-test
  ignored). No stale-golden failure in scope.

## Records

- STEP2-STATUS.md updated: the 3 rows flipped to verified-PASS
  (totals 4 → 7 rows; a concurrent SLOPE flip landed during this
  verification), per-file entry added, semaphore line moved
  (S2-V-BSA marked DONE in the queue; slot released).
- No code was fixed by this lane (verification only). No pushes.
