import csv, glob, json, os, re, shutil, sys
BASE=os.path.expanduser("~/workspace/openfallout3")
WORK={"関数がない未実装","関数あるが中身が違う","データ差異"}
HOLD_SETS=("short1_reject_holds","short2_slice_holds","short3_reject_holds","short4_holds","deldtor_holds")
KEEP=("short1_drafted","short3_drafted")
def norm_va(v):
    v=str(v).strip().lower()
    if v.startswith("0x"): v=v[2:]
    return v.zfill(8) if re.fullmatch(r"[0-9a-f]+", v or "") else v
rs=json.load(open(os.path.join(BASE,"step2-scratch-nextwave-prep/resolved_sets.json")))
excluded=set(); held=set()
for name,items in rs.items():
    s=set()
    for it in items:
        led,ln=it.rsplit(":",1); s.add((led,int(ln)))
    if name in HOLD_SETS: held|=s
    elif name not in KEEP: excluded|=s
genclear={}
for r in json.load(open(os.path.join(BASE,"step2-scratch-typefamily-gen/genclear.json"))):
    genclear.setdefault(r["bundle"],set()).add((r["ledger"],int(r["line"])))
def bundle_rows(bundle):
    files=[]
    with open(os.path.join(BASE,"step2-scratch-nextwave-prep/queue.tsv")) as fh:
        for r in csv.DictReader(fh,delimiter="\t"):
            if r["bundle"]==bundle: files.append(r["canon_file"])
    fileset=set(files); rows=[]
    for f in sorted(glob.glob(os.path.join(BASE,"audit/chunks/ledger-*.tsv"))):
        if ".bak" in f: continue
        lname=os.path.basename(f)
        with open(f,encoding="utf-8",errors="replace") as fh:
            rdr=csv.reader(fh,delimiter="\t"); next(rdr,None)
            for i,row in enumerate(rdr,start=2):
                if not row or len(row)<5: continue
                if row[2] in fileset and row[4] in WORK and (lname,i) not in excluded:
                    rows.append(dict(ledger=lname,line=i,va=norm_va(row[0]),sym=row[1],file=row[2],verdict=row[4],trace=row[5] if len(row)>5 else "",held=(lname,i) in held))
    return files,rows
for bundle in sys.argv[1:]:
    out=os.path.join(BASE,f"step2-scratch-claude-fleet-{bundle.lower()}")
    os.makedirs(out,exist_ok=True)
    files,rows=bundle_rows(bundle)
    gc=genclear.get(bundle,set())
    inscope=[r for r in rows if (r["ledger"],r["line"]) not in gc]
    excl=[r for r in rows if (r["ledger"],r["line"]) in gc]
    with open(os.path.join(out,"rows.json"),"w") as fh: json.dump(inscope,fh,ensure_ascii=False,indent=1)
    with open(os.path.join(out,"excluded_genclear.json"),"w") as fh: json.dump(excl,fh,ensure_ascii=False,indent=1)
    with open(os.path.join(out,"traces.txt"),"w") as fh:
        for r in inscope:
            fh.write(f"=== {r['file']} | {r['ledger']}:{r['line']} | VA {r['va']} | {r['verdict']}{' | HELD' if r['held'] else ''}\nSYM {r['sym']}\nTRACE {r['trace']}\n\n")
    canon_out=os.path.join(out,"canon")
    missing=[]
    for cf in files:
        src=os.path.join(BASE,"f3_decomp",cf)
        dst=os.path.join(canon_out,cf)
        if os.path.exists(src):
            os.makedirs(os.path.dirname(dst),exist_ok=True); shutil.copy2(src,dst)
        else: missing.append(cf)
    print(f"{bundle}: files={len(files)} queue_rows={len(rows)} inscope={len(inscope)} genclear_excluded={len(excl)} held_inscope={sum(1 for r in inscope if r['held'])} canon_missing={missing}")
