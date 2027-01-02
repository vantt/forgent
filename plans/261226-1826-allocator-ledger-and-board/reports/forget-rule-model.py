"""The forgetting rule of the allocation ledger, as a model.

State: live records, and per line a counted row (upto, live, missing). A forgetting names records; folding it removes exactly those.
Histories: three clones and a copy of one clone's disk (it goes on from the same store number), often apart; some events lost and
delivered late or twice. `store` names a record by the store's writer and number (refuted); `line` by a counter of its own per clone and
boot. usage: forget-rule-model.py <from seed> <to seed>"""
import random, sys
from functools import reduce
Z = (0, frozenset(), frozenset())

def history(rng):
    lines, know, ev = ['A', 'B', 'C'], {w: {} for w in 'ABC'}, {}
    fork = rng.randint(3, 12); base = 0; things = 0
    for i in range(rng.randint(10, 32)):
        if i == fork:
            lines.append('a'); know['a'] = dict(know['A']); base = know['A'].get('A', 0)
        w = rng.choice(lines)
        if rng.random() < .5:
            for v, n in know[rng.choice(lines)].items(): know[w][v] = max(know[w].get(v, 0), n)
        held = live(e for e in ev.values() if know[w].get(e['w'], 0) >= e['n']); by = {}
        for e in held: by.setdefault(e['x'], []).append(e)
        ended = [x for x, es in by.items() if any(e['kind'] == 'end' for e in es)]; open_ = [x for x in by if x not in ended]
        # only a thing whose opening record is held is forgotten, and whole
        ripe = [x for x in ended if any(e['kind'] == 'open' for e in by[x])]
        r, names, x, kind = rng.random(), (), 'tick', 'tick'
        if r < .3 or not by: things += 1; x, kind = things, 'open'
        elif r < .5 and open_: x, kind = rng.choice(open_), 'report'
        elif r < .7 and open_: x, kind = rng.choice(open_), 'end'
        elif ripe: kind = 'forget'; names = tuple((e['w'], e['n']) for e in by[rng.choice(ripe)])
        n = know[w].get(w, 0) + 1; know[w][w] = n
        ev[w, n] = dict(w=w, n=n, seen=dict(know[w]), kind=kind, x=x, names=names)
    return ev, base

def live(events):
    events = list(events); gone = {d for e in events for d in e['names']}
    return [e for e in events if (e['w'], e['n']) not in gone and e['kind'] not in ('forget', 'tick')]

def clone(rng, ev, lost):
    """What one clone was given, in an order the store may give: causal, but for lost events, which come late or never."""
    cut = {}
    for w in 'ABCa':
        top = max((n for v, n in ev if v == w), default=0); n = rng.randint(0, top)
        for v, m in (ev[w, n]['seen'] if n else {}).items(): cut[v] = max(cut.get(v, 0), m)
    left = {k: e for k, e in ev.items() if e['n'] <= cut.get(k[0], 0)}; out, done = [], {}
    while left:
        k = rng.choice([k for k, e in left.items() if all(done.get(v, 0) >= m - (v == k[0]) for v, m in e['seen'].items())])
        out.append(left.pop(k)); done[k[0]] = k[1]
    gone = [e for e in out if (e['w'], e['n']) in lost and rng.random() < .6]; late = [e for e in gone if rng.random() < .5]
    rng.shuffle(late); out = [e for e in out if e not in gone] + late
    return out + ([rng.choice(out)] if out and rng.random() < .3 else [])

def counted(row, n): return n <= row[0] and n not in row[2]

def fold(name):
    def step(state, e):
        rec, cnt = dict(state[0]), dict(state[1]); w, n = name(e['w'], e['n']); u, l, miss = cnt.get(w, Z)
        # an event that leaves no record moves the line on and counts no number
        if e['kind'] in ('forget', 'tick'): cnt[w] = (max(u, n), l, miss | set(range(u + 1, n + 1)))
        elif not counted((u, l, miss), n):
            cnt[w] = (max(u, n), l | {n}, (miss | set(range(u + 1, n))) - {n}); rec[w, n] = (e['x'], e['kind'], e['w'], e['n'])
        for v, k in (name(*d) for d in e['names']):
            rec.pop((v, k), None); u, l, miss = cnt.get(v, Z); cnt[v] = (max(u, k), l - {k}, (miss | set(range(u + 1, k))) - {k})
        return rec, cnt
    return step

def merge(a, b):
    cnt = {}
    for w in {*a[1], *b[1]}:
        p, q = a[1].get(w, Z), b[1].get(w, Z)
        cnt[w] = (max(p[0], q[0]),
                  frozenset(n for n in p[1] | q[1] if (n in p[1] or not counted(p, n)) and (n in q[1] or not counted(q, n))),
                  frozenset(n for n in p[2] | q[2] if not counted(p, n) and not counted(q, n)))
    return {d: r for d, r in {**a[0], **b[0]}.items() if d[1] in cnt[d[0]][1]}, cnt

lo, hi = int(sys.argv[1]), int(sys.argv[2])
for way in ('store', 'line'):
    bad = {}
    for seed in range(lo, hi):
        rng = random.Random(seed); ev, base = history(rng); lost = {k for k in ev if rng.random() < .08}
        name = (lambda w, n: ('A', base + n) if w == 'a' else (w, n)) if way == 'store' else (lambda w, n: (w, n))
        got = [clone(rng, ev, lost) for _ in range(3)]; A, B, C = (reduce(fold(name), g, ({}, {})) for g in got)
        union = {(e['w'], e['n']): e for g in got for e in g}; want = {(e['w'], e['n']) for e in live(union.values())}
        M = merge(merge(A, B), C); have = {r[2:] for r in M[0].values()}
        # a forgetting says its thing ended, also where the end itself was lost
        ended = {e['x'] for e in union.values() if e['kind'] == 'end'} | {ev[d]['x'] for e in union.values() for d in e['names']}; shut = {ev[d]['x'] for d in have if ev[d]['kind'] == 'end'}
        for law, ok in (('commutes', merge(A, B) == merge(B, A)), ('associates', M == merge(A, merge(B, C))), ('idempotent', merge(A, A) == A),
                        ('exact', have == want), ('open record lost', all(d in have for d, e in union.items() if e['kind'] in ('open', 'report') and e['x'] not in ended)),
                        ('ended thing opened again', not any(ev[d]['kind'] == 'open' and ev[d]['x'] in ended - shut for d in have))):
            if not ok: bad[law] = bad.get(law, 0) + 1
    print(way, lo, hi, 'violations', bad, flush=True)
