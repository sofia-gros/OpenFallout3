# S2-MECH-SHORT-3-IMPL STATUS

Lane: SHORT family rows #501-727 (227 rows), VA-ascending slice of census-2 SHORT pool (727).
Worktree: A:\Project\openfo3-s2-w116 branch port/s2-w116 base 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (= int6 HEAD, verified before clone). Local clone from openfo3-int6, origin re-pointed, git identity set, NEVER push.
Exe MD5 verified (VM copy p12-3-scratch/Fallout3.exe): cca1519163124089e768cfe336c416a5 OK.
NOTE: one exec tool result carrying this lane's own git-clone output was flagged as execution-risk; per owner standing rule (2026-11-26) + brief, noted here and work CONTINUES.
Scratch: ~/workspace/openfallout3/step2-scratch-mech-short-3-impl/ (slice.json, slice_lines.json, disasm.json/txt - own capstone sweep of all 227 bodies).

## Slice (num | ledger:line | VA | skeleton)
501 | ledger-G351.tsv:320 | 0095b0e0 | mov eax,IMM ; ret
502 | ledger-G280.tsv:6 | 0095b100 | mov eax,MEM ; ret
503 | ledger-G041.tsv:155 | 0096ae50 | mov eax,IMM ; ret
504 | ledger-G063.tsv:184 | 0096bc40 | mov eax,IMM ; ret
505 | ledger-G258.tsv:3 | 0096c400 | mov eax,IMM ; ret
506 | ledger-G349.tsv:319 | 00970a90 | mov eax,IMM ; ret IMM
507 | ledger-G294.tsv:73 | 00970d10 | mov eax,IMM ; ret
508 | ledger-G291.tsv:20 | 00970e30 | mov eax,IMM ; ret
509 | ledger-G291.tsv:2 | 00978710 | xor eax,eax ; ret
510 | ledger-G349.tsv:216 | 0097a2b0 | mov eax,IMM ; ret
511 | ledger-G349.tsv:217 | 0097a630 | mov eax,IMM ; ret
512 | ledger-G245.tsv:2 | 0097dd30 | lea eax,MEM ; ret
513 | ledger-G349.tsv:206 | 00984b40 | mov eax,MEM ; mov edx,MEM ; ret
514 | ledger-G349.tsv:210 | 009850b0 | mov eax,MEM ; ret
515 | ledger-G204.tsv:4 | 00985220 | mov al,MEM ; mov MEM,al ; ret IMM
516 | ledger-G258.tsv:5 | 00986c50 | lea eax,MEM ; ret
517 | ledger-G349.tsv:220 | 00990580 | mov eax,IMM ; ret
518 | ledger-G349.tsv:221 | 00990590 | mov eax,IMM ; ret
519 | ledger-G349.tsv:225 | 009908c0 | xor eax,eax ; ret
520 | ledger-G349.tsv:226 | 00990e90 | mov ax,MEM ; ret
521 | ledger-G349.tsv:227 | 00991070 | lea eax,MEM ; ret
522 | ledger-G200.tsv:8 | 009917f0 | mov eax,MEM ; sub eax,IMM ; ret
523 | ledger-G241.tsv:4 | 0099ef80 | xor eax,eax ; ret IMM
524 | ledger-G241.tsv:6 | 0099efc0 | mov eax,MEM ; ret IMM
525 | ledger-G291.tsv:6 | 009a1f50 | mov eax,IMM ; ret
526 | ledger-G241.tsv:3 | 009a5e40 | or eax,IMM ; ret IMM
527 | ledger-G240.tsv:5 | 009a7e30 | xor eax,eax ; ret IMM
528 | ledger-G240.tsv:7 | 009a7e90 | mov eax,MEM ; ret
529 | ledger-G277.tsv:7 | 009af680 | mov eax,MEM ; mov MEM,IMM ; ret IMM
530 | ledger-G260.tsv:2 | 009af690 | mov eax,MEM ; mov MEM,IMM ; ret IMM
531 | ledger-G349.tsv:323 | 009b0540 | xor eax,eax ; ret IMM
532 | ledger-G349.tsv:324 | 009b0550 | xor eax,eax ; ret IMM
533 | ledger-G280.tsv:8 | 009b0560 | mov eax,MEM ; ret
534 | ledger-G040.tsv:384 | 009b7e50 | mov al,MEM ; mov MEM,al ; ret
535 | ledger-G349.tsv:270 | 009bc8a0 | mov eax,MEM ; add eax,IMM ; ret
536 | ledger-G349.tsv:271 | 009bc8b0 | mov eax,MEM ; add eax,IMM ; ret
537 | ledger-G349.tsv:234 | 009d5020 | mov eax,IMM ; ret
538 | ledger-G063.tsv:186 | 009d94a0 | mov eax,IMM ; ret
539 | ledger-G270.tsv:4 | 009dac40 | mov eax,IMM ; ret
540 | ledger-G269.tsv:4 | 009db3a0 | mov eax,IMM ; ret
541 | ledger-G067.tsv:95 | 009dc380 | mov eax,IMM ; ret
542 | ledger-G275.tsv:6 | 009dc8b0 | mov eax,IMM ; ret
543 | ledger-G265.tsv:5 | 009dd1e0 | mov eax,IMM ; ret
544 | ledger-G277.tsv:10 | 009ddca0 | lea eax,MEM ; ret
545 | ledger-G278.tsv:2 | 009ddcb0 | mov eax,MEM ; mov MEM,IMM ; ret IMM
546 | ledger-G272.tsv:5 | 009e09a0 | mov eax,IMM ; ret
547 | ledger-G041.tsv:170 | 009e1510 | mov eax,IMM ; ret
548 | ledger-G240.tsv:8 | 009e1b40 | xor eax,eax ; ret
549 | ledger-G349.tsv:363 | 009e27d0 | fld MEM ; fstp MEM ; ret IMM
550 | ledger-G349.tsv:364 | 009e27e0 | fld MEM ; ret
551 | ledger-G349.tsv:366 | 009e2810 | fld MEM ; fstp MEM ; ret IMM
552 | ledger-G349.tsv:367 | 009e2820 | fld MEM ; ret
553 | ledger-G349.tsv:368 | 009e2830 | fld MEM ; fstp MEM ; ret IMM
554 | ledger-G228.tsv:2 | 009e2840 | fld MEM ; ret
555 | ledger-G349.tsv:371 | 009e5240 | fld MEM ; ret
556 | ledger-G227.tsv:3 | 009e7910 | mov eax,MEM ; ret
557 | ledger-G349.tsv:236 | 009e7930 | lea eax,MEM ; ret
558 | ledger-G351.tsv:383 | 009ecf30 | lea eax,MEM ; ret
559 | ledger-G349.tsv:373 | 009edad0 | mov al,MEM ; ret
560 | ledger-G260.tsv:3 | 009edae0 | xor eax,eax ; ret
561 | ledger-G040.tsv:117 | 009ef240 | mov eax,MEM ; ret
562 | ledger-G349.tsv:374 | 009efa10 | mov eax,IMM ; ret
563 | ledger-G040.tsv:118 | 009f0610 | mov eax,MEM ; ret
564 | ledger-G040.tsv:119 | 009f2260 | mov eax,MEM ; ret
565 | ledger-G030.tsv:141 | 009f22d0 | mov al,MEM ; mov MEM,al ; ret IMM
566 | ledger-G040.tsv:120 | 009f4b60 | mov eax,MEM ; ret
567 | ledger-G040.tsv:121 | 009f51c0 | mov eax,MEM ; ret
568 | ledger-G040.tsv:122 | 009f5280 | mov eax,MEM ; ret
569 | ledger-G040.tsv:123 | 009f5ab0 | mov eax,MEM ; ret
570 | ledger-G040.tsv:124 | 009f6340 | mov eax,MEM ; ret
571 | ledger-G040.tsv:125 | 009f6a80 | mov eax,MEM ; ret
572 | ledger-G040.tsv:126 | 009f74b0 | mov eax,MEM ; ret
573 | ledger-G040.tsv:127 | 009f7aa0 | mov eax,MEM ; ret
574 | ledger-G349.tsv:378 | 009f7bc0 | mov eax,IMM ; ret
575 | ledger-G349.tsv:379 | 00a06780 | mov eax,IMM ; ret
576 | ledger-G349.tsv:381 | 00a06960 | mov eax,IMM ; ret
577 | ledger-G349.tsv:382 | 00a06ae0 | mov eax,IMM ; ret
578 | ledger-G349.tsv:383 | 00a06cb0 | mov eax,IMM ; ret
579 | ledger-G349.tsv:384 | 00a06d10 | mov eax,IMM ; ret
580 | ledger-G349.tsv:385 | 00a06dc0 | mov eax,IMM ; ret
581 | ledger-G349.tsv:386 | 00a06ee0 | mov eax,IMM ; ret
582 | ledger-G349.tsv:387 | 00a06f50 | mov eax,IMM ; ret
583 | ledger-G349.tsv:388 | 00a06fc0 | mov eax,IMM ; ret
584 | ledger-G349.tsv:389 | 00a07020 | mov eax,IMM ; ret
585 | ledger-G349.tsv:390 | 00a070a0 | mov eax,IMM ; ret
586 | ledger-G349.tsv:391 | 00a07160 | mov eax,IMM ; ret
587 | ledger-G349.tsv:392 | 00a071d0 | mov eax,IMM ; ret
588 | ledger-G349.tsv:393 | 00a07230 | mov eax,IMM ; ret
589 | ledger-G349.tsv:394 | 00a07290 | mov eax,IMM ; ret
590 | ledger-G349.tsv:395 | 00a07390 | mov eax,IMM ; ret
591 | ledger-G349.tsv:396 | 00a07410 | mov eax,IMM ; ret
592 | ledger-G031.tsv:37 | 00a25d40 | ret
593 | ledger-G278.tsv:5 | 00a261c0 | mov eax,IMM ; ret
594 | ledger-G349.tsv:171 | 00a28310 | mov eax,MEM ; mov MEM,IMM ; ret IMM
595 | ledger-G063.tsv:188 | 00a28350 | mov eax,IMM ; ret
596 | ledger-G278.tsv:10 | 00a28360 | xor eax,eax ; ret IMM
597 | ledger-G031.tsv:57 | 00a28760 | add MEM,IMM ; ret
598 | ledger-G031.tsv:84 | 00a2a1c0 | mov eax,MEM ; and eax,IMM ; ret
599 | ledger-G031.tsv:97 | 00a2e9a0 | ret
600 | ledger-G031.tsv:99 | 00a2ea20 | ret
601 | ledger-G031.tsv:163 | 00a45ec0 | test eax,eax ; jne IMM ; ret
602 | ledger-G310.tsv:3 | 00a45fd0 | mov eax,MEM ; ret
603 | ledger-G031.tsv:167 | 00a45ff0 | mov eax,MEM ; mov eax,MEM ; ret
604 | ledger-G031.tsv:264 | 00a4c6e0 | mov eax,MEM ; ret
605 | ledger-G251.tsv:2 | 00a523d0 | mov eax,MEM ; add eax,IMM ; ret
606 | ledger-G251.tsv:3 | 00a523e0 | mov eax,MEM ; add eax,IMM ; ret
607 | ledger-G031.tsv:294 | 00a523f0 | mov eax,MEM ; add eax,IMM ; ret
608 | ledger-G349.tsv:399 | 00a54bd0 | mov eax,MEM ; ret
609 | ledger-G068.tsv:70 | 00a567c0 | lea eax,MEM ; ret
610 | ledger-G031.tsv:331 | 00a58170 | ret
611 | ledger-G040.tsv:128 | 00a63be0 | mov eax,MEM ; ret
612 | ledger-G040.tsv:129 | 00a644c0 | mov eax,MEM ; ret
613 | ledger-G040.tsv:130 | 00a647e0 | mov eax,MEM ; ret
614 | ledger-G351.tsv:109 | 00a66f40 | lea eax,MEM ; ret
615 | ledger-G351.tsv:110 | 00a66f50 | lea eax,MEM ; ret
616 | ledger-G351.tsv:113 | 00a68e20 | mov MEM,IMM ; ret
617 | ledger-G263.tsv:5 | 00a6a9f0 | fld MEM ; fstp MEM ; ret IMM
618 | ledger-G351.tsv:116 | 00a6ab90 | fld MEM ; ret
619 | ledger-G351.tsv:117 | 00a6aba0 | fld MEM ; ret
620 | ledger-G351.tsv:118 | 00a6abb0 | fld MEM ; ret
621 | ledger-G351.tsv:119 | 00a6abc0 | mov eax,MEM ; ret
622 | ledger-G351.tsv:121 | 00a6b1b0 | lea eax,MEM ; ret
623 | ledger-G351.tsv:122 | 00a6b1c0 | lea eax,MEM ; ret
624 | ledger-G041.tsv:186 | 00a6b1d0 | lea eax,MEM ; ret
625 | ledger-G351.tsv:123 | 00a6b1e0 | lea eax,MEM ; ret
626 | ledger-G345.tsv:363 | 00a6ba30 | mov eax,MEM ; ret
627 | ledger-G327.tsv:3 | 00a70590 | mov eax,MEM ; mov MEM,IMM ; ret IMM
628 | ledger-G327.tsv:4 | 00a705b0 | mov eax,MEM ; mov MEM,IMM ; ret IMM
629 | ledger-G327.tsv:5 | 00a705c0 | mov eax,MEM ; mov MEM,IMM ; ret IMM
630 | ledger-G349.tsv:172 | 00a706a0 | mov eax,MEM ; ret
631 | ledger-G276.tsv:2 | 00a70af0 | mov eax,IMM ; ret
632 | ledger-G267.tsv:6 | 00a711b0 | mov eax,IMM ; ret
633 | ledger-G284.tsv:4 | 00a712d0 | mov eax,IMM ; ret
634 | ledger-G274.tsv:2 | 00a71340 | mov eax,IMM ; ret
635 | ledger-G264.tsv:6 | 00a72440 | mov eax,IMM ; ret
636 | ledger-G243.tsv:3 | 00a72c20 | mov eax,MEM ; mov MEM,IMM ; ret IMM
637 | ledger-G041.tsv:189 | 00a73f50 | mov eax,MEM ; mov MEM,IMM ; ret IMM
638 | ledger-G263.tsv:14 | 00a74640 | mov eax,IMM ; ret
639 | ledger-G351.tsv:390 | 00a75260 | mov al,MEM ; mov MEM,al ; ret IMM
640 | ledger-G263.tsv:7 | 00a75280 | fldz ; ret
641 | ledger-G263.tsv:8 | 00a75290 | fld MEM ; ret
642 | ledger-G349.tsv:239 | 00a76270 | mov eax,IMM ; ret
643 | ledger-G351.tsv:392 | 00a76440 | mov al,MEM ; ret
644 | ledger-G351.tsv:393 | 00a76450 | shr eax,IMM ; ret
645 | ledger-G351.tsv:401 | 00a77590 | lea eax,MEM ; ret
646 | ledger-G351.tsv:126 | 00a77a30 | fld MEM ; fstp MEM ; ret
647 | ledger-G349.tsv:400 | 00a811f0 | mov eax,MEM ; ret
648 | ledger-G041.tsv:192 | 00a82760 | mov eax,MEM ; mov eax,MEM ; ret IMM
649 | ledger-G311.tsv:7 | 00a84ea0 | mov eax,MEM ; ret
650 | ledger-G068.tsv:71 | 00a977c0 | mov eax,MEM ; ret
651 | ledger-S021.tsv:51 | 00aa2eb0 | mov eax,MEM ; mov edx,MEM ; ret IMM
652 | ledger-S021.tsv:147 | 00aa73d0 | mov MEM,ecx ; mov al,IMM ; ret IMM
653 | ledger-S021.tsv:329 | 00ab0320 | mov MEM,IMM ; mov MEM,IMM ; ret
654 | ledger-S021.tsv:362 | 00ab3dc0 | movzx eax,MEM ; ret
655 | ledger-S021.tsv:415 | 00ab6b20 | fld MEM ; ret
656 | ledger-G072.tsv:214 | 00ac53d0 | mov ax,MEM ; ret
657 | ledger-G072.tsv:348 | 00acd640 | mov eax,IMM ; ret
658 | ledger-G345.tsv:369 | 00ad3ad0 | mov eax,MEM ; mov MEM,eax ; ret IMM
659 | ledger-G351.tsv:231 | 00ad3d70 | mov eax,MEM ; ret
660 | ledger-G041.tsv:231 | 00ad5a40 | mov MEM,IMM ; ret
661 | ledger-G345.tsv:384 | 00ad5a50 | mov eax,MEM ; ret
662 | ledger-G040.tsv:131 | 00ad5a60 | mov eax,MEM ; ret
663 | ledger-G347.tsv:42 | 00adeb40 | mov eax,MEM ; ret
664 | ledger-G346.tsv:51 | 00adeb50 | mov eax,MEM ; mov MEM,eax ; ret IMM
665 | ledger-G346.tsv:119 | 00af22c0 | mov eax,MEM ; mov MEM,eax ; ret IMM
666 | ledger-G347.tsv:58 | 00b222f0 | mov al,MEM ; mov MEM,al ; ret IMM
667 | ledger-G347.tsv:63 | 00b22ca0 | mov al,MEM ; mov MEM,al ; ret IMM
668 | ledger-G041.tsv:261 | 00b28170 | call IMM ; ret IMM
669 | ledger-G040.tsv:391 | 00b2adb0 | mov al,MEM ; mov MEM,al ; ret
670 | ledger-G068.tsv:22 | 00b2c580 | xor eax,eax ; ret IMM
671 | ledger-G347.tsv:111 | 00b30c60 | mov eax,MEM ; ret
672 | ledger-G347.tsv:112 | 00b30c70 | mov eax,MEM ; mov MEM,eax ; ret IMM
673 | ledger-G347.tsv:158 | 00b35560 | mov eax,MEM ; mov MEM,eax ; ret IMM
674 | ledger-G347.tsv:159 | 00b35580 | mov ax,MEM ; ret
675 | ledger-G347.tsv:164 | 00b35640 | mov eax,MEM ; ret
676 | ledger-G052.tsv:3 | 00b38060 | mov eax,MEM ; ret IMM
677 | ledger-G041.tsv:300 | 00b50a10 | mov eax,MEM ; ret IMM
678 | ledger-G040.tsv:322 | 00b85df0 | mov al,MEM ; ret
679 | ledger-G347.tsv:275 | 00b86380 | mov eax,MEM ; mov MEM,eax ; ret IMM
680 | ledger-G067.tsv:281 | 00b8e650 | lea eax,MEM ; ret
681 | ledger-G347.tsv:323 | 00b8e820 | mov ax,MEM ; mov MEM,ax ; ret IMM
682 | ledger-G040.tsv:394 | 00ba1460 | mov al,MEM ; mov MEM,al ; ret
683 | ledger-S022.tsv:34 | 00ba1490 | mov eax,MEM ; mov ax,MEM ; ret
684 | ledger-S022.tsv:35 | 00ba14a0 | mov eax,MEM ; mov ax,MEM ; ret
685 | ledger-G040.tsv:323 | 00ba1920 | mov al,MEM ; ret
686 | ledger-G040.tsv:395 | 00ba1930 | mov al,MEM ; mov MEM,al ; ret
687 | ledger-S022.tsv:312 | 00bb45c0 | mov al,MEM ; ret
688 | ledger-S023.tsv:24 | 00bc1a60 | mov eax,ecx ; mov MEM,IMM ; ret
689 | ledger-G040.tsv:399 | 00bc85d0 | mov al,MEM ; mov MEM,al ; ret
690 | ledger-S023.tsv:149 | 00bc8600 | mov MEM,IMM ; ret
691 | ledger-S023.tsv:325 | 00bcf720 | call IMM ; fld MEM ; ret
692 | ledger-S023.tsv:326 | 00bcf730 | call IMM ; fld MEM ; ret
693 | ledger-S023.tsv:327 | 00bcf740 | call IMM ; fld MEM ; ret
694 | ledger-S023.tsv:328 | 00bcf750 | call IMM ; fld MEM ; ret
695 | ledger-S023.tsv:329 | 00bcf760 | call IMM ; fld MEM ; ret
696 | ledger-S023.tsv:330 | 00bcf770 | call IMM ; fld MEM ; ret
697 | ledger-S023.tsv:337 | 00bcf840 | call IMM ; mov al,MEM ; ret
698 | ledger-S023.tsv:497 | 00bd7cb0 | or MEM,IMM ; mov al,IMM ; ret
699 | ledger-S023.tsv:511 | 00bd81d0 | mov MEM,IMM ; mov MEM,IMM ; ret
700 | ledger-S023.tsv:513 | 00bd8200 | mov eax,MEM ; mov MEM,eax ; ret IMM
701 | ledger-G242.tsv:7 | 00be5730 | or eax,IMM ; ret IMM
702 | ledger-G040.tsv:324 | 00be7470 | mov al,MEM ; ret
703 | ledger-S024.tsv:149 | 00be7480 | mov eax,MEM ; ret
704 | ledger-S024.tsv:170 | 00be81b0 | mov eax,MEM ; ret
705 | ledger-S024.tsv:377 | 00bf9d30 | mov eax,MEM ; mov eax,MEM ; ret IMM
706 | ledger-G040.tsv:132 | 00bff1d7 | mov eax,MEM ; ret
707 | ledger-G349.tsv:401 | 00c224c0 | lea eax,MEM ; ret
708 | ledger-G069.tsv:451 | 00c24260 | lea eax,MEM ; ret
709 | ledger-G078.tsv:6 | 00c24290 | mov eax,MEM ; ret
710 | ledger-G349.tsv:176 | 00c242b0 | mov eax,MEM ; mov MEM,eax ; ret IMM
711 | ledger-G072.tsv:545 | 00c28bc0 | call IMM ; pop ecx ; ret
712 | ledger-G072.tsv:546 | 00c28cb0 | cmp MEM,IMM ; ret
713 | ledger-G072.tsv:542 | 00c28d10 | call IMM ; pop ecx ; ret
714 | ledger-G347.tsv:460 | 00c45380 | retf IMM
715 | ledger-G347.tsv:620 | 00c5ae70 | jp IMM ; pop ecx ; ret
716 | ledger-G347.tsv:638 | 00c5cce0 | pop ecx ; ret
717 | ledger-G347.tsv:639 | 00c5cd20 | jp IMM ; pop ecx ; ret
718 | ledger-G347.tsv:648 | 00c5cfd0 | ret
719 | ledger-G347.tsv:682 | 00c5e830 | call IMM ; add esp,IMM ; ret
720 | ledger-G051.tsv:161 | 00c6b540 | call IMM ; pop ecx ; ret
721 | ledger-G043.tsv:59 | 00c7e3b0 | call IMM ; add esp,IMM ; ret
722 | ledger-G043.tsv:59 | 00c7e3b0 | call IMM ; add esp,IMM ; ret
723 | ledger-G142.tsv:15 | 00d5bb80 | pop ecx ; ret
724 | ledger-G142.tsv:16 | 00d5bce0 | add MEM,bh ; call IMM ; ret
725 | ledger-G041.tsv:412 | 00d85050 | mov al,MEM ; mov MEM,al ; ret
726 | ledger-G350.tsv:335 | 00d86470 | pop ecx ; ret
727 | ledger-G351.tsv:362 | 00d98200 | mov MEM,IMM ; ret

