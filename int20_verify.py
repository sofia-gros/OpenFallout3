import subprocess, re, sys, collections, json
repo = r"A:\Project\openfo3-int6"
path = "crates/fo3_gamebryo_core/src/extra_data.rs"
def show(ref):
    r = subprocess.run(["git","show",f"{ref}:{path}"], cwd=repo, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode!=0:
        print("FAIL show",ref,r.stderr); sys.exit(1)
    return r.stdout
def fns(text):
    return collections.Counter(re.findall(r'\bfn\s+([A-Za-z_][A-Za-z0-9_]*)', text))
def tests(text):
    # test fns: fn names preceded within 200 chars by #[test]
    names=[]
    for m in re.finditer(r'#\[test\][\s\S]{0,300}?\bfn\s+([A-Za-z_][A-Za-z0-9_]*)', text):
        names.append(m.group(1))
    return collections.Counter(names)
a_ref, b_ref = sys.argv[1], sys.argv[2]
merged = open(repo+"\\"+path.replace("/","\\"), encoding="utf-8", errors="replace").read()
# base is merge-base of a and b
base = subprocess.run(["git","merge-base",a_ref,b_ref], cwd=repo, capture_output=True, text=True).stdout.strip()
for label, func in [("fn",fns),("test",tests)]:
    ca, cb, cbase, cm = func(show(a_ref)), func(show(b_ref)), func(show(base)), func(merged)
    expected = cbase.copy()
    for k,v in ca.items(): expected[k]=expected.get(k,0)+(v-cbase.get(k,0))
    for k,v in cb.items(): expected[k]=expected.get(k,0)+(v-cbase.get(k,0))
    # remove zeros
    expected={k:v for k,v in expected.items() if v!=0}
    cm2={k:v for k,v in cm.items() if v!=0}
    ok = expected==cm2
    print(label, "base_total", sum(cbase.values()), "A_total", sum(ca.values()), "B_total", sum(cb.values()), "expected_merged", sum(expected.values()), "actual_merged", sum(cm2.values()), "OK" if ok else "MISMATCH")
    if not ok:
        for k in sorted(set(expected)|set(cm2)):
            if expected.get(k,0)!=cm2.get(k,0):
                print(" DIFF",k,expected.get(k,0),cm2.get(k,0))
print("base",base)
