"""HUM-0b — profils zonaux réels : pluie (GPCP v2.3, climatologie 1991-2020, mm/jour) sur toutes surfaces et sur les
terres seules, vent de surface (NCEP/NCAR, sigma 0,995, climatologie 1991-2020, m/s), par bande de latitude.

Données (NOAA PSL, à télécharger dans un dossier passé en argument) :
  https://downloads.psl.noaa.gov/Datasets/gpcp/precip.mon.ltm.1991-2020.nc            -> ltm.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis/surface/land.nc             -> land.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface/uwnd.sig995.mon.ltm.1991-2020.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface/vwnd.sig995.mon.ltm.1991-2020.nc
Lecture HDF5 : h5py.  `python zonal.py <dossier> [largeur de bande en degrés]`
"""
import sys
import h5py
import numpy as np

d = sys.argv[1]
pas = float(sys.argv[2]) if len(sys.argv) > 2 else 10.0


def lire(nom, var):
    f = h5py.File(f"{d}/{nom}")
    x = f[var][...].astype(float)
    a = dict(f[var].attrs)
    x = x * float(np.ravel(a.get("scale_factor", [1.0]))[0]) + float(np.ravel(a.get("add_offset", [0.0]))[0])
    return f["lat"][...].astype(float), f["lon"][...].astype(float), x


lat_p, lon_p, p = lire("ltm.nc", "precip")
p = p.mean(axis=0)  # moyenne annuelle (12 mois)
lat_m, lon_m, m = lire("land.nc", "land")
m = m.reshape(m.shape[-2:])
lat_u, _, u = lire("uwnd.sig995.mon.ltm.1991-2020.nc", "uwnd")
_, _, v = lire("vwnd.sig995.mon.ltm.1991-2020.nc", "vwnd")
u, v = u.mean(axis=0), v.mean(axis=0)

# Masque des terres de NCEP (grille 2,5° aux nœuds) porté aux centres GPCP par le plus proche voisin.
iy = np.abs(lat_m[:, None] - lat_p[None, :]).argmin(axis=0)
ix = np.abs(lon_m[:, None] - lon_p[None, :]).argmin(axis=0)
terre = m[np.ix_(iy, ix)] > 0.5

w = np.cos(np.radians(lat_p))[:, None] * np.ones_like(p)
print(f"# GPCP v2.3 1991-2020 (mm/jour), vent NCEP sigma 0,995 1991-2020 (m/s) ; bandes de {pas:g}°")
print("bande\tpluie_tout\tpluie_terres\tpart_terres\tu_moy\tv_moy(+nord)")
for b0 in np.arange(-90, 90, pas):
    b1 = b0 + pas
    s = (lat_p >= b0) & (lat_p < b1)
    sel = s[:, None] & np.ones_like(p, dtype=bool)
    tout = (p * w)[sel].sum() / w[sel].sum()
    st = sel & terre
    pt = (p * w)[st].sum() / w[st].sum() if st.any() else float("nan")
    su = (lat_u >= b0) & (lat_u < b1)
    wu = np.cos(np.radians(lat_u[su]))[:, None]
    um = (u[su] * wu).sum() / (wu.sum() * u.shape[1])
    vm = (v[su] * wu).sum() / (wu.sum() * v.shape[1])
    print(f"{b0:+.0f}..{b1:+.0f}\t{tout:.2f}\t{pt:.2f}\t{(w[st].sum() / w[sel].sum()):.2f}\t{um:+.1f}\t{vm:+.2f}")
