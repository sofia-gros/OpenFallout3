import subprocess
repo=r"A:\Project\openfo3-int6"; path="crates/fo3_gamebryo_core/src/extra_data.rs"
def show(ref):
    r=subprocess.run(["git","show",f"{ref}:{path}"],cwd=repo,capture_output=True,text=True,encoding="utf-8",errors="replace")
    return r.stdout.splitlines()
ours=show("50c9500dadbb92d654c10dc245d1bed23918223f")
theirs=show("b8c1e9fb35703d0dd70b96fc0571c974a0b74240")
for name,lines,mod in [("OURS",ours,"mod gi_gj_gk1_gl_gm_rehome_tests"),("THEIRS",theirs,"mod strict_ctor_rehome_tests")]:
    for i,l in enumerate(lines):
        if mod in l:
            print(name,"module at line",i+1,"context before:")
            for j in range(max(0,i-4),i+2): print(" ",j+1,repr(lines[j]))
            break
work=open(repo+"\\"+path.replace("/","\\"),encoding="utf-8",errors="replace").read().splitlines()
first=[i for i,l in enumerate(work) if l.startswith("<<<<<<<")][0]
last=[i for i,l in enumerate(work) if l.startswith(">>>>>>>")][-1]
print("WORK prefix tail:")
for j in range(first-5,first): print(" ",j+1,repr(work[j]))
print("WORK suffix head (after last conflict end line",last+1,"):")
for j in range(last+1,min(len(work),last+8)): print(" ",j+1,repr(work[j]))
print("WORK total lines",len(work),"OURS total",len(ours),"THEIRS total",len(theirs))
