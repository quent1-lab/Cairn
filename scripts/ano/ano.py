import sys, math
D=__import__('sys').argv[1] if len(__import__('sys').argv)>1 else 'data/'
def be(name):
    m={}
    for l in open(D+name+'.txt'):
        if l.startswith('%') or not l.strip(): continue
        p=l.split()
        y,mo,a=int(p[0]),int(p[1]),float(p[2])
        if not math.isnan(a): m[(y,mo)]=a
    return m
def cet():
    m={}
    for l in open(D+'cet.txt'):
        p=l.split()
        if len(p)>=13 and p[0].isdigit():
            y=int(p[0])
            for i in range(12):
                v=float(p[1+i])
                if v>-99: m[(y,i+1)]=v
    # convertir en anomalies mensuelles 1901-2000
    for mo in range(1,13):
        c=[m[(y,mo)] for y in range(1901,2001)]; mu=sum(c)/len(c)
        for y in range(1659,2030):
            if (y,mo) in m: m[(y,mo)]-=mu
    return m
Y0,Y1=1901,2000
def detrend(xs,ys):
    n=len(xs); mx=sum(xs)/n; my=sum(ys)/n
    b=sum((x-mx)*(y-my) for x,y in zip(xs,ys))/sum((x-mx)**2 for x in xs)
    return [y-my-b*(x-mx) for x,y in zip(xs,ys)]
def sd(v): mu=sum(v)/len(v); return math.sqrt(sum((x-mu)**2 for x in v)/(len(v)-1))
def r(a,b):
    ma=sum(a)/len(a); mb=sum(b)/len(b)
    return sum((x-ma)*(y-mb) for x,y in zip(a,b))/math.sqrt(sum((x-ma)**2 for x in a)*sum((y-mb)**2 for y in b))
def series(m):
    yrs=list(range(Y0,Y1+1))
    ann=detrend(yrs,[sum(m[(y,k)] for k in range(1,13))/12 for y in yrs])
    djf=detrend(yrs[1:],[(m[(y-1,12)]+m[(y,1)]+m[(y,2)])/3 for y in yrs[1:]])
    jja=detrend(yrs,[(m[(y,6)]+m[(y,7)]+m[(y,8)])/3 for y in yrs])
    mon=[m[(y,k)] for y in yrs for k in range(1,13)]
    mon=detrend(list(range(len(mon))),mon)
    return ann,djf,jja,mon
regs={'cet':cet()}
for n in ['germany','poland','sweden','finland','canada','russia']: regs[n]=be(n)
S={k:series(v) for k,v in regs.items()}
print("région   σann σDJF σJJA σmois | r1ann r1DJF r1JJA r1mois r2mois r3mois")
for k,(a,d,j,mo) in S.items():
    print(f"{k:8} {sd(a):4.2f} {sd(d):4.2f} {sd(j):4.2f} {sd(mo):4.2f} | {r(a[:-1],a[1:]):5.2f} {r(d[:-1],d[1:]):5.2f} {r(j[:-1],j[1:]):5.2f} {r(mo[:-1],mo[1:]):5.2f} {r(mo[:-2],mo[2:]):5.2f} {r(mo[:-3],mo[3:]):5.2f}")
pairs=[('germany','poland',520),('cet','germany',900),('germany','sweden',1000),('poland','finland',1100),('germany','finland',1500),('cet','poland',1400),('cet','finland',1900),('cet','sweden',1400)]
print("paire distance_km rann rDJF rJJA rmois")
for a,b,dk in pairs:
    A,B=S[a],S[b]
    print(a,b,dk,*[f"{r(A[i],B[i]):.2f}" for i in range(4)])
