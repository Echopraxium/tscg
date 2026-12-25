# TSCG — Essai à blanc de Gc (HandOver 2026-12-16 §4.1)

**Date** : 2026-12-16 · **Auteur** : Echopraxium avec la collaboration de Claude AI
**Base** : HEAD `e383d51` (M2 `owl:versionInfo` = 16.64.0, Cluster présent — commit `824a078`).
**Statut** : hors dépôt, rien n'est proposé comme lot. Brouillon de Gc tel que dans le HandOver (`->`, `_%`, `_@`, `_!`, `_?`).

## État du prototype Gc (fin d'après-midi, 2026-12-16) — lire d'abord

**Décidé par Michel** : loi « la cause n'est pas après l'effet » ; irréversibilité → pôle seul `_$` ; 4e lecture des pôles (passage / retour) ; signe d'un attracteur sur l'atome `A**_^` / `A**_$` (attractif / répulsif) ; signe de boucle indépendant de la polarité de A ; pas de flèches étiquetées `-T->`, `-F->`.

**Gc prototype** : une flèche `->` (causalité) ; `_%`, `_@` ; règle `_!` ; variable `_?` ; exposant `**` limité (A ; valeurs `_^`, `_$`, `_=` = selle) ; ordre déduit de l'axiome.

**Décision (Michel, 2026-12-20 14:13)** : le branchement de deux chaînes se fait **avec correspondance** — la sortie de l'une doit correspondre à l'entrée de l'autre (et non une simple concaténation qui affirmerait un nouveau lien). Conséquences et questions : `claude/TSCG_Research_M3_Axiomatics_2026-12-20.md` §0 bis.

**Ouvert** : signes de lien `->**_^` / `->**_$` (renforce / inhibe, signe de boucle calculable) ; « rendre possible » compte-t-il comme cause (Workflow, recettes) ; `|` appliqué à une formule de Gc (`(boucle) | _$`) ; Threshold : inflexion (boucle `| _=`) vs bascule (selle) ; signe convergent / divergent de L → `A**` (à confirmer) ; jeu restant de A (émergence, pression, ordre positionnel) et de D.

**Statuts (remarque de Michel : `->**` combinerait deux opérateurs)** : `->` est l'opérateur du monoïde Gc. `**` n'est **pas** un opérateur de Gc ni d'aucun monoïde : c'est un modificateur de jeton (il signe un atome), dont les valeurs viennent des pôles de Gs — un « `|` local » ; il s'emploie sans aucune flèche (Tropism). `->**_^` est donc une erreur de catégorie (modifier un opérateur). Issues pour les signes de lien : (1) pas de signe de lien, seule la boucle est signée — proposé ; (2) pôle comme étape `a -> _$ -> b` (inverseur ; loi `_$ -> _$ = _%`) — mais `_$` comme étape est déjà lu « atténue » (gain), et atténuer ≠ inverser ; (3) flèche étiquetée — écartée.

**`**` dans Gs ? (Michel)** : oui comme foyer naturel, mais pas comme second opérateur (une grammaire = un opérateur, `grammar_foundation:monoidalProduct`). Proposé : `**` = **notation de `|` à portée d'un seul atome et à précédence maximale** : `A**p ≡ (A | p)` employé comme facteur. Gs garde un seul opérateur ; `A**_= = A | _^ | _$` suit la définition de `_=`. Conséquence : premier encastrement d'un terme de Gs dans un produit de Gt, à écrire comme règle de formation restreinte (atome autorisé × pôle).

**Statut de `**` — analogie de Michel : « − » signe d'un nombre vs « − » soustraction.** Statut proposé : **opérateur unaire de Gs** (il s'attache à un seul atome, lie plus fort que tout), distinct du produit monoïdal `|` (binaire) — comme le moins unaire n'est pas une seconde addition ; la règle « un opérateur monoïdal par grammaire » est respectée. Points que l'analogie oblige à fixer : (1) composition des signes — le moins unaire compose par produit (−(−a) = a), les pôles sous `|` composent par fusion (`_^ | _$ = _=`) ; proposition : valeurs fermées `{_^, _$, _=}` et **pas d'empilement** (`A**_$**_$` mal formé) ; (2) A non signé — en arithmétique un nombre sans signe est positif ; ici, proposé : **A nu = signe non précisé**, sinon les 25 formules M2 avec A recevraient un sens « attractif » absent de leur texte (Composition, Environment…).

**Décision (Michel)** : **A nu = attractif par défaut** ; `A**_$` = répulsif (convention arithmétique). Vérification sur les 25 formules M2 avec A :
- texte qui affirme l'attraction (convergence, retour, « tend vers ») : Resilience, Constraint, Hierarchy, Cluster, Identity, Alignment, Stase, Coherence, TriadicBalance, Layer, Self-Organization (via le texte d'Alignment) — 11, conformes ;
- texte muet sur A (le défaut ajoute « attractif » sans contredire) : Homeostasis, Regulation, Scope, Pattern, Trajectory, Observer, Balance, Activation — 8 ;
- réglé par la convention : Tropism (positif = A, négatif = `A**_$`) ;
- **conflit réel** : Threshold — un point de bascule n'est pas attractif (`A**_$` ou selle `A**_=`), et l'inflexion n'est pas un point fixe ;
- **A dans un autre sens** : Composition (A = propriété émergente, pas un point de convergence) ;
- à relire : Environment (A = pression de sélection), Trade-off, Polarity.

**Clarification (Michel, 2026-12-16)** : `_^` / `_$` sont **une paire arbitraire** — indices 0 / 1, vrai / faux, premier / dernier, minimum / maximum, + / −. Conséquences proposées :
- les « lectures » des pôles ne sont pas des définitions concurrentes mais des **instances** d'une paire nue ; le texte M3 sur-engage (« onset/amplifying », « terminus/attenuating », « Territory excess / deficit », noms OWL `PositivePole` / `NegativePole`) — à réécrire en « paire arbitraire, lecture fixée par la position » (lot M3, décision de Michel ; renommer les IRIs a un fort impact) ;
- pour ne pas recréer de jeu, la lecture d'un pôle est fixée par **sa position syntaxique** ou par un **champ structuré** (libellés des deux aspects d'une paire polaire), jamais par la prose :
  - `A**p` : attractif / répulsif (règle) ;
  - `(boucle) | p` : rétroaction positive / négative (règle) ;
  - paire polaire de concept `[f | _^, f | _$]` : les deux libellés déclarés du concept (Coherence / Incoherence, Fusion / Fission…) — vérifiable : chaque concept polaire déclare ses deux libellés ;
  - pôle seul `f | _$` : un seul sens possible (Dissipation : irréversibilité) ;
  - `_=` = les deux à la fois (équilibre, selle, optimum central).
