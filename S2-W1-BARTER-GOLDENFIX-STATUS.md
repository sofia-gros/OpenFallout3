# S2-W1-BARTER-GOLDENFIX status — regenerate merchant golden rows from canon

- Lane: S2-W1-BARTER-GOLDENFIX (test-data fix only, NO code changes, NO
  builds/tests). Worktree A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base commit: 059debd (BARTER implementation, verified element-PASS by
  S2-V-BARTER). Fix commit: **5251671468ad1cebcb993a48258d5b30098c038a**
  ("test data - regenerate merchant golden rows from canon"), local only,
  tree clean after commit.
- File changed (only): crates/fo3_ui/tests/golden_formulas.tsv —
  98 lines changed (49 merchant_buy + 49 merchant_sell, TSV lines 352-449),
  every other row byte-identical (verified by byte-wise diff of old vs new:
  98 differing lines, all merchant_*; CRLF endings preserved).
  SHA-256 of new TSV: ef0734f6c1bcccc800de20e377c88f9d07f9cd51cc1e1d4c326bd4b127159e68
  (verified on the PC after scp; git diff --stat: 98 insertions / 98 deletions).

## Method

The repo generator crates/fo3_ui/tests/golden_gen.py exists, but its own
merchant_buy_factor / merchant_sell_factor still encode the OLD divergent
listing derivation (ftol_trunc(200 - capped), no sqrt) — running it
unchanged would reproduce the stale values. The rows were therefore
regenerated with an independent script
(step2-scratch-barter-goldenfix/regen_merchant.py) mirroring the canon
bodies exactly as the verified barter.rs implements them (ledger-S011.tsv
rows 102-103; decomp f3blk_00580000_o2.cpp buy ~line 6925, sell ~line 5904):
GMST inputs as f32 widened to f64; buy = (f32)(BuyBase - sqrt(200-capped)
* BuyMult - disp_term * DispBase), then (f32)((f64)value * 0.01);
sell steps in f64 with the single f32 cast before the x0.01;
disp_term = (disp-50)/10 C integer division.
Cross-checks against the verified expectations all pass:
buy(0,50)=0.07913961261510849 (~0.07913961), buy(100,50)=0.060499995946884155
(~0.0605), sell(0,50)=0.06813961267471313 (~0.06813961),
buy(0,-50)=0.22913961112499237 (~0.22913961).
NOTE: golden_gen.py itself still contains the old merchant derivation —
if it is ever re-run it will overwrite these rows with the stale values
again. Fixing the generator was outside this lane's mandate (TSV rows
only); coordinator decision requested.

## Regenerated rows (old -> new)

