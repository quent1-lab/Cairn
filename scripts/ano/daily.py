import math, datetime
v={}
for l in open((__import__('sys').argv[1] if len(__import__('sys').argv)>1 else 'data/')+'cetd.txt'):
    p=l.split()
    if len(p)==2 and p[0][:4].isdigit():
        y,m,d=map(int,p[0].split('-')); x=float(p[1])
        if 1901<=y<=2000 and x>-99 and not (m==2 and d==29): v[(y,m,d)]=x
keys=sorted(v); 
doy=lambda k: datetime.date(2001,k[1],k[2]).timetuple().tm_yday
clim=[0]*366; n=[0]*366
for k in keys: clim[doy(k)]+=v[k]; n[doy(k)]+=1
clim=[c/max(1,m) for c,m in zip(clim,n)]
# lissage 31 j circulaire
sm=[sum(clim[1+((i-1+j)%365)] for j in range(-15,16))/31 for i in range(1,366)]
a=[v[k]-sm[doy(k)-1] for k in keys]
# détendance linéaire
N=len(a); mx=(N-1)/2; my=sum(a)/N
b=sum((i-mx)*(x-my) for i,x in enumerate(a))/sum((i-mx)**2 for i in range(N))
a=[x-my-b*(i-mx) for i,x in enumerate(a)]
def ac(s,L):
    m=sum(s)/len(s); var=sum((x-m)**2 for x in s)
    return sum((s[i]-m)*(s[i+L]-m) for i in range(len(s)-L))/var
sd=lambda s: math.sqrt(sum(x*x for x in s)/len(s))
mon=[k[1] for k in keys]
print("σ jour : tout %.2f  DJF %.2f  JJA %.2f  MAM %.2f SON %.2f"%(sd(a),sd([x for x,m in zip(a,mon) if m in(12,1,2)]),sd([x for x,m in zip(a,mon) if m in(6,7,8)]),sd([x for x,m in zip(a,mon) if m in(3,4,5)]),sd([x for x,m in zip(a,mon) if m in(9,10,11)])))
print("autocorr:", " ".join(f"L{L}={ac(a,L):.2f}" for L in (1,2,3,5,7,10,15,20,30,45,60,90,180,365)))
print("demi-amplitude climatologie lissée %.1f"%((max(sm)-min(sm))/2))
