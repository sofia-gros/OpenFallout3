import json, math, collections, struct

pop = json.load(open(r'A:\Project\openfo3-re\staging\p9-pop.json'))
npcs = pop['npcs']
classes = {}
for esm, group in pop['classes'].items():
    for fid, c in group.items():
        classes[(esm, int(fid))] = c

GOV = [3, 2, 1, 1, 1, 4, 0, 4, 4, 5, 5, 3, 1, 2]

def measure(subset, label):
    tot_base = match_base = tot_tag = match_tag = 0
    for n in subset:
        acbs = bytes.fromhex(n['acbs'])
        level = struct.unpack_from('<h', acbs, 8)[0]
        data = bytes.fromhex(n['data'])
        spec = list(data[4:11])
        dnam = list(bytes.fromhex(n['dnam'])[:14])
        cls = classes.get((n['esm'], n.get('class')))
        tags = [t - 32 for t in cls['tags'] if t >= 32] if cls else []
        intel = spec[4]
        ntags = max(1, len(tags))
        tag_bonus = 15 + ((level - 1) * (10 + intel)) // ntags if tags else 0
        for pos in range(14):
            if pos == 12:
                continue
            b = 2 + 2 * spec[GOV[pos]] + math.ceil(spec[6] / 2)
            if pos in tags:
                tot_tag += 1
                match_tag += (dnam[pos] == b + tag_bonus)
            else:
                tot_base += 1
                match_base += (dnam[pos] == b)
    print(f'{label}: untagged {match_base}/{tot_base} = {match_base/max(1,tot_base):.4f}; tagged {match_tag}/{tot_tag} = {match_tag/max(1,tot_tag):.4f}')

auto = []
for n in npcs:
    acbs = bytes.fromhex(n['acbs'])
    flags = struct.unpack_from('<I', acbs, 0)[0]
    if flags & 0x10:
        auto.append(n)

no_tplt = [n for n in auto if not n.get('tplt')]
with_tplt = [n for n in auto if n.get('tplt')]
print(f'auto total {len(auto)}, no-tplt {len(no_tplt)}, with-tplt {len(with_tplt)}')
measure(auto, 'all auto-calc')
measure(no_tplt, 'no TPLT')
measure(with_tplt, 'with TPLT')
