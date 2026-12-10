# Interventions et QTE

```mermaid
sequenceDiagram
    participant M as Moteur Rust
    participant UI as React
    participant Q as Phaser (packages/qte)
    M->>UI: Intervention (situation, tags, choix, pertinence?)
    UI->>M: match_choose(action)
    alt action avec QTE
        M->>UI: QteSpec (type, difficulté, fenêtre, durée, séquence…)
        UI->>Q: mountQte(spec)
        Q-->>UI: QteInput (mesure brute : erreur ms, zone+offset, touches, puissance)
        UI->>M: match_submit_qte(input)
    end
    M->>M: qualité = f(mesure, spec) puis résolution
    M->>UI: InterventionResult + suite du match
```

## Situations (6) et choix
| Situation | Choix (QTE) |
|---|---|
| Ballon à 25 m | Frapper (frappe), Passe en profondeur (passe), Dribbler (dribble), Conserver (contrôle) |
| Occasion dans la surface | Reprise en une touche (contact), Contrôle puis placer (frappe placée), Remise (auto), Dribbler (dribble) |
| Contre-attaque | Dribbler (dribble), Profondeur (passe), Frapper (frappe), Conserver (contrôle) |
| Centre | Tête (contact), Reprise (contact), Laisser filer |
| Penalty | Tirer (penalty : le gardien lit une visée figée) |
| Pressing | Presser (timing), Garder sa position |

Les **tags** (défenseur qui arrive, coéquipier qui appelle, gardien avancé, angle fermé, mauvais pied, fatigue, fin de match, score…) modifient la pertinence tactique de chaque choix.

## Situations défensives et de gardien (lot 5)
| Situation | Choix (QTE) |
|---|---|
| Attaquant qui fonce | Tacle debout (tacle), Tacle glissé (tacle, faute si tardif), Temporiser |
| Passe en profondeur | Couper (interception), Suivre l'attaquant |
| Duel aérien | Dégager de la tête (duel aérien), Marquer l'attaquant |
| Frappe à contrer | Contrer (timing), Fermer l'angle |
| Frappe au but (gardien) | Plonger (arrêt), Rester au centre |
| Un contre un | Sortir (sortie), Plonger (arrêt) |
| Centre (gardien) | Capter (timing), Boxer (timing) |
| Penalty contre | Plonger (arrêt, deviner) |
| Relance | Rapide (relance à la main), Longue (relance au pied), Calmer le jeu |

## Cadence : 10 QTE par match complet (FOO-5)
Module `crates/simulation/src/cadence.rs`, paramètre `intervention.qte_per_90` (10) dans `game-data/balancing/default.json`.

