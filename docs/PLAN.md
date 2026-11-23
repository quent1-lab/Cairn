# Cairn — le plan de phases (brouillon, 2026-11-23)

Brouillon de la session sim, à valider par l'utilisateur. Sources : `docs/CADRAGE-COMPILE.md` (le cadrage),
`docs/INVENTAIRE.md` (l'existant, graphe des modèles §6), `docs/domaines/interface/INVENTAIRE-CLIENT.md`,
`docs/domaines/interface/REPONSE-SIM.md` (P11, P12), décisions `docs/CADRAGE.md` §23-§24. La contribution de la
session web (`docs/domaines/interface/PLAN-WEB.md`) est attendue pour J1, la plateforme, le retrait du mode local et
la 3D ; les sections marquées **[web]** la reprendront.

## 1. L'ordre

| Étape | Qui | Entrée | Sortie | Critère |
|---|---|---|---|---|
| Plan de phases (ce fichier) | sim, avec web | cadrage, inventaires | plan validé | validé par l'utilisateur |
| BRIEF modifié | sim | plan validé | `docs/BRIEF.md` avec une section « Ce qui a changé » | relu par l'utilisateur |
| **J0** | sim | plan validé, T0 figé | `Sim::step` découpé, coût par modèle | T0 identique au bit près |
| Retrait du mode local | web | plan validé | client qui ne lit plus l'ECS | rendus `preview` et serveur inchangés |
| Maquette de la plateforme (c) | web | plan validé, STYLE.md | maquette validée | validée par l'utilisateur |
| Architecture (d) | sim et web | frontières tracées par J0 | décisions écrites (§4) | validées par l'utilisateur |
| **J1** | web | (d) pour les types | bac à sable de la technique | critères écrits avant **[web]** |
| **J2** | sim (monde), web (vues) | J0, (d) | le globe | §6 |
| **J3** | sim, web (affichage) | J1, J2 | bandes avec bagage | §7 |

J0, le retrait du mode local et la maquette tournent en parallèle. Le retrait du mode local passe **avant** les
étapes de J0 qui déplacent des types : il réduit la liste des types de `sim` que le client lit (INVENTAIRE §6).

## 2. J0 — découper `Sim::step` à comportement constant (session sim)

**But** : des frontières de modèle et un coût par modèle, sans changer un bit du monde. C'est ce qui rend possibles
l'architecture (d), la perception (§15.2) et la migration modèle par modèle.

**Témoin T0** (`docs/domaines/performance/chantiers/T0.md`), figé au début avec le binaire de `main`, sur la Pi :
scène de référence 4 seeds × 2 scènes, 90 jours, capacité 16 384 ; même scène à 1 024 chunks, seed 42 tempérée,
30 jours. **Chaque étape de J0 rejoue T0 et doit le tenir au bit près** ; sinon elle est défaite, pas « expliquée ».

**Étapes**, une chose à la fois, un commit et un passage de T0 chacune :
1. Sortir de `sim.rs` les types et constantes lus par 19 modules (dans un module de types partagés).
2. Casser les cycles `agent` ↔ `demography` ↔ `social` ↔ `sim`, `chronicle` ↔ `divine`, `cult` ↔ `brain`.
3. Un module par modèle du graphe (monde, climat, météo, feu, flore, faune, corps, horloge, cerveau, mémoire,
   société, pression, technique, divinité), chacun avec son pas ; `Sim::step` devient la **liste ordonnée** des pas.
4. Les lectures directes du store (cerveau, faune, feu, météo, société, technique, divinité) passent par des vues
   explicites, **lisant les mêmes valeurs dans le même ordre**.
5. Le coût ventilé par modèle (chronomètre par pas, hors empreinte), mesuré sur la Pi, 4 seeds, 40/160/500 humains.

**Hors de J0** (ils changent le monde ou ne sont pas des frontières) : l'index spatial de `closest_herd` /
`nearest_herd` (M2b : coût humains × troupeaux), sauf s'il tient T0 au bit près (ordre de départage gardé) ; les
paramètres en données (G2) ; le bug D10b ; tout changement de comportement.

**Types lus par le client** : gardés stables pendant J0 ; tout changement de nom ou de chemin se fait avec la session
web, dans le même mouvement.

**Ce qui ferait échouer J0** : un pas dont l'ordre interne dépend d'un autre modèle sans le dire (les empreintes
divergent sans erreur de compilation). Parade : étapes petites, T0 à chaque commit.

## 3. Session web en parallèle de J0 **[web]**

- **Retrait du mode local** : périmètre, coût, ce qu'il libère pour J0.
- **Maquette de la plateforme** (étape c), en commençant par ce qui sert J0 et J1 (F.3) : coût par modèle, journal
  statistique (F.4), pages de J1.
- **La 3D pixel-art** (décision §24.2) : ce qu'il reste à faire, et sa place (avant J2 ou avec les vues du globe).

## 4. Architecture (d) — sim et web, après J0

À décider, chacune par écrit, avec l'utilisateur :
1. **Les types de J1** (matériau, geste, croyance, besoin du corps), avant le code de J1 (I.1, question 1).
2. **Le déterminisme entre machines** (I.2) : discipline des flottants, ou instantanés qui font foi et rejeu sur la
   machine qui les a produits. Mesure d'abord : la Pi rejoue-t-elle le monde de la VM au bit près ?
3. **Les instantanés** (G6, SRV-2) : format, cadence, taille (à mesurer), migration des versions (§23.2).
4. **Les paramètres en données** (G2) et **le harnais de scénarios** (G3).
5. **Le niveau de détail et les cadences** (G4, I.2) : la nature dort, agrégée par maille, loin des humains et des
   regards (seuil M3 franchi : ≥ 19 s par pas sur la VM si les 340 000 km² étaient éveillés) ; le réveil d'une maille
   dormante, à mesurer.
6. **Le terrain en volumes** (G11) : falaises, surplombs, grottes, en plus de l'altitude.

## 5. J1 — le bac à sable de la technique (session web) **[web]**

Hors monde ; il crée le maillon qui manque au graphe (l'**essai**, qui peut échouer). Critères écrits avant, avec
seuils : nombre de chemins de découverte distincts sur au moins 4 seeds, part des découvertes attestées en
préhistoire. Les usages viennent des besoins du corps (I.2).

## 6. J2 — le globe (session sim ; vues : session web)

- Globe de **300 km de rayon**, ≈ 30 % de terres (≈ 340 000 km²), **365 jours** par an, durée du jour selon la
  latitude.
- **Les échelles du générateur en fonction du rayon** : M1b a mesuré des taches de biome de 17 000 à 92 000 km²
  (bandes de latitude longues d'un continent, aucune mosaïque). Critère à sourcer avant : taille des taches de forêt
  et distribution des pentes sur des cartes réelles (I.3).
- La nature agrégée loin des humains (décision 4.5).
- Le climat refait avec la latitude vraie ; **ANO**, **PLU** et **NEI** y entrent.
- Côté web : vues du globe, lumière à la latitude vraie, la 3D.
- **Critères** (à écrire avant J2) : coût d'un pas au monde entier sous un seuil fixé avec le VPS ; taches de biome
  dans l'ordre de grandeur des cartes réelles ; T0 n'a plus cours (monde nouveau), un nouveau témoin se fige.

## 7. J3 — des bandes avec bagage (sim ; affichage : web)

- Départ au Paléolithique moyen (D.3) : bandes avec bagage (vêtements, feu entretenu par certaines, aucune ne sait
  l'allumer), apprentissage visible, perte d'un savoir.
- **Le corps dans une simplicité réaliste** (§23.3) : une horloge simple remplace Skeldon dans le monde ; les couches
  thermiques et Skeldon restent comme références des bacs à sable. La jauge `cold` tombe.
- La technique de J1 branchée sur les besoins du corps ; l'arbre de 8 techniques et `TechId` remplacés.
- **Le réseau de mariages** : monde de développement testé à ≈ 150 et ≈ 500 personnes ; l'extinction par manque de
  partenaires se mesure (I.2).
- Côté web : les nouveaux états (croyances, savoirs-faire, bagage) dans la fiche et `AgentDot` ; version du protocole.
- **Critère** : l'expérience n° 1, le nombre d'événements techniques par jour réel (A.3), mesuré.

## 8. Le sort des chantiers gelés (INVENTAIRE §3)

| Où ils reprennent | Chantiers |
|---|---|
| J0 (coût) puis PERF | PERF, PERF-MAR6d, index spatial des troupeaux |
| Architecture (d) | SRV-2 (instantanés), DEP-a (rodage, demande la persistance) |
| J2 (monde, climat) | ANO, PLU, NEI ; POU-1b se fond dans la flore par types |
| J3 (corps, bandes) | FRD, SOM-3, FHC (tombe avec `cold`), BAN, DEP-b (devient le départ), D13, RAN, MEM-2, MEM-4a, CUR, MAR-3/5/7/8, CHA-3/4 (avec la perception) |
| Remplacés | IDH (par J1) ; la prémisse « humain nu » de FRD (vêtements au départ) |
| Après J3, gardés | MBA, PRE-2, MOR-4b/4c/5c3/6/7, ENE-4/5, VIA, LCH, HAB (conclusions) |
| Bugs, après J0 | D10b, puis D2, D9, D1/D3, D5/D6/D8 à relire sur le code découpé |

Branches à archiver sans fusion (acquis négatifs déjà écrits) : `fb2` (FB-2), `exp/*`, `rep2-*`, `rep3*`,
`pou1-neutre`, `ano-*`, `instr-main`. Rouges connus (`les_curieux…`, `la_chasse_nourrit…`) : gardés rouges et
nommés jusqu'aux chantiers qui les reprennent (CUR, J3).

## 9. Questions à l'utilisateur

1. Valider l'ordre du §1 et le découpage de J0 (§2).
2. Le BRIEF : le modifier dès le plan validé (proposé), ou après J0 ?
3. Les branches du §8 : les archiver (étiquette puis suppression), ou les laisser ?

## 10. Ce que ce plan a pu manquer

- J0 suppose que T0 voit tout ce qui compte ; les tuiles n'y sont pas hachées (T0.md) : une étape qui ne toucherait
  que les tuiles loin des êtres passerait. Parade possible : un hachage des chunks chargés à la fin de chaque run.
- Le coût de J2 n'est pas encore borné par le réveil d'une maille dormante, jamais mesuré : c'est peut-être lui qui
  fixe le monde cible.
- Le plan ne dit rien de la divinité ni de la Chronique, renvoyées après tout le reste (H.8) : leurs lectures du
  store devront quand même passer par des vues à J0.
