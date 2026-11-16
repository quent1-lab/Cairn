import math
def ra(lat,d):
    phi=math.radians(lat); dec=-math.radians(23.44)*math.cos(2*math.pi*d/360)
    ws=math.acos(max(-1,min(1,-math.tan(phi)*math.tan(dec))))
    return ws*math.sin(phi)*math.sin(dec)+math.cos(phi)*math.cos(dec)*math.sin(ws)
def f(t,tmax=40):
    if t<=5 or t>=tmax: return 0
    if t<10: return (t-5)/5
    if t<=20: return 1
    return (tmax-t)/(tmax-20)
def profile(mean,l,new,tmax=40):
    lat=90*l; T=[mean-l*18*math.cos(2*math.pi*(d+0.5)/360) for d in range(360)]
    w=[(ra(lat,d)*f(T[d],tmax) if new else (1 if T[d]>5 else 0)) for d in range(360)]
    W=sum(w); p=[x/W for x in w]   # NPP annuelle = 1
    keep=math.exp(-1/300); kg=0
    for rep in range(5):
        for d in range(360): kg=kg*keep+p[d]; 
    st=[]
    for d in range(360): kg=kg*keep+p[d]; st.append(kg)
    return p,st
for name,mean,l in [("forêt 42",16.5,9.5/18),("forêt 7",9.3,10.3/18)]:
    for tmax in (35,40):
        po,so=profile(mean,l,False); pn,sn=profile(mean,l,True,tmax)
        win=lambda s: min(s)
        q=lambda p,a,b: sum(p[a:b])
        print(f"{name} tmax {tmax}: pousse déc-févr (j 330-60) {100*(q(po,0,60)+q(po,330,360)):.0f}% -> {100*(q(pn,0,60)+q(pn,330,360)):.0f}% de la NPP ; stock min {min(so):.3f} -> {min(sn):.3f} NPP ({100*(min(sn)/min(so)-1):+.0f} %), jour du min {so.index(min(so))} -> {sn.index(min(sn))} ; stock max {max(so):.3f} -> {max(sn):.3f}")
