import subprocess, re
repo=r"A:\Project\openfo3-int6"; path="crates/fo3_gamebryo_core/src/extra_data.rs"
def show(ref):
    r=subprocess.run(["git","show",f"{ref}:{path}"],cwd=repo,capture_output=True,text=True,encoding="utf-8",errors="replace")
    return r.stdout
work=open(repo+"\\"+path.replace("/","\\"),encoding="utf-8",errors="replace").read()
def modules(text):
    return set(re.findall(r'\bmod\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{', text))
base=modules(show("23d1ba9abe8be21a817aeba10851441fa323796c"))
for ref in ["4c289f33e144bd493e3d6dca9d2582d3415a5fff","b8c1e9fb35703d0dd70b96fc0571c974a0b74240","eea9c8ece49f2f9cf33a3bfbca880c88b6435d36"]:
    t=show(ref)
    for m in modules(t)-base:
        # extract module block by brace counting from its line in that ref
        lines=t.splitlines()
        for i,l in enumerate(lines):
            if re.search(r'\bmod\s+'+m+r'\s*\{', l):
                bal=0; end=None
                for j in range(i,len(lines)):
                    bal+=lines[j].count("{")-lines[j].count("}")
                    if bal==0 and j>i: end=j; break
                block="\n".join(lines[i:end+1])
                print(m, "from", ref[:7], "verbatim in merged:", block in work)
                break
