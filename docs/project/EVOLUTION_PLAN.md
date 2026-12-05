# Plan d'évolution — Football Legacy

Document vivant, **mis à jour à la fin de chaque lot**. Il permet de reprendre le travail à tout moment, par un humain ou par une nouvelle session Claude.

## Comment reprendre
1. Lire la section **État courant** ci-dessous.
2. `git fetch && git checkout <branche indiquée>`.
3. Reprendre le premier lot dont le statut n'est pas ✅, à la première case non cochée.
4. À la fin d'un lot :
   - tous les contrôles de la **Définition de terminé** passent ;
   - le statut, les cases et le journal de ce document sont à jour ;
   - un commit conventionnel est créé et poussé.

## État courant
| Clé | Valeur |
|---|---|
| Branche de travail | `fix/continuous-16-main` (basée sur `main`, PR #1 à #11 fusionnées) |
| Dernier lot terminé | Lot 16 |
| Lot en cours | Aucun : plan terminé, en attente de décisions (licence, distribution) |
| Dernière mise à jour | 2026-12-04 |

## Définition de terminé (chaque lot)
- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- `pnpm format:check`, `pnpm -r typecheck`, `pnpm -r lint`, `pnpm -r test`
- `pnpm e2e` quand l'UI est touchée
- `balance-report` = ALL WITHIN TARGETS, et `replay-check` OK quand le moteur est touché
- `tools/gen-contracts.sh` sans diff
- Textes fr/en ajoutés ; docs produit mises à jour
- Bug corrigé ⇒ test de non-régression

## Lots

Légende : ✅ terminé · 🔧 en cours · ⏳ à faire · 🧊 gelé (décision nécessaire)

### Lot 1 — Concurrence et temps de jeu (US-014) · ✅
Rendre la place de titulaire méritée et incertaine.
- [x] Le coach pondère forme récente et confiance selon sa philosophie (résultats immédiats : forme ×0,24 ; formation : confiance ×0,22)
- [x] Les coachs révisent leur jugement sur tous les joueurs après chaque match (pas seulement le personnage)
- [x] Concurrent établi au même poste à la création (confiance du coach 62, forme 58, +1,5 sur les attributs clés)
- [x] Panneau « Ta place dans l'équipe » dans le hub : rang au poste, places de titulaire, concurrent direct
- [x] Mesuré : 2,46 titularisations sur 6 (41 %), 5,8 apparitions sur 6 (cible : 2,1-4,8 titularisations)
- [x] Tests `form_and_coach_trust_decide_the_starting_place` et `new_career_has_an_established_position_rival`

Impact sur l'équilibrage : buts du personnage par saison 1,5 → 1,2 ; note moyenne 6,4 → 6,3. Les métriques de match ne changent pas.

### Lot 2 — Modes de progression du temps (US-012) · ✅
- [x] Commande `advance_until { target: next_match | next_event | season_end }` (un seul élément du journal de commandes, rejouable)
- [x] Arrêt sur tout événement narratif ou sur une nouvelle blessure. `next_match` s'arrête sur l'écran de composition ; les autres cibles jouent les matchs avec les attributs du joueur
- [x] Le plan d'entraînement courant est reconduit
- [x] Boutons « Avancer plus vite » dans le hub ; E2E « jusqu'à la fin de la saison »
- [x] Tests `advance_until_next_match_equals_week_by_week` (3 seeds + replay) et `advance_until_season_end_plays_everything_and_stops_on_events`

Mode « jour par jour » non retenu : le calendrier est hebdomadaire, un découpage en jours n'apporterait aucune décision supplémentaire en V0.x.

### Lot 3 — Petites corrections et confort · ✅
- [x] Récompenses : valeur numérique (`amount`, `decimals`) formatée par l'UI selon la langue (7,58). Champ `value` conservé pour la compatibilité des sauvegardes
- [x] Erreurs de validation du moteur (`invalid_input`) traduites via `create.errors.*`
- [x] Sauvegardes : export JSON (téléchargement), import de fichier, restauration de la copie de secours (commandes `export_save`, `import_save`, `restore_backup`) ; test d'API et E2E export → import
- [x] Remappage des touches dans les paramètres, conservé entre les sessions et transmis aux QTE ; E2E

Limite connue : dans l'application Tauri, le téléchargement passe par le navigateur intégré. Un vrai dialogue « Enregistrer sous » demandera le plugin `dialog` (lot 8).

### Lot 4 — Profondeur narrative (US-021) · ✅
- [x] 18 nouveaux événements dans `game-data/events/youth_life.json` (35 au total), adaptés aux 13-15 ans : crampons ou voyage scolaire, groupe de révision, jeux tard le soir, coéquipier blessé, tournoi de futsal pendant la trêve, arbitrage contesté, entraînement sous la pluie, séance vidéo, encadrement des U9, derby, grands-parents
- [x] 2 nouvelles chaînes : mentor (conseil → séance → départ, avec promesse au journal) ; défaite lourde → prise de parole → reconnaissance du coach
- [x] Événements réagissant au match : défaite lourde (≤ −3), but décisif, carton jaune. Nouvelles conditions `last_match_within`, `goal_difference` et `yellow_cards` ; les anciens événements liés au dernier match ne se déclenchent plus que juste après celui-ci
- [x] Nouvelle métrique dans balance-report : part maximale de carrières où apparaît un même événement ordinaire. Mesuré 0,40 (cible ≤ 0,6) ; 6,6 événements par saison
- [x] Test `match_reactive_events_respect_their_conditions` (60 seeds)

### Lot 5 — Postes défensifs et gardien (US-013) · ✅
- [x] Situations défensives (module `defending.rs`) : attaquant qui fonce sur toi, passe en profondeur, duel aérien, frappe à contrer. Actions : tacle glissé ou debout, temporiser, couper, suivre, dégager, marquer, contrer, fermer l'angle
- [x] Situations de gardien : frappe (plongeon guidé par la lecture de la zone visée), un contre un, centre (capter ou boxer), penalty contre, relance après un arrêt (rapide, longue, calmer)
- [x] Stats issues des événements : tacles, interceptions, duels, arrêts, fautes et cartons, penalties concédés. Nouvelles stats de saison : clean sheets, tacles, interceptions, arrêts (rétrocompatibles)
- [x] Objectifs par poste : clean sheets (gardien, défenseur central), actions défensives (latéral, milieux)
- [x] Rotation des gardiens à la mi-temps chez les jeunes, selon la confiance du coach envers les jeunes
- [x] balance-report par poste (ailier, milieu, défenseur central, gardien) : apparitions 4,6 à 5,9 sur 6, notes de 6,1 à 6,5, de 2,5 à 5,9 interventions par match. ALL WITHIN TARGETS
- [x] Tests : `defenders_and_keepers_get_coherent_interventions`, `a_benched_outfield_character_never_goes_in_goal` (non-régression d'un bug trouvé par le rapport d'équilibrage) ; E2E carrière de gardien

### Lot 6 — Carrière junior : détection et centre de formation (US-017, V0.2) · ✅
- [x] Catégories d'âge : le nom de la compétition suit l'âge (U14, U15, U16…)
- [x] Détection : l'intérêt des recruteurs (≥ 35 en fin de saison) déclenche une invitation, au maximum 3 dans une carrière. Ne pas être détecté reste possible (40 % des carrières détectées en 3 saisons)
- [x] Journée d'essai jouée sous forme d'événement : trois approches, chacune avec son bonus. Évaluation par le moteur (niveau, forme, intérêt des recruteurs, effort, part d'aléa) contre un seuil de 53
- [x] Réponse : admis (signer, ou rester fidèle à son club) ou refusé (rebondir ou douter). Après un refus, une nouvelle invitation reste possible plus tard
- [x] Signature → à la saison suivante, arrivée dans un des 4 centres de formation fictifs (`game-data/clubs/academy_u16.json`) et dans le championnat national U16 (2 × 40 min). Effectifs générés à l'âge du joueur, nouvelles relations, journal
- [x] Données : plusieurs compétitions et fichiers de clubs, validation des clés en double
- [x] Pas de changement de `state_format` : le format d'état n'avait pas besoin d'évoluer, les anciennes sauvegardes restent lisibles
- [x] Mesures (4 saisons, choix aléatoires) : 40 % détectés, 21 % passent un essai, 71 % des essais réussis, 4 % rejoignent un centre
- [x] Tests `joining_an_academy_moves_the_character_to_a_new_league` et `academy_trial_depends_on_the_player`

### Lot 7 — Lisibilité de la progression (US-023) et performance front (US-024) · ✅
- [x] Instantané hebdomadaire dans la carrière (niveau, forme, attributs clés du poste ; 400 points au plus ; champ rétrocompatible)
- [x] Profil : courbe du niveau avec survol (ligne de repère et valeur), évolution des attributs clés depuis le début, table de valeurs en accessibilité
- [x] Phaser chargé à la demande (`@fl/qte/scene`) : bundle initial de 373 ko (114 ko gzip), le chunk Phaser n'est chargé qu'au premier QTE
- [x] Nombres signés et estimations du potentiel formatés selon la langue (+0,7 en français)
- [x] Test `weekly_progress_is_recorded_for_charts`

### Lot 8 — Qualité continue · ✅
- [x] Smoke test natif dans la CI Linux (`native-smoke` : binaire Tauri sous Xvfb, capture d'écran en artefact). Script `tools/smoke-native.sh` corrigé (plus de fonction exportée)
- [x] Couverture Rust mesurée en CI (`cargo llvm-cov`) : 92,9 % des lignes, 93,6 % des fonctions ; seuil bloquant à 85 %
- [x] Actions GitHub `checkout` et `setup-node` passées en v5 (Node 24)
- [x] Reporté puis fait au lot 9 : dialogue « Enregistrer sous » natif dans Tauri pour l'export (plugin `dialog`)

### Lot 8b — Illustrations animées « manga sportif » (demande du 2026-12-04) · ✅
Des scènes animées originales dans l'esprit des mangas de football (lignes de vitesse, encrage, trame, éclats), sur les écrans où le joueur agit ou décide. Aucun personnage, logo ni motif emprunté à une œuvre existante.
- [x] Composant `Illustration` en SVG procédural (aucun fichier image) : lignes de concentration, trame, cadre encré, silhouettes articulées aux couleurs du club (membres plus épais en haut, cheveux en pointes)
- [x] 11 scènes : frappe, dribble, tête, penalty, pressing, tacle, plongeon, relance, célébration, regard, face-à-face
- [x] Intégration : écran titre, bandeau des événements narratifs, avant-match (face-à-face aux couleurs de l'adversaire), situation de match (scène selon la situation, à côté du mini-terrain), résultat d'action (but, arrêt, ballon récupéré…), bilan de saison
- [x] Animations CSS désactivées par « Réduire les animations » ou la préférence système ; jamais bloquantes
- [x] 13 tests Vitest (rendu accessible de chaque scène, identifiants SVG uniques, correspondance situation → scène) ; captures relues ; galerie de développement `/?gallery` ; registre des licences et direction artistique mis à jour

### Lot 9 — Premier contrat et agent (V0.3, début) · ✅
- [x] Domaine `employment` : contrat (club, rôle espoir / rotation / titulaire, durée, salaire brut mensuel fictif, clause de prolongation, temps de jeu promis selon le rôle), offres, tours de négociation, agents ; champs de carrière rétrocompatibles (`serde(default)`, testé)
- [x] 4 agents fictifs (`game-data/agents/agents.json`) : réseau, négociation, réputation, commission, stratégie (prestige, temps de jeu, salaire), validés par `validate-data`
- [x] Événement « Des agents frappent à la porte » (16-17 ans) ; l'agent prestige ne suit que les joueurs de centre de formation, l'agent « salaire » demande l'intérêt des recruteurs ; effet `hire_agent`
- [x] Offres au bilan de saison dès 17 ans : le club actuel (s'il est un centre) puis les clubs atteints par le réseau de l'agent (0 à 3), selon l'évaluation (niveau, forme, saison, confiance du coach) et le seuil du club. Sans offre, le centre prolonge à l'essai ou libère le joueur
- [x] Négociation déterministe en 2 ou 3 tours : le club accepte, contre-propose (dans ses limites cachées) ou met fin aux discussions ; une demande irréaliste coûte un tour de plus ; dernière offre à prendre ou à laisser
- [x] Signature : une seule à la fois (les autres offres sont closes), transfert au début de la saison suivante, confiance du coach plancher selon le rôle promis, promesse de temps de jeu vérifiée en fin de saison, clause de prolongation activée si le joueur est toujours voulu
- [x] Écran « Contrat » (contrat, agent, offres, négociation, historique), bandeau d'offres au bilan de saison, journal ; 17 tests Rust, 1 scénario E2E ; métriques d'équilibrage ajoutées au `balance-report`
- [x] Export de sauvegarde par la boîte de dialogue native « Enregistrer sous » dans l'application desktop (plugin `dialog`, fichier écrit côté Rust, aucune permission de fichiers donnée à l'interface) ; le navigateur garde le téléchargement

Hypothèse prise (à revoir au lot 10) : un joueur libéré reste une saison « à l'essai » dans son club faute de championnat senior amateur ; les divisions arrivent au lot 10.

### Lot 10 — Divisions seniors, montées et descentes, prêts, transferts (V0.3) · ✅
- [x] Pyramide senior fictive : Ligue Pro 1 et Ligue Pro 2 (professionnelles), National amateur ; 18 clubs seniors, effectifs de 18 à 33 ans ; centres de formation et clubs jeunes rattachés à un club senior (`parent`)
- [x] Divisions simulées en arrière-plan chaque semaine avec le même moteur de match (statistiques issues des matchs simulés, testé) ; créées seulement à partir de 17 ans pour ne pas ralentir les débuts de carrière
- [x] Montées et descentes en fin de saison (1 club entre chaque division, validé par `validate-data`), journal si le club du personnage monte ou descend ; zones colorées et autres divisions sur la page Classement
- [x] Passage en seniors à 18 ans : contrat signé avec un centre → équipe première du club parent ; sans contrat → équipe senior du club formateur (ou meilleur club de National) ; résout l'hypothèse du lot 9 sur les joueurs libérés
- [x] Prêts : un jeune pro (21 ans max) qui joue moins de 25 % des minutes se voit proposer une saison de prêt un ou deux niveaux plus bas ; retour automatique ensuite
- [x] Transferts : un joueur sous contrat qui domine attire des clubs plus réputés (via le réseau de l'agent), avec indemnité fictive ; il négocie son contrat comme une offre classique
- [x] Fin de contrat sans renouvellement : joueur libre, qui rebondit en National
- [x] Agents : ils démarchent d'abord les clubs susceptibles de signer le joueur (au lieu des plus prestigieux seulement)
- [x] Croissance physique de fin de saison réservée aux 20 ans et moins ; invitations en centre de formation limitées à 16 ans
- [x] 9 tests Rust (pyramide, montées et descentes, passage en seniors, prêt aller-retour, transfert, joueur libre, rejouabilité), 1 scénario E2E ; métriques seniors dans le `balance-report`

À surveiller (lot 15) : 3,5 buts par match en Ligue Pro 1, dans la cible mais en haut ; un rythme propre aux seniors serait plus réaliste.

### Lot 11 — Monde multi-pays, simulation à 3 niveaux, renouvellement des joueurs (V0.4) · ✅
- [x] Pays : clubs et compétitions portent un code pays ; deux championnats étrangers fictifs (Liga Costa Atlântica au Portugal, Ligue des Deux Rives en Belgique), 12 clubs ; noms portugais et belges ; joueurs majoritairement locaux (tirage sur un flux séparé, ce qui laisse le monde de départ inchangé)
- [x] Simulation à 3 niveaux : détaillé (le match du personnage), standard (les autres matchs de son pays, même moteur), statistique (les pays étrangers : score et buteurs tirés de la force des compositions, statistiques issues de ces buts simulés). Le niveau suit le pays du personnage s'il part à l'étranger
- [x] Montées, descentes, prêts et transferts restent dans un pays ; seuls les agents au réseau étendu (60 et plus) ouvrent les clubs étrangers
- [x] Renouvellement : déclin physique des joueurs de 31 ans et plus, retraites entre 33 et 37 ans, jeunes du centre (17-18 ans) pour compléter les effectifs ; les retraités inconnus du personnage quittent la sauvegarde (taille stable), les autres restent et un coéquipier proche qui se retire apparaît au journal
- [x] Page Classement : championnats étrangers listés avec leur pays
- [x] 6 tests Rust (cohérence du niveau statistique, effet de la force, championnats étrangers joués, départ à l'étranger, agents et étranger, retraites et effectifs), scénario E2E étendu ; section « renouvellement du monde » dans le `balance-report`

### Lot 12 — Sélections nationales et tournois internationaux (V0.5) · ✅
- [x] Données `game-data/international/nations.json` : 10 sélections (pays de la création de personnage), niveau A et U17, sélectionneurs fictifs ; 3 tournois fictifs à élimination directe (8 nations) : Coupe des Nations U17 (chaque saison), Coupe Continentale des Nations (une saison sur deux), Coupe Mondiale des Nations (une saison sur quatre)
- [x] Convocation déterministe selon le niveau, la forme, le club (centre de formation pour les U17 ; division et temps de jeu pour l'équipe A) et le niveau de la sélection ; U17 de 15 à 17 ans, équipe A dès 18 ans
- [x] Fenêtre internationale (semaine 7, sans match de championnat) : match amical joué comme un match de club, avec interventions (niveau détaillé) ; sélections comptées à part (statistiques de club inchangées), effets sur la confiance, la réputation et la progression
- [x] Tournois en fin de saison, au niveau statistique, avec le personnage s'il est convoqué ; tirs au but en cas d'égalité ; historique et journal par tournoi et par tour atteint
- [x] Effectifs des sélections : joueurs fictifs renouvelés chaque saison ; les sélections d'une catégorie d'âge quittée disparaissent du monde (sauvegarde stable)
- [x] Page Joueur : panneau « Sélection nationale » (convocable ou non, sélections jeunes et A, tournois) ; avant-match international ; conditions narratives « dernier match » calculées du côté du personnage (club ou sélection)
- [x] 7 tests Rust, scénario E2E étendu ; section « sélections » dans le `balance-report`

Limites connues : les sélections sont composées de joueurs générés et non des meilleurs joueurs du monde simulé de cette nationalité ; les noms des sélections sont en français dans les deux langues.

### Lot 13 — Rival, médias, sponsors, vie personnelle (V0.6) · ✅
- [x] Rival durable : choisi à la création (même génération, même moitié de terrain, autre club), il suit le personnage de championnat en championnat (rejoint un club de sa compétition) ; face-à-face (victoires, nuls, défaites, buts) tiré des matchs simulés ; 3 événements (comparaison dans la presse, après le duel, respect mutuel) avec un rôle narratif `rival`
- [x] Médias : attention médiatique calculée (réputation, division, sélections, train de vie) ; gros titres issus des événements simulés (triplé, récital, doublé, contre-performance, banc, duel avec le rival, contrat, transfert, convocation, titre, montée, descente, sponsor) ; fil limité à 40 titres ; conférence de presse
- [x] Sponsors fictifs (`game-data/sponsors/sponsors.json`) : offres au bilan selon l'attention, 2 au plus, montant selon l'attention, clause d'image (3 articles négatifs) ou sportive (30 % des matchs)
- [x] Finances et vie personnelle : salaire net de la commission de l'agent, sponsors, train de vie (modeste, confortable, flamboyant) à partir de 18 ans avec effets sur le moral, la fatigue et l'attention ; retour au train de vie modeste en cas de dettes ; événements « quitter le nid » et « première voiture »
- [x] Onglet « Vie » (rival, médias, sponsors, finances) et bandeau des offres de sponsors au bilan
- [x] Correction : les centres de formation ne font plus d'offre aux joueurs de 18 ans et plus (test de non-régression)
- [x] 9 tests Rust + 1 de non-régression, scénario E2E étendu ; section « rival, médias, argent » dans le `balance-report`

### Lot 14 — Vieillissement, changement de poste, retraite, biographie, Hall of Fame (V0.7) · ✅
- [x] Vieillissement du personnage : déclin physique dès 30 ans, puis perte de finesse technique dès 31 ans, atténués par le professionnalisme ; croissance tardive réduite (facteur d'âge 29-31 : 0,08 → 0,04)
- [x] Changement de poste : poste secondaire, poste au niveau proche (4 points) ou poste voisin (10 points) ; ancien poste devenu secondaire, confiance du coach en baisse, journal
- [x] Retraite : possible à chaque bilan dès 30 ans, obligatoire à 40 ans ; nouvelle phase `retired` ; événement « Et après ? » de 33 à 39 ans
- [x] Palmarès enregistré (titres, meilleur buteur ou joueur, montées, tournois) et biographie construite à partir des saisons et des moments marquants simulés (chapitres par club, meilleure saison, chaque moment raconté une fois)
- [x] Score d'héritage et Hall of Fame commun à toutes les sauvegardes (table SQLite, schéma v2 avec migration), alimenté à la retraite ; consultable depuis l'écran titre et l'écran de fin de carrière
- [x] Paramètres de traduction imbriqués (`*_key`) pour les noms de compétitions et de postes dans les textes
- [x] 6 tests Rust de simulation (dont 1 de non-régression), 2 tests de persistance, 1 test d'API, 1 test i18n, 1 scénario E2E et un scénario étendu ; section « carrières complètes » dans le `balance-report`

### Lot 15 — Équilibrage global, son, animations, accessibilité (V0.8) · ✅
- [x] Accessibilité : audit automatique axe-core (WCAG 2.1 A et AA) sur l'écran titre, la création, l'événement, tous les onglets, l'avant-match et le match, en contraste normal et élevé : aucune violation. Corrections : contrastes (texte discret, texte sur les couleurs de club calculé pour atteindre 4,5:1), zones défilantes accessibles au clavier, lien d'évitement, score annoncé aux lecteurs d'écran, zones de montée et descente signalées par une forme et un texte en plus de la couleur
- [x] Options d'affichage : taille du texte (100, 115, 130 %), contraste élevé
- [x] Son : effets générés par Web Audio (aucun fichier audio, donc aucune licence) — sifflets, but pour ou contre, réussite ou échec d'un QTE, événement, fanfare de titre et de fin de carrière ; volume, coupure et test dans les paramètres ; les sons ne font que suivre ce que la vue affiche
- [x] Animations courtes et non bloquantes : apparition des pages, score qui ressort quand il change, nouvelle action dans le fil du match ; toutes coupées par « Réduire les animations » ou la préférence système
- [x] Équilibrage : rapport complet vérifié sur trois graines (42, 7, 99), tout dans les cibles. Seuil d'admission en centre 53 → 54 (taux d'admission recentré autour de 0,70) ; l'arrivée en centre comptée au début de la 5ᵉ saison, puisque les invitations s'arrêtent à 16 ans ; héritage des gardiens rééquilibré (arrêts 0,2 → 0,5, clean sheets 0,8 → 1,5) et nouvelle section « héritage par poste »
- [x] Tests : 2 scénarios E2E d'accessibilité, tests Vitest des couleurs lisibles et des signaux sonores

### Lot 16 — Amélioration continue (audit) · ✅
- [x] Audit complet (tests, équilibrage sur trois graines, benchmark, diagnostic d'une carrière de 13 à 36 ans) ; détail dans [QUALITY_REPORT.md](../quality/QUALITY_REPORT.md) et [BACKLOG.md](BACKLOG.md) (US-041 à US-048)
- [x] Événements d'adolescents limités en âge, étiquette `youth_only` vérifiée par `validate-data`, test de non-régression
- [x] « Fatigue » moins répétitive (délai 3 → 8 semaines) et 5 événements seniors
- [x] Clubs jeunes retirés du monde dès 19 ans
- [x] Seuil de la marque locale 30 → 35 (sponsors dans la cible sur les trois graines)
- [x] Section « narration senior » et taille de sauvegarde dans le `balance-report`

### Après le plan
Les 15 lots du plan sont livrés. Les prochaines étapes (bêta, publication, licence) demandent une décision : voir [OPEN_POINTS.md](OPEN_POINTS.md) (A4 licence, A5 distribution).

## Décisions en attente (bloquantes pour certains lots)
Voir [OPEN_POINTS.md](OPEN_POINTS.md). Hypothèses prises par défaut en attendant :
- A1 (club de départ) : inchangé. Le personnage commence au club le plus modeste.
- A3 (postes) : tous les postes sont jouables depuis le lot 5.

## Journal
| Date | Lot | Résumé | Commit |
|---|---|---|---|
| 2026-12-04 | — | Création du plan | abc208f |
| 2026-12-04 | 1 | Concurrence pour la titularisation, panneau de statut | ee82f34 |
| 2026-12-04 | 2 | Avance rapide (prochain match, événement, fin de saison) | f74082c |
| 2026-12-04 | 3 | Formats localisés, export/import/secours, remappage | 7afa5bf |
| 2026-12-04 | 4 | 18 événements, 2 chaînes, événements liés au match, métrique de répétitivité | 90a51da |
| 2026-12-04 | 5 | Défenseurs et gardiens jouables, stats et objectifs par poste | 4de77c6 |
| 2026-12-04 | 6 | Détection, essai, centres de formation et championnat U16 | 79048d5 |
| 2026-12-04 | 7 | Courbes de progression, Phaser à la demande, formats localisés | 824664e |
| 2026-12-04 | 8 | Smoke natif et couverture (92,9 %) en CI, actions en Node 24 ; CI de la PR #2 entièrement verte | b88fd78 |
| 2026-12-04 | 8b | Illustrations animées originales sur les écrans d'action et de décision | b88fd78 |
| 2026-12-04 | 9 | Premier contrat pro, agents, négociation, « Enregistrer sous » natif | 5b9f717 |
| 2026-12-04 | 10 | Divisions seniors, montées et descentes, prêts, transferts | 652a24f |
| 2026-12-04 | 11 | Pays étrangers, simulation à 3 niveaux, retraites et jeunes | f14d1df |
| 2026-12-04 | 12 | Sélections nationales, fenêtre internationale, tournois | 4c11b7e |
| 2026-12-04 | 13 | Rival, médias, sponsors, finances et vie personnelle | ee07d4b |
| 2026-12-04 | 14 | Vieillissement, changement de poste, retraite, biographie, Hall of Fame | add5b1d |
| 2026-12-04 | 15 | Accessibilité vérifiée (axe), son procédural, animations, équilibrage sur trois graines | 2631c14 |
| 2026-12-04 | 16 | Audit continu : événements adaptés à l'âge, narration senior, clubs jeunes retirés | 93d3341 |
