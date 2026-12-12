# HandOver — Volume Landscape (PoC 3D) — 2026-11-29 (mise à jour 11:35)

Suite de : `claude/TSCG_HandOver_2026-11-29_trading-workbench.md` (positionnement, régulation, architecture, prototype v0).
Ce document couvre le prototype de visualisation 3D des historiques de cours, son état de l'art et les points ouverts.

## 0. Réorientation du 2026-11-29 (matin) — à lire en premier

Décisions prises avec Michel, **non encore implémentées** dans la page :

1. **Séparer données et indicateurs.** L'accélération et la cohérence sont des indicateurs techniques (calculs dérivés et paramétrés). Elles ne doivent plus modifier la surface (ni relief, ni couleur). La surface redevient « volume pur » ; les indicateurs passent dans un **calque superposé** activable (ruban au-dessus du tracé du prix ; oscillateur au sol).
2. **Objectif : détecter les « moves »**, notamment les manipulations de type chasse aux stops. Métaphore directrice de Michel : *les petits poissons qui se nourrissent dans le sillage d'un paquebot*. On cherche la trace du gros acteur et ce qui se passe après son passage, pas une prévision générale.
3. **Sous-ensemble d'indicateurs « morphés » en temps × prix × volume** (voir §7).
4. **Détecter la mécanique, pas l'intention.** Un balayage peut être une chasse délibérée ou une cascade mécanique ; l'outil ne désigne pas de coupable.

## 1. Où en est-on

- **Page** : `Volume Landscape PoC` (artifact, mobile first).
  URL : https://claude.ai/artifact/LLPVg4nu9dGpEHLaWov8fA
  Slug : `9c92a0fa-435b-4c91-93a7-e6e7042a66a9`
  Dernière version publiée : `1795923494-2a96` (seq 15). Inchangée ce matin.
- **Source de travail** : la copie locale `/home/claude/volume-landscape/index.html` a disparu avec la session précédente. La recréer depuis l'artifact (`read_artifact`) avant toute modification.
- **Données** : synthétiques uniquement (générateur `synth()`, 14 jours depuis 2026-10-01, pas de 30 s, prix de départ 60 000). Aucun actif réel testé.
- **Actif cible** : BTC/EUR Kraken (CSV de transactions à fournir par Michel). Alternative discutée : EUR/USD, plus proche d'Osler, mais volume Forex non centralisé (volume en ticks seulement). À vérifier sur le CSV : présence d'une colonne acheteur/vendeur (requise pour le delta de volume cumulé).

## 2. Ce que la page montre (état publié)

Axes :
- **x** : temps (tranches de `dt`, défaut 60 min) ;
- **y** (hauteur de l'écran) : prix, échelle log, bande `pp` (défaut 0,25 %) ;
- **z** (profondeur) : volume accumulé, échelle `vs` (défaut log sur 3 décades) ;
- **plan rouge** : volume moyen (moyenne pondérée des cellules) ;
- **ridges** : squelette des crêtes (suivi causal, pic ≥ 0,15 × max de tranche).

Cinquième information, deux canaux (à déplacer en calque, cf. §0) :
- **Relief** (`#rel`) : surface poussée le long de sa normale de `REL × tanh(s4)` (`REL = 0,35`).
- **Couleur** (`#cm`) : `vol` ; `d2` (accélération, désactivée si relief actif) ; `coh` (rose = prix et volume accélèrent ensemble, lavande = décélèrent ensemble, bleu = divergence ; intensité `sqrt(|tanh(sp)·tanh(s4)|)` ; neutre `NEUT`).

Mode croissance (`d1`) : retiré du menu, code conservé (`GROWTH_GAIN = 6`).

## 3. Définitions de calcul (toutes causales)

- Volume total par tranche : somme des volumes accumulés, `log1p`, EMA 6 h (`as6`).
- Accélération : différence sur 24 h (`Lg`) de la différence sur 24 h, sur le log du volume lissé.
- `s4[i] = ac[i] / (2 · max(es, 1e-9))`, `es` = EMA des |ac| (demi-vie 7 jours). `s4 = 0` pendant l'échauffement.
- Prix par tranche : log du bin VWAP (`vwapJ`), même traitement → `sp`.
- `coh[i] = tanh(sp) · tanh(s4)`.

## 4. Vérifications faites

- Syntaxe : `node --check` OK après chaque modification (session précédente).
- Harnais numérique (synthétique) : ~287 tranches mesurables sur 336 ; |s4| p50 ≈ 0,05, p90 ≈ 0,21, p99 ≈ 0,50.
- Captures du téléphone de Michel : lecture validée pour volume, accélération, cohérence.

**Non vérifié** : le sens « avance / recul » du relief (devient secondaire si le relief est retiré).

## 5. État de l'art

### 5.1 Visualisation et indicateurs (recherche du 2026-11-29, nuit)
- Volume en 3D / profils de volume : TradingView (Temporal Volume Profile 3D — LuxAlgo, Volume Profile 3D — Zeiierman, 3D Market Profile — BOSWaves).
- Accélération prix/volume : Apex Indicator ; Momentum and Acceleration (LuxAlgo).
- Divergence prix-volume : lecture classique.
- Karpoff (1987, *JFQA*) : relation prix–volume. Potters & Bouchaud (2003) : log prix/volume.
- Brevets « System and method for visualizing data » (3D date/prix/volume) : statut non vérifié.
- Revue EuroVis 2016 (STAR, données financières) : non lue.
- Non trouvé : relief d'accélération + cohérence à trois états sur surface causale (pas une preuve d'absence).

