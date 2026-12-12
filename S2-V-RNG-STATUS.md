# S2-V-RNG verification status — verdict: verified-PASS

- Lane verified: S2-W1-RNG, commit f4b9ca7 on branch port/s2-w07,
  worktree A:\Project\openfo3-s2-w07.
- Files: crates/fo3_ui/src/rng.rs, crates/fo3_combat/src/rng.rs,
  crates/fo3_ui/src/lib.rs, crates/fo3_combat/src/lib.rs.
- Canon: ledger-G023.tsv rows 0086c440 / 0086c460 / 0086c4b0;
  f3_decomp src/f3staging/f3blk_00860000_o2.cpp (ctor :1495-1500,
  draw :1510-1511, seed :3776-3779).
- Verified 2026-12-04 ~23:50 JST. STEP2-STATUS.md flipped to
  verified-PASS for the 3 G023 rows.

## 1. Independent element re-audit (diff vs canon) — PASS, every element

- Header words: ctor writes 1 / 0 (canon a0=1, a4=0) — both crates. PASS
- Index constants: ctor index = STATE_WORDS+1 = 625 (canon 0x271);
  twist threshold index >= 624. PASS
- Seed fill: state[0]=seed; state[i]=state[i-1] wrapping_mul 69069 for
  i in 1..624; index left at 624 (canon loop leaves index=624, so the
  first draw twists without reseeding). PASS
- Twist loop 1: k < 227 (= 624-397), state[k] = state[k+397] ^
  (value>>1) ^ MATRIX[value&1], value = (state[k]&0x80000000) |
  (state[k+1]&0x7fffffff). PASS
- Twist loop 2: k < 623, state[k] = state[k-227] ^ ... (written as
  k - (624-397)). PASS
- Wrap word: value from state[623] high bit | state[0] low 31 bits;
  state[623] = state[396] ^ (value>>1) ^ MATRIX[value&1]
  (396 = TWIST_DISTANCE-1). PASS
- Matrix table {0, 0x9908b0df}. PASS
- Tempering: none — result is the raw state[index++]. PASS
- Bound rule: maximum==u32::MAX (canon -1u) or 0x7fff -> result &
  maximum; otherwise result % maximum. PASS (both in fo3_ui
  bounded_draw and the UiRng::below default; fo3_combat next_word is
  the unbounded draw, equivalent to maximum=0xffffffff.)
- maximum==0: returns 0 BEFORE any index/state access — consumes
  nothing, triggers no reseed/twist. PASS
- Reseed condition: lazy tick reseed only when index == 625, inside
  the index>=624 branch, before the twist; after seeding index=624
  so the twist runs immediately. PASS
- False doc comment: the old "FUN_0086c4b0 equivalent" claim and the
  FUN_0044a2d0 / FUN_00401eb0 / _DAT_00dbb288 references are gone. PASS
- Decompiler identifiers: grep of all added diff lines for FUN_ /
  DAT_ / XorShift = zero hits. PASS
- Note (not a divergence): fo3_combat next_f32 scaling changed from
  the old xorshift-era ((v>>40) as f32)/2^24 to word x 2^-32, the
  canon scale already used by fo3_ui next_unit.

## 2. Independent golden-vector recomputation — PASS

Verifier's own Python mirror transcribed directly from the decomp
bodies (step2-scratch-rng/verify-mirror.py; NOT the lane's mirror):

- seed 1 fill: state[1]=0x10dcd, state[2]=0x1c587629,
  state[3]=0xa6ffb3d5, index after seed = 624 — matches embedded test.
- seed 1 raw draws: 0xff709c84, 0x4d2dd992, 0xee891f70, 0xae5f6fd6,
  0x2f73f25c, 0x6679d12a, 0x1da96d18, 0x2bbea71e — matches all 8
  embedded values in fo3_ui test and the 3 in fo3_combat test.
- seed 42 below(100): 75, 7, 47, 51 — matches (test asserts 75, 7).
- seed 42 below(0x7fff): 0x22d3 — matches embedded test.
- below(0): returns 0, index unchanged (624), next below(100) still
  75 — matches embedded test.

## 3. Scoped build + test (PC, windowless) — PASS

- Free space before run: A: 126.8 GB, C: 32.7 GB (both above the
  30 GB floor).
- CARGO_TARGET_DIR=A:\tmp\s2t-w07 (private), CARGO_BUILD_JOBS=6,
  cargo C:\Users\metal\.cargo\bin\cargo.exe, script staged at
  A:\Project\openfo3-re\staging\verify-test-w07.ps1.
- cargo check -p fo3_ui -p fo3_combat: CHECK_EXIT=0.
  (One warning: unused import `Read` in fo3_esm, a dependency crate —
  pre-existing, unrelated to this commit.)
- cargo test -p fo3_ui -p fo3_combat: TEST_EXIT=0.
  Per-binary: 24 + 3 + 36 + 1 + 2 + 0 + 0 = 66 passed / 0 failed.
  All 7 rng tests ok: seed_fill_is_linear_congruential,
  raw_draws_match_original_sequence, below_applies_original_bound_rules,
  global_rng_is_deterministic (fo3_ui); global_rng_is_deterministic_and_in_range,
  raw_words_match_original_sequence, scripted_cycles (fo3_combat);
  plus unit_scale_matches_original.
- No stale-golden issue: no golden/differential test failed, so the
  BARTER-style stale-expectation distinction did not arise.
- Full log: step2-scratch-rng/verify-build-log.txt (VM workspace).

## Outcome

Both halves PASS -> G023 rows 0086c440 / 0086c460 / 0086c4b0 flipped
to verified-PASS in STEP2-STATUS.md (entry dated 2026-12-04 ~23:50 JST).
No code or test data was changed by this verification lane.