- **Cible** : 10 QTE pour 90 minutes sur le terrain, environ une toutes les 9 minutes. Elle est calculée quand le personnage entre en jeu (coup d'envoi ou remplacement) à partir du temps restant : 2 × 35 min → 8, 2 × 40 min → 9, entrée à la 60e d'un match de 90 min → 3, entrée dans les 4 dernières minutes → 0. Des prolongations (120 min) donneraient 13.
- **Fenêtres** : la cible est découpée en fenêtres égales. Les déclencheurs naturels (dernier tiers, pressing, défense, penalty, tir du personnage) restent aléatoires, mais seulement tant que le quota cumulé est ouvert (pas plus de QTE que de fenêtres commencées). Chaque fenêtre a une échéance tirée entre 50 % et 75 % de sa durée (entre 15 % et 50 % pour la dernière fenêtre), sur un flux RNG dédié (`qte-cadence`) : les matchs sans personnage ne changent pas.
- **Opportunité planifiée** : si l'échéance passe sans QTE, la possession suivante crée une situation cohérente avec le poste et la possession. Ballon à l'équipe : relance pour le gardien, centre ou frappe à 25 m pour un défenseur central, contre-attaque ou frappe pour un latéral, tables offensives planifiées (moins d'occasions franches que les déclencheurs naturels) pour les ailiers et attaquants, table des déclencheurs naturels pour les milieux (Cm, Dm). Ballon à l'adversaire : pressing pour les attaquants, tables défensives pour les autres, situations de gardien pour le gardien. Dans le dernier quart d’un match à un but d’écart, le score change la pondération des situations (voir plus bas).
- **Choix sans QTE** (conserver, temporiser, garder sa position…) : ils ne comptent pas. L'opportunité est replanifiée 3 possessions plus tard (1 en fin de match). En mode automatique, après un refus, le personnage choisit une action avec QTE.
- **Enchaînements** (dribble réussi → occasion, penalty obtenu, relance après un arrêt) : ils peuvent utiliser la fenêtre suivante par avance, pas au-delà. Sans crédit, le penalty est tiré par le meilleur tireur parmi les coéquipiers : le personnage ne tire jamais un penalty sans QTE.
- **Présence** : aucune intervention hors du temps de jeu (banc, sortie, carton rouge). `max_per_match` (24) est un garde-fou sur les seuls QTE ; les choix sans QTE ont un garde-fou distinct, plus large (3 × `max_per_match`). Après une sortie ou un carton rouge, la cible affichée est ramenée au nombre de QTE joués.
- Un vrai tir peut utiliser au plus la fenêtre suivante. Sans crédit, un coéquipier prend le tir ; le joueur ne reçoit pas de tir simulé en son nom. La qualité de l’occasion, déjà tirée par le moteur, sert de base si le joueur tente le tir ; son geste reste déterminant.
- Le QTE planifié attend la deuxième moitié de sa fenêtre pour laisser la priorité aux occasions naturelles. Dans la dernière fenêtre, le QTE planifié peut être proposé plus tôt pour garder le temps d’une nouvelle occasion après un refus.
- Dans le dernier quart d’un match à un but d’écart, le score change la pondération des situations planifiées, pas leur nombre : plus d’occasions directes quand on est mené, et plus de situations pour protéger la surface quand on mène.
- L'écran de match affiche « QTE joués : joués/cible ».

Limites : le moteur n'a ni prolongations ni blessures en cours de match ; la règle « cible proportionnelle au temps restant à l'entrée » les couvrira. Un joueur humain qui refuse systématiquement les actions avec QTE en fin de match peut finir sous la cible : c'est son choix. Le niveau d'implication (faible, normal, élevé) ne change plus la cible, seulement la part de déclencheurs naturels.

## Les 16 QTE
Timing, direction, séquence et puissance, puis les 3 gestes d'attaque contextualisés (frappe, contact, penalty), sont décrits ci-dessous (section « Gestes contextualisés (FOO-6) »). Les 3 gestes du joueur de champ (dribble, passe, contrôle) le sont dans la section « Gestes du joueur de champ (FOO-7) », et les 6 gestes défensifs et de gardien (tacle, interception, duel aérien, arrêt, sortie, relance) dans la section « QTE gestuels défensifs et de gardien (FOO-8) ».

| Type | Mesure envoyée | Qualité calculée par le moteur |
|---|---|---|
| Timing | erreur signée en ms | 1 − 0,15·e/f dans la fenêtre f, puis décroissance |
| Direction | zone 0-5 + écart au centre 0-1 | (1 − écart)^1,2 ; zone vs plongeon du gardien. Conservé pour les anciennes sauvegardes et le contrat ; plus aucune action ne le propose depuis FOO-8 (le plongeon du gardien est le geste d'arrêt, `Save`) |
| Séquence | correctes / total / durée | ratio, ×0,6 si hors délai |
| Puissance | puissance 0-1 | écart à la cible vs tolérance |
| Frappe (FOO-6) | point visé dans le but (x, y en unités de but, hors cadre possible) + puissance 0-1 | dosage vs cible ; l'excès de puissance fait monter le ballon (1,6 hauteur de but par unité) ; hors cadre ⇒ tir non cadré ; placement (distance au centre) ⇒ ×0,8 à ×1,2 |
| Contact (FOO-6) | erreur de contact signée en ms + côté visé 0-1 | timing ; trop tôt ⇒ le ballon s'élève (0,18 hauteur/fenêtre), trop tard ⇒ il fuit vers l'extérieur (0,12 largeur/fenêtre) ; une tête vise bas, une reprise à mi-hauteur |
| Penalty (FOO-6) | point visé + puissance + durée d'immobilité du viseur (ms), mesurée jusqu'au début de la charge | comme la frappe ; si le viseur est resté figé plus de `700 + 900·(1 − gardien)` ms, le gardien plonge du bon côté (désactivé en mode sans contrainte de temps) |

### Gestes contextualisés (FOO-6)
- **Frappe** (Frapper, Contrôle puis placer) : viseur qui dérive dans et autour du but, puis jauge de puissance à maintenir/relâcher. La frappe placée demande moins de puissance (0,42-0,60) et un viseur plus stable ; la frappe de loin plus de puissance (0,64-0,82).
- **Contact** (Reprise, Tête) : le ballon arrive d'un centre ; on choisit le côté (gauche/droite, ou position du pointeur) et on frappe quand il entre dans le cercle de contact.
- **Penalty** : visée libre (nervosité légère), dosage, et duel psychologique : une visée figée trop longtemps est lue par le gardien.
- Le moteur décide tout (cadrage, zone, lecture du gardien, résultat). Le frontend n'envoie que les mesures brutes.
- La simulation automatique et l'exécution automatique gardent la résolution précédente (équilibrage inchangé).
- Les E2E jouent la frappe, le contact et le penalty à la souris et au clavier, et vérifient les mesures envoyées. Le penalty est préparé sur un match déterministe avec le vrai moteur. Manette et tactile : non testés sur appareil réel.
- Limite connue : la trajectoire et la réaction du gardien après la résolution ne sont pas encore animées (seul le départ du ballon vers le point visé l'est).

## Gestes du joueur de champ (FOO-7)
Trois familles gestuelles remplacent la séquence de flèches du dribble et la jauge abstraite de la passe, et donnent un geste à « Conserver ». Le moteur génère un **indice** (`GestureCue`) que l'interface met en scène ; l'interface ne renvoie que des mesures brutes, exprimées en temps moteur (le mode sans contrainte de temps ralentit la scène ×2,5 sans changer la mesure).

| Famille | Action | Ce qu'il faut lire | Mesure envoyée | Lecture du moteur |
|---|---|---|---|---|
| **Dribble** | Dribbler | le défenseur s'engage d'un côté à `commit_ms` | côté choisi (−1/0/1) + temps de réaction (ms, négatif = deviné) | côté opposé : qualité selon la réaction (fenêtre ≈ 350 ms) ; deviné trop tôt : 0,2 à 0,55 ; même côté ou immobile : **échec imposé** (ballon perdu) ; côté du pied faible : ×0,88 |
| **Passe** | Passe en profondeur | course du coéquipier (départ, vitesse), position et rayon de l'intercepteur | point visé sur la course + puissance + instant de lâcher | point visé vs position du coéquipier à l'arrivée du ballon (temps de vol `1100 − 700·puissance` ms) ; dosage vs puissance idéale (trop appuyée : ×0,85) ; balle molle (< 0,7) dans le rayon de l'intercepteur : **interception imposée** ; pied faible : tolérances ×0,8 |
| **Contrôle** | Conserver | hauteur et vitesse du ballon, instant d'arrivée, côté du presseur | erreur de contact (ms) + amorti 0-1 (durée d'appui) + orientation (−1/0/1) | timing du contact ; amorti vs idéal `0,2 + 0,45·vitesse + 0,3·hauteur` ; orienté vers le presseur ×0,55, protéger ×0,85 ; pied faible : tolérances ×0,8 |

Variantes : **zone** (dans la surface, le défenseur attend 250 ms de plus ; l'intercepteur couvre 0,03 de plus, et 0,02 de moins en contre-attaque ou en espace ouvert ; en contre-attaque le ballon du contrôle est plus rapide de 0,1), **pression** (défenseur qui arrive : il s'engage 200 ms plus tôt et presse toujours au contrôle ; la pression élargit le rayon de l'intercepteur jusqu'à 0,06), **coéquipier** (tag « coéquipier qui appelle » ou « ligne haute » : il court plus vite de 0,06), **pied** (pied faible du joueur ou tag « mauvais pied »). Ce que l'interface dessine vient de l'indice, jamais d'une règle recopiée : tolérance effective de la zone de dosage (déjà réduite au pied faible), seuil de passe appuyée, durée de montée de la jauge de passe (`charge_ms`), temps de vol (`flight_fast_ms`, `flight_slow_ms`), durée d'amorti complet (`cushion_full_ms`), côté du pied faible. La scène n'affiche aucun verdict : le résultat vient du moteur. Les zones de danger sont hachurées et les côtés du pied faible sont marqués par un triangle plein, pour ne pas reposer sur la seule couleur. La scène continue de s'animer après le geste (horloge d'affichage distincte de celle des mesures), y compris au ralenti. Les mesures hors bornes (`reaction_ms` ou `error_ms` au-delà de ±600 000 ms) sont refusées. Une passe perdue produit un événement `Interception`. Un QTE gestuel sans indice cohérent se termine en `auto`.

Les indices sont tirés du flux aléatoire du match : même graine et mêmes commandes, même QTE.

La simulation automatique et « laisser mon joueur exécuter » ne passent pas par ces mesures : leur résolution est inchangée, et ils n'émettent pas l'événement `Interception` de la passe interceptée (réservé au geste joué), si bien que les sauvegardes et le rapport d'équilibrage ne bougent pas. Les mesures de dribble et de contrôle au-delà de ±600 000 ms (mode sans contrainte de temps) sont ramenées à la borne, jamais refusées.

## QTE gestuels défensifs et de gardien (FOO-8)
Le moteur tire un **indice** (`QteSpec.defence`, type `DefenceCue`) avec le RNG du match ; l'UI le met en scène et renvoie des **mesures brutes** en temps moteur (le mode sans contrainte de temps ne fait que ralentir la scène ×2,5). Le moteur (`crates/simulation/src/defensive_qte.rs`) en tire une qualité et, si le geste l'a rendu inévitable, un **verdict imposé** : faute ou échec. Une bonne exécution n'est jamais une réussite garantie : `defending.rs` tire toujours les dés avec la qualité, les compétences et l'adversaire. Fenêtre `f` = `window_ms` (ms), tolérance spatiale `f/1000`.

| Geste | Ce que le joueur lit | Mesure envoyée | Faute imposée | Échec imposé |
|---|---|---|---|---|
| **Tacle** | l'attaquant pousse son ballon d'un côté ; il s'éloigne du pied à `exposed_ms` | erreur signée (ms) + côté du tacle | trop tôt (< −2f) : à travers l'homme ; glissé tardif (> 2f) : par derrière | mauvais côté ; debout tardif (> 3f) ; aucun engagement (≥ 900 ms) |
| **Interception** | la passe part à `pass_ms`, croise la ligne du défenseur à `cross_ms` | position sur la ligne au croisement + instant du premier mouvement | — | parti avant la passe (le passeur change de côté) ; hors de portée (> 2 × allonge) |
| **Duel aérien** | point de chute, attaquant, départ (`start`), ballon à hauteur de tête (ligne verte) exactement à `peak_ms` | position au saut + erreur de saut signée | saut tôt (< −f) collé à l'attaquant | saut tardif (> 3f) ; loin du point de chute |
| **Arrêt** | élan du tireur, puis trajectoire du ballon vers le point visé | point de plongeon (unités de but) + départ du plongeon / frappe | — | plongeon trop tard pour arriver ; parti avant la frappe hors penalty ; trop loin |
| **Sortie** | l'attaquant approche ; touche longue à `touch_ms` ; angle vers les poteaux ; ligne ballon → centre du but | position brute du gardien (`keeper_x`) + erreur de sortie ; le moteur calcule l'angle fermé (`attacker_x × depth`) et l'atteignabilité | sortie tardive (> 3f) : penalty | sortie trop tôt (lob, contournement) ; premier poteau ouvert ; jamais sorti |
| **Relance** | trois partenaires, distance, marquage | cible choisie + puissance | — | partenaire marqué ; ballon trop court |

## Résolution
`indice = 0,45·compétence + 0,33·exécution + 0,22·pertinence − défense adverse − fatigue − pression`.
Pour un tir : `P(but) = xG × (0,35 + 1,25·q) × (0,6 + 0,8·compétence) × gardien × pertinence`, plafonnée à 0,85 (0,93 au penalty).
- Un QTE parfait ne garantit pas le but (test : < 90 %).
- Un QTE raté n'est pas forcément catastrophique : faute obtenue, corner, simple perte de balle…
- Des enchaînements naturels : dribble réussi → occasion dans la surface ; pressing réussi → contre-attaque ; dribble fauté dans la surface → penalty.

Qualité : courbes partagées (1 au geste parfait, 0,85 au bord de la tolérance, puis décroissance) sur le temps et la distance ; l'arrêt mesure en mètres réels (but 7,32 × 2,44 m) avec une allonge qui diminue si le plongeon part tard. Les positions impossibles à atteindre (vitesse de l'indice), les mesures non finies et les durées hors de ±600 000 ms sont refusées (`Err`). L'aide « position idéale » de la sortie est décidée par le moteur (`assist` dans l'indice).

Résolution (`defending.rs`) : faute imposée → faute comptée, carton éventuel, penalty si dans la surface (sortie fautive : toujours penalty) ; échec imposé → le duel est perdu ou la relance interceptée, sans tirage ; un gardien battu n'est jamais crédité d'un arrêt. Un tir montré au joueur (indice d'arrêt) est cadré : l'issue est un arrêt ou un but, jamais « à côté » ; seul un tir non montré (sortie battue) peut finir à côté. Sans verdict, la formule existante s'applique ; pour le plongeon, l'arrêt vaut `(0,2 + 0,72·q) × (0,6 + 0,6·compétence)` et la zone de frappe est celle montrée au joueur.

« Laisser mon joueur exécuter » joue l'indice montré : le gardien plonge comme le gardien automatique contre le tir affiché (même zone, même cadrage), avec la qualité d'une exécution automatique. La simulation automatique (`auto_resolve`, sans indice) ne passe pas par ces gestes : le `balance-report` n'est pas modifié.

Fin de l'action : le résultat (`InterventionResult.finish`) renvoie l'indice joué, le verdict, le point d'arrivée du ballon et la position du geste ; l'UI les met en scène (`defence-outcome.ts`) : balle récupérée = ballon aux pieds du défenseur, arrêt = gardien sur le ballon, but = ballon au point visé et gardien battu, faute = coup de sifflet.
Le remappage des touches existe dans le code (`KeyMap`) ; l'écran de remappage est au backlog (US-015).

## Accessibilité
Clavier (Espace/Entrée, flèches, ZQSD, WASD), souris et tactile (le pointeur vise, l'appui maintenu dose, le relâchement frappe), manette (A + croix), assistance (fenêtres ×1,4), mode sans contrainte de temps, « laisser mon joueur exécuter », résolution automatique de tous les QTE (paramètre), réduction des animations. Les délais dépassés résolvent l'action : aucun blocage possible, même une charge maintenue. Pour les QTE classiques et les gestes de tir (frappe, contact, penalty), `deadlineMs` est l'unique source des échéances et des barres de temps ; le dribble, la passe et le contrôle gardent leurs propres échéances (`duration_ms` de l'indice) et leurs propres barres, et les gestes défensifs et de gardien ont leur propre scène. Un relâchement hors du canvas termine la charge. Pour la frappe et le penalty, la réduction des animations ne modifie pas la mesure. Le QTE directionnel (plus proposé, voir plus haut) réduisait la dérive du viseur.

## Lisibilité (FOO-30)
Les QTE se lisent sans dépendre de la couleur du club ni de la perception des couleurs (WCAG 1.4.1 et 1.4.11, contraste non textuel ≥ 3:1).

- **Palette partagée** : `packages/qte/src/palette.ts` (`qtePalette(accent, { highContrast })`). Elle est purement visuelle et ne touche à aucune mesure.
- **Curseur** : craie (`#f1efe6`) avec un contour sombre de 2 px. La couleur du club n'apparaît qu'en liseré autour du curseur.
- **Zone cible** : opaque (`#4f8f6a`), encadrée de craie (2 px, 3 px en contraste élevé), avec un cran au début et à la fin et deux repères hors de la barre pour l'instant idéal. La zone se reconnaît à sa forme.
- **Retour à l'appui** : le curseur se fige, un trait marque sa position et un libellé « Tôt », « Tard » ou « Parfait » s'affiche (`qte.feedback.*`). Il est aussi annoncé aux lecteurs d'écran. « Parfait » signifie « dans la zone dessinée ». La mesure brute envoyée au moteur (`error_ms`) est inchangée.
- **Marques du joueur** : `palette.mark` vaut la couleur du club si elle atteint 3:1 sur les deux bandes de pelouse, la craie sinon.
- **Garantie testée** : `palette.test.ts` vérifie les ratios ≥ 3:1 (curseur/zone, curseur/pelouse, zone/pelouse, bordure, marques) pour toutes les couleurs de `game-data` (clubs et sélections), en mode normal et en contraste élevé. `timing-view.test.ts` contient la capture de référence (formes dessinées) du QTE timing.

### Adopter la palette dans une scène QTE
1. Construire la palette une fois : `this.palette = qtePalette(opts.accent, { highContrast: opts.highContrast })`.
2. Remplacer `this.accent` par `palette.mark` pour les marques du joueur (viseur, jauge, joueur contrôlé), et par `cursorShapes(x, y, palette)` pour tout curseur qui traverse une zone.
3. Remplacer les zones `fillStyle(GOOD, 0.35)` par une zone opaque `palette.zoneFill`, encadrée par `palette.zoneBorder` et crantée (`palette.notch`, `palette.notchLength`), comme dans `timingLayout`.
4. Ne jamais porter une information par la seule couleur (`GOOD`/`BAD`) : ajouter une forme, un trait ou un libellé localisé.
5. Ajouter la scène à `palette.test.ts` si elle introduit une nouvelle couleur de fond ou de zone.
