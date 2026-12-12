# S2-RA-188-STATUS (FINAL)
- Lane: RA-188 independent re-audit (judge only, no code edited), single row 0042ea50, canon f3blk_00420000_o2.cpp
- Canon segment range self-confirmed: L40686 (`// @f3 0x0042ea50`) – L41556, 871 lines; next segment 0043ec60 begins immediately after. VV-174's claimed range is correct.
- Binary md5 self-verified: cca1519163124089e768cfe336c416a5 (Fallout3.exe). PE sections self-parsed: .rdata VA 0x99b000 / raw 0x999a00, .text VA 0x1000 / raw 0x400.
- Verdict: **PASS** — recorded in ~/workspace/openfallout3/ra-188/verdicts.tsv

## Independent element-by-element verification (canon body vs vv-174/crate/src/f0042ea50.rs)
- GetModelPath call #1 -> strcpy_s(idleSlash,260,...); strrchr '\\'; special=false, actor present -> IsSpecial(1) once. Impl matches.
- Special branch: only if skeletonSlash && !_strnicmp(skeletonSlash+1,"Skeleton",8). Path = "Data\" + ("Meshes\" iff _strnicmp(idleSlash,"Meshes\",7)!=0) + idleSlash, all strcat_s limit 260. extraList=strrchr(path); strcpy_s(extraList, 260-(extraList-path), "\MTIdle.KF"); scan FUN_00bc7e30(path,idleSlash,1,0) -> submit FUN_00429980(i,priority,queued,0) -> delete i. Impl matches (scan_submit set, delete only if non-null = C++ delete-null no-op).
- Special weapon: actorCast = IsActor()?actor:0 (IsActor evaluated unconditionally, once); weapon_get evaluated TWICE (condition + inside table expression), GetType once, two-stage table DAT_00f5ac6c[DAT_00f4eb6c[GetType()]]; p && *p gate; sprintf "\%sHolster.KF" then "\PA%sHolster.KF", each scan->submit(0)->delete; then strcpy_s(extraList,260-(extraList-path),"\Death.KF") + scan->submit->delete. Impl matches exactly, incl. evaluation counts.
- Special branch never reaches tail (canon if/else structure; impl returns). Impl matches, incl. special-but-not-Skeleton subcase doing nothing and returning.
- Non-special: weaponName=strrchr(idleSlash); condition ((weaponName && !_strnicmp(weaponName+1,"Skeleton",8)) || forceSkeleton) && useSkeleton. Skeleton branch: raceContext=0; only if actor && IsActor() (short-circuit) raceContext=FUN_006f6cc0(); list=FUN_0042d160(idleSlash,1,1,raceContext). Impl matches.
- Character branch: strcpy_s(path,260,idleSlash); directorySlash=strrchr(path); IsChild(1) -> Child, else FUN_006f4a50()==1 -> Female (DAT_00db854c), else Male (DAT_00db8530); all three copies limit 260-(directorySlash-path)-1 (the -1 is unique to this branch). List creation = heap(8)+zeroed single node, null on alloc failure. Chain: DAT_0106ca70->FUN_0042a040(DAT_010721b8->FUN_00553cc0(path, loadFlags=0, list)) — inner first, return passed unconditionally. Impl matches (char_load -> global_pass).
- Join structure: skeleton & character branches fall through to common submit FUN_00429980(list,priority,queued,0)+delete list, then tail; plain else goes via `goto special` straight to tail, skipping common submit. Impl matches (submitted_list Option).
- Tail: n = FUN_00c0050a(model, 0, &0x00f461c4, &0x00f4915c, 0) — 5-arg cast tokens verified; if n && n->FUN_00451310(): pObj=new list; race=n->FUN_00bd8090(); while race: ptr=strlen(item)+1, copy=heap(ptr), strcpy_s(copy,ptr,item), pObj->AddHead(copy) (null item ignored; existing item moved to new next node) => final order reversed; race=next. Then strcpy_s(path,260,model->GetModelPath()) — GetModelPath call #2, only inside this block; idx=strrchr; if idx strcpy_s(idx,260-(idx-path),"\SpecialAnims\"); submit(pObj,priority,queued,path); delete pObj. Impl matches all, incl. AddHead semantics and reversed order.

