#!/usr/bin/env python3
"""Phase 9 fit 2: DNAM governing attributes, tag-position mapping, tag bonus curve."""
import json, struct, collections, math

d = json.load(open(r"A:\Project\openfo3-re\staging\p9-pop.json"))
classes = {}
for esm, cs in d["classes"].items():
    for fid, c in cs.items():
        classes[(esm, int(fid))] = c

# skill candidates per DNAM position with governing SPEC index (S0 P1 E2 C3 I4 A5 L6)
GOV = {'Barter':3,'BigGuns':2,'EnergyWeapons':1,'Explosives':1,'Lockpick':1,
       'Medicine':4,'MeleeWeapons':0,'Repair':4,'Science':4,'SmallGuns':5,
       'Sneak':5,'Speech':3,'Throwing':1,'Unarmed':2}
ORDER = ['Barter','BigGuns','EnergyWeapons','Explosives','Lockpick','Medicine',
         'MeleeWeapons','Repair','Science','SmallGuns','Sneak','Speech',
         'Throwing','Unarmed']

def base(spec, luck, gov):
    return 2 + 2*spec[gov] + (luck + 1)//2   # ceil(luck/2) == (luck+1)//2

npcs = []
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n or "acbs" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = bytes.fromhex(n["dnam"]); acbs = bytes.fromhex(n["acbs"])
    spec = list(data[4:11])
    level = struct.unpack_from('<h', acbs, 8)[0]
    cls = classes.get((n["esm"], n.get("class", -1)))
    npcs.append({"edid": n["edid"], "spec": spec, "level": level,
                 "dnam": list(dnam), "cls": cls, "tplt": "tplt" in n})
print("npcs:", len(npcs))

# 1) per-position residual vs hypothesized base (exclude likely-tagged: use min-mode)
print("\n== residual (dnam - base) mode per position, hypothesized order ==")
for p, name in enumerate(ORDER):
    gov = GOV[name]
    res = collections.Counter()
    for n in npcs:
        r = n["dnam"][p] - base(n["spec"], n["spec"][6], gov)
        res[r] += 1
    top = res.most_common(3)
    print(f"  pos{p:2d} {name:14s} top residuals: {top}")

# 2) tag bonus: for NPCs whose class tags map to positions by ORDER hypothesis,
#    first find which positions are boosted per class: collect (class, position) boost stats
# AV index hypothesis: skills at AV 32..45 in ORDER (Barter=32 ... Unarmed=45)
print("\n== tag index -> boosted DNAM position ==")
tag2pos = collections.defaultdict(collections.Counter)
for n in npcs:
    if not n["cls"]: continue
    tags = [t for t in n["cls"]["tags"] if t != -1]
    for t in tags:
        pos = t - 32
        if 0 <= pos < 14:
            r = n["dnam"][pos] - base(n["spec"], n["spec"][6], GOV[ORDER[pos]])
            tag2pos[t][r > 0] += 1
for t in sorted(tag2pos):
    print(f"  AV{t} ({ORDER[t-32]}): boosted {tag2pos[t][True]} / not {tag2pos[t][False]}")

# 3) bonus vs level for tagged positions
print("\n== tag bonus by level (hypothesis map) ==")
bylvl = collections.defaultdict(list)
for n in npcs:
    if not n["cls"]: continue
    for t in n["cls"]["tags"]:
        if t == -1: continue
        pos = t - 32
        r = n["dnam"][pos] - base(n["spec"], n["spec"][6], GOV[ORDER[pos]])
        if r > 0: bylvl[n["level"]].append(r)
for lvl in sorted(bylvl)[:24]:
    v = bylvl[lvl]
    print(f"  lvl {lvl:3d}: n={len(v):4d} min={min(v)} max={max(v)} sample={v[:6]}")

# 4) Throwing (pos12): nonzero only when tagged with AV44?
print("\n== pos12 (Throwing?) vs tag 44 ==")
c = collections.Counter()
for n in npcs:
    if not n["cls"]: continue
    tagged44 = 44 in n["cls"]["tags"]
    c[(tagged44, n["dnam"][12] > 0)] += 1
print("  (class tags 44, dnam[12]>0):", dict(c))
