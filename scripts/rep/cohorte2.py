# Cohortes rut -> mise bas : effectif, faim des mères et des autres, cumulés et dispersion ; causes de mort des adultes (ans 10-20)
import csv,sys,statistics as st,math
def f(x):
    try: v=float(x); return 0.0 if math.isnan(v) else v
    except: return 0.0
for p in sys.argv[1:]:
    R=list(csv.DictReader(open(p))); co=[]
    for i,x in enumerate(R):
        if not (3600<=int(x['day'])<10800) or f(x['rut_mothers'])<=0 or (i>0 and f(R[i-1]['rut_mothers'])>0): continue
        m0=f(x['mothers']); o0=f(x['heads'])-f(x['young'])-m0; j=i+1; prev=m0; ms=os_=0
        while j<len(R) and f(R[j]['mothers'])<=prev*1.02:
            prev=f(R[j]['mothers']); ms+=f(R[j]['mothers_starved']); os_+=f(R[j]['adults_starved'])-f(R[j]['mothers_starved']); j+=1
        if j<len(R) and m0>0: co.append((m0,ms,o0,os_))
    M=sum(c[0] for c in co); MS=sum(c[1] for c in co); O=sum(c[2] for c in co); OS=sum(c[3] for c in co)
    gaps=[c[1]/c[0]-c[3]/max(c[2],1) for c in co]
    W=[x for x in R if 3600<=int(x['day'])<10800]
    pred=sum(f(x['predation']) for x in W); st_=sum(f(x['adults_starved']) for x in W); fond=sum(f(x['adults_died']) for x in W)
    print(f"{p.split('/')[-1]:26s} faim mères {100*MS/M:5.1f} autres {100*OS/O:5.1f} tous {100*(MS+OS)/(M+O):5.1f} | mères/cohorte {M/len(co):7.0f} | écart cumulé {100*(MS/M-OS/O):5.1f} pts | écart par cohorte {100*st.mean(gaps):5.1f} ± {100*st.stdev(gaps)/math.sqrt(len(gaps)):4.1f} (e.t.) | morts adultes: faim {st_:7.0f} loups {pred:7.0f} fond {fond:6.0f}")