- TSV line 352: merchant_buy(0,-50) 1.0655 -> 0.22913961112499237
- TSV line 353: merchant_sell(0,-50) 0.7545000000000001 -> -0.08186039328575134
- TSV line 354: merchant_buy(0,0) 0.9905 -> 0.15413960814476013
- TSV line 355: merchant_sell(0,0) 0.8295 -> -0.006860391702502966
- TSV line 356: merchant_buy(0,25) 0.9455 -> 0.10913960635662079
- TSV line 357: merchant_sell(0,25) 0.8745 -> 0.03813960775732994
- TSV line 358: merchant_buy(0,50) 0.9155 -> 0.07913961261510849
- TSV line 359: merchant_sell(0,50) 0.9045000000000001 -> 0.06813961267471313
- TSV line 360: merchant_buy(0,60) 0.9005 -> 0.06413961201906204
- TSV line 361: merchant_sell(0,60) 0.9195000000000001 -> 0.08313961327075958
- TSV line 362: merchant_buy(0,75) 0.8855 -> 0.049139607697725296
- TSV line 363: merchant_sell(0,75) 0.9345 -> 0.09813961386680603
- TSV line 364: merchant_buy(0,100) 0.8405 -> 0.004139608237892389
- TSV line 365: merchant_sell(0,100) 0.9795 -> 0.14313961565494537
- TSV line 366: merchant_buy(10,-50) 1.0205 -> 0.22752821445465088
- TSV line 367: merchant_sell(10,-50) 0.7095 -> -0.08347178250551224
- TSV line 368: merchant_buy(10,0) 0.9455 -> 0.15252822637557983
- TSV line 369: merchant_sell(10,0) 0.7845000000000001 -> -0.008471782319247723
- TSV line 370: merchant_buy(10,25) 0.9005 -> 0.1075282171368599
- TSV line 371: merchant_sell(10,25) 0.8295 -> 0.036528218537569046
- TSV line 372: merchant_buy(10,50) 0.8704999999999999 -> 0.077528215944767
- TSV line 373: merchant_sell(10,50) 0.8595 -> 0.06652821600437164
- TSV line 374: merchant_buy(10,60) 0.8555 -> 0.06252822279930115
- TSV line 375: merchant_sell(10,60) 0.8745 -> 0.08152821660041809
- TSV line 376: merchant_buy(10,75) 0.8405 -> 0.0475282184779644
- TSV line 377: merchant_sell(10,75) 0.8895000000000001 -> 0.09652821719646454
- TSV line 378: merchant_buy(10,100) 0.7955 -> 0.0025282171554863453
- TSV line 379: merchant_sell(10,100) 0.9345 -> 0.14152821898460388
- TSV line 380: merchant_buy(25,-50) 0.953 -> 0.22502940893173218
- TSV line 381: merchant_sell(25,-50) 0.642 -> -0.08597059547901154
- TSV line 382: merchant_buy(25,0) 0.878 -> 0.15002940595149994
- TSV line 383: merchant_sell(25,0) 0.7170000000000001 -> -0.01097059715539217
- TSV line 384: merchant_buy(25,25) 0.833 -> 0.1050294041633606
- TSV line 385: merchant_sell(25,25) 0.762 -> 0.03402940183877945
- TSV line 386: merchant_buy(25,50) 0.8029999999999999 -> 0.0750294029712677
- TSV line 387: merchant_sell(25,50) 0.792 -> 0.06402940303087234
- TSV line 388: merchant_buy(25,60) 0.788 -> 0.06002940237522125
- TSV line 389: merchant_sell(25,60) 0.807 -> 0.07902940362691879
- TSV line 390: merchant_buy(25,75) 0.773 -> 0.045029401779174805
- TSV line 391: merchant_sell(25,75) 0.8220000000000001 -> 0.09402940422296524
- TSV line 392: merchant_buy(25,100) 0.728 -> 2.940244485216681e-05
- TSV line 393: merchant_sell(25,100) 0.867 -> 0.13902941346168518
- TSV line 394: merchant_buy(50,-50) 0.8405 -> 0.2206135243177414
- TSV line 395: merchant_sell(50,-50) 0.5295000000000001 -> -0.09038648754358292
- TSV line 396: merchant_buy(50,0) 0.7655 -> 0.14561352133750916
- TSV line 397: merchant_sell(50,0) 0.6045 -> -0.015386482700705528
- TSV line 398: merchant_buy(50,25) 0.7205 -> 0.10061351954936981
- TSV line 399: merchant_sell(50,25) 0.6495000000000001 -> 0.029613519087433815
- TSV line 400: merchant_buy(50,50) 0.6905 -> 0.07061351835727692
- TSV line 401: merchant_sell(50,50) 0.6795 -> 0.05961351841688156
- TSV line 402: merchant_buy(50,60) 0.6755 -> 0.05561351776123047
- TSV line 403: merchant_sell(50,60) 0.6945 -> 0.07461351901292801
- TSV line 404: merchant_buy(50,75) 0.6605 -> 0.04061351716518402
- TSV line 405: merchant_sell(50,75) 0.7095 -> 0.08961351215839386
- TSV line 406: merchant_buy(50,100) 0.6154999999999999 -> -0.004386482760310173
- TSV line 407: merchant_sell(50,100) 0.7545000000000001 -> 0.1346135139465332
- TSV line 408: merchant_buy(75,-50) 0.728 -> 0.21581152081489563
- TSV line 409: merchant_sell(75,-50) 0.41700000000000004 -> -0.09518847614526749
- TSV line 410: merchant_buy(75,0) 0.653 -> 0.14081153273582458
- TSV line 411: merchant_sell(75,0) 0.49200000000000005 -> -0.020188473165035248
- TSV line 412: merchant_buy(75,25) 0.608 -> 0.09581153094768524
- TSV line 413: merchant_sell(75,25) 0.537 -> 0.024811528623104095
- TSV line 414: merchant_buy(75,50) 0.578 -> 0.06581152975559235
- TSV line 415: merchant_sell(75,50) 0.5670000000000001 -> 0.05481152981519699
- TSV line 416: merchant_buy(75,60) 0.563 -> 0.0508115291595459
- TSV line 417: merchant_sell(75,60) 0.5820000000000001 -> 0.06981153041124344
- TSV line 418: merchant_buy(75,75) 0.5479999999999999 -> 0.03581152856349945
- TSV line 419: merchant_sell(75,75) 0.5970000000000001 -> 0.08481152355670929
- TSV line 420: merchant_buy(75,100) 0.503 -> -0.009188472293317318
- TSV line 421: merchant_sell(75,100) 0.642 -> 0.12981152534484863
- TSV line 422: merchant_buy(100,-50) 0.6154999999999999 -> 0.21049998700618744
- TSV line 423: merchant_sell(100,-50) 0.3045 -> -0.10050000250339508
- TSV line 424: merchant_buy(100,0) 0.5405 -> 0.1354999989271164
- TSV line 425: merchant_sell(100,0) 0.37950000000000006 -> -0.02550000138580799
- TSV line 426: merchant_buy(100,25) 0.4955 -> 0.09050000458955765
- TSV line 427: merchant_sell(100,25) 0.42450000000000004 -> 0.019499998539686203
- TSV line 428: merchant_buy(100,50) 0.46549999999999997 -> 0.060499995946884155
- TSV line 429: merchant_sell(100,50) 0.4545 -> 0.0494999997317791
- TSV line 430: merchant_buy(100,60) 0.45049999999999996 -> 0.04549999535083771
- TSV line 431: merchant_sell(100,60) 0.46950000000000003 -> 0.06449999660253525
- TSV line 432: merchant_buy(100,75) 0.4355 -> 0.03049999661743641
- TSV line 433: merchant_sell(100,75) 0.48450000000000004 -> 0.0794999971985817
- TSV line 434: merchant_buy(100,100) 0.39049999999999996 -> -0.014500001445412636
- TSV line 435: merchant_sell(100,100) 0.5295000000000001 -> 0.12449999898672104
- TSV line 436: merchant_buy(120,-50) 0.6154999999999999 -> 0.21049998700618744
- TSV line 437: merchant_sell(120,-50) 0.3045 -> -0.10050000250339508
- TSV line 438: merchant_buy(120,0) 0.5405 -> 0.1354999989271164
- TSV line 439: merchant_sell(120,0) 0.37950000000000006 -> -0.02550000138580799
- TSV line 440: merchant_buy(120,25) 0.4955 -> 0.09050000458955765
- TSV line 441: merchant_sell(120,25) 0.42450000000000004 -> 0.019499998539686203
- TSV line 442: merchant_buy(120,50) 0.46549999999999997 -> 0.060499995946884155
- TSV line 443: merchant_sell(120,50) 0.4545 -> 0.0494999997317791
- TSV line 444: merchant_buy(120,60) 0.45049999999999996 -> 0.04549999535083771
- TSV line 445: merchant_sell(120,60) 0.46950000000000003 -> 0.06449999660253525
- TSV line 446: merchant_buy(120,75) 0.4355 -> 0.03049999661743641
- TSV line 447: merchant_sell(120,75) 0.48450000000000004 -> 0.0794999971985817
- TSV line 448: merchant_buy(120,100) 0.39049999999999996 -> -0.014500001445412636
- TSV line 449: merchant_sell(120,100) 0.5295000000000001 -> 0.12449999898672104