- **Décision (Michel)** : mnémonique officiel des pôles = **« premier / dernier »** (`^` / `$`, ancres d'expressions régulières). Accord pour réécrire le texte M3 des pôles en « paire arbitraire » (futur lot M3). Noms OWL proposés à la place de `PositivePole` / `NegativePole` : `FirstPole` / `LastPole` (à confirmer). Cohérent avec l'ordre des paires polaires `[f1, f2]` à HEAD (f1 = `_^`, f2 = `_$`) et avec A nu = premier pôle (attractif).

**Précision (Michel)** : la paire peut aussi se lire accélération / décélération, amplification / atténuation — toujours selon la sémantique du concept (libellés déclarés).

**Unaire + binaire dans un monoïde : est-ce permis ?** (algèbre standard)
- Un monoïde au sens strict = (M, ·, e) : une opération binaire associative et un neutre (opération d'arité 0). Gs a déjà les deux (`|`, l'ensemble vide stéréopsique).
- Ajouter une opération unaire est permis, mais la structure change de nom et il faut écrire la loi qui la lie au produit : groupe (inverse, x · x⁻¹ = e — le moins unaire de (ℤ, +, 0, −)), monoïde involutif (x** = x, (xy)* = y*x*), monoïde ou ensemble « à opérateurs » (action d'un petit ensemble sur M).
- **Cas de `**`** : restreint aux atomes, sans empilement, il n'opère jamais sur une formule ; il ne fait que nommer quelques générateurs dérivés (`A**_$ := (A | _$)`, `A**_= := (A | _=)`), comme `_=` est dérivé. Les grammaires TSCG étant des monoïdes **libres** sur Base16, le monoïde reste libre, aucune loi nouvelle n'est nécessaire, et Base16 ne change pas. La règle « une grammaire, un produit monoïdal » est respectée.
- Si un jour `**` s'appliquait à des formules entières ou s'empilait, il faudrait choisir et écrire une loi de compatibilité (involution, distributivité sur `|`…).

**Décision (Michel)** : la restriction de `**` (atomes autorisés seulement, sans empilement) sera une règle de formation du futur lot M3.

## Spécification de `**` (proposée)

`**` = **loi de composition externe partielle** (Michel : deux opérandes, `A**_^`, donc pas unaire) — opération binaire *hétérogène* E × P̄ → 𝕋*, dont les deux arguments viennent d'ensembles différents (un atome, un pôle), comme le produit par un scalaire d'un espace vectoriel (K × V → V) ou la puissance aⁿ dans tout monoïde (ℕ × M → M). Elle n'est pas une loi interne (M × M → M) : la règle « un produit monoïdal par grammaire » reste respectée. Lecture équivalente : une famille d'opérateurs unaires {`**p`}, un par pôle.
- 𝕋₀ = Base16 ; P̄ = {`_^`, `_$`, `_=`} avec `_=` := `_^ | _$`.
- Ensemble des atomes signables E ⊆ 𝕋₀ ; valeurs admises V(a) ⊆ P̄ pour a ∈ E. Domaine D = {(a, p) | a ∈ E, p ∈ V(a)}.
- `**` : D → jetons marqués, (a, p) ↦ a**p — **une marque, pas une fusion** : `|` est l'opérateur (loi interne), `**` la loi de composition externe (Michel, 19 h 30) ; chaque couple (atome, valeur) a son entrée de table, sans réduction par `|` (sinon `F**_{}` = F et `F**_*` = `_*`). Pas une primitive : Base16 inchangé, monoïde libre.
- Hors de D : non défini (mal formé) — donc ni formule, ni jeton déjà signé (pas d'empilement).
- Précédence : `**` > `×` > `+` > `|` (> `->`). Normalisation : a**p est un seul facteur, distinct de a.
- État : E = {A}. **Défaut « A nu attractif » (formulation de Michel)** : `A**_^` n'est pas interdit, il **s'écrit simplement A** — comme +5 s'écrit 5. Règle de forme canonique : `A**_^` → `A` (le parseur l'accepte, la normalisation le réécrit, un contrôle peut signaler « écrire A »). Le monoïde reste libre parce que `**` est défini par une table explicite par (atome, valeur) — `A**_^` s'écrit A ; `A**_$`, `A**_=` sont des jetons marqués — et non par une fusion avec `|`.
- Mise en œuvre : E et V déclarés en M3 (propriété sur chaque type, lue par les outils comme le registre AXIS) ; EBNF : `factor ::= atom | atom "**" pole | "(" expr ")"` contrôlé contre (E, V) ; SHACL : toute occurrence `x**p` hors de D, ou `**` suivi de `**`, est une violation.
- Extension de E : règle de gouvernance (≥ 3 concepts M2 dont le texte affirme le signe de l'atome), pas une règle mathématique.

## Base16 ou 20 types ? (Michel, 2026-12-16)

Michel compte 20 types : Gt `A St F It D _1` ; Gm `R E V O Im _0` ; Gs `T K Ss L _^ _$ _{} _*`.

À HEAD, M3 distingue déjà deux sortes : **16 primitives (Base16)** et un registre `m3:grammar_foundation:SpecialElements`, « the four special elements … neutral elements of ×, +, | and the pseudo-absorbent of | » (`_1`, `_0`, `_{}`, `_*`).

Lecture algébrique : les 16 primitives sont les **générateurs** ; les neutres sont des **constantes** (opérations d'arité 0 — dans un monoïde libre, le neutre est le mot vide, pas un générateur) ; `_*` est un élément absorbant **ajouté** (Gs devient un monoïde avec zéro adjoint, plus strictement libre — d'où sans doute « pseudo »). Les deux comptes sont justes à deux niveaux : 16 générateurs, 20 symboles d'alphabet.

Dérivés à HEAD : `_{}` « Defined as EmptyTerritory | EmptyMap » = `_1 | _0` ; `_*` défini comme l'union des 16 primitives ; `_=` = `_^ | _$`. ~~Constantes vraiment indépendantes : `_1`, `_0`~~ — **erreur de Claude, corrigée** : les quatre éléments spéciaux sont des constantes primitives (voir plus bas ; un neutre est propre à son monoïde). Gc n'ajoute aucun générateur : constantes `_%`, `_@`, règle `_!`, variable `_?`.

**Décision (Michel)** : on compte **20** (16 générateurs + `_1`, `_0`, `_{}` + `_*`). Conséquences relevées à HEAD (`e383d51`) : « Base16 » = 225 occurrences dans 33 fichiers ; **Base16 porte un codage hexadécimal** dans TriskeleToolchain — chaque primitive = un quartet (nibble) de 4 bits (`isa.rs` : `format_base16(0x12FF, 4)` = `"St·F·L·L"`, A = 0 … L = F), utilisé par l'assembleur, le désassembleur et le format TVM. 20 symboles ne tiennent pas dans 4 bits. Proposition : garder **Base16** pour les 16 générateurs (le quartet) et nommer à part l'alphabet de 20 (Base16 + les 4 éléments spéciaux) ; la limite dure porte sur Base16. `_{}` devient une constante propre (« `_1 | _0` » reste une lecture, pas une définition).

**Décision (Michel)** : **Base16 reste le nom du codage de TriskeleToolchain** (16 générateurs = quartets). Côté ontologie, M3 compte 20 symboles. Impact : reformuler « Base16 » dans M3 / M2 / M1 (5 fichiers JSON-LD), les README M3 / M2, le preprint, les Smart Prompts, le skill `tscg-m2-candidate-filter`, `OntologicalOverfitting.md` ; ne pas toucher les ~12 fichiers de TriskeleToolchain. Ouvert : nom de l'alphabet de 20 ; la limite « pas de 17e générateur » reste-t-elle dure en M3, maintenant que sa raison (le quartet) est propre à Triskele ?

**Règle de compte (Michel)** : ni les opérateurs, ni les types dérivés (ex. `_=` = `_^ | _$`). Vérification : `_{}` et `_*` ne sont **pas** dérivables dans les monoïdes, malgré le « Defined as » de HEAD — `x | (_1 | _0) = x` exigerait que `_1` et `_0` soient neutres pour `|` (non affirmé) ; `_* = A | St | … | L` ne donne `_* | a = _*` que si `|` est idempotent (`a | a = a`), ce qu'un monoïde libre commutatif n'est pas — « union » y est une lecture ensembliste. Ce sont donc des **constantes primitives** avec leur loi ; les « Defined as » sont à réécrire en lectures (lot M3). Compte : **20 sans Gc, 22 avec Gc** (`_%`, `_@`). Non comptés : `->`, `**`, `_=`, `A**p`, `<->`, `_!`, `_?`.

**Précision (Michel)** : un élément neutre est propre à son monoïde — `_1` est le neutre de Gt, pas de Gm ni de Gs. Donc : un neutre par monoïde (`_1` ×, `_0` +, `_{}` |, `_%` ->), de même pour les absorbants (`_*` de `|`, `_@` de `->`) ; dans une autre grammaire, ces constantes ne sont que des termes (`A | _1` ≠ `A`). Conséquence : `_{}` = `_1 | _0` ne peut pas être une définition (ni `_1` ni `_0` n'est neutre pour `|`) — lecture seulement ; réécriture dans le lot M3.

## `**` sur A, D, T, L : sens, nécessité, suffisance (HEAD `e383d51`)

| Atome | Sens de `**_$` (défaut = `_^`) | `**_=` | Textes M2 qui affirment la paire | Verdict |
|---|---|---|---|---|
| A | répulsif | selle | Tropism (« away from »), Alignment (Larsen : diverge), Convergence (« away from repeller », champ de polarité) — 3 | **nécessaire et suffisant** (seule lacune théorique : la stabilité marginale, qu'aucun texte n'exige) |
| L | dehors (défaut dedans) | sur la frontière | System (« an inside and an outside (L) »), Homeostasis (« internal state despite external perturbations » — justifierait son L, aujourd'hui sans justification) ; Environment implicite — 2 explicites + 1 | **candidat** ; risque de 2e lecture (rang haut / bas : Hierarchy, Layer) |
| D | décélère ? diminue ? bloque ? | inflexion | Threshold seul (« accelerating » / « slowing down ») — 1 | **non** : 3 lectures possibles, déjà portées par les paires polaires globales (Amplification, Activation) |
| T | fin (défaut début) | — | 0 (« ends » de Link / Relation = extrémités spatiales, pas temporelles) | **non** : l'ordre vient de `->`, la fin de `_!` / `_$` |

**Proposition de Michel pour D** : D seul = vitesse constante non nulle ; `D**_^` = accélération ; `D**_=` = immobile ; `D**_$` = décélération ; lecture par défaut à expliciter en M3.
Remarques de Claude : (1) `_=` = `_^ | _$` = équilibre de l'accélération et de la décélération = **accélération nulle**, donc vitesse constante, pas immobilité ; (2) M3 définit D comme « a change of the state variables » : l'immobilité est l'**absence** de D (Stase `St × It × A | T | _=` n'a pas de D) ; (3) « vitesse constante » par défaut ajouterait ce sens aux 32 formules M2 qui contiennent D (Process, Transformation, sigmoïde… ne sont pas à vitesse constante). Variante proposée : D seul = changement, rythme non précisé ; `D**_^` accélère ; `D**_$` décélère ; `D**_=` accélération nulle (vitesse constante, ou l'instant d'inflexion) ; immobile = pas de D. Sigmoïde : `D**_^` puis `D**_$`, inflexion `D**_=` — cohérent avec la boucle `| _=`. Contrairement à A, D nu ≠ `D**_^`, donc V(D) = {`_^`, `_$`, `_=`} (pas d'identité forcée). Textes : 1 (Threshold) — sous le seuil de 3 proposé, décision de Michel.

**`A**_=` (Michel)** = « sur la courbe d'indifférence » — ni attiré ni repoussé. C'est l'**équilibre indifférent** de la mécanique (triplet classique : stable / instable / indifférent) = `A` / `A**_$` / `A**_=`. Remplace la lecture « selle » proposée plus tôt par Claude, et comble la lacune relevée (stabilité marginale). Cohérence : `_=` lu partout comme **équilibre, ni l'un ni l'autre** — `A**_=` indifférent, `D**_=` accélération nulle. La selle n'a plus d'écriture (aucun texte M2 ne l'exige) ; le point de bascule de Threshold = `A**_$` (instable).

**Décision (Michel)** : `_=` = **équilibre, ni l'un ni l'autre**, lecture commune à tous les atomes ; d'où `D**_=` = accélération nulle, immobile = absence de D.

**T et L avec la même grille (proposition de Claude)**

T (M3 : « When? »)

| Écriture | Sens proposé | Textes M2 |
|---|---|---|
| T | quand (durée ou instant, non précisé) | 18 formules |
| `T**_^` | début (premier) | 0 — l'ordre vient de `->` |
| `T**_$` | fin (dernier) | 0 — la fin vient de `_!` / pôle seul `_$` |
| `T**_=` | ni début ni fin : permanent, stationnaire | 1 (Transducer, « steady-state ») |

Verdict : **pas nécessaire**. Variante écartée : `T**_=` = instant (début = fin) réglerait le dernier jeu de T (durée / instant : State, Event, Transducer « instantaneous » — 3 textes), mais c'est une lecture « les deux à la fois », contraire à la lecture commune de `_=`.

L (lecture « situé »)

| Écriture | Sens proposé | Textes M2 |
|---|---|---|
| L | situé (position non précisée) | 17 formules |
| `L**_^` | dedans | Homeostasis (« internal state »), Component (« located in the whole ») |
| `L**_$` | dehors | Environment (implicite) |
| `L**_=` | ni dedans ni dehors : sur la frontière | (Interface, Boundable : sans L aujourd'hui) |

Verdict : **candidat** — sens cohérent avec la lecture commune de `_=`, 3 textes dont 1 implicite. Il faut écarter la 2e lecture (rang premier / dernier : Hierarchy, Layer). À faire avec la réécriture de `typeL` en M3 (« converging » → « situé »).

**T** en accélération / décélération (question de Michel)** — proposé comme lecture **unique** (pas « selon le contexte ») : le **tempo**, rapport entre deux échelles de temps.
- `T**_^` plus vite (accelerando, accéléré / time-lapse, hétérochronie par accélération) ; `T**_$` plus lent (ritardando, ralenti, néoténie) ; `T**_=` ni plus vite ni plus lent : **synchrone, temps réel** (lecture commune de `_=` respectée) ; T nu = quand.
- Ancrage M3 : `typeT` = « how Territory and Map correspond temporally » ; ses exemples citent le rythme musical (tempo), la synchronisation réseau, le développement embryonnaire (hétérochronie).
- Distinct de D : `D**_^` = l'état change de plus en plus vite (une voiture accélère) ; `T**_^` = l'échelle de temps elle-même s'accélère (le film de cette voiture passé en accéléré).
- Remplace début / fin (0 texte). Nécessité en M2 : faible (Processor « cadence ») — ancrage surtout M3.

**Question de Michel : D = vitesse, et D avec T = accélération / décélération ?** Précédent à HEAD : Gradient `F × T` / `It × T` = « temporal gradient » (une dérivée). Objections : (1) 13 des 18 formules avec T contiennent déjà D (Process, State, System, Event, Alignment, Processor…) — lire « D avec T » comme accélération changerait leur sens ; (2) dans ces 13, T est joint par `|`, pas par `×` ; `T` dans un produit `×` est précisément la dette de Gradient (primitive de Gs dans Gt) ; (3) la combinaison dirait « dérivée » mais pas son signe — il faudrait encore `_^` / `_$`. Proposé : garder `D**` (signe de l'accélération ; D porte déjà le temps : « temporal evolution capacity ») et `T**` (tempo) séparés — sinon on confond les deux accélérations (la voiture, le film).

**Proposition de Michel : `D | T**_^`** (D = vitesse ; l'accélération = D joint à un T signé). Deux conceptions cohérentes :
- (a) `D**` = signe de l'accélération de D ; `T**` = tempo (rapport d'échelles de temps Territory / Map). Distingue la voiture qui accélère (`D**_^`) du film passé en accéléré (`… | T**_^`).
- (b) **`T**` = signe de la variation dans le temps de ce à quoi T est joint** ; D, F, It restent sans signe. Voiture qui accélère = `D | T**_^`. Gains : un seul atome signé pour toutes les accélérations (D, F, It…) ; T joint par `|` (pas la dette `× T` de Gradient) ; aucune des 13 formules « D … | T » ne change de sens (T nu). Coûts : (1) portée — dans `St × D × F | T**_^`, l'accélération porte sur tout le terme de Gt, pas sur D seul ; (2) la lecture « tempo / film en accéléré » n'a plus d'écriture propre (collision voiture / film) ; (3) s'éloigne de `typeT` (correspondance temporelle Territory / Map).
- Correction de Claude : la ligne « `T**_^` = accelerando, time-lapse » mêlait deux choses — accelerando = tempo qui augmente (une accélération), time-lapse = tempo plus élevé mais constant.

**Proposition de Michel (18 h 57) — remplace la table D précédente** : `D**` = **orientation du mouvement** (`_^` vers l'avant / le haut, `_$` vers l'arrière / le bas) ; `T**` = **accélération / décélération** (conception b). Exemple : progrès en accélération = `D**_^ | T**_^`.

| | `T**_^` (s'intensifie) | `T**_$` (ralentit) | `T**_=` (rythme constant) |
|---|---|---|---|
| `D**_^` (avance) | progrès qui s'accélère (croissance exponentielle) | progrès qui ralentit (logistique après l'inflexion) | progrès régulier |
| `D**_$` (recule) | déclin qui s'accélère (effondrement) | déclin qui ralentit (amortissement) | déclin régulier |
| `D**_=` (ni avant ni arrière) | oscillation / rotation qui s'emballe | qui s'amortit | sur place, régulière |

- D nu = mouvement, orientation non précisée ; immobile = pas de D ; T nu = quand.
- Sigmoïde : `D**_^ | T**_^` puis `D**_^ | T**_$`, inflexion `D**_^ | T**_=`.
- **Retenu (Michel : « assez générique »)** — convention : `T**_^` = le mouvement **s'intensifie** (|v| augmente), quelle que soit son orientation — sinon, en physique, un recul qui s'accélère aurait une accélération de signe négatif.
- Nécessité : D** (orientation) — Amplification (hausse / baisse), Entropy (ΔS > 0 / < 0), Threshold (croissance) ; T** — Threshold (« accelerating » / « slowing down »).
- Coûts acceptés avec (b) : portée de `| T**` sur tout le terme de Gt ; la lecture tempo / film n'a plus d'écriture ; `typeT` à réécrire en conséquence.

**L (Michel, 19 h 09)** : L nu ou `L**_^` = dedans ; `L**_$` = dehors (le message dit « dedans », lu comme une coquille) ; `L**_=` = sur la frontière (interface, boundary) — distingue System (dedans) et Environment (`L**_$`). Remarque de Claude : « dedans » par défaut ne convient qu'à 2-3 des 17 formules avec L (Component, Homeostasis) ; il ne convient pas aux positions relatives (Graph, Node, Relation, Link, Network), aux rangs (Layer, Hierarchy), à Space ni à Path. Proposé : L nu = situé (non précisé), `L**_^` explicite.

**St (Michel)** : `St**_^` = structure globale / externe d'un objet ; `St**_$` = structure interne (composants). Ancrage systémique : **boîte noire / boîte blanche**. Domaines : physiologie, biologie cellulaire, électronique et circuits intégrés (boîtier / brochage vs circuit interne), mécanique automobile (unités fonctionnelles), robotique (corps vs capteurs / actionneurs). Textes M2 : **Imbrication** `St × St` (« a system contains subsystems that reproduce the parent's structure ») → `St**_^ × St**_$` (contenant × contenu) ; Composition (le tout / les parties) ; Modularity (« decomposition into … functional units ») ; Interface (structure vue du dehors) — ≥ 3. St figure dans 45 des 74 formules : St nu = structure non précisée. `St**_=` laissé sans valeur pour l'instant (« ni globale ni interne » = la structure de la frontière, déjà portée par `L**_=`).

**Décision (Michel, 19 h 11)** : **L nu = position** (d'un objet, d'une cible, d'une destination) ; `L**_^` = intérieur de l'objet ; `L**_$` = extérieur ; `L**_=` = sur la frontière. L nu ≠ aucun pôle → V(L) = {`_^`, `_$`, `_=`}. La position couvre aussi le rang (position dans un ordre : Layer, Hierarchy). Distinction avec A : L dit *où* est la cible, A dit qu'elle *attire*.

**Atomes signables (Michel : « je crois que c'est tout »)** : A, D, T, L, St — avec un doute sur F.

**F (analyse de Claude)** : F nu = flux (sens non précisé) ; `F**_^` = entrant ; `F**_$` = sortant ; `F**_=` = traversant (entre et sort à égalité : flux net nul). Ancrage : M3 `typeF` « input F drives D, D produces output F » ; `typeD` « a flux may cross a system without changing its state (F without D, e.g. a Channel) ». Textes : Processor (entrée → sortie), Transducer (« converting a flow of one type into a flow of another »), Resource (« consumed by, or produced by »), Channel (traverse) — ≥ 3. Le sens est relatif au système décrit (l'entrant de l'un est le sortant de l'autre), comme L.
Le doute réel : **`F**` entre en concurrence avec les ports de Gc** pour porter l'entrée et la sortie (Processor `St × It × F**_^ × F**_$ × D | T` sans Gc, contre `_? -> … -> _?`). Deux porteurs = du jeu : il faut choisir. Si `F**` est retenu, Gc se recentre sur la boucle et les chaînes causales.

**Sans ports (question de Michel, 19 h 13)** : si `F**` porte l'entrée et la sortie, `_?` perd son rôle de port. Il en gardait deux : port libre, et étape à préciser (variable). Proposé :
- `_?` reste **variable seulement** (règles de réécriture TRIZ, gabarits) ;
- la boucle s'écrit **sans port**, par une règle de lecture : **une chaîne qui commence et finit par le même terme est un cycle** (marche fermée d'un graphe) — `a -> b -> a` ; règle le point ouvert (a) sans symbole nouveau ;
- la plus petite boucle : **`x -> x`** (le processus se nourrit lui-même — « myself to myself » d'Odin, littéralement) ; FeedbackLoop = `(D × F | T) -> (D × F | T)` ; `<->` = `a -> b -> a` ;
- `_!` reste (fin explicite de chaîne : freeze).
Gc devient : `->`, `_%`, `_@`, `_!`, variable `_?`, règle du cycle, axiome « la cause n'est pas après l'effet ». Les candidats « ports » (Processor, Transducer, Dissipation) passent à `F**` ; restent à Gc : boucles (Alignment, FeedbackLoop), chaînes causales (M1, fight / flight).

**F (Michel, 19 h 18)** — F = « flux des objets transportés entre ports / connecteurs », parallèle à D : F nu ou `F**_^` = **sortant** ; `F**_$` = **entrant** ; `F**_=` = **stationnaire, débit nul** (bouchon sur l'autoroute, caillot dans une artère, trachée obstruée). Remplace la proposition de Claude (entrant `_^` / sortant `_$` / traversant `_=`).
Remarques de Claude : (1) « pas de F » (aucun échange) ≠ `F**_=` (une voie d'échange existe mais rien ne passe) — distinction utile, parallèle à D (`D**_=` sur place) ; (2) défaut « sortant » sur les 29 formules avec F : ne convient pas à Resource (« consumed »), Environment (flux dans les deux sens), Balance (entre flux), Network (flux le long des liens), Process, Channel ; proposé : F nu = flux sans sens précisé, `F**_^` explicite ; (3) les « ports / connecteurs » de F sont physiques (Interface, Pluggable, `L**_=`), sans lien avec les ports `_?` de Gc ; Processor = `St × It × F**_$ × F**_^ × D | T`.

**F, variante « débit » (Michel, 19 h 22)** : F nu = flux nominal (attendu) ; `F**_^` = petit débit ; `F**_=` = bloqué (anomalie) ; `F**_$` = haut débit. Comparaison avec la variante « sens » (entrant / sortant / débit nul) — une seule lecture doit être retenue :
- lecture commune de `_=` (« ni l'un ni l'autre ») : sens ✓ (bloqué = ni entrant ni sortant) ; débit ✗ (le milieu entre petit et haut débit est le nominal, pas le blocage, qui est un extrême) ;
- « nominal / anomalie » suppose une référence attendue — un jugement côté Map (V : vérifiable contre une attente), alors que F est un atome de Territory (Gt) ;
- besoin : sens — M3 `typeF` + Processor, Transducer, Resource, Channel, et supprime les ports de Gc ; débit — Amplification surtout, et proche de `T**` (débit élevé ≠ débit qui augmente, mais voisin) ;
- cohérence des pôles entre atomes : si la lecture débit est gardée, `_^` = haut débit serait cohérent avec `D**_^` (en avant) et `T**_^` (s'intensifie).
Avec la lecture débit, l'entrée / la sortie d'un Processor n'aurait plus de porteur (retour aux ports de Gc).

**`_*` comme valeur d'exposant (Michel)** : oui — les valeurs de la loi externe sont des constantes de Gs, `_*` en est une ; P̄ = {`_^`, `_$`, `_=`, `_*`}. Conditions : `a**_*` défini par la table comme jeton propre (pas `(a | _*)`, qui s'effondrerait en `_*` par la loi de l'absorbant) ; admis atome par atome (V(F) ∋ `_*` : flux non confiné — fuite, diffusion, rayonnement). `_{}` comme exposant donnerait `(a | _{}) = a` : sans effet, inutile.

**F (Michel, 19 h 28)** : débit nul = **`F**_{}`** (le vide) ; fuite = **`F**_*`** (l'universel, partout). Paire symétrique des deux constantes de Gs : rien / partout. Conséquences :
- algèbre : `(F | _{}) = F` par la loi du neutre — `F**_{}` ne peut donc pas être lu par `|` ; plus généralement, proposé : **abandonner la règle `a**p := (a | p)`** — les valeurs de `**` sont des constantes de Gs employées comme **marques**, chaque couple (atome, valeur) a son entrée de table, sans réduction par `|` (le monoïde reste libre) ;
- `F**_=` se libère : lecture commune « ni entrant ni sortant » = **traversant** (entre et ressort à égalité, flux net nul mais non vide).
Table F proposée : F = flux (sens non précisé) ; `F**_^` sortant ; `F**_$` entrant ; `F**_=` traversant ; `F**_{}` débit nul (une voie existe, rien n'y passe) ; `F**_*` fuite / diffusion (non confiné) ; pas de F = aucun échange.

**Décision (Michel, 19 h 30)** : `**` n'est pas `|` — `|` opérateur (loi interne), `**` loi de composition externe ; table de marques ; `F**_=` = traversant.

**Table consolidée des atomes signables (valeurs ∈ {`_^`, `_$`, `_=`, `_{}`, `_*`})**

| Atome | nu | `_^` | `_$` | `_=` | autres |
|---|---|---|---|---|---|
| A | attractif | s'écrit A | répulsif | indifférent | — |
| D | mouvement | en avant / haut | en arrière / bas | ni l'un ni l'autre (sur place) | — |
| T | quand | s'intensifie | ralentit | rythme constant | — |
| L | position | intérieur | extérieur | frontière | — |
| St | structure | globale / externe | interne | — | — |
| F | flux | sortant | entrant | traversant | `_{}` débit nul ; `_*` fuite |

Absence de l'atome : pas de D = immobile ; pas de F = aucun échange.

## Point d'étape (17 h 15)

**Gc actuel** — noms : Gc / Causality / Odin's Sacrifice ; opérateur `->` (causalité ; associatif, non commutatif ; générateurs = formules entières de Gt, Gm, Gs) ; éléments `_%` (neutre) et `_@` (absorbant) ; règle de formation `_!` ; variable `_?` ; axiome « la cause n'est pas après l'effet » (l'ordre en est déduit) ; piste `<->` (causalité mutuelle, dérivée). Hors de Gc : flèches étiquetées (écartées), signes de lien (reportés : seules les boucles sont signées), `**` (Gs).

**Décidé côté Gs, indépendant de Gc** : `**` unaire sur atomes (A ; `_^`, `_$`, `_=` ; pas d'empilement ; A nu attractif) ; pôles = paire arbitraire, mnémonique premier / dernier (noms `FirstPole` / `LastPole` proposés) ; irréversibilité → pôle seul `_$` ; omissions M3 (commutativité de `|`, loi de `_*`).

**Critères** : nommage ✓ ; axiomatique — lois écrites et un axiome entre opérateurs avec conséquence dérivée, mais aucun outil ne le vérifie encore ; garde anti-overfitting — ~8 candidats M2 (ports et boucles), 4 phrases entières + 4 partielles, Workflow négatif ; la non-commutativité n'est exercée qu'en M0 (fight / flight) et M1 (chaîne d'irréversibilité) ; jeu réduit pour T, L, F et les pôles, pas pour A et D.

**Proposition de séquence** : (1) lot M3 « Gs » d'abord (indépendant de Gc) ; (2) second essai à blanc avec le Gc minimal + test à l'aveugle ; (3) décisions ouvertes (fermeture de boucle, `|` sur une formule de Gc, « rendre possible » = cause ?, Threshold, signe de L) ; (4) test TRIZ ; (5) lot M3 Gc.

**Prochaine étape suggérée** : refaire l'essai à blanc des 4 + 4 candidats avec ce Gc minimal, re-compter les phrases rendues superflues et les collisions, puis test à l'aveugle.

## Conventions provisoires (nécessaires pour écrire, à trancher par Michel)

- Précédence (point ouvert c) : `->` lie **le plus faiblement** : `× > + > | > ->`. Chaque étape est une formule entière.
- Fermeture (point ouvert a) : « boucle fermée » = la sortie `_?` est reliée à l'entrée `_?`.
- Garde : Gc n'encode que ce que le texte à HEAD affirme déjà. Mesure = phrases explicatives rendues superflues.

## Résultats

| Concept | Formule HEAD | Réécriture retenue | Phrases rendues superflues | Gain inexprimable sans Gc |
|---|---|---|---|---|
| Processor | `St × It × F × D \| T` | `_? -> St × It × F × D \| T -> _?` | 1 phrase (« both entity … and morphism … due to F ») + propriété `m2:ontologicalNature` | oui : le morphisme (entrée → sortie) |
| Alignment | `A × It × D \| V + O \| L \| T` | `_? -> A × It × D \| V + O \| L -> _?` (fermée) | 1 phrase entière (fermeture de boucle « carried by D and T ») + 1 partielle (« T is the iteration ») | oui : la fermeture de boucle |
| FeedbackLoop | `m2:Process × m2:Alignment × m2:Homeostasis` | `_? -> D × F \| T -> _?` (fermée) | 0 phrase entière du commentaire ; « Cyclic » + terme de signature `output_fed_back_to_input` | oui : la boucle elle-même |
| Workflow | `St × D × F \| R + V` | aucune — formule inchangée | 0 | non |

## Variantes rejetées (avec raison)

- **Processor `F -> St × D | T -> It`** : contredit les exemples (moteur thermique chaleur → travail, mitochondrie glucose → ATP : la sortie n'est pas informationnelle). Surajustement.
- **Alignment par étapes `_? -> It | O -> D -> V -> _?`** : encode bien « measure, correct, measure again », mais A et L (qualifient toute la boucle) ne se placent pas sans décider la précédence et la loi d'échange avec `|` (points b, c).
- **FeedbackLoop `_? -> Homeostasis -> Alignment -> _?`** : vrai pour le seul pôle négatif ; le pôle positif ne peut contenir Alignment (effet Larsen).
- **Workflow en chaîne d'étapes** : le commentaire dit « structured network », pas « séquence » (l'ordre n'est que dans la signature, les exemples et `discoveryContext`) ; une recette « with dependencies » est un DAG, que `->` linéaire ne rend qu'avec la loi d'échange. Une chaîne de longueur quelconque demande en plus des étapes-variables.

## Constats

1. Toutes les réécritures retenues ont la même forme : une formule HEAD encadrée par des ports `_?`, ouverte (Processor) ou fermée (Alignment, FeedbackLoop). Le gain de Gc est **la topologie (port / boucle)**, pas l'ordonnancement interne des étapes.
2. **T à double sens confirmé** : dans Alignment, T = l'itération → absorbé par la boucle (retirer T est un changement de sens, décision de Michel). Dans FeedbackLoop, T = « evolves over time » (temps propre) → reste. Dans Processor, T mêle latence / cadence (temps) et « successive stages » (ordre, non précisé → non encodé).
3. Alignment fermé = FeedbackLoop fermé + A, It, V + O, L : la phrase « Alignment is thus a negative feedback » devient une inclusion vérifiable. Mais Alignment ⊑ Process à HEAD et l'héritage multiple est exclu : à trancher.
4. FeedbackLoop : l'essai révèle que le **commentaire** lui-même mélange les deux pôles (définition par Homeostasis / Alignment, puis « encompasses positive feedback »). Gc règle la boucle, pas la polarité (`poleMapping` reste hors grammaire).
5. Points ouverts touchés : (a) et (c) obligatoirement ; (b) seulement par les variantes rejetées.

## Annexe — audit de T sur toutes les formules (HEAD `e383d51`)

M3 (`m3:odins_wisdom.typeT`) : T = « Pure Temporality », question transcendantale « When? », correspondance temporelle Territory / Map. M2 : **18 formules** contiennent T. M1 : **0** formule directe (T n'y entre que via les arguments Fm2).

| Sens de T affirmé par le texte | Concepts | Avec Gc |
|---|---|---|
| Durée / persistance | Resilience, System, Environment (hérite de System), Stase, Role, Process | T reste |
| Instant | State, Event | T reste |
| Ordre avant / après, sans causalité | Storage, Memory, Step, Transformation | T reste (l'ordre simple reste à T selon le brouillon Gc) |
| Irréversibilité | Dissipation | T reste |
| Transmission (émis → transmis → reçu) | Signal | ports `_? -> … -> _?`, T reste (propagation dans le temps) |
| Étapes successives + latence / cadence | Processor | ports ; « successive stages » non encodé ; T reste pour latence / cadence |
| Itération (mesurer, corriger, re-mesurer) | Alignment | boucle fermée ; T sort (décision de Michel) |
| Taux de variation | Gradient (`F × T` ou `It × T`) | hors Gc |
| Contradiction | Transducer (« a-temporal », T hérité) | hors Gc |

**Seul Alignment perd T.** Le second sens de T (direction) est beaucoup plus rare que le HandOver ne le laissait penser : 1 itération (Alignment), 1 transmission (Signal), 1 mélange (Processor). Le morphisme de Transducer et de Dissipation est porté en prose par F, pas par T.

Dettes relevées en passant (non corrigées) :
- Gradient : T (primitive de Gs) employé avec `×`, comme la dette F9 (Ss avec `×`).
- Transducer : commentaire « a-temporal » mais T dans la formule (hérité de Processor `St × It × F × D | T`).
- Hiérarchie de Dissipation contradictoire : `rdfs:subClassOf m2:Process` et commentaire « a Process, not a Transducer », alors que Processor dit `Processor ⊃ Transducer ⊃ Dissipation` et Transducer « Dissipation is a further specialization (degrading Transducer) ».
- Dissipation : « T = irreversibility » vs note Feynman « irreversibility emerges only through the Entropy it generates, not from Dissipation itself ».
- Écart M3 / M2 : M3 définit T comme correspondance temporelle Territory / Map ; M2 l'emploie surtout comme durée ou instant ordinaires.

## Annexe 2 — audit D, A, F, L et reste de M2 (HEAD `e383d51`)

Couverture : 74 formules M2 ; 62 contiennent T, D, A, F ou L ; les 12 autres ont aussi été lues (FeedbackLoop en fait partie, sa formule étant écrite avec des noms de concepts). D : 32, F : 29, A : 25, L : 17.

**Candidats Gc retenus (le texte affirme déjà la direction)**

| Forme | Concepts | Phrase rendue superflue |
|---|---|---|
| Ports (entrée → sortie) | Processor, Transducer, Dissipation, Signal, Modelisation | Processor : « both entity … and morphism … » ; Transducer : « Inherits entity_and_morphism nature from F » ; Dissipation : « Dissipation is the morphism F_active → F_degraded » ; Signal : « emitted, transmitted, received » (partiel) ; Modelisation : « Territory→Map traversal » (partiel — la loi du passage reste Φ) |
| Boucle fermée | Alignment, FeedbackLoop ; Regulation (faible : la rétroaction n'y est dite que par l'attribut `feedback_polarity`) | voir plus haut |
| Chaînes entre concepts (niveau M1, pas dans une formule M2) | Dissipation→Entropy→Inertia→AbsorbingState (écrite avec → dans Entropy ; `m1:Inertia = Fm2(Storage, Entropy)`, `m1:AbsorbingState = Fm2(Stase, Entropy)`) ; Trigger → Event ; Threshold → Bifurcation ; Observer → Pattern | — |

**Faux amis (direction déjà portée ailleurs, Gc n'ajoute rien)**
- « vers un attracteur » → A : Constraint, Resilience, Cluster, Coherence, TriadicBalance, Self-Organization, Tropism.
- vers / loin, hausse / baisse, ascendant / descendant → pôles `_^` / `_$` : Amplification, Composition, Activation, Entropy.
- rang, niveau, position → L « situé » : Layer, Hierarchy.
- suite dans le temps → T : Process, Behavior, Step, Transformation.
- trajectoire « circular » (Trajectory) → forme géométrique, pas une boucle causale.
- Representation « mapping A→B » et ordre de lecture des parenthèses → correspondance, pas action.
- Interface : le texte décrit ce que la traversée fait au flux ; Interface est plutôt le raccord qu'exige une flèche (contrat Pluggable) qu'une étape — piste, non encodée.
- 21 formules à D / A / F sans aucun indice de direction dans le texte.

**L (17 formules)** — M3 (`typeL`, question « Converging? ») : direction de convergence vers A, Wiener / Ashby.
- « situé / rang / position » : 13 — Layer, Hierarchy, Network, System, Environment, Link, Node (lu via le texte de Graph), Relation, Path, Component, Space, Graph, Step.
- « convergent / divergent » : 3 — Threshold, Event (« read as in Threshold »), Alignment.
- sans justification dans son commentaire : 1 — Homeostasis.

**Constat clé sur L** : Gc reprend la *boucle* (la sortie revient à l'entrée), pas le *signe* (converger ou diverger). Le HandOver (« Rewriting L would remove it — Gc would take over that role ») est donc à nuancer : si L devient « situé », le signe des 3 cas convergents perd son porteur (pôles ? L conservé ?). À trancher avec le point ouvert (d).

**Constat sur F** : trois textes attribuent le morphisme à F (Processor, Transducer, Dissipation) ; or F figure dans 29 formules, dont Channel, Signal, Resource, Network, qui ne sont pas des morphismes. Les ports de Gc portent ce que F ne peut pas porter.

Dettes relevées (non corrigées) : Tropism `hasPolarity dual` mais formule unique (vers / loin non écrits en paire polaire) ; Homeostasis sans justification de L ; Regulation = Homeostasis sans L, rétroaction seulement par attribut.

## Critère d'adoption (HandOver : « garder Gc seulement si chacun gagne quelque chose d'inexprimable »)

## Annexe 3 — A, T, L et les pôles (intuition de Michel, 2026-12-16)

M3 (`M3_GrammarFoundation`) : `_^` = « onset/amplifying pole », `_$` = « terminus/attenuating pole » — la définition mêle un vocabulaire temporel (onset / terminus) et un vocabulaire de signe (amplifying / attenuating).

Sens des 11 paires polaires M2 à HEAD :
- sens de passage inverse : Coding (encode / decode, « Source → code »), Fusion (fusion / fission), Composition (composition / decomposition) ;
- signe d'effet : Synergy (1+1>2 / <2), Amplification (gain >1 / <1), Activation (enable / block), Entropy, Coherence ;
- vers / loin d'un repère : **Convergence** `F × D | _^ / _$` = « toward attractor » / « away from repeller » — c'est exactement la lecture M3 de L, déjà écrite avec des pôles ;
- Territory / Map : Pattern (pôles employés pour la perspective — anomalie) ;
- pôle seul : Dissipation `| T | _$` (« T = irreversibility »).

Lecture : A est le *repère* (Threshold : « a Threshold is a pole (A) »), non un pôle modificateur — Stase, Identity, Cluster ont A sans paire. Le signe L (M3) double les pôles (Convergence). T n'a un rôle de pôle que comme début / fin ou irréversibilité (Dissipation, Storage, m1:Hub « `_^` then `_$` »).

Partage proposé (à décider) : A = le repère (vers quoi) ; `_^` / `_$` = le signe (dans quel sens) ; T = l'axe du temps (quand) ; L = l'axe de la position (où) ; `->` = la causalité (qui agit sur qui). Conséquence pour (d) : le signe convergent / divergent passe aux pôles, L devient « situé » ; FeedbackLoop = paire polaire sur une boucle fermée (`_$` négative, `_^` positive), Alignment = son pôle `_$` enrichi de A, It, V + O.

## Annexe 4 — déplacer `_^`, `_$`, `_=` dans Gc ? (question de Michel, 2026-12-16)

À HEAD : M3 met déjà les pôles à part (« TKSL — the 4 nominal Gs primitives … Poles _^/_$ are polarity modifiers, not nominal primitives ») ; `_=` n'est pas dans Base16 : il est **défini** par `_= = _^ | _$` (M3_OdinsWisdom, « stereopsic fusion of the two poles … optimal Territory/Map calibration »). Trois lectures des pôles coexistent en M3 : onset / terminus, amplifying / attenuating, Territory excess / deficit.

Pour :
- lecture « gain » : `_@` (0, puits) < `_$` (atténue) < `_%` (100 % transmis) < `_^` (amplifie) forment une échelle de transmission cohérente avec Gc ; le signe d'une boucle fermée trouve sa place (`_$` négative, `_^` positive) ;
- paires de sens inverse (Coding, Fusion, Composition) = un passage et son retour, domaine propre de `->` (TRIZ 13).

Contre :
- environ la moitié des usages portent sur des **états**, pas des passages : Coherence, Convergence, Pattern (anomalie Territory / Map), Stase, Invariant, Balance, TriadicBalance, Storage (premier tri, à refaire) — les faire entrer dans Gc ajouterait un sens absent du texte ;
- `_=` est défini avec `|` et signifie un calage Territory / Map : c'est de la stéréopsie, il appartient à Gs ; le déplacer exigerait d'emblée un axiome entre grammaires (point b) ;
- `f -> _^` lirait « f agit sur l'amplificateur » : un gain serait une étiquette de flèche, donc une syntaxe nouvelle.

Lecture proposée : ne pas déplacer ; Gc **emploie** les pôles de Gs pour le signe d'une boucle (`boucle | _$`). Préalable dans tous les cas : choisir laquelle des trois lectures M3 des pôles fait foi.

## Annexe 5 — les trois lectures des pôles, contextualisées par Gc (Michel, 2026-12-16)

Michel : les trois lectures M3 des pôles sont toutes possibles ; Gc permettrait de les contextualiser.

Règle candidate (proposée par Claude, à décider) — la lecture d'un pôle se déduit de sa place par rapport à `->` :

| Contexte syntaxique | Lecture | Cas à HEAD |
|---|---|---|
| aucune flèche (formule d'état) | excès / déficit de Territory ; `_=` = calage | Coherence, Pattern, Stase, Invariant, Balance, TriadicBalance |
| étape entre ports, ou boucle fermée | gain : amplifie / atténue | Amplification, Synergy, Dissipation (`_$`), signe de FeedbackLoop |
| extrémités d'une chaîne | début / fin | m1:Hub (« `_^` then `_$` ») |

Condition : la lecture doit être **calculable depuis la syntaxe** (un outil peut la déduire). Sinon on recrée l'ambiguïté de T, où deux sens étaient indiscernables dans la formule.

Cas de test :
- Transducer `… | T | _=` : une fois porté (ports), la règle lirait `_=` comme un gain, alors que le texte dit « equilibrium regime: instantaneous or steady-state » (un régime) — contre-exemple possible.
- Activation (enable / block) : `_$` = bloquer ressemble à `_@` (puits) — risque de collision entre un pôle et un élément de Gc.
- Coding, Fusion, Composition : un passage et son retour (encoder / décoder) — une quatrième lecture (sens inverse), qui en Gc s'écrirait par l'inversion `a -> b` / `b -> a` plutôt que par un pôle.

**Décision (Michel, 2026-12-16)** : le passage et son retour (Coding, Fusion, Composition) = **4e lecture** des pôles.

## Annexe 6 — « trop de jeu » dans les atomes (Michel, 2026-12-16)

Constat de Michel : avec les trois monoïdes, D, F, A, T et L ont « trop de jeu » — on dit tout avec les formules, mais avec des interprétations contextualisées par le descriptif ; cela sent l'overfitting.

Ce que l'audit de ce jour mesure (lectures distinctes affirmées par les commentaires M2, premier compte) :
- T : 8 (durée, instant, ordre, irréversibilité, transmission, itération, taux de variation, contradiction Transducer) ;
- L : 2 (situé 13, convergent 3) — la définition M3 est la lecture minoritaire ;
- pôles : 4 ;
- A : au moins 6 (attracteur visé, centre — Cluster, pôle-lieu — Threshold, propriété émergente — Composition, pression — Environment, forme propre — Resilience, attracteur positionnel — Layer) ;
- D : au moins 4 (changement d'état, correction — Alignment, changement de dynamique — Threshold, conférer / exercer / retirer — Role) ;
- F : flux, plus une attribution erronée du morphisme (Processor, Transducer, Dissipation).

Preuve à HEAD : Alignment et Threshold « share A × It × D | L but are read in different contexts ». Le contrôle de non-collision est syntaxique : il ne voit pas deux formules identiques lues différemment.

Nature : l'inverse de l'Ontological Overfitting (un concept par phénomène) — **peu d'atomes, chacun étiré par la prose**. La prose est un paramètre libre : toute formule s'ajuste, aucune ne peut être réfutée. Conséquence : un test de généralité (TRIZ §4.1b) réussirait toujours, donc ne prouverait rien, tant que le jeu n'est pas réduit.

Pistes (à décider) :
1. Un sens par atome, fixé en M3 ; une réinterprétation en prose devient un constat, pas une liberté.
2. Polysémie réelle (T, pôles) : la lecture doit se déduire de la syntaxe (règle de contexte Gc), pas du descriptif.
3. Mesurer le jeu (lectures par atome) et le faire baisser lot après lot.
4. Test à l'aveugle : retrouver ou distinguer les concepts à partir des seules formules, sans noms ni commentaires.

Gc réduit le jeu de T (direction, itération), L (signe), F (morphisme) et des pôles ; il ne touche ni A ni D, et doit lui-même garder un seul sens pour `->` (causalité).

## Annexe 7 — flèche T : la séquence (Michel, 2026-12-16)

Michel : `T*->` = T au sens **séquence**. Lecture : une flèche typée par T = succession pure (« a vient avant b »), à côté de `->` = causalité (« a produit / agit sur b »), conformément au brouillon Gc (l'ordre simple n'est pas `->`). Symbole à choisir (`*` est déjà pris par `_*` et sert de `×` en ASCII ; `-T->` évite la confusion).

Essai rapide sur le groupe « ordre » de l'audit T :

| Concept | Réécriture | Phrase rendue superflue |
|---|---|---|
| Step | `_? -T-> St × It × D \| O \| L -T-> _?` | « in a time order (T) » ; « Node specialized for sequential/temporal contexts » |
| Storage | `_? -T-> St × F \| _= -T-> _?` | « retain now, restore later (T) » (partiel) |
| Memory | `_? -T-> It × St \| R + Im \| Ss -T-> _?` | « gives a past back later (T) » (partiel) |
| Transformation | `_? -T-> D × St × It \| O + V -T-> _?` | « Transformation is the passage from one state to another » (partiel) |
| Process | inchangé | « sequence » et « unfolds in time » mêlés : on ne peut pas trancher sans ajouter de sens |
| Workflow | inchangé | réseau à dépendances (DAG) et chaîne de longueur quelconque : la flèche T ne suffit pas |
| m1:Hub | `… \| _^ -T-> … \| _$` | « `_^` then `_$` » |

Effet sur T : le sens « ordre » quitte l'atome pour la syntaxe ; restent à l'atome la durée, l'instant (réponses à « When? »), l'irréversibilité, et deux dettes (Gradient, Transducer).

**Décision (Michel, 2026-12-16)** : loi retenue — **la cause n'est pas après l'effet** : `a -> b` implique « b n'est pas avant a » (pas « strictement avant » : conversion instantanée de Transducer). Première loi entre deux opérateurs de TSCG.

Question suivante de Michel : un marqueur par interprétation (ex. `T%->` pour ordre / séquence). Analyse de Claude :
- `%` entre en conflit avec `_%` (le neutre de Gc, « 100 % transmis »).
- Règle proposée pour borner le mécanisme : **une lecture devient une flèche typée seulement si elle relie deux étapes** ; une lecture qui qualifie une seule formule reste dans l'atome, et l'atome n'en garde qu'une.
- Tri des lectures de T : ordre → flèche T (relationnelle) ; transmission → `->` ; itération → boucle ; durée et instant → atome (« When? ») ; irréversibilité → pourrait passer au pôle seul (Dissipation a déjà `| T | _$`) ; Gradient et Transducer → dettes. Une seule flèche T suffit : pas besoin de quatre marqueurs.

## Annexe 8 — prototypage (Michel, 2026-12-16 après-midi)

- **Décision** : l'irréversibilité passe de T au pôle seul `_$` (Dissipation `D × F | T | _$` : formule inchangée, T y redevient « When? », hérité de Process).
- **Piste F** : M3 (`m3:eagle_eye:typeF`) définit F comme relationnel (« a transfer … between systems ») et écrit déjà Processor en chaîne : « input F drives D, D produces output F ». F serait le type naturel des ports (`-F->`) ; D reste intra-système (atome). À tester : collisions des étapes sans F (ex. `St × It × D | T` = formule de State).
- **Proposition de Michel** : `->A` = s'approcher de l'attracteur (point d'eau), `A->` = s'en éloigner (prédateur). Ce sont les ports `_? -> A` et `A -> _?`. Démontre la non-commutativité de `->` (impossible avec `×`, `+`, `|`).
- **Conflit à trancher** : en lecture *causale* (brouillon Gc), l'attracteur agit sur le système dans les deux cas (`A -> x`), la différence attirer / repousser est un signe (pôle) ; en lecture *mouvement* (de → vers), l'approche s'écrit `x -> A` et la fuite `A -> x`. Les deux lectures donnent des flèches opposées pour l'approche. Conséquence aussi pour (d) : le signe convergent / divergent de L irait soit aux pôles (Convergence le fait déjà), soit au sens de la flèche relatif à A — un seul porteur à retenir. Threshold (approche / franchissement) serait un premier cas test.

- **Décision (Michel)** : variante `A -> _^` / `A -> _$` ; puis « un pôle A peut être attractif ou répulsif » → **le signe se rapporte à A** (attractif `_^`, répulsif `_$`), comme Convergence à HEAD (« toward attractor » / « away from repeller »).
- **Écriture proposée** : un pôle s'applique à une formule entière, pas à un atome ; pour signer A seul, A devient sa propre étape en Gc : `A | _^ -> _?` (attractif), `A | _$ -> _?` (répulsif) — `|` lie plus fort que `->`.
- **Conséquences** : un répulseur = un équilibre instable, déjà couvert par M3 (`typeA` : « Convergence points, stable states, equilibria ») ; Tropism positif / négatif = `A | _^` / `A | _$` (dette réglée) ; ~~FeedbackLoop : négative = autour d'un A attractif, positive = autour d'un A répulsif~~ — **corrigé (Michel)** : le signe de la boucle (négative / positive) est **indépendant** de la polarité de A (attractif / répulsif). Ex. : thermostat = boucle négative + A attractif ; interrupteur bistable = boucle positive créant deux A attractifs séparés par un A répulsif ; Larsen = boucle positive, équilibre silencieux répulsif ; oscillateur = boucle négative avec délai, sans point fixe atteint (cf. R. Thomas : circuit positif nécessaire à la multistationnarité, circuit négatif à l'homéostasie / aux oscillations). Deux signes, deux places : pôle sur l'étape A = attractif / répulsif ; pôle sur la boucle fermée = gain de la boucle (`_$` négative / atténue, `_^` positive / amplifie). FeedbackLoop = paire polaire sur la boucle, A facultatif ; Alignment = boucle `_$` + `A | _^`. Écrire un pôle sur une boucle (`(_? -> f -> _?) | _$`) applique `|` à une formule de Gc : règle à écrire (point b / c). Threshold (point de bascule) : peut-être un A répulsif suivi d'un franchissement (`-T->`) — cas test.

- **Exemples (2026-12-16)** : fight / flight = `menace -> organisme` vs `organisme -> menace` (non-commutativité pure), freeze = `… -> _!` ; point d'eau / lion = `A | _^ -> gazelle` et `A | _$ -> gazelle` ; thermostat, interrupteur bistable, Larsen, proies / prédateurs (`<->`).
- **Flèches signées** `-^->`, `-$->` : statut proposé = variantes étiquetées de `->` (comme `-T->`, `-F->`), mêmes lois, plus une loi de composition des signes le long d'un chemin (`_^`·`_^` = `_^`, `_^`·`_$` = `_$`, `_$`·`_$` = `_^`) ; le signe d'une boucle devient calculable. Avec `_@` comme 0 (absorbant), cohérent avec la loi de `_@`.
- **Proposition de Michel : opérateur « exposant »** `A**_^` / `A**_$` — pose un pôle sur un seul atome (précédence la plus haute), alors que `f | _^` signe une formule entière. Permet Alignment `A**_^ × It × D | V + O | L`, Tropism `A**_^ / A**_$ × St × D × F`. Retire aux pôles globaux la lecture « attractif / répulsif ».

- **Décision (Michel)** : **`A**_^` plutôt que `A -^->`** — le signe d'un attracteur se pose sur l'atome, pas sur la flèche qui en part. Reste ouvert : faut-il aussi signer les flèches (nécessaire pour calculer le signe d'une boucle à partir de ses liens, ex. proies / prédateurs), et sous quelle forme (`->**_^` ou `-^->`).
- **Limiter `**` à certains atomes** : oui, par une règle de formation déclarée en M3 (propriété sur chaque type, ex. `acceptsExponent`), appliquée par la grammaire EBNF de `fm2_notation` et par SHACL. Liste de départ proposée : **A** (attractif / répulsif) et **`->`** (signe du lien) ; F, T, L, D écartés (le sens est porté par la flèche, ou n'a pas de texte qui l'affirme) ; Gm et K, Ss : aucun texte. Extension seulement si ≥ 3 concepts M2 affirment le signe de l'atome (précédent `_=`). Valeurs admises : `_^`, `_$` ; piste : `A**_=` = point-selle (attractif dans une direction, répulsif dans l'autre), puisque `_= = _^ | _$` — candidat pour Threshold.

- **Sigmoïde (question de Michel : `A**_=` = point d'inflexion ?)** — Non sur A : l'inflexion n'est pas un point fixe (la vitesse y est maximale), donc pas un attracteur ni un point-selle. Oui pour `_=`, mais sur la boucle : à l'inflexion, l'accélération par la boucle positive et le freinage par la boucle négative s'équilibrent (dérivée seconde nulle) — c'est la définition M3 de `_=` (« fusion of the two poles »). Écriture prototype :
  `A**_$` (x = 0, répulsif) ; `A**_^` (x = K, attractif ; asymptote = Constraint à HEAD) ;
  `(_? -> croissance -> _?) | _^  -T->  (_? -> croissance -> _?) | _$` ; inflexion = le passage `-T->`, boucle `| _=`.
  Cohérent avec Threshold à HEAD (« the inflection point … is a Threshold »). `A**_=` reste le point-selle (≥ 2 dimensions : état instable intermédiaire d'un interrupteur bistable, col de montagne). Conséquence : deux espèces de seuil — l'inflexion (équilibre des boucles) et le point de bascule (selle ou répulseur entre bassins).

- **Michel (2026-12-16)** : les flèches étiquetées (`-T->`, `-F->`…) sentent l'overfitting par étiquettes. Proposition de Claude : **une seule flèche `->`** (causalité), sans étiquette ; T et F restent des atomes dans les étapes ; **l'ordre se déduit de l'axiome « la cause n'est pas après l'effet »** (première conséquence dérivée d'une loi de Gc). Réécritures : Step `_? -> St × It × D | O | T | L -> _?`, Storage `_? -> St × F | T | _= -> _?`, Memory, Transformation de même ; sigmoïde `(croissance)|_^ -> (croissance)|_$` (la croissance produit l'encombrement). Cas test : une succession sans causalité (prérequis d'une recette, DAG de Workflow) — « rendre possible » compte-t-il comme « agir sur » ? Seule étiquette restante possible : le signe `->**_^` / `->**_$`, valeurs fermées (pôles), seulement si le signe d'une boucle doit se calculer lien par lien.

## Bilan de l'essai (proposition de Claude, décision de Michel)

- **Gain mesuré** : 4 phrases entières rendues superflues (Processor, Alignment, Dissipation, Transducer) et 4 partielles (Alignment / T, Signal, Modelisation, FeedbackLoop). Aucune réécriture retenue n'ajoute de sens absent du texte.
- **Portée réelle en M2 : deux formes seulement** — le port ouvert `_? -> f -> _?` (morphisme) et la boucle fermée. Aucune formule M2 n'a besoin d'une chaîne de plusieurs étapes.
- **Conséquence** : en M2, la non-commutativité de `->` n'est jamais mise à l'épreuve (une seule étape entre deux ports). Elle ne l'est que par les chaînes entre concepts (M1 : Dissipation→Entropy→Inertia→AbsorbingState) et, à venir, par les règles de réécriture TRIZ (13, 10, 24, 23, 25).
- **Points ouverts** : (a) fermeture — nécessaire partout ; (c) précédence — nécessaire, minimal ; (b) loi d'échange — inutile en M2, utile seulement pour les variantes rejetées et les DAG ; (d) L — Gc ne reprend pas le signe convergent / divergent.
- **Critère « axiomatique »** : il ne sera rempli qu'à partir de M1 / TRIZ, pas par M2 seul.
- **Lecture proposée** : garder Gc, à périmètre réduit en M2 (ports + boucle, règle de sobriété), et faire du test TRIZ (§4.1b) la preuve de la non-commutativité avant tout lot M3 complet.

3 sur 4. Workflow ne gagne rien. Lu à la lettre (« chacun »), le critère n'est pas atteint ; lu comme règle de sobriété (`->` seulement quand l'ordre ou la boucle est constitutif), Workflow est le cas négatif attendu. **Décision de Michel.**
