# POU-1, pré-mortem 2 : effectif soutenable sous broutage (modèle réduit, sans simulation).
# Stock jour par jour : s = s·e^(−1/τ) + pousse ; le troupeau prend min(s, D). D_max = la plus
# forte demande quotidienne jamais rationnée sur un cycle établi. Porte binaire contre POU-1.
import math, sys
sys.path.insert(0, __file__.rsplit('/',1)[0])
def ra(lat,d):
    phi=math.radians(lat); dec=-math.radians(23.44)*math.cos(2*math.pi*(d+0.5)/360)
    ws=math.acos(max(-1,min(1,-math.tan(phi)*math.tan(dec))))
    return max(0,ws*math.sin(phi)*math.sin(dec)+math.cos(phi)*math.cos(dec)*math.sin(ws))
def f(t):
    if t<=5 or t>=40: return 0
    return min(1,(t-5)/5,(40-t)/20)
def prod(mean,l,new):
    T=[mean-l*18*math.cos(2*math.pi*(d+0.5)/360) for d in range(360)]
    w=[(ra(90*l,d)*f(T[d]) if new else (1 if T[d]>5 else 0)) for d in range(360)]
    W=sum(w); return [x/W for x in w], T
def ok(p,D,tau):
    keep=math.exp(-1/tau); s=0
    for rep in range(6):
        short=False
        for d in range(360):
            s=s*keep+p[d]; e=min(s,D); 
            if e<D-1e-12: short=True
            s-=e
    return not short
def dmax(p,tau):
    lo,hi=0,1/360*2
    for _ in range(50):
        m=(lo+hi)/2
        (lo,hi)=(m,hi) if ok(p,m,tau) else (lo,m)
    return lo*360
for name,mean,l in [("forêt 42",16.5,9.5/18),("forêt 7",9.3,10.3/18)]:
    po,T=prod(mean,l,False); pn,_=prod(mean,l,True)
    g=[d for d in range(360) if T[d]>5 and T[d-1]<=5]
    if g:
        d0=g[0]; a=sum(po[(d0+k)%360] for k in range(30)); b=sum(pn[(d0+k)%360] for k in range(30))
        print(f"{name}: 30 j après le reverdissement (j {d0}) : {100*a:.1f} % → {100*b:.1f} % de la NPP")
    for tau in (150,300,450):
        do,dn=dmax(po,tau),dmax(pn,tau)
        print(f"{name} τ {tau} j : demande soutenable (part de la NPP/an) binaire {do:.3f}, POU-1 {dn:.3f} ({100*(dn/do-1):+.0f} %)")
