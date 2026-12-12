# S2-GEN-S001-MGEF-IMPL Status
Started: 2026-12-05 18:46 JST
Scope: ledger-S001, verdict exactly `関数あるが中身が違う` — count verified 4 (note ledger spelling omits は).

## 4 rows
1. Line 48, VA 0x00402070, EffectItem chunk handler (EFIT/CTDA) — port: fo3_esm/src/records/effect_list.rs EffectItem::parse_efit + EffectListBuilder::push. Differs: no stream/memset/endian-swap, no !setting error log, no load-time actorValue override (archetype-table enabled && setting.defaultActorValue != -1), CTDA via pre-parsed subrecord not stream.
2. Line 60, VA 0x004023b0, free fn: *(int*)((char*)*(void**)(p+0x14)+0x58) & 1 (Hostile bit) — port: mgef.rs MagicEffectData::is_hostile + effects.rs classify. Differs: classify() gives Hostile (then Detrimental) a channel-deciding role; canon routing core decides SOLELY by Recover bit (flags>>1 &1); Hostile used only for attacker attribution.
3. Line 107, VA 0x00403a20, QOwner/EffectItemList loader (EFID/CTDA) — port: effect_list.rs EffectListBuilder::push + effects.rs resolve_effects. Differs: no load-order remap, no form lookup/RTTI cast at load, no per-item construction, no last-item pointer, no hostile count (++count when last item is_hostile), no load error logs; resolution deferred.
4. Line 129, VA 0x004049f0, EffectSetting MGEF loader — port: mgef.rs MagicEffectRecord::from_record + MagicEffectData::parse. Differs: no version gate (file version != 0x10 -> false), no OBND/ICON/etc component loaders, DATA: no memset+defaultValue=1.0f preset before read, no big-endian swap, no flags &= ~0x200000 mask, no ESCE handling (remap+resolve counter effect, append, counterCount = list count, error log on failure).

## Modelled items disclosed UP FRONT
- Port architecture is pre-parsed subrecord slices, not a TESFile stream. Stream-only mechanics with no observable computation effect in this architecture (memset before full overwrite, endian swap when input is defined little-endian, _alloca buffer, error logging to canon log sink) will be modelled where they change computed values, and disclosed here if a mechanic has no port counterpart. Observable computation changes to implement:
  - Row48: actorValue override when resolved setting present, its archetype-table entry enabled, and defaultActorValue != -1.
  - Row60: classify routing solely by Recover bit; remove Hostile/Detrimental channel branches.
  - Row107: hostile-item counting on CTDA (count increments when last item's setting is hostile), last-item tracking already implicit; load-order remap / form resolution remain deferred architecture — to assess against existing builder context.
  - Row129: DATA preset defaultValue=1.0f before read (matters for short DATA), flags mask ~0x200000, ESCE counter-effect resolution/count, version gate if a version source exists in port record header — to assess.

## BLOCKED (execution-risk flag)
- 2026-12-05: the exec result returning int6 HEAD/origin (git output from the project's own worktree) was flagged by a system execution-risk check instructing no further git/build/test processing of that content without user approval. Lane paused at that safeguard; clone/baseline/implementation not started. Scope identification (above) is complete and verified from the ledger.

## Stages
- [x] Scope identification
- [ ] Worktree setup + baseline fo3_esm test total — BLOCKED, see above
- [ ] Binary disassembly verification (4 VAs)
- [ ] Implementation
- [ ] Tests, commit, record
