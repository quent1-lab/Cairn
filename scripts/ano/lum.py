import math
# Insolation journalière hors atmosphère (MJ/m²/j), FAO-56 éq. 21, année de 360 j calée sur le solstice d'hiver au jour 0 comme Cairn.
def ra(lat_deg, d):
    phi=math.radians(lat_deg)
    dec=-math.radians(23.44)*math.cos(2*math.pi*d/360)
    ws=math.acos(max(-1,min(1,-math.tan(phi)*math.tan(dec))))
    return 24*60/math.pi*0.0820*(ws*math.sin(phi)*math.sin(dec)+math.cos(phi)*math.cos(dec)*math.sin(ws))
def fT(t,t0=4,t1=10,t2=20,tm=40):
    if t<=t0 or t>=tm: return 0
    if t<t1: return (t-t0)/(t1-t0)
    if t<=t2: return 1
    return (tm-t)/(tm-t2)
# Irlande (Moorepark ~52°N) : températures moyennes mensuelles approx. (Met Éireann, ordre de grandeur) ; mois au milieu.
temps={'déc':6.0,'janv':5.5,'févr':5.8,'mars':7.0,'avr':8.5,'mai':11.0,'juin':13.8}
mid={'déc':-5,'janv':25,'févr':55,'mars':85,'avr':115,'mai':145,'juin':175}
ref=ra(52,mid['mai'])*fT(temps['mai'])
for m in temps:
    d=mid[m]; r=ra(52,d)
    print(f"{m:5} Ra {r:5.1f} MJ  f(T) {fT(temps[m]):.2f}  T seule {fT(temps[m])/fT(temps['mai']):.2f}  lumière×T {r*fT(temps[m])/ref:.2f}")