## .rdata strings self-decoded (file offset = raw .rdata 0x999a00 + (VA-0x400000-0x99b000))
- 0x00db4ab4 off 0x9b34b4 "Skeleton"; 0x00db85c0 off 0x9b6fc0 "Data\\"; 0x00db84e0 off 0x9b6ee0 "Meshes\\"; 0x00db85b4 off 0x9b6fb4 "\MTIdle.KF"; 0x00db85a4 off 0x9b6fa4 "\%sHolster.KF"; 0x00db8594 off 0x9b6f94 "\PA%sHolster.KF"; 0x00db8588 off 0x9b6f88 "\Death.KF"; 0x00db856c off 0x9b6f6c "\Locomotion\Child\IdleAnims"; 0x00db854c off 0x9b6f4c "\Locomotion\Female\IdleAnims"; 0x00db8530 off 0x9b6f30 "\Locomotion\Male\IdleAnims"; 0x00db8520 off 0x9b6f20 "\SpecialAnims\". All byte-identical to impl constants. Cast tokens 0x00f461c4 / 0x00f4915c confirmed as push args in binary.

## Binary spot-checks (objdump 0x42ea50-0x42efe5, self-read)
- 0x42eaba: actor null-checked only before IsSpecial (vtable +0x22c, arg 1).
- 0x42ebcb-0x42ec09: IsActor (vtable +0x100) -> actorCast; FUN_006f6c90 called at 0x42ebe7 and again at 0x42ebf6; GetType = movsbl 0xf4(eax); tables 0x00f4eb6c then 0x00f5ac6c. Weapon double evaluation + two-stage lookup confirmed.
- 0x42ec22/0x42ec71: sprintf with 0x00db85a4 / 0x00db8594; Death strcpy 0x00db8588 at 0x42ecc4; MTIdle->Holster->PAHolster->Death scan/submit/delete sequence confirmed in order.
- 0x42ed8d: IsCharacter via vtable +0x218 called with NO null test on actor (see UB section).
- 0x42eddb-0x42ee07: IsChild (vtable +0x1a0, arg 1) -> 0x00db856c; FUN_006f4a50 at 0x42edee, cmp eax,1, equal -> push 0x00db854c (Female), not-equal -> 0x00db8530 (Male); size computed as (path_end - directorySlash) with the -1 (0x123 vs 0x124 base). Gender==1 -> Female confirmed.
- 0x42ee21: heap(8) list creation, zeroed 2 dwords, null stays null. 0x42ee42-0x42ee54: FUN_00553cc0(path,0,list) on DAT_010721b8 then FUN_0042a040 on DAT_0106ca70.
- 0x42ee86: cast call — push 0, push 0x00f4915c, push 0x00f461c4, push 0, push model, call 0x00c0050a. 5-arg order (model,0,&0x00f461c4,&0x00f4915c,0) confirmed.
- 0x42ef5c-0x42efb8: tail GetModelPath #2, strrchr, strcpy_s(idx, 260-(idx-path), 0x00db8520), submit(pObj,priority,queued,path).

## UB note verification (VV-174 code comment) — CONFIRMED correct
- Canon body: `else if (actor->IsCharacter())` has no actor null guard (segment body, non-special else-if). IsCharacter is virtual in ActorQ. Binary 0x42ed8d dereferences actor's vtable (mov (%edi),%edx; mov 0x218(%edx),%eax; call *%eax) with edi=actor untested on this path (reachable with actor==null whenever the skeleton condition is false). Calling a virtual function on a null pointer is undefined behaviour in canon -> out of scope under the 100% rule (undefined behaviour excluded). Impl's documented modelling (treat as false, proceed to tail) is therefore acceptable and is a modelling note, not a trace claim. No defined-consequence path diverges.
- Related UB-domain-only edges (not mismatches): character branch with backslash-less path (canon strcpy_s to null directorySlash), race-copy/tail-list allocation failure (canon strcpy_s/AddHead on null) — all undefined in canon; impl's guards differ only there.

## Tests (corroboration only, self-run)
- flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, dedicated target ~/workspace/openfallout3/ra-188/target (deleted after): 9 passed / 0 failed. Log: ~/workspace/openfallout3/ra-188/test.log (self-read). Verdict does NOT rest on tests; it rests on the canon/binary trace above.
- No ledger flip, no PC access, no code edited.
