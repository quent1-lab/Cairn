# HER, lecture : demande soutenable selon la persistance du fourrage (modèle réduit, sans simulation).
# Reprend scripts/ano/pou_broute.py (POU-1) : stock jour par jour s = s·e^(−k(d)) + pousse ;
# le troupeau prend min(s, D) ; D_max = la plus forte demande constante jamais rationnée.
# k(d) = 1/τ (constante, le modèle) ou k_chaud / k_froid selon la température du jour (forme saisonnière).
# ra, f, prod : copiés de scripts/ano/pou_broute.py (forme POU-1 : lumière × chaleur).
# POU-1, pré-mortem 2 : effectif soutenable sous broutage (modèle réduit, sans simulation).
# Stock jour par jour : s = s·e^(−1/τ) + pousse ; le troupeau prend min(s, D). D_max = la plus
# forte demande quotidienne jamais rationnée sur un cycle établi. Porte binaire contre POU-1.
import math, sys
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
def ok(p,T,D,kf):
    s=0
    for rep in range(6):
        short=False
        for d in range(360):
            s=s*math.exp(-kf(T[d]))+p[d]; e=min(s,D)
            if e<D-1e-12: short=True
            s-=e
    return not short
def dmax(p,T,kf):
    lo,hi=0,2/360
    for _ in range(50):
        m=(lo+hi)/2
        (lo,hi)=(m,hi) if ok(p,T,m,kf) else (lo,m)
    return lo*360
CLIMATS=[("sans hiver (forêt 42)",16.5,9.5/18),("à hiver (forêt 7)",9.3,10.3/18),("froid (moy. 2 °C)",2.0,1.0)]
if __name__=="__main__":
    for name,mean,l in CLIMATS:
        p,T=prod(mean,l,True)
        ref=dmax(p,T,lambda t:1/300)
        row=[f"τ {tau}: {dmax(p,T,lambda t,tau=tau:1/tau)/ref:.2f}" for tau in (80,120,150,210,300,450,600)]
        print(f"{name}: D_max(τ 300) = {ref:.3f} NPP/an ; relatif : "+", ".join(row))

# Forme saisonnière : τ_chaud les jours au-dessus de 5 °C, τ_froid en dessous (bouts tirés des sources, HER.md).
def saison(tc,tf): return lambda t: 1/tc if t>5 else 1/tf
if __name__=="__main__":
    for name,mean,l in CLIMATS:
        p,T=prod(mean,l,True); ref=dmax(p,T,lambda t:1/300)
        froid=sum(1 for t in T if t<=5)
        row=[f"({tc},{tf}): {dmax(p,T,saison(tc,tf))/ref:.2f}" for tc,tf in ((100,240),(100,600),(180,600),(270,600),(100,2700),(270,2700))]
        print(f"{name} ({froid} j ≤ 5 °C) : "+", ".join(row))
