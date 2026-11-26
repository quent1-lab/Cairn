# HER, après la clôture : lecture du banc par mois (out/her/mois/), ans 41-50.
import os, sys
R=os.path.expanduser('~/Cairn/out/her/mois')
def load(f):
    d={}
    for line in open(f):
        if line.startswith('#h,'):
            a=line.strip().split(','); y=int(a[1])
            if 41<=y<=50:
                k=(a[2],int(a[3])); w=float(a[4]); e=d.setdefault(k,[0,0,0,0,0])
                e[0]+=w; e[1]+=w*float(a[5]); e[2]+=w*float(a[6]); e[3]+=w*float(a[7]); e[4]+=float(a[8])
    return d
for sc in ('froid_7','tempere_2024'):
    for v in 'nmh':
        f=f"{R}/{v}_{sc}.csv"
        if not os.path.exists(f): continue
        d=load(f)
        for sp in ('Aurochs','Gazelle','Deer','Reindeer'):
            rows=[d.get((sp,m)) for m in range(12)]
            if not any(rows): continue
            rat=" ".join(f"{100*e[1]/e[0]:3.0f}" if e and e[0] else "  -" for e in rows)
            par=" ".join(f"{e[2]/e[0]:.2f}" if e and e[0] else "  - " for e in rows)
            hab=sum(e[3] for e in rows if e)/sum(e[0] for e in rows if e)
            st=[e[4] if e else 0 for e in rows]; tot=sum(st) or 1
            chaud=sum(st[3:9])/tot
            print(f"{sc:12} {v.upper()} {sp:8} rationné % par mois [{rat}] | part [{par}] | habitat {hab:.2f} | morts faim {sum(st):.0f}, mois chauds {100*chaud:.0f} %")