## Stages
- [x] Slice extracted + ledger lines resolved (227/227)
- [x] Worktree created + HEAD verified
- [ ] Classification (impl vs reject) per binary body
- [ ] Implementation + tests
- [ ] Scoped tests per touched crate (baselines TBD)
- [ ] Commits recorded here

## Rejects

(none yet)

## Commits

## Result
Implemented 22/227 rows; 205 recorded rejects (62 EXCL-CLASS, 121 EXCL-NAME, 8 OUT-BOUNDARY, 12 OUT-CALL, 2 OUT-DUP). Classification follows the GEN-ACC precedent: a row is implemented only when the canon file grounds a real owner class (Havok hkp*/hka* and Gamebryo Ni*/Bs* files) and the binary body is exactly a listed SHORT sub-shape on that owner, or the trace itself names the free function (#640). All 227 bodies were disassembled from the canon binary by my own capstone sweep (scratch disasm.json/txt) and compared element-by-element with the ledger traces; sampled traces agreed with the binary in every implemented row.

## Implemented rows (22)
- #502 ledger-G280.tsv:6 VA 0095b100 | mov eax, dword ptr [ecx + 0xc] ; ret | fo3_physics havok_accessors HkpMalleableConstraintDataState::constraint_data ([ecx+0xc] load)
- #512 ledger-G245.tsv:2 VA 0097dd30 | lea eax, [ecx + 0x10] ; ret | fo3_physics HkpTransformShapeState::field_0x10_ref (lea [ecx+0x10])
- #515 ledger-G204.tsv:4 VA 00985220 | mov al, byte ptr [esp + 4] ; mov byte ptr [ecx + 0x1e23], al ; ret 4 | fo3_physics HkpCollisionDispatcherState::set_byte_0x1e23 (arg byte store [ecx+0x1e23])
- #516 ledger-G258.tsv:5 VA 00986c50 | lea eax, [ecx + 0x44] ; ret | fo3_physics HkpSimpleConstraintContactMgrState::field_0x44_ref (lea [ecx+0x44])
- #522 ledger-G200.tsv:8 VA 009917f0 | mov eax, dword ptr [ecx + 0xa4] ; sub eax, 1 ; ret | fo3_physics Hkp3AxisSweepState::field_0xa4_minus_one ([ecx+0xa4] load, sub 1)
- #524 ledger-G241.tsv:6 VA 0099efc0 | mov eax, dword ptr [ecx + 4] ; ret 8 | fo3_physics HkpShapeContainerState::field_0x04 ([ecx+4] load)
- #528 ledger-G240.tsv:7 VA 009a7e90 | mov eax, dword ptr [ecx + 0x18] ; ret | fo3_physics HkpTriSampledHeightFieldCollectionState::field_0x18 ([ecx+0x18] load)
- #533 ledger-G280.tsv:8 VA 009b0560 | mov eax, dword ptr [ecx + 0xc] ; ret | fo3_physics HkpMalleableConstraintDataState::field_0x0c_value ([ecx+0xc] load, second reader)
- #544 ledger-G277.tsv:10 VA 009ddca0 | lea eax, [ecx + 0x18] ; ret | fo3_physics HkpGenericConstraintDataState::field_0x18_ref (lea [ecx+0x18])
- #554 ledger-G228.tsv:2 VA 009e2840 | fld dword ptr [ecx + 0x14] ; ret | fo3_physics HkpCylinderShapeState::cylinder_radius (fld [ecx+0x14])
- #556 ledger-G227.tsv:3 VA 009e7910 | mov eax, dword ptr [ecx + 0x4c] ; ret | fo3_physics HkpConvexVerticesShapeState::field_0x4c ([ecx+0x4c] load)
- #602 ledger-G310.tsv:3 VA 00a45fd0 | mov eax, dword ptr [ecx + 0x18] ; ret | fo3_physics HkpMoppCachedShapeMediatorState::field_0x18 ([ecx+0x18] load)
- #609 ledger-G068.tsv:70 VA 00a567c0 | lea eax, [ecx + 0x14] ; ret | fo3_gamebryo_core short_accessors NiMaterialResourceState::field_0x14_ref (lea [ecx+0x14])
- #617 ledger-G263.tsv:5 VA 00a6a9f0 | fld dword ptr [esp + 4] ; fstp dword ptr [ecx + 8] ; ret 4 | fo3_physics HkpLinearParametricCurveState::set_value (fld arg; fstp [ecx+8])
- #640 ledger-G263.tsv:7 VA 00a75280 | fldz ; ret | fo3_physics zero_float (fldz; ret — trace-named GetZeroFloat)
- #641 ledger-G263.tsv:8 VA 00a75290 | fld dword ptr [ecx + 8] ; ret | fo3_physics HkpLinearParametricCurveState::value (fld [ecx+8])
- #649 ledger-G311.tsv:7 VA 00a84ea0 | mov eax, dword ptr [ecx + 0xc] ; ret | fo3_physics HkpMoppShapeMediatorState::field_0x0c ([ecx+0xc] load)
- #650 ledger-G068.tsv:71 VA 00a977c0 | mov eax, dword ptr [ecx + 0x1c] ; ret | fo3_gamebryo_core NiMaterialResourceState::field_0x1c ([ecx+0x1c] load)
- #656 ledger-G072.tsv:214 VA 00ac53d0 | mov ax, word ptr [ecx + 0x80] ; ret | fo3_gamebryo_core BsStripPsSysDataState::field_0x80 (mov ax,[ecx+0x80])
- #680 ledger-G067.tsv:281 VA 00b8e650 | lea eax, [ecx + 0xc8] ; ret | fo3_gamebryo_core BsResizableTriShapeState::bound_0xc8_ref (lea [ecx+0xc8])
- #708 ledger-G069.tsv:451 VA 00c24260 | lea eax, [ecx + 8] ; ret | fo3_gamebryo_core NiTextureState::field_0x08_ref (lea [ecx+8])
- #709 ledger-G078.tsv:6 VA 00c24290 | mov eax, dword ptr [ecx + 0x28] ; ret | fo3_physics HkaWaveletCompressedAnimationState::field_0x28 ([ecx+0x28] load)

## Tests (PC, private CARGO_TARGET_DIR=target-w116, CARGO_BUILD_JOBS=2)
Baselines before change: fo3_gamebryo_core lib 843 passed; fo3_physics suites 40+1+2+0=43 passed.
After change: fo3_gamebryo_core lib 847 passed (+4 new short3 tests); fo3_physics lib 54 passed (+14 new short3 tests), other suites 1+2+0 unchanged. 0 failed in both crates. Every implemented row is pinned by a test using a distinguishable non-default value plus offset/size assertions.

## Commit
b0f7e6524e1f8794149ec206320d5ab26cc9dcc2 on port/s2-w116 — 'STEP2 MECH-SHORT-3: implement 22 binary-verified short accessors (Havok + Gamebryo modelled states)' — 3 files, 665 insertions (crates/fo3_physics/src/havok_accessors.rs, crates/fo3_gamebryo_core/src/short_accessors.rs new, crates/fo3_gamebryo_core/src/lib.rs module line). Local only, never pushed. No ledger rows flipped. STEP2-STATUS.md untouched.

## Reject list (205)
- #501 ledger-G351.tsv:320 VA 0095b0e0 | mov eax, 0xd ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #503 ledger-G041.tsv:155 VA 0096ae50 | mov eax, 4 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #504 ledger-G063.tsv:184 VA 0096bc40 | mov eax, 5 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #505 ledger-G258.tsv:3 VA 0096c400 | mov eax, 0x10f3370 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #506 ledger-G349.tsv:319 VA 00970a90 | mov eax, 0x60 ; ret 8 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #507 ledger-G294.tsv:73 VA 00970d10 | mov eax, 0x11692bc ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #508 ledger-G291.tsv:20 VA 00970e30 | mov eax, 1 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #509 ledger-G291.tsv:2 VA 00978710 | xor eax, eax ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #510 ledger-G349.tsv:216 VA 0097a2b0 | mov eax, 0x11692c4 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #511 ledger-G349.tsv:217 VA 0097a630 | mov eax, 0x11692d4 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #513 ledger-G349.tsv:206 VA 00984b40 | mov eax, dword ptr [ecx] ; mov edx, dword ptr [ecx + 4] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #514 ledger-G349.tsv:210 VA 009850b0 | mov eax, dword ptr [esp + 0xc] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #517 ledger-G349.tsv:220 VA 00990580 | mov eax, 0x1169320 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #518 ledger-G349.tsv:221 VA 00990590 | mov eax, 0x1169320 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #519 ledger-G349.tsv:225 VA 009908c0 | xor eax, eax ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #520 ledger-G349.tsv:226 VA 00990e90 | mov ax, word ptr [eax] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #521 ledger-G349.tsv:227 VA 00991070 | lea eax, [ecx + 0x20] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #523 ledger-G241.tsv:4 VA 0099ef80 | xor eax, eax ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #525 ledger-G291.tsv:6 VA 009a1f50 | mov eax, 2 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #526 ledger-G241.tsv:3 VA 009a5e40 | or eax, 0xffffffff ; ret 8 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #527 ledger-G240.tsv:5 VA 009a7e30 | xor eax, eax ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #529 ledger-G277.tsv:7 VA 009af680 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #530 ledger-G260.tsv:2 VA 009af690 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #531 ledger-G349.tsv:323 VA 009b0540 | xor eax, eax ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #532 ledger-G349.tsv:324 VA 009b0550 | xor eax, eax ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #534 ledger-G040.tsv:384 VA 009b7e50 | mov al, byte ptr [esp + 4] ; mov byte ptr [0x1061950], al ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #535 ledger-G349.tsv:270 VA 009bc8a0 | mov eax, dword ptr [esp + 8] ; add eax, 0x10 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #536 ledger-G349.tsv:271 VA 009bc8b0 | mov eax, dword ptr [esp + 8] ; add eax, 0x10 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #537 ledger-G349.tsv:234 VA 009d5020 | mov eax, 0xe7f91c ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #538 ledger-G063.tsv:186 VA 009d94a0 | mov eax, 2 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #539 ledger-G270.tsv:4 VA 009dac40 | mov eax, 0xc ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #540 ledger-G269.tsv:4 VA 009db3a0 | mov eax, 9 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #541 ledger-G067.tsv:95 VA 009dc380 | mov eax, 8 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #542 ledger-G275.tsv:6 VA 009dc8b0 | mov eax, 0x13 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #543 ledger-G265.tsv:5 VA 009dd1e0 | mov eax, 6 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #545 ledger-G278.tsv:2 VA 009ddcb0 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #546 ledger-G272.tsv:5 VA 009e09a0 | mov eax, 0x12 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #547 ledger-G041.tsv:170 VA 009e1510 | mov eax, 0x65 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #548 ledger-G240.tsv:8 VA 009e1b40 | xor eax, eax ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #549 ledger-G349.tsv:363 VA 009e27d0 | fld dword ptr [esp + 4] ; fstp dword ptr [ecx + 0x18] ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #550 ledger-G349.tsv:364 VA 009e27e0 | fld dword ptr [ecx + 0x18] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #551 ledger-G349.tsv:366 VA 009e2810 | fld dword ptr [esp + 4] ; fstp dword ptr [ecx + 0x10] ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #552 ledger-G349.tsv:367 VA 009e2820 | fld dword ptr [ecx + 0x10] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #553 ledger-G349.tsv:368 VA 009e2830 | fld dword ptr [esp + 4] ; fstp dword ptr [ecx + 0x14] ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #555 ledger-G349.tsv:371 VA 009e5240 | fld dword ptr [ecx + 0x14] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #557 ledger-G349.tsv:236 VA 009e7930 | lea eax, [ecx + 0x50] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #558 ledger-G351.tsv:383 VA 009ecf30 | lea eax, [ecx + 0x14] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #559 ledger-G349.tsv:373 VA 009edad0 | mov al, byte ptr [ecx + 0x40] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #560 ledger-G260.tsv:3 VA 009edae0 | xor eax, eax ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #561 ledger-G040.tsv:117 VA 009ef240 | mov eax, dword ptr [0x11697d8] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #562 ledger-G349.tsv:374 VA 009efa10 | mov eax, 0xe46978 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #563 ledger-G040.tsv:118 VA 009f0610 | mov eax, dword ptr [0x11697e8] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #564 ledger-G040.tsv:119 VA 009f2260 | mov eax, dword ptr [0x11697f8] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #565 ledger-G030.tsv:141 VA 009f22d0 | mov al, byte ptr [esp + 4] ; mov byte ptr [ecx + 0x61], al ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #566 ledger-G040.tsv:120 VA 009f4b60 | mov eax, dword ptr [0x116981c] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #567 ledger-G040.tsv:121 VA 009f51c0 | mov eax, dword ptr [0x1169820] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #568 ledger-G040.tsv:122 VA 009f5280 | mov eax, dword ptr [0x1169824] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #569 ledger-G040.tsv:123 VA 009f5ab0 | mov eax, dword ptr [0x1169828] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #570 ledger-G040.tsv:124 VA 009f6340 | mov eax, dword ptr [0x1169834] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #571 ledger-G040.tsv:125 VA 009f6a80 | mov eax, dword ptr [0x1169838] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #572 ledger-G040.tsv:126 VA 009f74b0 | mov eax, dword ptr [0x116983c] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #573 ledger-G040.tsv:127 VA 009f7aa0 | mov eax, dword ptr [0x1169840] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #574 ledger-G349.tsv:378 VA 009f7bc0 | mov eax, 0xe7ce98 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #575 ledger-G349.tsv:379 VA 00a06780 | mov eax, 0xdcc864 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #576 ledger-G349.tsv:381 VA 00a06960 | mov eax, 0xe81b18 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #577 ledger-G349.tsv:382 VA 00a06ae0 | mov eax, 0xe81c94 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #578 ledger-G349.tsv:383 VA 00a06cb0 | mov eax, 0xe802c4 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #579 ledger-G349.tsv:384 VA 00a06d10 | mov eax, 0xe802f8 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #580 ledger-G349.tsv:385 VA 00a06dc0 | mov eax, 0xe7d270 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #581 ledger-G349.tsv:386 VA 00a06ee0 | mov eax, 0xe822f4 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #582 ledger-G349.tsv:387 VA 00a06f50 | mov eax, 0xe8032c ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #583 ledger-G349.tsv:388 VA 00a06fc0 | mov eax, 0xe7c094 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #584 ledger-G349.tsv:389 VA 00a07020 | mov eax, 0xe82534 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #585 ledger-G349.tsv:390 VA 00a070a0 | mov eax, 0xe80360 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #586 ledger-G349.tsv:391 VA 00a07160 | mov eax, 0xe82898 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #587 ledger-G349.tsv:392 VA 00a071d0 | mov eax, 0xe36d04 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #588 ledger-G349.tsv:393 VA 00a07230 | mov eax, 0xe803e0 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #589 ledger-G349.tsv:394 VA 00a07290 | mov eax, 0xe37524 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #590 ledger-G349.tsv:395 VA 00a07390 | mov eax, 0xe804a8 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #591 ledger-G349.tsv:396 VA 00a07410 | mov eax, 0xe82e60 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #592 ledger-G031.tsv:37 VA 00a25d40 | ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #593 ledger-G278.tsv:5 VA 00a261c0 | mov eax, 0xb ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #594 ledger-G349.tsv:171 VA 00a28310 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 8 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #595 ledger-G063.tsv:188 VA 00a28350 | mov eax, 1 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #596 ledger-G278.tsv:10 VA 00a28360 | xor eax, eax ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #597 ledger-G031.tsv:57 VA 00a28760 | add dword ptr [0x116c254], 1 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #598 ledger-G031.tsv:84 VA 00a2a1c0 | mov eax, dword ptr [ecx + 0x10] ; and eax, 0x7fffffff ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #599 ledger-G031.tsv:97 VA 00a2e9a0 | ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #600 ledger-G031.tsv:99 VA 00a2ea20 | ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #601 ledger-G031.tsv:163 VA 00a45ec0 | test eax, eax ; jne 0xa45ec5 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #603 ledger-G031.tsv:167 VA 00a45ff0 | mov eax, dword ptr [ecx + 0x1c] ; mov eax, dword ptr [eax + 0x14] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #604 ledger-G031.tsv:264 VA 00a4c6e0 | mov eax, dword ptr [esp + 4] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #605 ledger-G251.tsv:2 VA 00a523d0 | mov eax, dword ptr [esp + 4] ; add eax, 0x10 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #606 ledger-G251.tsv:3 VA 00a523e0 | mov eax, dword ptr [esp + 4] ; add eax, 0x10 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #607 ledger-G031.tsv:294 VA 00a523f0 | mov eax, dword ptr [esp + 4] ; add eax, 0x20 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #608 ledger-G349.tsv:399 VA 00a54bd0 | mov eax, dword ptr [ecx + 0xc] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #610 ledger-G031.tsv:331 VA 00a58170 | ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #611 ledger-G040.tsv:128 VA 00a63be0 | mov eax, dword ptr [0x116c494] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #612 ledger-G040.tsv:129 VA 00a644c0 | mov eax, dword ptr [0x116c498] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #613 ledger-G040.tsv:130 VA 00a647e0 | mov eax, dword ptr [0x116c49c] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #614 ledger-G351.tsv:109 VA 00a66f40 | lea eax, [ecx + 0x60] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #615 ledger-G351.tsv:110 VA 00a66f50 | lea eax, [ecx + 0x70] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #616 ledger-G351.tsv:113 VA 00a68e20 | mov dword ptr [ecx + 0xc], 0 ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #618 ledger-G351.tsv:116 VA 00a6ab90 | fld dword ptr [ecx + 0x90] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #619 ledger-G351.tsv:117 VA 00a6aba0 | fld dword ptr [ecx + 0x94] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #620 ledger-G351.tsv:118 VA 00a6abb0 | fld dword ptr [ecx + 0x98] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #621 ledger-G351.tsv:119 VA 00a6abc0 | mov eax, dword ptr [ecx + 0x9c] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #622 ledger-G351.tsv:121 VA 00a6b1b0 | lea eax, [ecx + 0x60] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #623 ledger-G351.tsv:122 VA 00a6b1c0 | lea eax, [ecx + 0x70] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #624 ledger-G041.tsv:186 VA 00a6b1d0 | lea eax, [ecx + 0x80] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #625 ledger-G351.tsv:123 VA 00a6b1e0 | lea eax, [ecx + 0x90] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #626 ledger-G345.tsv:363 VA 00a6ba30 | mov eax, dword ptr [ecx + 0x80] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #627 ledger-G327.tsv:3 VA 00a70590 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 0x18 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #628 ledger-G327.tsv:4 VA 00a705b0 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 0x20 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #629 ledger-G327.tsv:5 VA 00a705c0 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 0xc | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #630 ledger-G349.tsv:172 VA 00a706a0 | mov eax, dword ptr [ecx + 0x38] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #631 ledger-G276.tsv:2 VA 00a70af0 | mov eax, 0x64 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #632 ledger-G267.tsv:6 VA 00a711b0 | mov eax, 0x10 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #633 ledger-G284.tsv:4 VA 00a712d0 | mov eax, 0xf ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #634 ledger-G274.tsv:2 VA 00a71340 | mov eax, 0x66 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #635 ledger-G264.tsv:6 VA 00a72440 | mov eax, 0xe ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #636 ledger-G243.tsv:3 VA 00a72c20 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 0 ; ret 0xc | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #637 ledger-G041.tsv:189 VA 00a73f50 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 0x14 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #638 ledger-G263.tsv:14 VA 00a74640 | mov eax, 3 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #639 ledger-G351.tsv:390 VA 00a75260 | mov al, byte ptr [esp + 4] ; mov byte ptr [ecx + 0xc], al ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #642 ledger-G349.tsv:239 VA 00a76270 | mov eax, 1 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #643 ledger-G351.tsv:392 VA 00a76440 | mov al, byte ptr [esp + 4] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #644 ledger-G351.tsv:393 VA 00a76450 | shr eax, 8 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #645 ledger-G351.tsv:401 VA 00a77590 | lea eax, [ecx + 0x30] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #646 ledger-G351.tsv:126 VA 00a77a30 | fld dword ptr [esp + 4] ; fstp dword ptr [eax + 4] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #647 ledger-G349.tsv:400 VA 00a811f0 | mov eax, dword ptr [ecx + 0x14] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #648 ledger-G041.tsv:192 VA 00a82760 | mov eax, dword ptr [esp + 4] ; mov eax, dword ptr [eax] ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #651 ledger-S021.tsv:51 VA 00aa2eb0 | mov eax, dword ptr [esp + 4] ; mov edx, dword ptr [esp + 8] ; ret 8 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #652 ledger-S021.tsv:147 VA 00aa73d0 | mov dword ptr [ecx + 0x108], ecx ; mov al, 1 ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #653 ledger-S021.tsv:329 VA 00ab0320 | mov word ptr [ecx + 0xc], 0 ; mov byte ptr [ecx + 0xe], 0xff ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #654 ledger-S021.tsv:362 VA 00ab3dc0 | movzx eax, word ptr [ecx + 0x48] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #655 ledger-S021.tsv:415 VA 00ab6b20 | fld dword ptr [ecx + 0x24] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #657 ledger-G072.tsv:348 VA 00acd640 | mov eax, 0x116ee70 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #658 ledger-G345.tsv:369 VA 00ad3ad0 | mov eax, dword ptr [esp + 4] ; mov dword ptr [ecx + 0x84], eax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #659 ledger-G351.tsv:231 VA 00ad3d70 | mov eax, dword ptr [ecx + 0x80] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #660 ledger-G041.tsv:231 VA 00ad5a40 | mov dword ptr [0x116ef58], 0 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #661 ledger-G345.tsv:384 VA 00ad5a50 | mov eax, dword ptr [0x116f3dc] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #662 ledger-G040.tsv:131 VA 00ad5a60 | mov eax, dword ptr [0x116f3e0] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #663 ledger-G347.tsv:42 VA 00adeb40 | mov eax, dword ptr [ecx + 0x90] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #664 ledger-G346.tsv:51 VA 00adeb50 | mov eax, dword ptr [esp + 4] ; mov dword ptr [ecx + 0x90], eax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #665 ledger-G346.tsv:119 VA 00af22c0 | mov eax, dword ptr [esp + 4] ; mov dword ptr [ecx + 0x6c], eax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #666 ledger-G347.tsv:58 VA 00b222f0 | mov al, byte ptr [esp + 4] ; mov byte ptr [ecx + 2], al ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #667 ledger-G347.tsv:63 VA 00b22ca0 | mov al, byte ptr [esp + 4] ; mov byte ptr [ecx + 0x5c], al ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #668 ledger-G041.tsv:261 VA 00b28170 | call 0xb275f0 ; ret 4 | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #669 ledger-G040.tsv:391 VA 00b2adb0 | mov al, byte ptr [esp + 4] ; mov byte ptr [0x11761dc], al ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #670 ledger-G068.tsv:22 VA 00b2c580 | xor eax, eax ; ret 0x1c | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #671 ledger-G347.tsv:111 VA 00b30c60 | mov eax, dword ptr [ecx + 0x7c] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #672 ledger-G347.tsv:112 VA 00b30c70 | mov eax, dword ptr [esp + 4] ; mov dword ptr [ecx + 0x7c], eax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #673 ledger-G347.tsv:158 VA 00b35560 | mov eax, dword ptr [esp + 4] ; mov dword ptr [ecx + 0x80], eax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #674 ledger-G347.tsv:159 VA 00b35580 | mov ax, word ptr [ecx + 0x8c] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #675 ledger-G347.tsv:164 VA 00b35640 | mov eax, dword ptr [ecx + 0x88] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #676 ledger-G052.tsv:3 VA 00b38060 | mov eax, dword ptr [ecx + 0x80] ; ret 8 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #677 ledger-G041.tsv:300 VA 00b50a10 | mov eax, dword ptr [ecx + 0x6c] ; ret 8 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #678 ledger-G040.tsv:322 VA 00b85df0 | mov al, byte ptr [0x1178190] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #679 ledger-G347.tsv:275 VA 00b86380 | mov eax, dword ptr [ecx + 0x5c] ; mov dword ptr [0x1091980], eax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #681 ledger-G347.tsv:323 VA 00b8e820 | mov ax, word ptr [esp + 4] ; mov word ptr [ecx + 0xc4], ax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #682 ledger-G040.tsv:394 VA 00ba1460 | mov al, byte ptr [esp + 4] ; mov byte ptr [0x1178274], al ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #683 ledger-S022.tsv:34 VA 00ba1490 | mov eax, dword ptr [ecx] ; mov ax, word ptr [eax + 0x70] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #684 ledger-S022.tsv:35 VA 00ba14a0 | mov eax, dword ptr [ecx] ; mov ax, word ptr [eax + 0xc0] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #685 ledger-G040.tsv:323 VA 00ba1920 | mov al, byte ptr [0x1178275] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #686 ledger-G040.tsv:395 VA 00ba1930 | mov al, byte ptr [esp + 4] ; mov byte ptr [0x1178275], al ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #687 ledger-S022.tsv:312 VA 00bb45c0 | mov al, byte ptr [ecx + 0x3c] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #688 ledger-S023.tsv:24 VA 00bc1a60 | mov eax, ecx ; mov byte ptr [eax + 0x30], 0 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #689 ledger-G040.tsv:399 VA 00bc85d0 | mov al, byte ptr [esp + 4] ; mov byte ptr [0x11786e4], al ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #690 ledger-S023.tsv:149 VA 00bc8600 | mov dword ptr [0x11786f4], 0x20000 ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #691 ledger-S023.tsv:325 VA 00bcf720 | call 0xbd6800 ; fld dword ptr [eax + 0x11c] ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #692 ledger-S023.tsv:326 VA 00bcf730 | call 0xbd6800 ; fld dword ptr [eax + 0x120] ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #693 ledger-S023.tsv:327 VA 00bcf740 | call 0xbd6800 ; fld dword ptr [eax + 0x124] ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #694 ledger-S023.tsv:328 VA 00bcf750 | call 0xbd6800 ; fld dword ptr [eax + 0x128] ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #695 ledger-S023.tsv:329 VA 00bcf760 | call 0xbd6800 ; fld dword ptr [eax + 0x12c] ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #696 ledger-S023.tsv:330 VA 00bcf770 | call 0xbd6800 ; fld dword ptr [eax + 0x130] ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #697 ledger-S023.tsv:337 VA 00bcf840 | call 0xbd6800 ; mov al, byte ptr [eax + 0x139] ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #698 ledger-S023.tsv:497 VA 00bd7cb0 | or dword ptr [ecx + 0x10], 0x800 ; mov al, 1 ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #699 ledger-S023.tsv:511 VA 00bd81d0 | mov dword ptr [ecx], 0xea89c4 ; mov dword ptr [ecx + 0x44], 0 ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #700 ledger-S023.tsv:513 VA 00bd8200 | mov eax, dword ptr [esp + 4] ; mov dword ptr [ecx + 0x44], eax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #701 ledger-G242.tsv:7 VA 00be5730 | or eax, 0xffffffff ; ret 4 | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #702 ledger-G040.tsv:324 VA 00be7470 | mov al, byte ptr [0x1179580] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #703 ledger-S024.tsv:149 VA 00be7480 | mov eax, dword ptr [ecx + 0x14278] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #704 ledger-S024.tsv:170 VA 00be81b0 | mov eax, dword ptr [ecx + 0x1b08] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #705 ledger-S024.tsv:377 VA 00bf9d30 | mov eax, dword ptr [esp + 4] ; mov eax, dword ptr [ecx + eax*4 + 0x2284] ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #706 ledger-G040.tsv:132 VA 00bff1d7 | mov eax, dword ptr [0x11798b0] ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #707 ledger-G349.tsv:401 VA 00c224c0 | lea eax, [ecx + 0x28] ; ret | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #710 ledger-G349.tsv:176 VA 00c242b0 | mov eax, dword ptr [esp + 4] ; mov dword ptr [ecx + 0x28], eax ; ret 4 | EXCL-CLASS: owner is a decomp stand-in (no real class grounded by the canon file); a modelled home would require an invented class
- #711 ledger-G072.tsv:545 VA 00c28bc0 | call 0x401010 ; pop ecx ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #712 ledger-G072.tsv:546 VA 00c28cb0 | cmp dword ptr [ebp - 1], 0x59 ; ret | OUT-BOUNDARY: bytes at the VA are a fragment of a larger body, not a complete <=3-instruction function
- #713 ledger-G072.tsv:542 VA 00c28d10 | call 0x401010 ; pop ecx ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #714 ledger-G347.tsv:460 VA 00c45380 | retf 0xfbaa ; dec esp ; int3 ; int3 ; int3 ; int3 | OUT-BOUNDARY: bytes at the VA are a fragment of a larger body, not a complete <=3-instruction function
- #715 ledger-G347.tsv:620 VA 00c5ae70 | jp 0xc5ae71 ; pop ecx ; ret | OUT-BOUNDARY: bytes at the VA are a fragment of a larger body, not a complete <=3-instruction function
- #716 ledger-G347.tsv:638 VA 00c5cce0 | pop ecx ; ret | OUT-BOUNDARY: bytes at the VA are a fragment of a larger body, not a complete <=3-instruction function
- #717 ledger-G347.tsv:639 VA 00c5cd20 | jp 0xc5cd21 ; pop ecx ; ret | OUT-BOUNDARY: bytes at the VA are a fragment of a larger body, not a complete <=3-instruction function
- #718 ledger-G347.tsv:648 VA 00c5cfd0 | ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #719 ledger-G347.tsv:682 VA 00c5e830 | call 0x89ec10 ; add esp, 8 ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #720 ledger-G051.tsv:161 VA 00c6b540 | call 0x401010 ; pop ecx ; ret | OUT-CALL: body contains a call; not one of the enumerated SHORT sub-shapes (callee identity unmodelled)
- #721 ledger-G043.tsv:59 VA 00c7e3b0 | call 0xc24b70 ; add esp, 8 ; ret | OUT-DUP: same VA/body as the twin ledger row; fragment body (call; add esp; ret) is not a SHORT sub-shape
- #722 ledger-G043.tsv:59 VA 00c7e3b0 | call 0xc24b70 ; add esp, 8 ; ret | OUT-DUP: same VA/body as the twin ledger row; fragment body (call; add esp; ret) is not a SHORT sub-shape
- #723 ledger-G142.tsv:15 VA 00d5bb80 | pop ecx ; ret | OUT-BOUNDARY: bytes at the VA are a fragment of a larger body, not a complete <=3-instruction function
- #724 ledger-G142.tsv:16 VA 00d5bce0 | add byte ptr [ecx + 0x114824c], bh ; call 0x9b08a0 ; ret | OUT-BOUNDARY: bytes at the VA are a fragment of a larger body, not a complete <=3-instruction function
- #725 ledger-G041.tsv:412 VA 00d85050 | mov al, byte ptr [0x1067b4e] ; mov byte ptr [0x1177d70], al ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
- #726 ledger-G350.tsv:335 VA 00d86470 | pop ecx ; ret | OUT-BOUNDARY: bytes at the VA are a fragment of a larger body, not a complete <=3-instruction function
- #727 ledger-G351.tsv:362 VA 00d98200 | mov dword ptr [0x108eae4], 0xe2005c ; ret | EXCL-NAME: free function (const / global / argument-derived return or out-pointer store) with no grounded identity in the canon file or trace; any descriptive name would be invented
