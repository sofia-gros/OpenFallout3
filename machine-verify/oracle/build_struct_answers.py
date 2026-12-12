#!/usr/bin/env python3
"""Build oracle struct answers from typedb identities: the identity
whose cluster contains the row's unit is the ground truth for that
row (typedb's own determination).  Unique hit -> answer recorded in
oracle_table.json; anything else is printed for manual review."""
import json
import os
import sys

H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
os.environ.setdefault("TYPEDB_WIRE", "1")
import typedb_wire as tw

TARGETS = {
    "006dda40": "Link", "006cf200": "Link", "006cf210": "Link",
    "007a2ea0": "PathingLocation", "00765600": "ListNode",
    "0056fbf0": "State", "00619c60": "Node", "00bfc570": "Owner",
    "006c0fc0": "Holder", "00bf86a0": "Pool", "006d1a30": "Data",
    "007233c0": "Name", "0060b3e0": "Entry", "007ac7e0": "Map",
    "005a4390": "Array", "00ca77f0": "S_00ca59d0_Bin",
    "00a4cd60": "Clone_a4c", "006c0ac0": "FUN_006c0ac0_Owner",
    "00dd6a10": "Edge", "0098fce0": "hkInplaceArray",
    "00e48de0": "hkpCVCStandIn", "00608510": "Target2",
    "00a4f1a0": "NiBinaryStream", "006cebf0": "BGSSaveLoadGame",
    "00c27670": "NiPSysModifier",
}

rows = {}
for fn in ["rows_subset42.jsonl", "rows_struct26.jsonl",
           "rows_decl24.jsonl"]:
    for l in open(fn):
        r = json.loads(l)
        rows[r["va"]] = r["unit"]

tab = json.load(open("oracle_table.json"))
structs = tab.setdefault("structs", {})
for va, name in TARGETS.items():
    unit = rows[va]
    rec = tw._name_rec(name)
    key = "%s|%s" % (va, name)
    if rec is None:
        print(va, name, "-> NO typedb record (manual)")
        structs[key] = {"status": "pending-manual",
                        "note": "no typedb record for this name"}
        continue
    hits = []
    for ident in rec["identities"]:
        cu = ident.get("cluster_units") or ident.get("units") or []
        if unit in cu and ident.get("layout"):
            hits.append(ident)
    if len(hits) == 1:
        ident = hits[0]
        structs[key] = {
            "status": "answer", "identity": ident["id"],
            "layout": ident["layout"],
            "basis": "typedb identity %s: row unit %s is in its "
                     "cluster (unique among %d identities)"
                     % (ident["id"], unit, len(rec["identities"])),
        }
        print(va, name, "-> ANSWER", ident["id"],
              "size", ident["layout"].get("size"))
    else:
        print(va, name, "-> cluster hits:", len(hits),
              [h["id"] for h in hits], "(manual)")
        structs[key] = {"status": "pending-manual",
                        "note": "cluster hits=%d" % len(hits)}
json.dump(tab, open("oracle_table.json", "w"), ensure_ascii=False,
          indent=1)
print("structs entries:", len(structs))
