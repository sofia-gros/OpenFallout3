import subprocess, sys
repo=r"A:\Project\openfo3-int6"; path="crates/fo3_gamebryo_core/src/extra_data.rs"
def show(ref):
    r=subprocess.run(["git","show",f"{ref}:{path}"],cwd=repo,capture_output=True,text=True,encoding="utf-8",errors="replace")
    return r.stdout.splitlines()
ours=show("11585c570a7d21ee02e232f13594c8d1390389f9")
theirs=show("eea9c8ece49f2f9cf33a3bfbca880c88b6435d36")
def extract_fn(lines, needle):
    for i,l in enumerate(lines):
        if needle in l:
            start=i
            while start>0 and lines[start-1].lstrip().startswith("///"):
                start-=1
            bal=0; end=None
            for j in range(i, len(lines)):
                bal+=lines[j].count("{")-lines[j].count("}")
                if bal==0 and "{" in "".join(lines[i:j+1]):
                    end=j; break
            assert end is not None, needle
            print("extract", needle, "lines", start+1, "-", end+1)
            return lines[start:end+1]
    sys.exit("not found "+needle)
gigm = extract_fn(ours, "fn triple(&self)") + [""] + extract_fn(ours, "fn set_triple(&mut self")
sl12_names = ["fn payload_byte_at(", "fn payload_dword_ref(", "fn set_payload_byte_at(", "fn set_payload_float_at("]
# order by position in theirs
pos = sorted(sl12_names, key=lambda n: next(i for i,l in enumerate(theirs) if n in l))
sl12=[]
for n in pos:
    if sl12: sl12+=[""]
    sl12+=extract_fn(theirs, n)
work=open(repo+"\\"+path.replace("/","\\"),encoding="utf-8",errors="replace").read().splitlines()
# parse hunks
hunks=[]; i=0
while i < len(work):
    if work[i].startswith("<<<<<<<"):
        j=i+1; head=[]
        while not work[j].startswith("======="): head.append(work[j]); j+=1
        k=j+1; other=[]
        while not work[k].startswith(">>>>>>>"): other.append(work[k]); k+=1
        hunks.append((i,k,head,other)); i=k+1
    else: i+=1
assert len(hunks)==4, len(hunks)
out=[]; idx=0
# region 1: hunks 1-3 combined
out+=work[:hunks[0][0]]
out+=gigm+[""]+sl12
# between hunk3 end and hunk4 start: common lines
out+=work[hunks[2][1]+1:hunks[3][0]]
# hunk4: head block + other block (both complete top-level units)
out+=hunks[3][2]+hunks[3][3]
out+=work[hunks[3][1]+1:]
text="\n".join(out)+"\n"
assert "<<<<<<<" not in text and ">>>>>>>" not in text and "\n=======\n" not in text
open(repo+"\\"+path.replace("/","\\"),"w",encoding="utf-8",newline="\n").write(text)
print("resolved lines", len(out))
