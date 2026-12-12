import subprocess, collections
repo=r"A:\Project\openfo3-int6"; path="crates/fo3_gamebryo_core/src/extra_data.rs"
def show(ref):
    r=subprocess.run(["git","show",f"{ref}:{path}"],cwd=repo,capture_output=True,text=True,encoding="utf-8",errors="replace")
    return r.stdout.splitlines()
base=collections.Counter(show("23d1ba9abe8be21a817aeba10851441fa323796c"))
merged=collections.Counter(show("b791dd75a703ed2d7c824ec37639e5a94908c534"))
expected=base.copy()
for ref in ["4c289f33e144bd493e3d6dca9d2582d3415a5fff","b8c1e9fb35703d0dd70b96fc0571c974a0b74240","eea9c8ece49f2f9cf33a3bfbca880c88b6435d36"]:
    cap=collections.Counter(show(ref))
    for k,v in cap.items():
        d=v-base.get(k,0)
        if d>0: expected[k]=expected.get(k,0)+d
diffs=[(k,expected.get(k,0),merged.get(k,0)) for k in set(expected)|set(merged) if expected.get(k,0)!=merged.get(k,0)]
print("line-multiset expected total",sum(expected.values()),"merged total",sum(merged.values()),"mismatched lines",len(diffs))
for k,e,m in diffs[:20]: print(" ",e,m,repr(k[:100]))