### 5.2 Seuils psychologiques et stops (recherche du 2026-11-29, matin)
- **Osler** (Fed de New York ; *J. Finance* 2003 ; staff report 150, 2005) : sur des ordres réels d'une banque (devises), les stop-loss se regroupent juste au-delà des chiffres ronds, les prises de bénéfice sur les chiffres ronds. Les tendances sont anormalement rapides quand le cours atteint ces niveaux ; effet significatif sur des heures, pas sur des jours. Les stops propagent les tendances (« cascades de prix »), les prises de bénéfice sont une rétroaction négative. **Le mieux étayé.**
- **Fibonacci** : mécanisme auto-réalisateur plausible, mais preuves faibles. Wikipédia (critiques) : importance non confirmée par les données. Test G10 (forexop, blog) : avec 4 niveaux dans la zone, les retracements y tombent par hasard. Point faible : choix arbitraire de l'ancrage (swing). **À tester contre des ratios aléatoires.**

### 5.3 Modèles physiques des marchés (recherche du 2026-11-29, matin)
- **Loi en racine carrée de l'impact des méta-ordres** : Δ(Q) = Yσ√(Q/V) (Tóth et al. 2011, *Phys. Rev. X* ; Donier et al. ; Benzaquen & Bouchaud). Carnet d'ordres « latent » : l'essentiel de la liquidité est caché. **Usage : référence « effort contre résultat » ; résidu > 0 = cascade, < 0 = absorption.** Justifie aussi l'échelle sqrt.
- **Processus de Hawkes** (Filimonov & Sornette 2012, *Phys. Rev. E* ; Hardiman, Bercot & Bouchaud 2013) : ratio de branchement = événements engendrés par événement parent = gain de la boucle. **Attention** : biais connu, des changements de régime donnent un faux n ≈ 1 (arXiv 1308.6756). Usage prudent, avec contrôle.
- **Modèles à agents** : banc d'essai avec vérité connue (teneurs de marché, suiveurs de tendance, stops regroupés, paquebot exécutant un méta-ordre).
- **LPPLS (bulles, Sornette)** : écartés (échelle semaines/mois, pouvoir prédictif contesté).

### 5.4 Formulation et points juridiques
- Formulation défendable : un encodage précis et des règles de lecture fixées à l'avance, testées contre le hasard. Pas l'idée de la 3D, du log ou de la relation prix–volume.
- Représentation non brevetable en droit européen en tant que telle (art. 52 CBE) sauf effet technique ; brevets de visualisation admis aux États-Unis. Conseil en PI requis avant commercialisation. Pas un avis juridique.

## 6. Modèle conceptuel : la boucle auto-amplifiée

- **Boucle positive (stops)** : franchissement d'un niveau → stops déclenchés → ordres au marché → prix plus loin → couche de stops suivante. Variante crypto : liquidations forcées des positions à levier.
- **Gain** : ratio de branchement n (Hawkes). n < 1 amorti ; n ≈ 1 critique ; n > 1 emballement jusqu'à épuisement.
- **Carburant** : stops posés au-delà du niveau ; peu de frein dans un **creux** de volume.
- **Frein** : rétroaction négative (prises de bénéfice, liquidité accumulée) sur les **crêtes**.
- **Candidat TSCG** : Case Study (type short squeeze) — boucle positive, boucle négative, réservoir, seuil. Si modélisé : partir des concepts M2 lus sur HEAD, pas de mémoire.

