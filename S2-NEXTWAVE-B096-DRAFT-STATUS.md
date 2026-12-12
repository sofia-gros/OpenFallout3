# S2-NEXTWAVE-B096-DRAFT STATUS (final)

- Lane: VM only (PC use banned, owner gaming 2026-12-06). No RA called, no
  self-PASS; this is draft only, verification is a later phase.
- Extraction basis: typefamily.tsv bundle=B096 set extracted directly →
  108 rows, all ledger-G348.tsv, canon src/staging/blk_00ca0000_o2.cpp,
  verdict all 関数がない未実装. No GEN-CLEAR rows in the bundle.
  Extract saved at step2-scratch-nextwave-b096/rows.json, traces at
  traces.txt / traces.json.
- Clone: git clone --local from vm-drafts/BASE into vm-drafts/b096. The
  branch nextwave-b096-draft did not exist in BASE (only main), so the
  clone was made from main and the branch created locally; origin
  removed, no push. No execution-risk notice appeared on the clone, so
  the normal in-clone path was used (no scratch fallback).
- Trace recovery: line 281's ledger trace is truncated mid-switch; the
  full body was recovered from f3_decomp blk_00ca0000_o2.cpp
  (@f3 0x0091b810: cases 0→handler A, 1/2/7→handler B).
- HELD rows (5): lines 288/289/290/291 drafted — they are pure
  field/address computations with fully determined traces (precedent:
  prior lanes drafted trivial getters). Line 229 is a named hold: it
  returns the address of an unmodelled global singleton whose value
  cannot be represented without inventing data.
- Placement: all modules in crates/fo3_gamebryo_core (b096_arrays,
  b096_arrays_b, b096_arrays_c, b096_cells, b096_cells_b, b096_serial,
  b096_serial_b, b096_serial_c, b096_entries, b096_entries_b,
  b096_holders, b096_misc), registered in lib.rs. Each file ≤ 400
  lines. Unmodelled callees and data-section constants are named
  seams (function pointers / value parameters); nothing invented.
  Notable trace-faithfulness notes: line 344's variable shifts use
  x86 count masking (wrapping_shr); line 204's null-pointer test was
  corrected after measurement showed the original faults the same
  way on iteration 2; line 309's unconditional self-call is modelled
  as a single seam dispatch; line 241's key split (slot/index) is
  taken as seam-supplied fields.
- Tests (measured, single flock per run, check+test in one lock
  acquisition): cargo check --tests clean for the new modules;
  b096-filtered run: 37 passed / 0 failed (execution confirmed from
  the test runner output listing all 37 tests). Full crate suite:
  1050 passed / 0 failed. Private CARGO_TARGET_DIR under scratch was
  deleted after the runs.
- Warnings in touched files: 0 remaining (three unnecessary-unsafe
  and unused-static warnings found during the run were fixed).
- Commit: 45108a5 (branch nextwave-b096-draft, local only, not pushed).

## Row table (ledger-G348 line / VA / disposition)

