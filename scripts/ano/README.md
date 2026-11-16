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