## 7. Calque d'indicateurs — spécification cible

Surface = volume pur. Indicateurs superposés, chacun activable :

1. **Zones de stops probables** : bandes fines juste au-delà des chiffres ronds, des crêtes et des bords de la zone de valeur.
2. **Détecteur de balayage** : entrée du prix dans une zone de stops avec pic de volume (relatif à l'heure habituelle). Repère : pointe sur le tracé du prix.
3. **Issue : cascade ou rejet**, sur les heures suivantes. Cascade = continuation accélérée dans un creux ; rejet = retour dans la zone de valeur en quelques tranches.
4. **Crête visée** : flèche du point de balayage jusqu'à la prochaine crête dans le sens du mouvement (longueur probable de la cascade, cf. H3).
5. **VWAP ancré au balayage** : prix moyen d'entrée de ceux qui ont absorbé les stops.
6. **Grosses transactions** : sphères aux échanges > p99 de taille.
7. **Effort contre résultat** : résidu par rapport à la loi en racine carrée.
8. **Régularité des ordres** (signature TWAP / méta-ordre découpé).
9. **Niveaux Fibonacci** (38,2 / 50 / 61,8 %) sur swings confirmés après coup, règle d'ancrage fixe ; contrôle par ratios aléatoires 20–80 %.
10. **Accélération / cohérence** : conservées en ruban optionnel, plus centrales.
11. *(Plus tard)* Ratio de branchement Hawkes glissant ; delta de volume cumulé si la colonne acheteur/vendeur existe.

Non détectable avec des transactions seules : spoofing, layering (exigent le carnet d'ordres).

## 8. Hypothèses à tester (toutes contre un contrôle aléatoire, hors période de réglage)

- **H1** : sortie de crête vers creux → mouvement rapide.
- **H2** : rebonds sur crêtes estompées.
- **H3** : *une cascade s'arrête sur la crête suivante* (fréquence d'arrêt à la crête visée vs hasard).
- **H-sillage** : après un balayage ou un groupe de grosses transactions, distribution cascade/rejet et rendement sur N heures vs points tirés au hasard.
- **H-Fib** : part de volume et fréquence de crêtes/rebonds aux niveaux Fibonacci vs ratios aléatoires.
- **H-ronds** : même test aux chiffres ronds (attendu positif d'après Osler ; le BTC/EUR 2026 peut différer).

## 9. Prochaines étapes (ordre proposé)

1. Recréer la source locale depuis l'artifact.
2. **Surface en volume pur** ; déplacer accélération/cohérence en ruban optionnel.
3. **Calque balayage** : zones de stops (chiffres ronds, crêtes, zone de valeur), détecteur, issue cascade/rejet, flèche « crête visée ».
4. **Données synthétiques avec vérité connue** : injecter un balayage (puis, à terme, modèle à agents) pour vérifier le code.
5. Test de contrôle (H-sillage, H3) sur synthétique : contrôle du code uniquement.
6. CSV Kraken réel → H1, H2, H3, H-ronds, H-Fib.
7. Résidu racine carrée, puis Hawkes (prudence sur le biais).
8. Double surface (log prix + log volume) : sur confirmation seulement.
9. Mise à jour de la HandOver principale (`trading-workbench`).

## 10. Limites connues

- Constantes (`REL`, `GROWTH_GAIN`, facteur 2 de `s4`, demi-vie 7 j, lag 24 h, lissage 6 h) non calibrées sur données réelles.
- Le sqrt de la cohérence amplifie les faibles accords.
- Une zone colorée n'est pas un signal. Aucun résultat économique ou statistique n'est établi.

## 11. Points ouverts (hors page)

- Repo GitHub : création par Michel, puis livraison en patches `git am` (préférence enregistrée).
- Cadre légal avant commercialisation : signaux (MiFID II, MAR), TOB, requalification 33 % (fiscalité belge), brevets cités. À faire vérifier par un juriste.
- Tous les paramètres en durées (heures, jours), jamais en nombre de tranches.

## 12. Reprise rapide

1. `read_artifact` sur le slug → recréer `index.html` localement.
2. Contrôles : `#cm`, `#rel`, `#win`, `#dt`, `#pp`, `#vs`, `#rid`, `#acc`, `#norm`.
3. Fonctions clés : `build()` (calculs causaux, retour `{s4, sp, coh, n1, tracks, …}`), `update()`, `cohColour()`, `syncColourOptions()`, `legend()`, `profile()`.
4. Publier avec `publish_files` et le `base_version` courant (`1795923494-2a96`).
