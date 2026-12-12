# S2-GEN-THUNK-5 STATUS — GEN family #3, slice 5 (G-A Register, rows 401–500 of 522)

Lane: S2-GEN-THUNK-5 (generation, fo3_ui, ledger-S025, canon f3blk_00c80000)
Scope: G-A rows 401–500 (100 rows), stacked directly on slice 4 commit
f46313e62b4d6271d7d1d4eaeb3e816dcca68361, branch port/s2-w30,
worktree A:\Project\openfo3-s2-w30, file crates/fo3_ui/src/setting_collection.rs.
Method: slices 1–4 generator/scratch adapted (extract_ga5.py / generate5.py /
verify_sample5.py in step2-scratch-gen-thunk-5/, copied from slice 4 and
re-ranged to G-A rows 401–500). Generation parameters ONLY from exe bytes
(defect D1 honoured: no phantom Setting ctor; object = static 12-byte .data
record, value @+4, name ptr @+8; body = ensure-singleton -> Register ->
onexit). Defects D2–D6 honoured (byte-exact strings from exe).
Bespoke rows 0x00c85c80 / 0x00c955d0 / 0x00c99510: must NOT be in this slice;
if the sweep surfaces one, STOP and report.
Exe: playercam-work/Fallout3.exe, MD5 re-verified this lane =
cca1519163124089e768cfe336c416a5 (matches required value).

## Stage
Stage: COMPLETE (committed locally, no push, no ledger flips).

## Extraction (exe bytes only)
100 rows extracted (extract_ga5.py -> ga_slice5.json). Names unique, no
overlap with slices 1–4 names, all share the same vtable word 0xdb3a94 as
slices 1–4. Bespoke VAs: NONE in this slice. Type split from exe bytes:
8 string settings / 92 numeric settings.
PC setting_collection.rs SHA-256 =
f6ef4038cbe3d2c589754e82c95d9c707a27157f959581252118fa4b15287a6d,
identical to slice 4's generated file — generation base confirmed.

## Worktree baseline
PC A:\Project\openfo3-s2-w30, branch port/s2-w30.
HEAD verified = f46313e (slice 4 commit), git status clean (no porcelain
output). OK to work.

## Baseline / expected test counts (stated BEFORE running)
Baseline (slice 4 record): cargo test -p fo3_ui = 56 passed / 0 failed.
EXPECTED post-change: cargo test -p fo3_ui = 61 passed / 0 failed
(+5 new tests, the slice pattern).

## Target rows (G-A rows 401–500 in ledger order; recorded BEFORE coding)
All 100 verdicts = 関数がない未実装 (unimplemented). Ledger line / VA:
552 0x00c94480, 553 0x00c944e0, 554 0x00c94540, 555 0x00c945a0, 556 0x00c94600, 557 0x00c94660, 558 0x00c946c0, 559 0x00c94720, 560 0x00c94780, 561 0x00c947e0, 562 0x00c94840, 563 0x00c948a0, 564 0x00c94900, 565 0x00c94960, 566 0x00c949c0, 567 0x00c94a20, 568 0x00c94a80, 569 0x00c94ae0, 571 0x00c94d70, 573 0x00c94f80, 574 0x00c95030, 581 0x00c95940, 582 0x00c959a0, 583 0x00c95a00, 584 0x00c95a60, 585 0x00c95ac0, 586 0x00c95b20, 587 0x00c95b80, 588 0x00c95be0, 592 0x00c96150, 593 0x00c961b0, 594 0x00c96210, 597 0x00c96720, 609 0x00c973c0, 610 0x00c97420, 611 0x00c97480, 617 0x00c977a0, 618 0x00c97800, 624 0x00c98290, 625 0x00c982f0, 626 0x00c98350, 627 0x00c98450, 639 0x00c991a0, 640 0x00c99200, 641 0x00c99260, 651 0x00c9a460, 652 0x00c9a4c0, 653 0x00c9a520, 654 0x00c9a580, 659 0x00c9aba0, 660 0x00c9ac00, 661 0x00c9ac60, 662 0x00c9acc0, 669 0x00c9b420, 675 0x00c9b6d0, 676 0x00c9b780, 677 0x00c9b7e0, 678 0x00c9b840, 679 0x00c9b8a0, 684 0x00c9bc80, 685 0x00c9bce0, 686 0x00c9bd40, 687 0x00c9bda0, 688 0x00c9be00, 694 0x00c9c640, 695 0x00c9c6a0, 753 0x00c9de70, 757 0x00c9e3e0, 758 0x00c9e440, 759 0x00c9e4a0, 760 0x00c9e500, 761 0x00c9e560, 762 0x00c9e5c0, 763 0x00c9e620, 764 0x00c9e680, 765 0x00c9e6e0, 766 0x00c9e740, 767 0x00c9e7a0, 768 0x00c9e800, 769 0x00c9e860, 770 0x00c9e8c0, 771 0x00c9e920, 772 0x00c9e980, 773 0x00c9e9e0, 774 0x00c9ea40, 775 0x00c9eaa0, 776 0x00c9eb00, 777 0x00c9eb60, 780 0x00c9efb0, 781 0x00c9f010, 782 0x00c9f070, 783 0x00c9f0d0, 785 0x00c9f2e0, 786 0x00c9f340, 787 0x00c9f3a0, 788 0x00c9f400, 789 0x00c9f460, 790 0x00c9f4c0, 792 0x00c9f730, 793 0x00c9f790.
(Full per-row parameters: step2-scratch-gen-thunk-5/ga_slice5.json and
rowlist.txt.)

