# HER : synthèse du banc extinctions_champ (out/her/, témoin dans out/nic/). Médiane des ans 41-50.
import os, statistics as st, sys
R=os.path.expanduser('~/Cairn/out')
def tem(c,s):
    a=f"{R}/nic/temoin/{c}_{s}.csv"
    return a if os.path.exists(a) else f"{R}/nic/var2/temoin_{c}_{s}.csv"
def load(f):
    sp={};fo={};cl={};fc={};zc=None;lines=[]
    for line in open(f):
        a=line.strip().split(',')
        if line.startswith('#zc,'): zc=[int(x) for x in a[1:]]
        elif line.startswith('#fc,'): fc[int(a[1])]=[float(x) for x in a[2:]]
        elif line.startswith('#c,'): cl.setdefault(a[2],{})[int(a[1])]=[float(x) for x in a[3:]]
        elif line.startswith('#f,'): fo[int(a[1])]=float(a[2]); lines.append(line)
        elif line[0].isdigit(): sp.setdefault(a[1],{})[int(a[0])]=float(a[4]); lines.append(line)
    return dict(sp=sp,fo=fo,cl=cl,fc=fc,zc=zc,lines=lines)
def med(d): return st.median([d.get(y,0) for y in range(41,51)])
SC=[(c,s) for c in ('froid','tempere') for s in ('2024','7','10','11')]
# 0. contrôle nul
for c,s in (('froid','2024'),('tempere','7')):
    f=f"{R}/her/n_{c}_{s}.csv"
    if os.path.exists(f): print(f"N {c} {s} : identique au témoin = {load(f)['lines']==load(tem(c,s))['lines']}")
T={k:load(tem(*k)) for k in SC}
V={v:{k:load(f"{R}/her/{v}_{k[0]}_{k[1]}.csv") for k in SC if os.path.exists(f"{R}/her/{v}_{k[0]}_{k[1]}.csv")} for v in 'mbhn'}
for sp in ('Aurochs','Deer','Reindeer','Gazelle'):
    print(f"\n{sp} : médiane ans 41-50, rapport au témoin")
    for k in SC:
        t=med(T[k]['sp'].get(sp,{}))
        if not t: continue
        r=[f"{v.upper()} {med(V[v][k]['sp'].get(sp,{}))/t:.3f}" for v in 'bmh' if k in V[v]]
        print(f"  {k[0][:3]} {k[1]:4} témoin {t:10.0f} | "+"  ".join(r))
# 5. par classe : rapport à N (la loi aux valeurs d'avant, identique au témoin), médiane des ans 41-50
def cm(d,sp,i): return st.median([d['cl'].get(sp,{}).get(y,[0]*4)[i] for y in range(41,51)])
for sp in ('Aurochs','Deer'):
    print(f"\n{sp} par classe de jours froids (0 / 1-90 / 91-180 / >180) : rapport à N")
    for k in SC:
        if k not in V['n']: continue
        n=V['n'][k]; out=[]
        for v in 'bmh':
            if k not in V[v]: continue
            out.append(v.upper()+" "+" ".join(f"{cm(V[v][k],sp,i)/cm(n,sp,i):.3f}" if cm(n,sp,i)>0 else "  - " for i in range(4)))
        tot=[round(cm(n,sp,i)/1e3) for i in range(4)]
        print(f"  {k[0][:3]} {k[1]:4} mailles {n['zc']} N (k têtes) {tot} | "+" | ".join(out))
print("\nfourrage de fin d'année (médiane 41-50, Mt) par classe : N / M")
for k in SC:
    if k in V['n'] and k in V['m']:
        f=lambda d,i: st.median([d['fc'].get(y,[0]*4)[i] for y in range(41,51)])/1e6
        print(f"  {k[0][:3]} {k[1]:4} "+"  ".join(f"{f(V['n'][k],i):.1f}/{f(V['m'][k],i):.1f}" for i in range(4)))