## Other suspect rows (NOT changed — coordinator approval required)

The `price` rows are composed in golden_gen.py's barter_price() from the
merchant factors: mode 1 -> merchant_buy_factor, mode 2 ->
merchant_sell_factor (mode 0 uses condition_adjusted_value only and is
not suspect). 162 of 243 price rows derive from the merchant factors.
Recomputing them with the generator's composition but the canon merchant
factors (scan script: step2-scratch-barter-goldenfix/scan_price_rows.py),
54 stored values disagree with canon — all mode 2 (mode 1 rows coincide:
both old and canon buy factors keep ceil(factor*value) below value on the
price grid's disp set {0,50,100}, so the value floor makes them equal).
These 54 rows will fail the golden differential once the merchant rows
pass; they were left untouched per the lane mandate. Full list
(TSV line, mode, value, skill, disp, gold, stored -> canon-composed):

- TSV line 579	mode 2	value 10.0	skill 0	disp 0	gold 40	stored 8.0 -> canon 0.0
- TSV line 580	mode 2	value 10.0	skill 0	disp 0	gold 100000	stored 8.0 -> canon 0.0
- TSV line 582	mode 2	value 10.0	skill 0	disp 50	gold 40	stored 9.0 -> canon 1.0
- TSV line 583	mode 2	value 10.0	skill 0	disp 50	gold 100000	stored 9.0 -> canon 1.0
- TSV line 585	mode 2	value 10.0	skill 0	disp 100	gold 40	stored 10.0 -> canon 1.0
- TSV line 586	mode 2	value 10.0	skill 0	disp 100	gold 100000	stored 10.0 -> canon 1.0
- TSV line 588	mode 2	value 10.0	skill 50	disp 0	gold 40	stored 6.0 -> canon 0.0
- TSV line 589	mode 2	value 10.0	skill 50	disp 0	gold 100000	stored 6.0 -> canon 0.0
- TSV line 591	mode 2	value 10.0	skill 50	disp 50	gold 40	stored 7.0 -> canon 1.0
- TSV line 592	mode 2	value 10.0	skill 50	disp 50	gold 100000	stored 7.0 -> canon 1.0
- TSV line 594	mode 2	value 10.0	skill 50	disp 100	gold 40	stored 8.0 -> canon 1.0
- TSV line 595	mode 2	value 10.0	skill 50	disp 100	gold 100000	stored 8.0 -> canon 1.0
- TSV line 597	mode 2	value 10.0	skill 100	disp 0	gold 40	stored 4.0 -> canon 0.0
- TSV line 598	mode 2	value 10.0	skill 100	disp 0	gold 100000	stored 4.0 -> canon 0.0
- TSV line 600	mode 2	value 10.0	skill 100	disp 50	gold 40	stored 5.0 -> canon 1.0
- TSV line 601	mode 2	value 10.0	skill 100	disp 50	gold 100000	stored 5.0 -> canon 1.0
- TSV line 603	mode 2	value 10.0	skill 100	disp 100	gold 40	stored 5.0 -> canon 1.0
- TSV line 604	mode 2	value 10.0	skill 100	disp 100	gold 100000	stored 5.0 -> canon 1.0
- TSV line 660	mode 2	value 100.0	skill 0	disp 0	gold 40	stored 40.0 -> canon 0.0
- TSV line 661	mode 2	value 100.0	skill 0	disp 0	gold 100000	stored 83.0 -> canon 0.0
- TSV line 663	mode 2	value 100.0	skill 0	disp 50	gold 40	stored 40.0 -> canon 7.0
- TSV line 664	mode 2	value 100.0	skill 0	disp 50	gold 100000	stored 90.0 -> canon 7.0
- TSV line 666	mode 2	value 100.0	skill 0	disp 100	gold 40	stored 40.0 -> canon 14.0
- TSV line 667	mode 2	value 100.0	skill 0	disp 100	gold 100000	stored 98.0 -> canon 14.0
- TSV line 669	mode 2	value 100.0	skill 50	disp 0	gold 40	stored 40.0 -> canon 0.0
- TSV line 670	mode 2	value 100.0	skill 50	disp 0	gold 100000	stored 60.0 -> canon 0.0
- TSV line 672	mode 2	value 100.0	skill 50	disp 50	gold 40	stored 40.0 -> canon 6.0
- TSV line 673	mode 2	value 100.0	skill 50	disp 50	gold 100000	stored 68.0 -> canon 6.0
- TSV line 675	mode 2	value 100.0	skill 50	disp 100	gold 40	stored 40.0 -> canon 13.0
- TSV line 676	mode 2	value 100.0	skill 50	disp 100	gold 100000	stored 75.0 -> canon 13.0
- TSV line 678	mode 2	value 100.0	skill 100	disp 0	gold 40	stored 38.0 -> canon 0.0
- TSV line 679	mode 2	value 100.0	skill 100	disp 0	gold 100000	stored 38.0 -> canon 0.0
- TSV line 681	mode 2	value 100.0	skill 100	disp 50	gold 40	stored 40.0 -> canon 5.0
- TSV line 682	mode 2	value 100.0	skill 100	disp 50	gold 100000	stored 45.0 -> canon 5.0
- TSV line 684	mode 2	value 100.0	skill 100	disp 100	gold 40	stored 40.0 -> canon 12.0
- TSV line 685	mode 2	value 100.0	skill 100	disp 100	gold 100000	stored 53.0 -> canon 12.0
- TSV line 741	mode 2	value 250.0	skill 0	disp 0	gold 40	stored 40.0 -> canon 0.0
- TSV line 742	mode 2	value 250.0	skill 0	disp 0	gold 100000	stored 207.0 -> canon 0.0
- TSV line 744	mode 2	value 250.0	skill 0	disp 50	gold 40	stored 40.0 -> canon 17.0
- TSV line 745	mode 2	value 250.0	skill 0	disp 50	gold 100000	stored 226.0 -> canon 17.0
- TSV line 747	mode 2	value 250.0	skill 0	disp 100	gold 40	stored 40.0 -> canon 36.0
- TSV line 748	mode 2	value 250.0	skill 0	disp 100	gold 100000	stored 245.0 -> canon 36.0
- TSV line 750	mode 2	value 250.0	skill 50	disp 0	gold 40	stored 40.0 -> canon 0.0
- TSV line 751	mode 2	value 250.0	skill 50	disp 0	gold 100000	stored 151.0 -> canon 0.0
- TSV line 753	mode 2	value 250.0	skill 50	disp 50	gold 40	stored 40.0 -> canon 15.0
- TSV line 754	mode 2	value 250.0	skill 50	disp 50	gold 100000	stored 170.0 -> canon 15.0
- TSV line 756	mode 2	value 250.0	skill 50	disp 100	gold 40	stored 40.0 -> canon 34.0
- TSV line 757	mode 2	value 250.0	skill 50	disp 100	gold 100000	stored 188.0 -> canon 34.0
- TSV line 759	mode 2	value 250.0	skill 100	disp 0	gold 40	stored 40.0 -> canon 0.0
- TSV line 760	mode 2	value 250.0	skill 100	disp 0	gold 100000	stored 95.0 -> canon 0.0
- TSV line 762	mode 2	value 250.0	skill 100	disp 50	gold 40	stored 40.0 -> canon 12.0
- TSV line 763	mode 2	value 250.0	skill 100	disp 50	gold 100000	stored 114.0 -> canon 12.0
- TSV line 765	mode 2	value 250.0	skill 100	disp 100	gold 40	stored 40.0 -> canon 31.0
- TSV line 766	mode 2	value 250.0	skill 100	disp 100	gold 100000	stored 132.0 -> canon 31.0

No other row kinds derive from the merchant formula: skill_factors rows
are FUN_005854e0 (a separate, linear canon function, already matching
barter.rs); cond_value / ench_value / round_price / lock / hacking rows
are independent.

## Outcome

- Merchant golden rows now encode canon; the BARTER re-run of
  `cargo test -p fo3_ui` enters the verification queue in finish order
  (this lane ran no builds/tests). Expectation: merchant_buy /
  merchant_sell rows pass; the differential will then stop at the first
  disagreeing `price` mode-2 row (TSV line 579) until the 54 suspect
  price rows above are approved for regeneration.
