# S2-W1-BSA lane status

Worktree: A:\Project\openfo3-s2-w09 (branch port/s2-w09), base 2413b32.
Scope (per assignment): BSA hashing in fo3_bsa only - ledger-S023 rows
00bccb20 (name hash), 00bccca0 (directory/file hash split), data row
01069244 (extension code table). Other S023 divergent rows
(00bc95f0/00bc97a0/00bcb240/00bcb7c0 archive lookup/open, facegen rows)
are outside this lane's assignment summary (BSA hashing replacement).

Coordinator process update acknowledged (2026-12-04 follow-up): drafting
from the f3_decomp C++ bodies as primary source, ledger traces as check.
The two hash bodies were read directly from
f3_decomp/src/f3staging/f3blk_00bc0000_o2.cpp (name hash at line 3138,
directory/file split at line 16344) and cross-checked against the
ledger-S023 traces - they agree element for element.

DONE 2026-12-04 ~23:47 JST - commit d009b0a (local only, no push):
- crates/fo3_bsa/src/hash.rs rewritten: name_hash core (canon byte
  layout + hash step c + (h<<6) + (h<<16) - h, empty-name early return),
  EXTENSION_CODES table (6 entries, index order "", .nif, .kf, .dds,
  .wav, .adp) with byte-wise wrapping ADD of the index-derived 0x80
  bits; split_path + hash_directory_and_file (canon dir/file split);
  hash_folder/hash_filename rebuilt on them; '/' substitution removed.
- crates/fo3_bsa/src/lib.rs: export hash_directory_and_file.
- Unit tests carry expected values from an independent Python model of
  the decomp bodies (step2-scratch-bsa/model.py).
No builds/tests run in this lane (verification queue).

Unproven edges (for the verification lane):
- The canon lowercase helper's body is outside the canon file (only its
  declaration is in f3blk_00bc0000_o2.cpp:3137); implemented as ASCII
  lowercase per the ledger trace description.
- Canon split uses fixed buffers (drive 16 / dir 260 / fname 260 /
  ext 16) with failure semantics on overflow; not emulated (paths whose
  components exceed those sizes).
- hash_folder("") now returns the hash of "." (canon empty-directory
  substitution), changing root-folder lookup behaviour vs the old port;
  the real-BSA differential tests in the verification queue are the
  arbiter.
