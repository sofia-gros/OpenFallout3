import os, sys
H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H); sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))
import gen
by_type, by_va = gen.vtable_census()
known = {"NiNode": 0x0082daa0, "NiLight": 0x00833130,
         "NiAlphaController": 0x0061a650, "NiGeometry": 0x00854e20}
for cls, va in known.items():
    for ent in by_type.get(cls, []):
        if va in ent["slots"]:
            print(cls, "vtable@%08x" % ent["va"], "col", ent["col"],
                  "slot idx", ent["slots"].index(va), "nslots", len(ent["slots"]))
for cls in ("NiAlphaController", "NiTransformController"):
    for ent in by_type.get(cls, []):
        print(cls, "vtable@%08x" % ent["va"], "col", ent["col"],
              "slots[?]", ["%08x" % s for s in ent["slots"]])
