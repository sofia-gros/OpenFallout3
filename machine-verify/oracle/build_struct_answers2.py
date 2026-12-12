#!/usr/bin/env python3
"""Second struct-answer pass: normalize all answers to decl-dict
format and add the hand-determined layouts."""
import json
import os
import sys

H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
os.environ.setdefault("TYPEDB_WIRE", "1")
import typedb_wire as tw

tab = json.load(open("oracle_table.json"))
structs = tab.setdefault("structs", {})


def slim_to_decl(name, lay):
    fields = {}
    offsets = {}
    for fname, off, ty in lay.get("fields") or []:
        fields[fname] = tw._tupleize(ty)
        offsets[fname] = off
    return {
        "name": name, "fields": fields, "offsets": offsets,
        "size": lay["size"], "extent": lay.get("extent", lay["size"]),
        "align": lay.get("align", 1), "methods": {}, "ctors": [],
        "has_bitfield": bool(lay.get("has_bitfield")),
        "has_vtable": bool(lay.get("has_vtable")),
        "bases": list(lay.get("bases") or []),
        "base_offsets": dict(lay.get("base_offsets") or {}),
        "own_fields": list(lay.get("own_fields") or list(fields)),
    }


def detuple(x):
    if isinstance(x, tuple):
        return [detuple(i) for i in x]
    if isinstance(x, dict):
        return {k: detuple(v) for k, v in x.items()}
    if isinstance(x, list):
        return [detuple(i) for i in x]
    return x


def decl_to_json(d):
    return detuple(d)


# 1) normalize existing identity answers (slim layout -> decl dict)
for key, ent in structs.items():
    if ent.get("status") == "answer" and "layout" in ent \
            and isinstance(ent["layout"].get("fields"), list):
        name = key.split("|", 1)[1]
        ent["layout"] = decl_to_json(slim_to_decl(name, ent["layout"]))

# 2) BGSSaveLoadGame: the identity that HAS the accessed field
rec = tw._name_rec("BGSSaveLoadGame")
ident = [i for i in rec["identities"]
         if i["id"] == "BGSSaveLoadGame#44309fc1"][0]
structs["006cebf0|BGSSaveLoadGame"] = {
    "status": "answer", "identity": ident["id"],
    "layout": decl_to_json(slim_to_decl("BGSSaveLoadGame",
                                        ident["layout"])),
    "basis": "2 cluster hits; #44309fc1 is the identity whose layout "
             "contains the accessed field pReferencesMap (field "
             "evidence).",
}

# 3) NiPSysModifier: identity #c84b7a2f + field-name alias
rec = tw._name_rec("NiPSysModifier")
ident = [i for i in rec["identities"]
         if i["id"] == "NiPSysModifier#c84b7a2f"][0]
lay = decl_to_json(slim_to_decl("NiPSysModifier", ident["layout"]))
lay["fields"]["m_bModifierActive"] = ["prim", "bool"]
lay["offsets"]["m_bModifierActive"] = 20
if "m_bModifierActive" not in lay["own_fields"]:
    lay["own_fields"].append("m_bModifierActive")
structs["00c27670|NiPSysModifier"] = {
    "status": "answer", "identity": ident["id"], "layout": lay,
    "basis": "identity #c84b7a2f has 'active' (unsigned char) at offset "
             "20; the modifier layout shape in the row unit's own "
             "TTurbulenceModifier (target@16, m_bModifierActive@20) "
             "and nipsysmodifier.cpp's body (this->m_bModifierActive) "
             "put the same field at offset 20 under the name the body "
             "uses. Field-name correspondence supplied explicitly.",
}

