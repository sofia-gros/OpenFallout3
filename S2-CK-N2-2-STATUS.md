# S2-CK-N2-2 STATUS — COMPLETE
Target: 643eb4d03dace7bda3ede896e7aab6cbe8f9a169 branch port/s2-w92 parent dbe619f
Changed: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs only (verified via PC git show --stat: 1 file, 80+/32-)
Toolchain VM: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (cargo not on PATH initially; prior CK lanes' path used)

## Hashes
PC archive: A:\tmp\s2-ck-n2-2-643eb4d.zip size 7880090
PC SHA256: 3885FA47C1A20D9822298EEAD03A9FF0E99DBF7A6050DC20E98423517D74E48A
VM SHA256: 3885fa47c1a20d9822298eead03a9ff0e99dbf7a6050dc20e98423517d74e48a MATCH
PC blob hash (git rev-parse commit:path): d5782c1f59d5d579453b59f242615b59ac687da8
VM LF-normalized blob sha1 of extracted file: d5782c1f59d5d579453b59f242615b59ac687da8 MATCH (extracted file had CRLF; normalized CRLF->LF before hashing)
Extracted to scratch src/, ALL files' mtimes reset to now before building.

## cargo check -p fo3_gamebryo_core (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR)
Exit: 0. Errors: 0. Warnings: 3 actual (plus 2 summary lines)
- fo3_esm image_space.rs:32 unused import Read (pre-existing, other crate)
- fo3_esm dial.rs:471 variable does not need mut (pre-existing, other crate)
- fo3_gamebryo_core geometry.rs:1072 value assigned to world never read (pre-existing, other file)
- ni_runtime_dtors.rs: 0 warnings
Log: step2-scratch-ck-n2-2/check1.log

## cargo check -p fo3_gamebryo_core --tests (same flock/env)
Exit: 0. Errors: 0. Warnings: 8 actual (plus 2 summary lines)
- Same 3 as above
- bs_simple_array_dtors.rs:1154,1158 unused variable header x2 (pre-existing, other file, test only)
- reserved_noops.rs:41 function pointer comparisons (pre-existing, other file, test only)
- ni_runtime_dtors.rs:3509,3548 value assigned to blends_block never read x2 (test only)
  NOTE: these 2 are PRE-EXISTING, NOT new: identical blends_block code exists verbatim in parent dbe619f (verified via PC git show parent:path | Select-String blends_block) and the commit diff dbe619f..643eb4d contains no blends_block lines / does not touch that region. So 0 NEW warnings attributable to this commit's changes in ni_runtime_dtors.rs.
Log: step2-scratch-ck-n2-2/check2.log

## Verdict: PASS
Archive + blob hashes match, both check forms exit 0, 0 errors, 0 new warnings attributable to ni_runtime_dtors.rs. Caveat for parent: --tests surfaces 2 pre-existing warnings physically inside ni_runtime_dtors.rs test code (lines 3509/3548), unchanged from parent; lib check has 0 in that file. If the gate is read as absolute-zero in-file warnings for --tests regardless of pre-existence, that literal reading would differ — flagged explicitly here rather than hidden.
