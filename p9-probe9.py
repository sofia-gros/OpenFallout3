import json, math, collections, struct

pop = json.load(open(r'A:\Project\openfo3-re\staging\p9-pop.json'))
npcs = pop['npcs']
classes = {}
for esm, group in pop['classes'].items():
    for fid, c in group.items():
        classes[(esm, int(fid))] = c

GOV = [3, 2, 1, 1, 1, 4, 0, 4, 4, 5, 5, 3, 1, 2]

def base_skill(spec, pos):
    return 2 + 2 * spec[GOV[pos]] + math.ceil(spec[6] / 2)

tot_base = match_base = 0
tot_tag = match_tag = 0
tot_all = match_all = 0
resid = collections.defaultdict(collections.Counter)
n_auto = 0
for n in npcs:
    acbs = bytes.fromhex(n['acbs'])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    if not (flags & 0x10):
        continue
    n_auto += 1
    level = struct.unpack_from('<h', acbs, 8)[0]
    data = bytes.fromhex(n['data'])
    spec = list(data[4:11])
    dnam = list(bytes.fromhex(n['dnam'])[:14])
    cls = classes.get((n['esm'], n.get('class')))
    tags = []
    if cls:
        tags = [t - 32 for t in cls['tags'] if t >= 32]
    intel = spec[4]
    ntags = max(1, len(tags))
    tag_bonus = 15 + ((level - 1) * (10 + intel)) // ntags if tags else 0
    for pos in range(14):
        if pos == 12:
            continue
        b = base_skill(spec, pos)
        resid[pos][dnam[pos] - b] += 1
        if pos in tags:
            tot_tag += 1
            if dnam[pos] == b + tag_bonus:
                match_tag += 1
        else:
            tot_base += 1
            if dnam[pos] == b:
                match_base += 1
        tot_all += 1
        if dnam[pos] == b + (tag_bonus if pos in tags else 0):
            match_all += 1

print(f'auto-calc NPCs: {n_auto}')
print(f'untagged positions: exact {match_base}/{tot_base} = {match_base/max(1,tot_base):.4f}')
print(f'tagged positions:   exact {match_tag}/{tot_tag} = {match_tag/max(1,tot_tag):.4f}')
print(f'all positions:      exact {match_all}/{tot_all} = {match_all/max(1,tot_all):.4f}')
for pos in range(14):
    if pos == 12:
        continue
    print(f'pos {pos}: mode residual = {resid[pos].most_common(2)}')
