# S2-CK-N4A STATUS — compile check slice N4-A commit 2a90c7c
Started: 2026-12-06 (subagent)
Target: commit 2a90c7c branch port/s2-w99 parent b16892b, PC A:\Project\openfo3-s2-w99
Files: ni_map_dtors.rs (new), lib.rs, ni_runtime_dtors.rs
State: PC verified HEAD=2a90c7c clean, blobs recorded, archive created PC SHA256 bacd31bbe57265d77b856a044f9d30469d29e2ba6078e0b85262c5bcf04c7a26, scp in progress
PC HEAD: 2a90c7c6ee3e4c28fde8d235f1133e4fbbb6734b clean, branch port/s2-w99, parent b16892b OK
Archive note: first tar.gz (PC SHA256 bacd31bbe57265d77b856a044f9d30469d29e2ba6078e0b85262c5bcf04c7a26) matched PC==VM but GNU gzip on VM reported unexpected EOF; regenerated as uncompressed tar on PC, PC tar -tf OK 527 entries.
Archive (used): ck-n4a-v3.tar SHA256 PC e2c02c3a361214c8aaa416e27eb2e21ccab03de346bd106352785fce5821abf3 == VM e2c02c3a361214c8aaa416e27eb2e21ccab03de346bd106352785fce5821abf3 MATCH, 16537600 bytes
Blobs LF-normalized == PC git objects: ni_map_dtors.rs a2d8a2f39c369c16ef4be9bf2132bdb913f9d112; lib.rs 1076165f206cd7df0284365ab988bb50964cf088; ni_runtime_dtors.rs cb6ce5ab20d820aef552622d88282ce7f3a8f926 — ALL MATCH (raw extracted files are CRLF)
Extracted, all mtimes reset to now.
Stage: cargo checks under flock

## VERDICT: PASS
- cargo 1.99.1 / rustc 1.99.1, flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch
- check -p fo3_gamebryo_core: EXIT 0, 0 errors, 3 warnings (fo3_esm x2: image_space.rs:32 unused import Read, dial.rs:471 unused mut; geometry.rs:1072 x1 unused_assignments world) - all pre-existing known
- check -p fo3_gamebryo_core --tests: EXIT 0, 0 errors, 6 warnings (above 3 + bs_simple_array_dtors.rs:1154/1158 x2 unused variable header, reserved_noops.rs:41 x1 fn pointer comparison) - all pre-existing known
- ni_map_dtors.rs / ni_runtime_dtors.rs / lib.rs warnings: 0 in both forms; none of the three filenames appears in either log
- Logs: step2-scratch-ck-n4a/check-normal.log, check-tests.log
