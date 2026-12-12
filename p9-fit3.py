#!/usr/bin/env python3
"""Phase 9 fit 3: identify the -10 subpopulation; per-position formula search."""
import json, struct, collections

d = json.load(open(r"A:\Project\openfo3-re\staging\p9-pop.json"))
classes = {}
for esm, cs in d["classes"].items():
    for fid, c in cs.items():
        classes[(esm, int(fid))] = c

npcs = []
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n or "acbs" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = list(bytes.fromhex(n["dnam"])); acbs = bytes.fromhex(n["acbs"])
    spec = list(data[4:11])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    level = struct.unpack_from('<h', acbs, 8)[0]
    npcs.append({"edid": n["edid"], "spec": spec, "level": level, "dnam": dnam,
                 "cls": classes.get((n["esm"], n.get("class", -1))),
                 "tplt": "tplt" in n, "flags": flags, "esm": n["esm"]})

def base(spec, gov, c, luckmode):
    luck = spec[6]
    lb = (luck + 1)//2 if luckmode == 'ceil' else luck//2 if luckmode == 'floor' else 0
    return c + 2*spec[gov] + lb

# group B: residual -10 at pos0 under (gov=Cha, c=2, ceil)
grpB = [n for n in npcs if n["dnam"][0] - base(n["spec"], 3, 2, 'ceil') == -10]
grpA = [n for n in npcs if n["dnam"][0] - base(n["spec"], 3, 2, 'ceil') == 0]
print(f"groupA (resid 0): {len(grpA)}  groupB (resid -10): {len(grpB)}")
for name, g in [("A", grpA), ("B", grpB)]:
    print(f"  group{name}: tplt {sum(x['tplt'] for x in g)}, lvl>=100: {sum(x['level']>=100 for x in g)}, "
          f"flags sample: {collections.Counter(x['flags'] for x in g).most_common(4)}")
print("  B esm split:", collections.Counter(x['esm'] for x in grpB))
print("  A esm split:", collections.Counter(x['esm'] for x in grpA))
print("  B level range:", min(x['level'] for x in grpB), max(x['level'] for x in grpB))
print("  B examples:", [x['edid'] for x in grpB[:8]])

# per-position formula search on group A only (clean base population)
print("\n== per-position best (gov, c, luckmode) by mode-residual-0 count, group A ==")
for p in range(14):
    best = []
    for gov in range(7):
        for c in (0, 2):
            for lm in ('ceil', 'floor', 'none'):
                cnt = sum(1 for n in grpA if n["dnam"][p] - base(n["spec"], gov, c, lm) == 0)
                best.append((cnt, gov, c, lm))
    best.sort(reverse=True)
    print(f"  pos{p:2d}: {best[:3]}")

# tag bonus fit on group A, levels 1..30, classes with known tags
print("\n== tag bonus fit (group A, 1<=lvl<=30): bonus vs 15+floor((lvl-1)*(10+Int)/ntags) ==")
ok = bad = 0
badex = []
for n in grpA:
    if not n["cls"] or not (1 <= n["level"] <= 30): continue
    tags = [t for t in n["cls"]["tags"] if t != -1]
    if not tags: continue
    int_ = n["spec"][4]
    for t in tags:
        pos = t - 32
        if not (0 <= pos < 14): continue
        gov = [3,2,1,1,1,4,0,4,4,5,5,3,1,2][pos]
        r = n["dnam"][pos] - base(n["spec"], gov, 2, 'ceil')
        pred = 15 + ((n["level"] - 1) * (10 + int_)) // len(tags)
        if r == pred: ok += 1
        else:
            bad += 1
            if len(badex) < 10: badex.append((n["edid"], n["level"], int_, len(tags), r, pred))
print(f"  exact: {ok}, mismatch: {bad}")
for e in badex: print("   mismatch:", e)
