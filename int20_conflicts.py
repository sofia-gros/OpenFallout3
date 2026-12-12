import sys
path=r"A:\Project\openfo3-int6\crates\fo3_gamebryo_core\src\extra_data.rs"
lines=open(path,encoding="utf-8",errors="replace").read().splitlines()
i=0; h=0
while i < len(lines):
    if lines[i].startswith("<<<<<<<"):
        h+=1; start=i
        j=i+1; head=[]
        while not lines[j].startswith("======="): head.append(lines[j]); j+=1
        k=j+1; other=[]
        while not lines[k].startswith(">>>>>>>"): other.append(lines[k]); k+=1
        print(f"=== HUNK {h} lines {start+1}-{k+1} HEAD {len(head)} lines OTHER {len(other)} lines")
        print("--- HEAD ---"); print("\n".join(head[:60]))
        if len(head)>60: print(f"... ({len(head)-60} more)")
        print("--- OTHER ---"); print("\n".join(other[:60]))
        if len(other)>60: print(f"... ({len(other)-60} more)")
        # overlap analysis
        hs=set(head); os_=set(other)
        print(f"--- common lines: {len(hs & os_)} ; head-only {len(hs-os_)} ; other-only {len(os_-hs)}")
        i=k+1
    else:
        i+=1
print("total hunks",h)
