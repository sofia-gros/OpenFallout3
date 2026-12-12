import csv, glob, os, sys
base=os.path.expanduser('~/workspace/openfallout3')
traces=os.path.join(base,'step2-scratch-mech-ini2-prep/traces.tsv')
rows=[]
with open(traces, encoding='utf-8') as f:
    r=csv.DictReader(f, delimiter='\t')
    for row in r: rows.append(row)
print('traces data rows:', len(rows))
blocked=[x for x in rows if int(x['va'],16)==0x00cf9440]
print('blocked rows:', [(x['ledger'],x['line'],x['va']) for x in blocked])
flip=[x for x in rows if int(x['va'],16)!=0x00cf9440]
print('flip set:', len(flip))
from collections import Counter
dist=Counter(); va_bad=[]; ledgers=set()
cache={}
for x in flip:
    led=x['ledger']; ln=int(x['line']); ledgers.add(led)
    if led not in cache:
        with open(os.path.join(base,'audit/chunks',led), encoding='utf-8') as f: cache[led]=f.read().splitlines()
    lines=cache[led]
    if ln<1 or ln>len(lines): va_bad.append((led,ln,'OOR')); continue
    fields=lines[ln-1].split('\t')
    try: va=int(fields[0].strip(),16)
    except Exception: va_bad.append((led,ln,'unparseable field1: '+fields[0][:40])); continue
    if va!=int(x['va'],16): va_bad.append((led,ln,f"field1 {fields[0]} != trace {x['va']}"))
    dist[fields[4] if len(fields)>4 else '<missing>']+=1
print('ledgers touched:', sorted(ledgers))
print('field5 distribution:', dict(dist))
print('VA mismatches:', va_bad)
# blocked row current state
for x in blocked:
    led=x['ledger']; ln=int(x['line'])
    with open(os.path.join(base,'audit/chunks',led), encoding='utf-8') as f: lines=f.read().splitlines()
    fl=lines[ln-1].split('\t')
    print('blocked row field1:', fl[0], 'field5:', fl[4] if len(fl)>4 else '?')
# ledger-wide pass count
total=0; per={}
for p in sorted(glob.glob(os.path.join(base,'audit/chunks','ledger-*.tsv'))):
    c=0
    with open(p, encoding='utf-8') as f:
        for i,line in enumerate(f):
            if i==0: continue
            fl=line.rstrip('\n').split('\t')
            if len(fl)>4 and fl[4]=='合格': c+=1
    per[os.path.basename(p)]=c; total+=c
print('ledger-wide 合格 total:', total)
for led in sorted(ledgers): print(' pre', led, per.get(led))
