# S2-CK-LOADSAVE-T3-2-FIX STATUS

Lane: S2-CK-LOADSAVE-T3-2-FIX — VM cargo-check pre-check for T3-2 fix commit
Commit under check: 8fe09ad56ba6746af11d79ed6f929450c5bc7068
PC worktree: A:\Project\openfo3-s2-w13 (branch port/s2-w13)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-t3-2fix/

## Stages
- [ ] Started 2026-12-05 11:59 JST
- [x] PC rev-parse named commit — returned exactly 8fe09ad56ba6746af11d79ed6f929450c5bc7068
- [x] PC git archive + SHA-256/size — SHA-256 2AF98889744B9419C16576C51C5D7E3509F4461F9C210132525492B55A5DA5E7, size 10270720 bytes (A:\tmp\t3-2fix-8fe09ad.tar)
- [x] scp tar to VM, SHA-256 match verified — VM 2af98889744b9419c16576c51c5d7e3509f4461f9c210132525492b55a5da5e7 == PC value, size 10270720 bytes both sides; transfer completed before extraction
- [x] Python tarfile extraction with per-member length checks — 441 members, 0 length mismatches
- [x] Confirm stream_load_save.rs version-gated item loader — present: `load_blend_interp_item` (line 1906) called from `load_blend_interpolator`; priority read is version-gated — read_u8 path for stream_version >= 0x0a01_006e (and in the >= 0x0a01_0070 branch), priority_from_i32(read_i32) below 0x0a01_006e; file size 140810 bytes
- [x] VM cargo check -p fo3_nif (flock, CARGO_BUILD_JOBS=2) — exit 0, 0 warnings, 0 errors, finished in 18.84s; toolchain cargo/rustc 1.99.1; full log: ~/workspace/openfallout3/step2-scratch-ck-t3-2fix/cargo-check.log

Result: PASS
- Evidence commit: 8fe09ad56ba6746af11d79ed6f929450c5bc7068 (PC rev-parse returned exactly this)
- Tar: A:\tmp\t3-2fix-8fe09ad.tar, 10270720 bytes, SHA-256 PC 2AF98889744B9419C16576C51C5D7E3509F4461F9C210132525492B55A5DA5E7 == VM 2af98889744b9419c16576c51c5d7e3509f4461f9c210132525492b55a5da5e7 (match)
- Extraction: 441 members, 0 per-member length mismatches
- stream_load_save.rs: version-gated item loader confirmed (load_blend_interp_item; read_u8 priority path gated at 0x0a01_006e / 0x0a01_0070, i32 form below)
- cargo check -p fo3_nif: exit 0, warnings 0
