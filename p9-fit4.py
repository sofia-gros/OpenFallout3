#!/usr/bin/env python3
"""Phase 9 fit 4: tag bonus curve on auto-calc (ACBS flag 0x10) NPCs only."""
import json, struct, collections

d = json.load(open(r"A:\Project\openfo3-re\staging\p9-pop.json"))
classes = {}
for esm, cs in d["classes"].items():
    for fid, c in cs.items():
        classes[(esm, int(fid))] = c
GOV = [3,2,1,1,1,4,0,4,4,5,5,3,1,2]
def base(spec, gov): return 2 + 2*spec[gov] + (spec[6] + 1)//2

rows = []
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n or "acbs" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = list(bytes.fromhex(n["dnam"])); acbs = bytes.fromhex(n["acbs"])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    if not (flags & 0x10): continue
    spec = list(data[4:11]); level = struct.unpack_from('<h', acbs, 8)[0]
    cls = classes.get((n["esm"], n.get("class", -1)))
    if not cls: continue
    tags = [t for t in cls["tags"] if t != -1]
    for t in tags:
        pos = t - 32
        if 0 <= pos < 14:
            r = dnam[pos] - base(spec, GOV[pos])
            rows.append((level, spec[4], len(tags), r, n["edid"], pos))
print("auto-calc tagged samples:", len(rows))
tab = collections.defaultdict(collections.Counter)
for lvl, int_, nt, r, edid, pos in rows:
    if 1 <= lvl <= 30: tab[(lvl, int_, nt)][r] += 1
for k in sorted(tab):
    print(f"  lvl={k[0]:2d} Int={k[1]} ntags={k[2]}: {tab[k].most_common(3)}")

# candidate formulas: score exact matches
def cands(lvl, int_, nt):
    return {
        "15+fl((l-1)(10+I)/nt)": 15 + ((lvl-1)*(10+int_))//nt,
        "10+fl((l-1)(10+I)/nt)": 10 + ((lvl-1)*(10+int_))//nt,
        "fl((l-1)(10+I)/nt)+l": ((lvl-1)*(10+int_))//nt + lvl,
        "fl(l*(10+I)/nt)": (lvl*(10+int_))//nt,
        "10+fl((l-1)*13/nt)": 10 + ((lvl-1)*13)//nt,
        "fl((l-1)(10+I+nt)/nt)": ((lvl-1)*(10+int_+nt))//nt,
    }
score = collections.Counter(); tot = 0
for lvl, int_, nt, r, edid, pos in rows:
    if not (1 <= lvl <= 30): continue
    tot += 1
    for name, v in cands(lvl, int_, nt).items():
        if v == r: score[name] += 1
print(f"\ncandidate exact-match of {tot}:")
for name, s in score.most_common(): print(f"  {name}: {s}")

# group B uniformity: residual -10 at all positions?
gb = 0; gb_all = 0
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n or "acbs" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = list(bytes.fromhex(n["dnam"])); acbs = bytes.fromhex(n["acbs"])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    if flags & 0x10: continue
    spec = list(data[4:11])
    res = [dnam[p] - base(spec, GOV[p]) for p in range(14)]
    if res[0] == -10:
        gb += 1
        if all(x == -10 for x in res[:12]) and res[13] == -10: gb_all += 1
print(f"\nnon-autocalc NPCs with pos0 residual -10: {gb}; with ALL 13 fitted positions at -10: {gb_all}")

# pos12 deep look: values + residual under Per base, split by tag44
vals = collections.Counter(); res12 = collections.Counter()
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = list(bytes.fromhex(n["dnam"]))
    spec = list(data[4:11])
    vals[dnam[12]] += 1
    res12[dnam[12] - base(spec, 1)] += 1
print("\npos12 value histogram (top):", vals.most_common(8))
print("pos12 residual vs Per-base (top):", res12.most_common(8))
