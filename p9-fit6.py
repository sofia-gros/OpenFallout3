#!/usr/bin/env python3
"""Phase 9 fit 6: which ACBS field separates the lvl vs lvl+1 tag-bonus clusters?"""
import json, struct, collections

d = json.load(open(r"A:\Project\openfo3-re\staging\p9-pop.json"))
classes = {}
for esm, cs in d["classes"].items():
    for fid, c in cs.items():
        classes[(esm, int(fid))] = c
GOV = [3,2,1,1,1,4,0,4,4,5,5,3,1,2]
def base(spec, gov): return 2 + 2*spec[gov] + (spec[6] + 1)//2

groups = collections.defaultdict(list)
for n in d["npcs"]:
    if "dnam" not in n or "data" not in n or "acbs" not in n: continue
    data = bytes.fromhex(n["data"]); dnam = list(bytes.fromhex(n["dnam"])); acbs = bytes.fromhex(n["acbs"])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    if not (flags & 0x10): continue
    spec = list(data[4:11]); level = struct.unpack_from('<h', acbs, 8)[0]
    if level not in (11, 14) or spec[4] != 3: continue
    cls = classes.get((n["esm"], n.get("class", -1)))
    if not cls: continue
    tags = [t for t in cls["tags"] if t != -1]
    if len(tags) != 3: continue
    r = dnam[tags[0]-32] - base(spec, GOV[tags[0]-32])
    pred = 15 + ((level-1)*(10+3))//3
    pred1 = 15 + ((level)*(10+3))//3
    key = 'lvl' if r == pred else 'lvl+1' if r == pred1 else f'other{r}'
    fatigue, barter = struct.unpack_from('<HH', acbs, 4)
    cmin, cmax, speed = struct.unpack_from('<HHH', acbs, 10)
    f32 = struct.unpack_from('<f', acbs, 16)[0]
    disp, tflags = struct.unpack_from('<hH', acbs, 20)
    groups[key].append((n["edid"], flags, fatigue, cmin, cmax, speed, f32, disp, tflags, "tplt" in n))

for k, rows in groups.items():
    print(f"== {k}: {len(rows)}")
    print("   flags:", collections.Counter(r[1] for r in rows).most_common(5))
    print("   fatigue:", collections.Counter(r[2] for r in rows).most_common(3),
          " cmin:", collections.Counter(r[3] for r in rows).most_common(3),
          " cmax:", collections.Counter(r[4] for r in rows).most_common(3))
    print("   speed:", collections.Counter(r[5] for r in rows).most_common(3),
          " f32@16:", collections.Counter(r[6] for r in rows).most_common(3),
          " disp:", collections.Counter(r[7] for r in rows).most_common(3),
          " tflags:", collections.Counter(r[8] for r in rows).most_common(3),
          " tplt:", collections.Counter(r[9] for r in rows))
    for r in rows[:4]: print("   ex:", r[0], "tplt" if r[9] else "")
