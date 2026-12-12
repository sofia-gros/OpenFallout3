path=r"A:\Project\openfo3-int6\crates\fo3_gamebryo_core\src\extra_data.rs"
lines=open(path,encoding="utf-8",errors="replace").read().splitlines()
# find 4th hunk
starts=[i for i,l in enumerate(lines) if l.startswith("<<<<<<<")]
s=starts[3]
j=s+1; head=[]
while not lines[j].startswith("======="): head.append(lines[j]); j+=1
k=j+1; other=[]
while not lines[k].startswith(">>>>>>>"): other.append(lines[k]); k+=1
print("HEAD first 3:"); print("\n".join(head[:3]))
print("HEAD last 12:"); print("\n".join(head[-12:]))
print("OTHER first 3:"); print("\n".join(other[:3]))
print("OTHER last 12:"); print("\n".join(other[-12:]))
print("AFTER hunk (next 10 lines):")
print("\n".join(lines[k+1:k+11]))
print("BEFORE hunk (prev 6 lines):")
print("\n".join(lines[s-6:s]))
# also hunks 1-3 boundaries
for n in range(3):
    s=starts[n]; j=s+1; head=[]
    while not lines[j].startswith("======="): head.append(lines[j]); j+=1
    k=j+1; other=[]
    while not lines[k].startswith(">>>>>>>"): other.append(lines[k]); k+=1
    print(f"HUNK{n+1} HEAD last3:", head[-3:] if head else [])
    print(f"HUNK{n+1} OTHER last3:", other[-3:] if other else [])
    print(f"HUNK{n+1} AFTER next3:", lines[k+1:k+4])
    print(f"HUNK{n+1} BEFORE prev3:", lines[s-3:s])
