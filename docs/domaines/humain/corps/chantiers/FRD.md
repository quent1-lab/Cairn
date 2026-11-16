# FRD — le froid humain

Ouvert au registre le 2026-11-16 depuis ANO (`docs/domaines/monde/chantiers/ANO.md` §15-16).
Décision de l'utilisateur : ANO est garée (× 0 sur `main`) et ce chantier passe avant qu'elle se
rallume. Non commencé.

## Ce qu'on sait
- `agent.rs:354` : le froid s'accumule dès 0 °C ressenti, proportionnellement au déficit
  (saturation en 12 h à −20 °C), et se résorbe au-dessus ; à saturation, il mord la santé
  (`DAMAGE_HYPOTHERMIA`). Ressenti = air (`Climate::instant`) + 4 °C en forêt + 8 °C à l'abri
  (`SHELTER_BONUS_C`) + chaleur des huttes (`structures::hut_warmth`). Aucun vêtement ; le feu ?
  (à lire).
- Sous l'anomalie réelle du jour (ANO, `main` `23e1fb5`, acceptation 1 an), le ressenti minimal au
  foyer froid descend à −22/−30 °C (−11/−14 sans) : 0 survivant sur 60 sur 4 seeds, 196 morts de froid
  sur 237 ; aux deux bouts de la fourchette sourcée, même sens (3/4 et 4/4 éteintes).
- Le défaut est antérieur à ANO : le seuil et la vitesse ont été posés sous un climat sans extrêmes.

## À faire (méthode `chantier`, porte du type B)
Lecture du froid humain contre le réel : thermorégulation (production de chaleur, isolation du
vêtement en clo, température critique inférieure), ethnographie des peuples du froid (vêtement,
feu, abri, activité de nuit) ; sourceur ; deux bouts ; contre le statu quo.