# 4) hkpCVCStandIn + hkArray: hand-built from the def unit's comment
structs["00e48de0|hkpCVCStandIn"] = {
    "status": "answer",
    "layout": {
        "name": "hkpCVCStandIn",
        "fields": {"m_kVertexIndices": ["struct", "hkArray"],
                   "m_kNumVerticesPerFace": ["struct", "hkArray"]},
        "offsets": {"m_kVertexIndices": 8, "m_kNumVerticesPerFace": 20},
        "size": 32, "extent": 32, "align": 4, "methods": {}, "ctors": [],
        "has_bitfield": False, "has_vtable": True,
        "bases": [], "base_offsets": {},
        "own_fields": ["m_kVertexIndices", "m_kNumVerticesPerFace"],
    },
    "basis": "def unit's own comment: sizeof(hkpConvexVerticesConnectivity)"
             "==0x20, hkArray data at +0x08/+0x14 (size +0x0c/+0x18, "
             "capacity +0x10/+0x1c); body accesses only the two arrays' "
             "m_iElementCount. Base (8 bytes: vptr+flags) flattened.",
}
structs["00e48de0|hkArray"] = {
    "status": "answer",
    "layout": {
        "name": "hkArray",
        "fields": {"m_data": ["ptr", ["void"]],
                   "m_iElementCount": ["prim", "int"],
                   "m_iCapacityState": ["prim", "int"]},
        "offsets": {"m_data": 0, "m_iElementCount": 4,
                    "m_iCapacityState": 8},
        "size": 12, "extent": 12, "align": 4, "methods": {}, "ctors": [],
        "has_bitfield": False, "has_vtable": False,
        "bases": [], "base_offsets": {},
        "own_fields": ["m_data", "m_iElementCount", "m_iCapacityState"],
    },
    "basis": "hkArray field names/order from hkArray_e48d in the same "
             "canon file family; sizes from the CVC unit comment.",
}

# 5) S_00ca59d0_Bin: hand-built (decl.py cannot parse fn-pointer fields)
structs["00ca77f0|S_00ca59d0_Bin"] = {
    "status": "answer",
    "layout": {
        "name": "S_00ca59d0_Bin",
        "fields": {"unk00": ["prim", "int"],
                   "unk04": ["prim", "unsigned int"],
                   "unk08": ["ptr", ["void"]],
                   "unk0C": ["ptr", ["void"]]},
        "offsets": {"unk00": 0, "unk04": 4, "unk08": 8, "unk0C": 12},
        "size": 16, "extent": 16, "align": 4, "methods": {}, "ctors": [],
        "has_bitfield": False, "has_vtable": False,
        "bases": [], "base_offsets": {},
        "own_fields": ["unk00", "unk04", "unk08", "unk0C"],
    },
    "basis": "the unit's own definition text (blk_00ca0000:2939): two "
             "scalars + two function pointers; decl.py cannot parse "
             "fn-pointer fields (struct stays unresolved), so the "
             "layout is transcribed by hand; fn pointers typed as "
             "plain pointers.",
}

# 6) FUN_006c0ac0_Owner: hand-built (sequential int fields)
fields = {}
offsets = {}
for off in range(0, 0x128, 4):
    nm = "unk%02x" % off if off < 0x100 else "unk%x" % off
    fields[nm] = ["prim", "int"]
    offsets[nm] = off
fields["unk108"] = ["ptr", ["struct", "Target6c0ac0"]]
fields["unk128"] = ["prim", "unsigned __int64"]
offsets["unk128"] = 0x128
structs["006c0ac0|FUN_006c0ac0_Owner"] = {
    "status": "answer",
    "layout": {
        "name": "FUN_006c0ac0_Owner", "fields": fields,
        "offsets": offsets, "size": 0x130, "extent": 0x130, "align": 8,
        "methods": {}, "ctors": [], "has_bitfield": False,
        "has_vtable": False, "bases": [], "base_offsets": {},
        "own_fields": list(fields),
    },
    "basis": "the unit's own definition text (f3blk_006c0000:9757-9840):"
             " int fields at every 4 bytes 0x00-0x124, a Target6c0ac0* "
             "at 0x108, unsigned __int64 at 0x128.",
}

json.dump(tab, open("oracle_table.json", "w"), ensure_ascii=False,
          indent=1)
print("structs entries:", len(structs))
