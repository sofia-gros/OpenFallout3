#!/usr/bin/env python3
"""Phase 9 fit 1: CLAS tag value census (semantic check) + DNAM structure scan."""
import json, struct, collections

d = json.load(open(r"A:\Project\openfo3-re\staging\p9-pop.json"))
classes = {}
for esm, cs in d["classes"].items():
    for fid, c in cs.items():
        classes[(esm, int(fid))] = c

tagvals = collections.Counter()
print("== CLAS tags (class -> tag AV indices, attr weights) ==")
for (esm, fid), c in sorted(classes.items(), key=lambda kv: kv[1]["edid"]):
    tags = [t for t in c["tags"] if t != -1]
    tagvals.update(tags)
    print(f"  {c['edid']:34s} tags={tags} rest={c['rest']} attr={c['attr']}")
print("distinct tag values:", sorted(tagvals))

# DNAM structure: which byte positions vary across NPCs?
npcs = [n for n in d["npcs"] if "dnam" in n and "data" in n]
print("\nNPCs with DATA+DNAM:", len(npcs))
vary = [0]*28
for n in npcs:
    db = bytes.fromhex(n["dnam"])
    for i, b in enumerate(db):
        if b: vary[i] += 1
print("DNAM byte nonzero counts by position:", vary)
# DATA sizes
print("DATA lengths:", collections.Counter(len(bytes.fromhex(n['data'])) for n in npcs))
# sample rows
for n in npcs[:5]:
    data = bytes.fromhex(n["data"])
    hp = struct.unpack_from('<i', data, 0)[0]
    spec = list(data[4:11])
    acbs = bytes.fromhex(n["acbs"])
    level = struct.unpack_from('<h', acbs, 8)[0]
    cls = classes.get((n["esm"], n.get("class", -1)), {}).get("edid", "?")
    print(f"  {n['edid']:28s} lvl={level} hp={hp} SPEC={spec} class={cls} dnam={list(bytes.fromhex(n['dnam']))}")