## Sample verification (self-check)
Independent re-read of the exe (verify_sample5.py in scratch, separate code
path from the extractor) for 11 rows spread across the subset (subset indices
0, 9, 21, 34, 47, 52, 66, 73, 85, 91, 99): object VA, thunk VA, name string
and value slot all re-derived from the body/record bytes and compared against
the GENERATED file text — 11/11 MATCH.
Naming grep over the generated file (FUN_/DAT_/Cls_/GlobalObjectO2): clean.
Generator re-run check: generate5.py re-run reproduces the final file
byte-for-byte (SHA-256 f483107125fcbbec6aac11f1999e1328f19ac640c42799e3310317562300a229
before and after re-run, cmp identical).
Generated file: 4393 lines, 500 initializers total (100 x slices 1-5).
Diff vs slice-4 file: insertions only apart from the 2 header count lines.

## Build / test (PC, w30, private target dir A:\tmp\s2t-w30, CARGO_BUILD_JOBS=3)
Telemetry before: RAM 48.5% in use, GPU temp ~44 C, A: free 108.3 GB,
C: free 31.1 GB (both >= 30 GB floor, OK).
File transferred by scp, SHA-256 verified identical both sides
(f483107125fcbbec6aac11f1999e1328f19ac640c42799e3310317562300a229).
Baseline (slice 4 record): cargo test -p fo3_ui = 56 passed / 0 failed.
Post-change:
- cargo check -p fo3_ui: exit 0, no fo3_ui warnings (warnings in log are
  pre-existing fo3_esm ones)
- cargo test -p fo3_ui: 61 passed / 0 failed (58 + 1 + 2 + 0) = baseline 56
  + 5 new tests, exactly the expected count stated before running.

## COMMIT (local only, no push)
0ceb322ea4d43f617cd21bf4de15f7d4395e386f on branch port/s2-w30, parent =
f46313e62b4d6271d7d1d4eaeb3e816dcca68361 (slice 4, as required).
"STEP2 GEN-THUNK-5: generate G-A Register slice 5 (rows 401-500 of 522,
ledger-S025 f3blk_00c80000) - extend setting_collection.rs in w05 shape,
parameters from exe bytes only" — 1 file changed, 789 insertions,
2 deletions (crates/fo3_ui/src/setting_collection.rs only). Tree clean after
commit. No cargo/rustc was running against this worktree at commit time
(process list empty). No ledger rows flipped.

## Remaining for slice 6
G-A Register rows remaining: 522 - 500 = 22. Other templates untouched:
G-B 139, G-B' 1, G-C 103, G-D 44, G-E 2; bespoke 3 excluded.

