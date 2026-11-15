# Lecture REP-2 : ans Y0..Y1-1, médianes annuelles par run (cerf seul : forêt)
import csv,sys,statistics as st,math
Y0,Y1=int(sys.argv[1]),int(sys.argv[2])
def f(x):
    try: v=float(x); return 0.0 if math.isnan(v) else v
    except: return 0.0
for p in sys.argv[3:]:
    R=list(csv.DictReader(open(p)))
    has='mothers' in R[0]
    rows=[]
    for y in range(Y0,Y1):
        r=[x for x in R if y*360<=int(x['day'])<(y+1)*360]
        if len(r)<60: continue
        g=lambda k:[f(x[k]) for x in r]
        heads=g('heads'); yg=g('young')
        ad=st.mean(h-a for h,a in zip(heads,yg))
        starv=sum(g('adults_starved'))/ad
        died=sum(g('adults_died'))/ad
        ypk=max(yg)
        ysurv=1-(sum(g('young_starved'))+sum(g('young_died')))/ypk if ypk else float('nan')
        rut=[x for x in r if f(x['greenup_heads'])>0]
        crut=f(rut[0]['greenup_c']) if rut else float('nan')
        dens=st.median(g('sq_density'))
        d=dict(starv=starv,died=died,ysurv=ysurv,young_pk=ypk/ad,crut=crut,dens=dens,pred=sum(g('predation'))/ad)
        if has and rut:
            rm=sum(f(x['rut_mothers']) for x in rut); ro=sum(f(x['rut_others']) for x in rut)
            cmw=sum(f(x['rut_mothers_c'])*f(x['rut_mothers']) for x in rut)
            cow=sum(f(x['rut_others_c'])*f(x['rut_others']) for x in rut)
            cmo=sum(f(x['conceived_mothers']) for x in rut); coo=sum(f(x['conceived_others']) for x in rut)
            d['n_rut_rows']=len(rut)
            d['cm_rut']=cmw/rm if rm>0 else float('nan'); d['co_rut']=cow/ro if ro>0 else float('nan')
            d['concep_ratio']=(cmo/rm)/(coo/ro) if rm>0 and ro>0 and coo>0 else float('nan')
            d['suitees']=sum(f(x['rut_calves']) for x in rut)/rm if rm>0 else float('nan')
            ms=sum(g('mothers_starved')); mo=st.mean(g('mothers')) or 1
            d['m_starv']=ms/mo
            d['o_starv']=(sum(g('adults_starved'))-ms)/max(ad-mo,1)
            d['mothers_frac']=mo/ad
        rows.append(d)
    keys=max((r.keys() for r in rows), key=len)
    def med(k):
        v=[r[k] for r in rows if k in r and not math.isnan(r[k])]
        return f"{st.median(v):.3f}({len(v)})" if v else "nan"
    print(p.split('/')[-1], ' '.join(f"{k}={med(k)}" for k in keys))
    # dispersion interannuelle de la faim des adultes
    s=[r['starv'] for r in rows]; print('   faim adultes min/max', f"{min(s):.3f} {max(s):.3f}")
