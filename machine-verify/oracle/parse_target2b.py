import json, os, sys
H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H); sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))
import decl, gen
src = open("/home/hatch/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00600000_o2.cpp", encoding="utf-8", errors="replace").read()
lines = src.splitlines(True)
lock = "".join(lines[37097:37103])
end = None
for i in range(37104, len(lines)):
    if lines[i].rstrip() == "};":
        end = i; break
tmpl = "".join(lines[37104:end + 1])
tgt = "".join(lines[37926:37944])
info = gen._whole_info("src/f3staging/f3blk_00600000_o2.cpp")
seed = {nm: st for nm, st in info.structs.items() if not st.get("unresolved")}
print("seed size:", len(seed), "Lock in seed:", "Lock" in seed,
      "SimpleArray in seed:", "SimpleArray" in seed)
text = lock + "\n" + tmpl + "\n" + tgt
sub = decl.parse_block(text, seed_structs=seed)
st = sub.structs.get("Target2")
print("unresolved:", st.get("unresolved") if st else None)
if st and not st.get("unresolved"):
    def detuple(x):
        if isinstance(x, tuple): return [detuple(i) for i in x]
        if isinstance(x, dict): return {k: detuple(v) for k, v in x.items()}
        if isinstance(x, list): return [detuple(i) for i in x]
        return x
    out = {k: detuple(st.get(k)) for k in ("name","fields","offsets","size","extent","align","has_bitfield","has_vtable","bases","base_offsets","own_fields")}
    out["methods"] = {}; out["ctors"] = []
    print(json.dumps(out, ensure_ascii=False))