## Full generated-row list (100)
1. ledger line 552 | 0x00c94480 | 関数がない未実装 | obj 0xf4e3e0 | thunk 0xd89830 | name 'fFurnitureMarker23HeadingDelta' | value '0x0' | value_str None
2. ledger line 553 | 0x00c944e0 | 関数がない未実装 | obj 0xf4e3ec | thunk 0xd89840 | name 'fFurnitureMarker24HeadingDelta' | value '0x0' | value_str None
3. ledger line 554 | 0x00c94540 | 関数がない未実装 | obj 0xf4e3f8 | thunk 0xd89850 | name 'fFurnitureMarker25HeadingDelta' | value '0x0' | value_str None
4. ledger line 555 | 0x00c945a0 | 関数がない未実装 | obj 0xf4e404 | thunk 0xd89860 | name 'fFurnitureMarker26HeadingDelta' | value '0x0' | value_str None
5. ledger line 556 | 0x00c94600 | 関数がない未実装 | obj 0xf4e410 | thunk 0xd89870 | name 'fFurnitureMarker27HeadingDelta' | value '0x0' | value_str None
6. ledger line 557 | 0x00c94660 | 関数がない未実装 | obj 0xf4e41c | thunk 0xd89880 | name 'fFurnitureMarker28HeadingDelta' | value '0x0' | value_str None
7. ledger line 558 | 0x00c946c0 | 関数がない未実装 | obj 0xf4e428 | thunk 0xd89890 | name 'fFurnitureMarker29HeadingDelta' | value '0x0' | value_str None
8. ledger line 559 | 0x00c94720 | 関数がない未実装 | obj 0xf4e434 | thunk 0xd898a0 | name 'fFurnitureMarker30HeadingDelta' | value '0x0' | value_str None
9. ledger line 560 | 0x00c94780 | 関数がない未実装 | obj 0xf4e440 | thunk 0xd898b0 | name 'fFurnitureMarker31HeadingDelta' | value '0x0' | value_str None
10. ledger line 561 | 0x00c947e0 | 関数がない未実装 | obj 0xf4e44c | thunk 0xd898c0 | name 'fFurnitureMarker32HeadingDelta' | value '0x0' | value_str None
11. ledger line 562 | 0x00c94840 | 関数がない未実装 | obj 0xf4e458 | thunk 0xd898d0 | name 'fFurnitureMarker33HeadingDelta' | value '0x0' | value_str None
12. ledger line 563 | 0x00c948a0 | 関数がない未実装 | obj 0xf4e464 | thunk 0xd898e0 | name 'fFurnitureMarker34HeadingDelta' | value '0x0' | value_str None
13. ledger line 564 | 0x00c94900 | 関数がない未実装 | obj 0xf4e470 | thunk 0xd898f0 | name 'fFurnitureMarker35HeadingDelta' | value '0x0' | value_str None
14. ledger line 565 | 0x00c94960 | 関数がない未実装 | obj 0xf4e47c | thunk 0xd89900 | name 'fFurnitureMarker36HeadingDelta' | value '0x0' | value_str None
15. ledger line 566 | 0x00c949c0 | 関数がない未実装 | obj 0xf4e488 | thunk 0xd89910 | name 'fFurnitureMarker37HeadingDelta' | value '0x0' | value_str None
16. ledger line 567 | 0x00c94a20 | 関数がない未実装 | obj 0xf4e494 | thunk 0xd89920 | name 'fFurnitureMarker38HeadingDelta' | value '0x0' | value_str None
17. ledger line 568 | 0x00c94a80 | 関数がない未実装 | obj 0xf4e4a0 | thunk 0xd89930 | name 'fFurnitureMarker39HeadingDelta' | value '0x0' | value_str None
18. ledger line 569 | 0x00c94ae0 | 関数がない未実装 | obj 0xf4e4ac | thunk 0xd89940 | name 'fFurnitureMarker40HeadingDelta' | value '0x0' | value_str None
19. ledger line 571 | 0x00c94d70 | 関数がない未実装 | obj 0xf4e530 | thunk 0xd89960 | name 'iLevCharLevelDifferenceMax' | value '0x0' | value_str None
20. ledger line 573 | 0x00c94f80 | 関数がない未実装 | obj 0xf4e568 | thunk 0xd89970 | name 'iLevCreaLevelDifferenceMax' | value '0x0' | value_str None
21. ledger line 574 | 0x00c95030 | 関数がない未実装 | obj 0xf4e580 | thunk 0xd89980 | name 'iLevItemLevelDifferenceMax' | value '0x0' | value_str None
22. ledger line 581 | 0x00c95940 | 関数がない未実装 | obj 0xf4e8e4 | thunk 0xd89a50 | name 'sArmorWeightLight' | value '0xdb37c4' | value_str 'Light'
23. ledger line 582 | 0x00c959a0 | 関数がない未実装 | obj 0xf4e8f0 | thunk 0xd89a60 | name 'sArmorWeightHeavy' | value '0xdc9878' | value_str 'Heavy'
24. ledger line 583 | 0x00c95a00 | 関数がない未実装 | obj 0xf4e8fc | thunk 0xd89a70 | name 'iArmorWeightHelmet' | value '0x5' | value_str None
25. ledger line 584 | 0x00c95a60 | 関数がない未実装 | obj 0xf4e908 | thunk 0xd89a80 | name 'iArmorWeightCuirass' | value '0x1e' | value_str None
26. ledger line 585 | 0x00c95ac0 | 関数がない未実装 | obj 0xf4e914 | thunk 0xd89a90 | name 'iArmorWeightGreaves' | value '0xf' | value_str None
27. ledger line 586 | 0x00c95b20 | 関数がない未実装 | obj 0xf4e920 | thunk 0xd89aa0 | name 'iArmorWeightGauntlets' | value '0x5' | value_str None
28. ledger line 587 | 0x00c95b80 | 関数がない未実装 | obj 0xf4e92c | thunk 0xd89ab0 | name 'iArmorWeightBoots' | value '0x14' | value_str None
29. ledger line 588 | 0x00c95be0 | 関数がない未実装 | obj 0xf4e938 | thunk 0xd89ac0 | name 'iArmorWeightShield' | value '0xf' | value_str None
30. ledger line 592 | 0x00c96150 | 関数がない未実装 | obj 0xf4e9d0 | thunk 0xd89ad0 | name 'fRandomDoorDistance' | value '0x43160000' | value_str None
31. ledger line 593 | 0x00c961b0 | 関数がない未実装 | obj 0xf4e9dc | thunk 0xd89ae0 | name 'fAutoDoorActivateDistance' | value '0x43960000' | value_str None
32. ledger line 594 | 0x00c96210 | 関数がない未実装 | obj 0xf4e9e8 | thunk 0xd89af0 | name 'sRandomDoorTeleportFailureMessage' | value '0xdca3f8' | value_str 'This door leads nowhere.'
33. ledger line 597 | 0x00c96720 | 関数がない未実装 | obj 0xf4ec04 | thunk 0xd89b30 | name 'fLevelScalingMult' | value '0x3f19999a' | value_str None
34. ledger line 609 | 0x00c973c0 | 関数がない未実装 | obj 0xf4fa98 | thunk 0xd89d60 | name 'sDefaultCellName' | value '0xdcdb0c' | value_str 'Wilderness'
35. ledger line 610 | 0x00c97420 | 関数がない未実装 | obj 0xf4faa4 | thunk 0xd89d70 | name 'fSeenDataUpdateRadius' | value '0x44800000' | value_str None
36. ledger line 611 | 0x00c97480 | 関数がない未実装 | obj 0xf4fab0 | thunk 0xd89d80 | name 'iHoursToRespawnCell' | value '0x48' | value_str None
37. ledger line 617 | 0x00c977a0 | 関数がない未実装 | obj 0xf50124 | thunk 0xd89de0 | name 'iCalcLevelAdjustDown' | value '0x1' | value_str None
38. ledger line 618 | 0x00c97800 | 関数がない未実装 | obj 0xf50130 | thunk 0xd89df0 | name 'iCalcLevelAdjustUp' | value '0x1' | value_str None
39. ledger line 624 | 0x00c98290 | 関数がない未実装 | obj 0xf50850 | thunk 0xd89f20 | name 'fVATSCameraDollyTime' | value '0x3f800000' | value_str None
40. ledger line 625 | 0x00c982f0 | 関数がない未実装 | obj 0xf5085c | thunk 0xd89f30 | name 'fVATSCameraDollyMin' | value '0x43800000' | value_str None
41. ledger line 626 | 0x00c98350 | 関数がない未実装 | obj 0xf50868 | thunk 0xd89f40 | name 'fVATSCameraCutAwayDistance' | value '0x41c80000' | value_str None
42. ledger line 627 | 0x00c98450 | 関数がない未実装 | obj 0xf50a50 | thunk 0xd89f50 | name 'iMessageBoxMaxItems' | value '0xa' | value_str None
43. ledger line 639 | 0x00c991a0 | 関数がない未実装 | obj 0xf5a478 | thunk 0xd8a000 | name 'fCombatSoundWeaponPct' | value '0x3f59999a' | value_str None
44. ledger line 640 | 0x00c99200 | 関数がない未実装 | obj 0xf5a484 | thunk 0xd8a010 | name 'fCombatSoundArmorPct' | value '0x3f666666' | value_str None
45. ledger line 641 | 0x00c99260 | 関数がない未実装 | obj 0xf5a490 | thunk 0xd8a020 | name 'fCombatSoundFleshPct' | value '0x3f4ccccd' | value_str None
46. ledger line 651 | 0x00c9a460 | 関数がない未実装 | obj 0xf5c7f4 | thunk 0xd8a030 | name 'fCreatureCalcDamage' | value '0x3f800000' | value_str None
47. ledger line 652 | 0x00c9a4c0 | 関数がない未実装 | obj 0xf5c800 | thunk 0xd8a040 | name 'fCreatureCalcCombat' | value '0x40000000' | value_str None
48. ledger line 653 | 0x00c9a520 | 関数がない未実装 | obj 0xf5c80c | thunk 0xd8a050 | name 'fCreatureCalcMagic' | value '0x40000000' | value_str None
49. ledger line 654 | 0x00c9a580 | 関数がない未実装 | obj 0xf5c818 | thunk 0xd8a060 | name 'fCreatureCalcStealth' | value '0x40000000' | value_str None
50. ledger line 659 | 0x00c9aba0 | 関数がない未実装 | obj 0xf5cac8 | thunk 0xd8a0b0 | name 'fNPCGeneticVariation' | value '0x3f000000' | value_str None
51. ledger line 660 | 0x00c9ac00 | 関数がない未実装 | obj 0xf5cad4 | thunk 0xd8a0c0 | name 'iVampirismAgeOffset' | value '0x14' | value_str None
52. ledger line 661 | 0x00c9ac60 | 関数がない未実装 | obj 0xf5cae0 | thunk 0xd8a0d0 | name 'fAttributeClassPrimaryBonus' | value '0x40a00000' | value_str None
53. ledger line 662 | 0x00c9acc0 | 関数がない未実装 | obj 0xf5caec | thunk 0xd8a0e0 | name 'fAttributeClassSecondaryBonus' | value '0x40a00000' | value_str None
54. ledger line 669 | 0x00c9b420 | 関数がない未実装 | obj 0xf5cd18 | thunk 0xd8a150 | name 'fRaceGeneticVariation' | value '0x3f000000' | value_str None
55. ledger line 675 | 0x00c9b6d0 | 関数がない未実装 | obj 0xf5cd70 | thunk 0xd8a1a0 | name 'iStandardEmotionValue' | value '0x64' | value_str None
56. ledger line 676 | 0x00c9b780 | 関数がない未実装 | obj 0xf5cda4 | thunk 0xd8a1b0 | name 'sSpecNameCombat' | value '0xde5270' | value_str 'Combat'
57. ledger line 677 | 0x00c9b7e0 | 関数がない未実装 | obj 0xf5cdb0 | thunk 0xd8a1c0 | name 'sSpecNameMagic' | value '0xde637c' | value_str 'Magic'
58. ledger line 678 | 0x00c9b840 | 関数がない未実装 | obj 0xf5cdbc | thunk 0xd8a1d0 | name 'sSpecNameStealth' | value '0xde6394' | value_str 'Stealth'
59. ledger line 679 | 0x00c9b8a0 | 関数がない未実装 | obj 0xf5cdc8 | thunk 0xd8a1e0 | name 'sNoviceSkillLevelText' | value '0xde63b0' | value_str 'You have a basic understanding of this skill.'
60. ledger line 684 | 0x00c9bc80 | 関数がない未実装 | obj 0xf5d1fc | thunk 0xd8a2a0 | name 'iSpeechChallengeDifficultyVeryEasy' | value '0x0' | value_str None
61. ledger line 685 | 0x00c9bce0 | 関数がない未実装 | obj 0xf5d208 | thunk 0xd8a2b0 | name 'iSpeechChallengeDifficultyEasy' | value '0x19' | value_str None
62. ledger line 686 | 0x00c9bd40 | 関数がない未実装 | obj 0xf5d214 | thunk 0xd8a2c0 | name 'iSpeechChallengeDifficultyAverage' | value '0x32' | value_str None
63. ledger line 687 | 0x00c9bda0 | 関数がない未実装 | obj 0xf5d220 | thunk 0xd8a2d0 | name 'iSpeechChallengeDifficultyHard' | value '0x4b' | value_str None
64. ledger line 688 | 0x00c9be00 | 関数がない未実装 | obj 0xf5d22c | thunk 0xd8a2e0 | name 'iSpeechChallengeDifficultyVeryHard' | value '0x64' | value_str None
65. ledger line 694 | 0x00c9c640 | 関数がない未実装 | obj 0xf5d7ec | thunk 0xd8a360 | name 'fHitCasterSizeSmall' | value '0x41400000' | value_str None
66. ledger line 695 | 0x00c9c6a0 | 関数がない未実装 | obj 0xf5d7f8 | thunk 0xd8a370 | name 'fHitCasterSizeLarge' | value '0x41c00000' | value_str None
67. ledger line 753 | 0x00c9de70 | 関数がない未実装 | obj 0xf5dec4 | thunk 0xd8a7b0 | name 'fWeatherCloudSpeedMax' | value '0x3dcccccd' | value_str None
68. ledger line 757 | 0x00c9e3e0 | 関数がない未実装 | obj 0xf5df3c | thunk 0xd8a7d0 | name 'fMasserAngleFadeStart' | value '0x425c0000' | value_str None
69. ledger line 758 | 0x00c9e440 | 関数がない未実装 | obj 0xf5df48 | thunk 0xd8a7e0 | name 'fMasserAngleFadeEnd' | value '0x42340000' | value_str None
70. ledger line 759 | 0x00c9e4a0 | 関数がない未実装 | obj 0xf5df54 | thunk 0xd8a7f0 | name 'fMasserAngleShadowEarlyFade' | value '0x3f000000' | value_str None
71. ledger line 760 | 0x00c9e500 | 関数がない未実装 | obj 0xf5df60 | thunk 0xd8a800 | name 'fMasserSpeed' | value '0x3e800000' | value_str None
72. ledger line 761 | 0x00c9e560 | 関数がない未実装 | obj 0xf5df6c | thunk 0xd8a810 | name 'fMasserZOffset' | value '0x420c0000' | value_str None
73. ledger line 762 | 0x00c9e5c0 | 関数がない未実装 | obj 0xf5df78 | thunk 0xd8a820 | name 'iMasserSize' | value '0x5e' | value_str None
74. ledger line 763 | 0x00c9e620 | 関数がない未実装 | obj 0xf5df84 | thunk 0xd8a830 | name 'fSecundaAngleFadeStart' | value '0x425c0000' | value_str None
75. ledger line 764 | 0x00c9e680 | 関数がない未実装 | obj 0xf5df90 | thunk 0xd8a840 | name 'fSecundaAngleFadeEnd' | value '0x42200000' | value_str None
76. ledger line 765 | 0x00c9e6e0 | 関数がない未実装 | obj 0xf5df9c | thunk 0xd8a850 | name 'fSecundaAngleShadowEarlyFade' | value '0x3f000000' | value_str None
77. ledger line 766 | 0x00c9e740 | 関数がない未実装 | obj 0xf5dfa8 | thunk 0xd8a860 | name 'fSecundaSpeed' | value '0x3e99999a' | value_str None
78. ledger line 767 | 0x00c9e7a0 | 関数がない未実装 | obj 0xf5dfb4 | thunk 0xd8a870 | name 'fSecundaZOffset' | value '0x42480000' | value_str None
79. ledger line 768 | 0x00c9e800 | 関数がない未実装 | obj 0xf5dfc0 | thunk 0xd8a880 | name 'iSecundaSize' | value '0x28' | value_str None
80. ledger line 769 | 0x00c9e860 | 関数がない未実装 | obj 0xf5dfcc | thunk 0xd8a890 | name 'fWeatherTransMax' | value '0x3e800000' | value_str None
81. ledger line 770 | 0x00c9e8c0 | 関数がない未実装 | obj 0xf5dfd8 | thunk 0xd8a8a0 | name 'fWeatherTransMin' | value '0x3c23d70a' | value_str None
82. ledger line 771 | 0x00c9e920 | 関数がない未実装 | obj 0xf5dfe4 | thunk 0xd8a8b0 | name 'fWeatherTransAccel' | value '0x40800000' | value_str None
83. ledger line 772 | 0x00c9e980 | 関数がない未実装 | obj 0xf5dff0 | thunk 0xd8a8c0 | name 'fWeatherFlashDuration' | value '0x3e800000' | value_str None
84. ledger line 773 | 0x00c9e9e0 | 関数がない未実装 | obj 0xf5dffc | thunk 0xd8a8d0 | name 'fWeatherFlashDirectional' | value '0x3f800000' | value_str None
85. ledger line 774 | 0x00c9ea40 | 関数がない未実装 | obj 0xf5e008 | thunk 0xd8a8e0 | name 'fWeatherFlashAmbient' | value '0x3e99999a' | value_str None
86. ledger line 775 | 0x00c9eaa0 | 関数がない未実装 | obj 0xf5e014 | thunk 0xd8a8f0 | name 'fSecondsBetweenWindowUpdate' | value '0x41200000' | value_str None
87. ledger line 776 | 0x00c9eb00 | 関数がない未実装 | obj 0xf5e020 | thunk 0xd8a900 | name 'fUnderwaterFullDepth' | value '0x447a0000' | value_str None
88. ledger line 777 | 0x00c9eb60 | 関数がない未実装 | obj 0xf5e02c | thunk 0xd8a910 | name 'fDaytimeColorExtension' | value '0x3f000000' | value_str None
89. ledger line 780 | 0x00c9efb0 | 関数がない未実装 | obj 0xf5e088 | thunk 0xd8a920 | name 'fStarsRotateDays' | value '0x40800000' | value_str None
90. ledger line 781 | 0x00c9f010 | 関数がない未実装 | obj 0xf5e094 | thunk 0xd8a930 | name 'fStarsRotateXAxis' | value '0x0' | value_str None
91. ledger line 782 | 0x00c9f070 | 関数がない未実装 | obj 0xf5e0a0 | thunk 0xd8a940 | name 'fStarsRotateYAxis' | value '0x0' | value_str None
92. ledger line 783 | 0x00c9f0d0 | 関数がない未実装 | obj 0xf5e0ac | thunk 0xd8a950 | name 'fStarsRotateZAxis' | value '0x3f800000' | value_str None
93. ledger line 785 | 0x00c9f2e0 | 関数がない未実装 | obj 0xf5e0d8 | thunk 0xd8a980 | name 'fSunMinimumGlareScale' | value '0x3e800000' | value_str None
94. ledger line 786 | 0x00c9f340 | 関数がない未実装 | obj 0xf5e0e4 | thunk 0xd8a990 | name 'fSunReduceGlareSpeed' | value '0x40800000' | value_str None
95. ledger line 787 | 0x00c9f3a0 | 関数がない未実装 | obj 0xf5e0f0 | thunk 0xd8a9a0 | name 'fSunAlphaTransTime' | value '0x40000000' | value_str None
96. ledger line 788 | 0x00c9f400 | 関数がない未実装 | obj 0xf5e0fc | thunk 0xd8a9b0 | name 'fSunXExtreme' | value '0xc3c80000' | value_str None
97. ledger line 789 | 0x00c9f460 | 関数がない未実装 | obj 0xf5e108 | thunk 0xd8a9c0 | name 'fSunYExtreme' | value '0x41c80000' | value_str None
98. ledger line 790 | 0x00c9f4c0 | 関数がない未実装 | obj 0xf5e114 | thunk 0xd8a9d0 | name 'fSunZExtreme' | value '0xc2c80000' | value_str None
99. ledger line 792 | 0x00c9f730 | 関数がない未実装 | obj 0xf5e1e4 | thunk 0xd8a9e0 | name 'fSneakBaseValue' | value '0xc1c80000' | value_str None
100. ledger line 793 | 0x00c9f790 | 関数がない未実装 | obj 0xf5e1f0 | thunk 0xd8a9f0 | name 'fSneakMaxDistance' | value '0x44bb8000' | value_str None
