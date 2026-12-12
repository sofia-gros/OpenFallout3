import subprocess, sys
repo=r"A:\Project\openfo3-int6"; path="crates/fo3_gamebryo_core/src/extra_data.rs"
def show(ref):
    r=subprocess.run(["git","show",f"{ref}:{path}"],cwd=repo,capture_output=True,text=True,encoding="utf-8",errors="replace")
    return r.stdout.splitlines()
ours=show("50c9500dadbb92d654c10dc245d1bed23918223f")
theirs=show("b8c1e9fb35703d0dd70b96fc0571c974a0b74240")
def mod_start(lines,name):
    for i,l in enumerate(lines):
        if name in l: return i
    sys.exit("module not found "+name)
oi=mod_start(ours,"mod gi_gj_gk1_gl_gm_rehome_tests")
ti=mod_start(theirs,"mod strict_ctor_rehome_tests")
# sanity: module runs to EOF in both (last non-empty line is module close '}')
for lines,i,name in [(ours,oi,"ours"),(theirs,ti,"theirs")]:
    tail=[l for l in lines[i:] if l.strip()]
    assert tail[-1]=="}", (name, tail[-1])
    assert lines[i-1]=="#[cfg(test)]", (name, lines[i-1])
gigm=ours[oi:]
strict=theirs[ti:]
work=open(repo+"\\"+path.replace("/","\\"),encoding="utf-8",errors="replace").read().splitlines()
first=[i for i,l in enumerate(work) if l.startswith("<<<<<<<")][0]
prefix=work[:first]  # ends with #[cfg(test)]
assert prefix[-1]=="#[cfg(test)]", prefix[-1]
resolved=prefix+gigm+["","#[cfg(test)]"]+strict
text="\n".join(resolved)+"\n"
open(repo+"\\"+path.replace("/","\\"),"w",encoding="utf-8",newline="\n").write(text)
# verify both module texts appear verbatim as contiguous blocks
assert "\n".join(gigm) in text, "gigm block missing"
assert "\n".join(strict) in text, "strict block missing"
assert "<<<<<<<" not in text and ">>>>>>>" not in text
print("resolved lines",len(resolved),"gigm lines",len(gigm),"strict lines",len(strict),"prefix lines",len(prefix))
print("module blocks verbatim: OK; no conflict markers: OK")
