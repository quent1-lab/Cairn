# Variabilité réelle de la température (chantier ANO)

Téléchargement (dans un dossier de données, hors dépôt) :

    curl -o cet.txt  https://www.metoffice.gov.uk/hadobs/hadcet/data/meantemp_monthly_totals.txt
    curl -o cetd.txt https://www.metoffice.gov.uk/hadobs/hadcet/data/meantemp_daily_totals.txt
    for c in germany poland sweden finland canada russia; do
      curl -o $c.txt https://berkeley-earth-temperature.s3.us-west-1.amazonaws.com/Regional/TAVG/$c-TAVG-Trend.txt
    done

Puis `python3 -I ano.py <dossier>/` (σ et autocorrélations mensuelles, saisonnières, annuelles,
corrélation entre régions) et `python3 -I daily.py <dossier>/` (σ et autocorrélation des
anomalies journalières, Angleterre centrale). Période 1901-2000, tendance linéaire retirée.

Stations continentales au jour (GHCN-Daily, NOAA) :

    for id in PLM00012375 FIE00142101 GME00127786 RSM00027612; do
      curl -o $id.csv https://www.ncei.noaa.gov/data/global-historical-climatology-network-daily/access/$id.csv
    done
    cd <dossier> && python3 -I ghcn.py PLM00012375.csv FIE00142101.csv GME00127786.csv RSM00027612.csv

`npp.py` : part de la NPP qui tombe hors de la saison moyenne, porte binaire contre degrés-jours
(modèle du climat de Cairn, sans simulation).
