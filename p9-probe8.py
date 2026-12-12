import json, math, collections

pop = json.load(open(r'A:\Project\openfo3-re\staging\p9-pop.json'))
print(type(pop), len(pop))
if isinstance(pop, dict):
    print(list(pop.keys())[:10])
    sample = list(pop.values())[0]
else:
    sample = pop[0]
print(json.dumps(sample, indent=1)[:800])
