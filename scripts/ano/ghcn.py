import csv, sys, math, datetime
def load(path):
    v={}
    with open(path) as f:
        r=csv.DictReader(f)
        for row in r:
            def g(k):
                x=(row.get(k) or '').strip()
                return float(x)/10 if x else None
            t=g('TAVG'); 
            if t is None:
                a,b=g('TMAX'),g('TMIN')
                if a is not None and b is not None: t=(a+b)/2
            if t is None: continue
            d=datetime.date.fromisoformat(row['DATE'])
            if 1960<=d.year<=2020 and not(d.month==2 and d.day==29): v[d]=t
    return v
def ac(s,L):
    pairs=[(s[i],s[i+L]) for i in range(len(s)-L) if s[i] is not None and s[i+L] is not None]
    ma=sum(a for a,_ in pairs)/len(pairs); mb=sum(b for _,b in pairs)/len(pairs)
    num=sum((a-ma)*(b-mb) for a,b in pairs); da=sum((a-ma)**2 for a,_ in pairs); db=sum((b-mb)**2 for _,b in pairs)
    return num/math.sqrt(da*db)
for p in sys.argv[1:]:
    v=load(p)
    doy=lambda d: datetime.date(2001,d.month,d.day).timetuple().tm_yday
    c=[0]*366;n=[0]*366
    for d,t in v.items(): c[doy(d)]+=t;n[doy(d)]+=1
    c=[a/max(1,b) for a,b in zip(c,n)]
    sm=[sum(c[1+((i-1+j)%365)] for j in range(-15,16))/31 for i in range(1,366)]
    A=(max(sm)-min(sm))/2
    days=sorted(v); d0=days[0]
    # série continue avec trous
    N=(days[-1]-d0).days+1
    s=[None]*N
    for d,t in v.items(): s[(d-d0).days]=t-sm[doy(d)-1]
    # détendance
    xs=[i for i in range(N) if s[i] is not None]; ys=[s[i] for i in xs]
    mx=sum(xs)/len(xs); my=sum(ys)/len(ys)
    b=sum((x-mx)*(y-my) for x,y in zip(xs,ys))/sum((x-mx)**2 for x in xs)
    for i in xs: s[i]=s[i]-my-b*(i-mx)
    def sd(months): 
        w=[s[(d-d0).days] for d in days if d.month in months]
        return math.sqrt(sum(x*x for x in w)/len(w))
    print(f"{p[:-4]}: n={len(v)} demi-ampl {A:.1f} | σ jour DJF {sd((12,1,2)):.2f} ({sd((12,1,2))/A:.2f}·A) JJA {sd((6,7,8)):.2f} ({sd((6,7,8))/A:.2f}·A) | ac1 {ac(s,1):.2f} ac5 {ac(s,5):.2f} ac10 {ac(s,10):.2f} ac30 {ac(s,30):.2f}")
