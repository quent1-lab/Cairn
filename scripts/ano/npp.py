import math
Phi=lambda z:0.5*(1+math.erf(z/math.sqrt(2)))
phi=lambda z:math.exp(-z*z/2)/math.sqrt(2*math.pi)
def run(mean,l,w,s):
    A=l*18
    on=off=dd_on=dd_off=0; clim_days=0
    for d in range(360):
        c=math.cos(2*math.pi*(d+0.5)/360)
        m=mean - l*18*c - 5
        sig=A*((w+s)/2+(w-s)/2*c)
        p=Phi(m/sig); dd=sig*phi(m/sig)+m*Phi(m/sig)
        if m>0: on+=p; dd_on+=dd; clim_days+=1
        else: off+=p; dd_off+=dd
    return clim_days, on+off, off/(on+off), dd_off/(dd_on+dd_off), (0 if clim_days==360 else sum(max(0,mean-l*18*math.cos(2*math.pi*(d+0.5)/360)-5) for d in range(360) if False))
for name,mean,l in [("seed 42 forêt",16.5,9.5/18),("seed 7 forêt",9.3,10.3/18),("frais",4.0,0.6),("froid",0.0,0.7)]:
    for w,s in [(0.43,0.24),(0.52,0.36)]:
        cd,exp,share,dds=run(mean,l,w,s)[:4]
        print(f"{name:14} hiver {w} été {s}: jours saison moyenne {cd}, attendus {exp:.0f}, part de la NPP hors saison moyenne : binaire {share*100:.1f} %, degrés-jours {dds*100:.1f} %")
