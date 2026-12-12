#!/usr/bin/env python3
"""Phase 9 fit 5: what distinguishes the two tag-bonus clusters?"""
import json, struct, collections

d = json.load(open(r"A:\Project\openfo3-re\staging\p9-pop.json"))
classes = {}
for esm, cs in d["classes"].items():
    for fid, c in cs.items():
        classes[(esm, int(fid))] = c
GOV = [3,2,1,1,1,4,0,4,4,5,5,3,1,2]
def base(spec, gov): return 2 + 2*spec[gov] + (spec[6] + 1)//2

# lvl 14, Int 3, ntags 3: print class + residuals per NPC
print("== lvl14 Int3 ntags3 NPCs: class, classATTR, per-tag residuals ==")
seen = collections.Counter()
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n or "acbs" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = list(bytes.fromhex(n["dnam"])); acbs = bytes.fromhex(n["acbs"])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    if not (flags & 0x10): continue
    spec = list(data[4:11]); level = struct.unpack_from('<h', acbs, 8)[0]
    cls = classes.get((n["esm"], n.get("class", -1)))
    if not cls or level != 14 or spec[4] != 3: continue
    tags = [t for t in cls["tags"] if t != -1]
    if len(tags) != 3: continue
    res = tuple(dnam[t-32] - base(spec, GOV[t-32]) for t in tags)
    seen[(cls["edid"], res)] += 1
for (edid, res), c in sorted(seen.items()):
    print(f"  {edid:24s} res={res} n={c}")

# hypothesis: pool uses class ATTR Int weight (index 4)
print("\n== candidate: 15 + floor((lvl-1)*(10+classIntW)/nt) vs 15 + floor((lvl-1)*(10+Int)/nt) ==")
s1 = s2 = tot = 0
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n or "acbs" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = list(bytes.fromhex(n["dnam"])); acbs = bytes.fromhex(n["acbs"])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    if not (flags & 0x10): continue
    spec = list(data[4:11]); level = struct.unpack_from('<h', acbs, 8)[0]
    if not (1 <= level <= 30): continue
    cls = classes.get((n["esm"], n.get("class", -1)))
    if not cls: continue
    tags = [t for t in cls["tags"] if t != -1]
    if not tags: continue
    for t in tags:
        pos = t - 32
        r = dnam[pos] - base(spec, GOV[pos])
        tot += 1
        if r == 15 + ((level-1)*(10+spec[4]))//len(tags): s2 += 1
        if r == 15 + ((level-1)*(10+cls["attr"][4]))//len(tags): s1 += 1
print(f"  classIntW: {s1}/{tot}   npcInt: {s2}/{tot}")

# per-tag-index remainder? bonus by tag slot (1st/2nd/3rd tag of the class)
print("\n== residual by tag slot (lvl 11, Int 3, ntags 3) ==")
slot = collections.defaultdict(collections.Counter)
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n or "acbs" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = list(bytes.fromhex(n["dnam"])); acbs = bytes.fromhex(n["acbs"])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    if not (flags & 0x10): continue
    spec = list(data[4:11]); level = struct.unpack_from('<h', acbs, 8)[0]
    cls = classes.get((n["esm"], n.get("class", -1)))
    if not cls or level != 11 or spec[4] != 3: continue
    tags = [t for t in cls["tags"] if t != -1]
    if len(tags) != 3: continue
    for i, t in enumerate(tags):
        slot[i][dnam[t-32] - base(spec, GOV[t-32])] += 1
for i in sorted(slot): print(f"  slot{i}: {slot[i].most_common(3)}")