| line | VA | disposition |
|---|---|---|
| 186 | 0041cad0 | drafted in b096_arrays |
| 189 | 004478c0 | drafted in b096_arrays |
| 191 | 0046ee70 | drafted in b096_arrays |
| 192 | 0049fac0 | drafted in b096_arrays |
| 194 | 004d58c0 | drafted in b096_cells |
| 197 | 0054e950 | drafted in b096_cells |
| 199 | 0056fa90 | drafted in b096_arrays |
| 200 | 0057b4d0 | drafted in b096_cells |
| 203 | 005aaa20 | drafted in b096_arrays |
| 204 | 005b9110 | drafted in b096_arrays |
| 205 | 005e5240 | drafted in b096_arrays |
| 207 | 00602700 | drafted in b096_arrays |
| 208 | 006fbf40 | drafted in b096_cells |
| 225 | 008f9a10 | drafted in b096_cells |
| 229 | 00901e10 | named-hold: returns address of unmodelled global singleton (CpuOpaque), value not representable without invention |
| 231 | 0090c9b0 | drafted in b096_cells_b |
| 233 | 0090f040 | drafted in b096_cells_b |
| 234 | 0090f260 | drafted in b096_cells_b |
| 235 | 0090fb20 | drafted in b096_serial |
| 236 | 0090fc70 | drafted in b096_serial |
| 238 | 00910440 | drafted in b096_entries |
| 239 | 00910490 | drafted in b096_arrays_c |
| 240 | 00910640 | drafted in b096_arrays_c |
| 241 | 00910760 | drafted in b096_entries |
| 242 | 00910a40 | drafted in b096_cells_b |
| 243 | 00910a60 | drafted in b096_arrays_c |
| 244 | 00910c50 | drafted in b096_entries |
| 245 | 00910cf0 | drafted in b096_entries |
| 246 | 00910dc0 | drafted in b096_serial |
| 249 | 009111a0 | drafted in b096_entries |
| 250 | 00911230 | drafted in b096_holders |
| 252 | 00911700 | drafted in b096_entries |
| 253 | 00911730 | drafted in b096_entries |
| 254 | 00911780 | drafted in b096_entries |
| 255 | 00911820 | drafted in b096_serial |
| 256 | 00912040 | drafted in b096_entries_b |
| 257 | 00912360 | drafted in b096_entries_b |
| 259 | 009123e0 | drafted in b096_entries |
| 260 | 00912430 | drafted in b096_holders |
| 261 | 009126d0 | drafted in b096_entries_b |
| 262 | 00912760 | drafted in b096_entries_b |
| 263 | 009127d0 | drafted in b096_entries |
| 264 | 00912a00 | drafted in b096_entries |
| 265 | 00912a50 | drafted in b096_entries |
| 266 | 00912ac0 | drafted in b096_entries |
| 267 | 00912c00 | drafted in b096_entries |
| 268 | 00913090 | drafted in b096_serial_c |
| 269 | 00917240 | drafted in b096_entries |
| 270 | 009172b0 | drafted in b096_arrays_b |
| 271 | 00917370 | drafted in b096_misc |
| 272 | 00917f90 | drafted in b096_entries_b |
| 273 | 00918100 | drafted in b096_entries_b |
| 274 | 00918270 | drafted in b096_entries_b |
| 275 | 009191f0 | drafted in b096_entries_b |
| 277 | 0091a280 | drafted in b096_entries_b |
| 278 | 0091a580 | drafted in b096_entries_b |
| 279 | 0091b6d0 | drafted in b096_entries_b |
| 281 | 0091b810 | drafted in b096_entries_b |
| 282 | 0091b910 | drafted in b096_holders |
| 283 | 0091bb00 | drafted in b096_entries_b |
| 284 | 0091bcd0 | drafted in b096_serial |
| 285 | 0091c190 | drafted in b096_holders |
| 287 | 0091d0c0 | drafted in b096_holders |
| 288 | 0091dd50 | drafted in b096_holders [HELD row drafted: pure field/address computation, fully determined trace] |
| 289 | 0091dda0 | drafted in b096_holders [HELD row drafted: pure field/address computation, fully determined trace] |
| 290 | 0091ddd0 | drafted in b096_holders [HELD row drafted: pure field/address computation, fully determined trace] |
| 291 | 0091dde0 | drafted in b096_holders [HELD row drafted: pure field/address computation, fully determined trace] |
| 292 | 00921850 | drafted in b096_holders |
| 293 | 00921ba0 | drafted in b096_serial |
| 294 | 00922550 | drafted in b096_holders |
| 295 | 00922580 | drafted in b096_holders |
| 305 | 0092ab00 | drafted in b096_holders |
| 306 | 0092ab40 | drafted in b096_holders |
| 307 | 0092ab80 | drafted in b096_holders |
| 308 | 0092ac20 | drafted in b096_holders |
| 309 | 0092ac40 | drafted in b096_holders |
| 310 | 0092bf20 | drafted in b096_holders |
| 312 | 0092c0c0 | drafted in b096_holders |
| 313 | 0092c160 | drafted in b096_holders |
| 314 | 0092c220 | drafted in b096_holders |
| 315 | 0092c440 | drafted in b096_holders |
| 316 | 0092c5e0 | drafted in b096_holders |
| 317 | 0092c650 | drafted in b096_holders |
| 318 | 0092c740 | drafted in b096_holders |
| 320 | 0092ca80 | drafted in b096_serial_b |
| 321 | 0092cbf0 | drafted in b096_holders |
| 322 | 0092cc70 | drafted in b096_holders |
| 323 | 0092ccc0 | drafted in b096_holders |
| 324 | 0092cd30 | drafted in b096_holders |
| 325 | 0092d520 | drafted in b096_holders |
| 326 | 0092d670 | drafted in b096_serial_b |
| 327 | 0092da00 | drafted in b096_holders |
| 329 | 0092db30 | drafted in b096_holders |
| 330 | 0092dba0 | drafted in b096_arrays_b |
| 331 | 0092dc90 | drafted in b096_serial_b |
| 332 | 0092f490 | drafted in b096_holders |
| 333 | 0092f610 | drafted in b096_holders |
| 334 | 0092f8e0 | drafted in b096_arrays_b |
| 337 | 00930e00 | drafted in b096_serial_b |
| 338 | 00930eb0 | drafted in b096_holders |
| 339 | 009313e0 | drafted in b096_serial_b |
| 340 | 009434b0 | drafted in b096_misc |
| 341 | 00943530 | drafted in b096_misc |
| 342 | 00944950 | drafted in b096_misc |
| 343 | 0094f620 | drafted in b096_serial_b |
| 344 | 00954ba0 | drafted in b096_misc |
| 345 | 00954db0 | drafted in b096_misc |
| 348 | 00ab0910 | drafted in b096_entries_b |