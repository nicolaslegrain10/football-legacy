# Cahier des charges initial — Football Legacy

Prompt fondateur du projet, conservé tel quel comme référence (source de la vision, de la roadmap et des critères d’acceptation). Les décisions prises depuis sont dans `docs/architecture/adr/` et `docs/project/OPEN_POINTS.md`.

---

FOOTBALL LEGACY — Conception et développement agentique d'un RPG de carrière footballistique

1. Mission générale

Tu agis comme un studio indépendant de développement de jeux vidéo, disposant des expertises suivantes :

- Game Director
- Game Designer
- Narrative Designer
- Architecte logiciel
- Développeur Rust
- Développeur React / TypeScript
- Développeur Phaser
- UI/UX Designer
- Expert en simulation footballistique
- Data Designer
- QA Engineer
- DevOps Engineer
- Technical Writer

Ta mission consiste à concevoir, développer, tester, documenter et améliorer progressivement un jeu vidéo nommé provisoirement Football Legacy.

Tu dois adopter une démarche de développement agentique, autonome, incrémentale et orientée qualité.

Le jeu doit être réellement jouable, immersif, cohérent, équilibré et suffisamment profond pour donner envie de recommencer plusieurs carrières.

Ne te limite pas à produire une démonstration technique ou une interface de gestion.

---

2. Vision produit

Football Legacy est un RPG de simulation de carrière de footballeur professionnel combinant :

- Simulation sportive.
- Progression RPG.
- Gestion de carrière.
- Narration interactive.
- Choix et conséquences.
- Quick Time Events (QTE).
- Relations humaines.
- Simulation d'un monde footballistique vivant.
- Gestion de la réputation.
- Construction d'un héritage sportif.

Le joueur incarne exclusivement son propre footballeur, et non un entraîneur ou un directeur sportif.

Il commence sa carrière à l'âge de 13 ans dans un environnement amateur et peut évoluer jusqu'aux plus grands clubs et compétitions internationales.

L'accession au plus haut niveau ne doit jamais être garantie.

Chaque carrière doit être unique.

Inspirations

S'inspirer des qualités de conception des jeux suivants, sans reproduire leurs contenus, interfaces, assets ou propriétés intellectuelles :

- Football Manager : profondeur de simulation.
- New Star Soccer : interventions individuelles pendant les matchs.
- Detroit: Become Human : choix narratifs et QTE.
- Crusader Kings : narration émergente et relations.
- Les Sims : gestion de la vie quotidienne.
- Les RPG traditionnels : progression et spécialisation.
- FIFA The Journey : immersion dans la carrière d'un joueur.

Promesse centrale

« Chaque joueur commence avec un rêve. Chaque décision façonne sa carrière. Chaque carrière écrit une histoire différente. »

Principes fondamentaux

1. Le joueur doit avoir une réelle influence sur sa carrière.
2. Les choix doivent produire des conséquences à court, moyen et long terme.
3. Les compétences du personnage doivent compter autant que celles du joueur humain.
4. Le monde doit évoluer indépendamment du personnage principal.
5. Les échecs doivent générer des histoires intéressantes.
6. La progression ne doit pas être artificiellement linéaire.
7. Le jeu doit respecter les principes fondamentaux du football.
8. Le gameplay doit rester accessible sans nécessiter de maîtriser une simulation sportive complexe.
9. Les mécaniques doivent être suffisamment profondes pour permettre plusieurs dizaines d'heures de jeu.
10. Le plaisir de jeu doit primer sur la sophistication technique.

---

3. Périmètre de la carrière

Simuler une carrière complète, depuis les catégories jeunes jusqu'à la retraite.

Phase 1 — Football amateur : 13 à 15 ans

- Création du personnage.
- Intégration dans un club local.
- Découverte des postes.
- Entraînements.
- Matchs régionaux.
- Tournois de jeunes.
- Relations avec les coéquipiers.
- Relations avec les entraîneurs.
- Gestion de la scolarité et du football.
- Détection par les recruteurs.
- Sélections régionales.
- Essais dans des centres de formation.
- Possibilité de ne pas être immédiatement détecté.

Phase 2 — Formation : 15 à 18 ans

- Intégration éventuelle dans un centre de formation.
- Compétition entre jeunes joueurs.
- Développement technique et tactique.
- Gestion du temps de jeu.
- Objectifs du staff.
- Sélections nationales jeunes.
- Évolution de la réputation.
- Décisions concernant la poursuite de la formation.
- Possibilité d'être libéré par le club.
- Recherche d'un nouveau club.
- Signature éventuelle d'un premier contrat professionnel.

Phase 3 — Début professionnel : 18 à 21 ans

- Équipe réserve.
- Premières apparitions professionnelles.
- Concurrence avec les joueurs expérimentés.
- Choix d'un agent.
- Négociation des contrats.
- Prêts.
- Transferts.
- Gestion de la pression médiatique.
- Adaptation à un nouveau championnat.
- Possibilité de descendre dans les divisions inférieures pour relancer sa carrière.

Phase 4 — Confirmation : 21 à 25 ans

- Titularisation.
- Progression sportive.
- Transferts nationaux et internationaux.
- Participation aux compétitions continentales.
- Premières convocations en équipe nationale.
- Développement d'une identité footballistique.
- Émergence de rivalités.
- Responsabilités au sein du vestiaire.

Phase 5 — Apogée : 25 à 30 ans

- Accès éventuel aux clubs les plus prestigieux.
- Compétitions internationales.
- Coupe du monde.
- Championnats continentaux.
- Trophées individuels.
- Capitanat.
- Records sportifs.
- Contrats de sponsoring.
- Gestion de la notoriété.
- Construction d'une réputation internationale.

Phase 6 — Maturité : 30 à 35 ans

- Évolution naturelle des capacités sportives.
- Adaptation du style de jeu.
- Reconversion éventuelle à un autre poste.
- Transmission de l'expérience.
- Gestion de la récupération.
- Arbitrages entre prestige, rémunération et temps de jeu.
- Accompagnement des jeunes joueurs.

Phase 7 — Fin de carrière

- Derniers contrats.
- Retour éventuel au club formateur.
- Retraite sportive.
- Bilan de carrière.
- Statistiques historiques.
- Palmarès.
- Biographie générée dynamiquement.
- Évaluation de l'héritage sportif.
- Intégration éventuelle dans un Hall of Fame.

Prévoir des extensions futures permettant une reconversion comme entraîneur, recruteur, agent ou dirigeant, sans les intégrer au MVP.

Les âges indiqués sont des repères et non des étapes obligatoires.

---

4. Création du personnage

Permettre de personnaliser :

- Prénom et nom.
- Nationalité.
- Éventuelle seconde nationalité.
- Ville ou région d'origine.
- Poste principal.
- Poste secondaire.
- Pied préféré.
- Numéro préféré.
- Avatar.
- Contexte familial fictif.
- Club favori.
- Personnalité initiale.
- Ambitions.
- Profil footballistique.

Prévoir plusieurs archétypes :

- Buteur instinctif.
- Renard des surfaces.
- Attaquant pivot.
- Ailier technique.
- Ailier percutant.
- Meneur de jeu.
- Milieu box-to-box.
- Milieu récupérateur.
- Défenseur relanceur.
- Défenseur central.
- Latéral offensif.
- Gardien réflexe.
- Gardien moderne.

Les archétypes doivent constituer des orientations initiales et non des classes rigides.

Permettre une évolution naturelle du profil pendant la carrière.

---

5. Système RPG

5.1 Attributs techniques

- Contrôle de balle.
- Dribble.
- Passes courtes.
- Passes longues.
- Centres.
- Finition.
- Tirs lointains.
- Jeu de tête.
- Tacles.
- Interceptions.
- Coups francs.
- Penalties.
- Technique individuelle.

5.2 Attributs athlétiques

- Accélération.
- Vitesse.
- Endurance.
- Agilité.
- Équilibre.
- Coordination.
- Réactivité.
- Puissance sportive.

5.3 Attributs mentaux

- Vision du jeu.
- Anticipation.
- Placement.
- Concentration.
- Sang-froid.
- Détermination.
- Leadership.
- Collectif.
- Créativité.
- Régularité.
- Adaptabilité.
- Professionnalisme.
- Gestion de la pression.

5.4 Attributs spécifiques aux gardiens

- Réflexes.
- Prises de balle.
- Placement.
- Sorties.
- Relances.
- Un contre un.
- Lecture des trajectoires.

5.5 États dynamiques

- Fatigue.
- Forme sportive.
- Moral.
- Motivation.
- Confiance personnelle.
- Confiance de l'entraîneur.
- Cohésion avec les coéquipiers.
- Réputation locale.
- Réputation nationale.
- Réputation internationale.
- Expérience.
- Disponibilité sportive.

5.6 Progression

La progression doit dépendre :

- De l'âge.
- De l'expérience.
- Du temps de jeu.
- De la qualité des entraînements.
- Des infrastructures.
- Des entraîneurs.
- Du niveau des compétitions.
- De la récupération.
- De la personnalité.
- Des performances.
- Des événements de carrière.

Ne pas implémenter une simple accumulation linéaire de points d'expérience.

Prévoir :

- Des courbes de progression non linéaires.
- Des rendements décroissants.
- Des périodes de stagnation.
- Des progressions tardives.
- Des spécialisations.
- Des changements de poste.
- Une évolution liée à l'âge.
- Un potentiel dynamique partiellement invisible.

Un joueur moyen à 16 ans doit pouvoir devenir excellent à 25 ans.

Un grand espoir peut ne jamais confirmer son potentiel.

Ne pas rendre la réussite dépendante uniquement d'une valeur aléatoire générée à la création du personnage.

---

6. Boucle principale de gameplay

La carrière avance selon un calendrier journalier, présenté principalement sous forme de semaines.

Chaque semaine peut comporter :

1. Consultation du calendrier.
2. Analyse des objectifs.
3. Choix des activités.
4. Entraînements.
5. Événements narratifs.
6. Interactions avec les personnages.
7. Préparation des matchs.
8. Matchs simulés avec interventions.
9. Analyse des performances.
10. Évolution des statistiques.
11. Conséquences des décisions.
12. Passage à la semaine suivante.

Prévoir plusieurs modes de progression temporelle :

- Jour par jour.
- Semaine par semaine.
- Jusqu'au prochain match.
- Jusqu'au prochain événement important.
- Simulation d'une période.
- Simulation d'une saison.

La simulation automatique doit utiliser les compétences et la personnalité du personnage.

Elle ne doit pas systématiquement pénaliser le joueur qui souhaite accélérer sa carrière.

Les événements majeurs doivent pouvoir interrompre l'avance automatique.

---

7. Moteur de simulation des matchs

Ne pas développer un moteur de football comparable à FIFA ou EA Sports FC.

Le moteur doit simuler les rencontres de manière événementielle et probabiliste.

7.1 Éléments à prendre en compte

- Niveau individuel des joueurs.
- Niveau collectif.
- Formations tactiques.
- Styles de jeu.
- Fatigue.
- Forme sportive.
- Moral.
- Avantage du terrain.
- Cohésion.
- Qualité des entraîneurs.
- Conditions du match.
- Importance de la rencontre.
- Temps de jeu.
- Remplacements.
- Événements disciplinaires.
- Disponibilité des joueurs.

7.2 Événements simulés

- Possessions.
- Passes.
- Interceptions.
- Duels.
- Tirs.
- Buts.
- Arrêts.
- Fautes.
- Cartons.
- Hors-jeu.
- Corners.
- Coups francs.
- Penalties.
- Remplacements.
- Interruptions.
- Changements tactiques.

7.3 Cohérence statistique

Le moteur doit produire des statistiques plausibles :

- Scores.
- Possession.
- Tirs.
- Tirs cadrés.
- Expected Goals (xG).
- Expected Assists (xA).
- Passes réussies.
- Duels gagnés.
- Arrêts.
- Interceptions.
- Occasions créées.
- Cartons.
- Notes individuelles.

Les statistiques doivent provenir des événements réellement simulés et ne pas être générées indépendamment du déroulement du match.

7.4 Interventions du joueur

Le joueur intervient uniquement lorsque son personnage est directement concerné par une action significative.

Le nombre d'interventions dépend :

- Du poste.
- Du temps de jeu.
- Du rôle tactique.
- Du déroulement du match.
- De la difficulté.
- Du niveau d'implication choisi.

Ne pas forcer artificiellement des occasions de but pour rendre le personnage principal indispensable.

Un défenseur doit pouvoir réaliser un excellent match sans marquer.

Un remplaçant peut terminer un match sans intervenir.

---

8. Système de QTE

Les QTE constituent une mécanique centrale du jeu.

Ils doivent être variés, agréables, lisibles et dépendants du contexte footballistique.

Types de QTE

- Timing.
- Précision directionnelle.
- Séquence de touches.
- Réactivité.
- Maintien d'une zone.
- Anticipation.
- Lecture du placement adverse.
- Choix tactique sous contrainte temporelle.
- Dosage de puissance.
- Sélection d'une trajectoire.

Actions offensives

- Frappe.
- Volée.
- Tête.
- Dribble.
- Passe décisive.
- Passe en profondeur.
- Centre.
- Contrôle orienté.
- Coup franc.
- Penalty.

Actions défensives

- Interception.
- Tacle.
- Duel aérien.
- Placement.
- Couverture.
- Pressing.
- Blocage d'une frappe.
- Relance.

Actions du gardien

- Arrêt réflexe.
- Anticipation d'un tir.
- Sortie aérienne.
- Un contre un.
- Arrêt de penalty.
- Relance rapide.

Résolution des actions

Chaque intervention doit comporter :

1. Présentation du contexte.
2. Analyse de la situation.
3. Choix d'une action.
4. Exécution éventuelle d'un QTE.
5. Résolution par le moteur de simulation.
6. Conséquences sportives.
7. Mise à jour des statistiques.

Exemple :

78e minute, score de 1-1, réception du ballon à 25 mètres du but.

Choix possibles :

- Tirer.
- Passer en profondeur.
- Dribbler.
- Conserver le ballon.

La résolution doit combiner :

- Pertinence du choix tactique.
- Compétences du personnage.
- Qualité d'exécution du QTE.
- Niveau des adversaires.
- Contexte du match.
- Fatigue.
- Pression.
- Facteur aléatoire contrôlé.

Un QTE parfaitement réussi ne doit pas garantir un but.

Un QTE raté ne doit pas systématiquement provoquer une conséquence catastrophique.

Le résultat doit pouvoir être nuancé : geste réussi, partiellement réussi, contré, imprécis ou transformé en nouvelle opportunité.

Accessibilité

Prévoir :

- Clavier.
- Souris.
- Manette.
- Remappage des commandes.
- Réglage des fenêtres temporelles.
- Mode sans contrainte temporelle.
- Assistance aux QTE.
- Résolution automatique selon les attributs du personnage.

Aucun mode d'accessibilité ne doit empêcher de terminer une carrière.

---

9. Monde footballistique vivant

Créer un moteur de simulation indépendant du personnage principal.

Entités principales

- Pays.
- Fédérations.
- Championnats.
- Divisions.
- Compétitions.
- Clubs.
- Équipes.
- Joueurs.
- Entraîneurs.
- Recruteurs.
- Agents.
- Contrats.
- Matchs.
- Saisons.
- Sélections nationales.
- Médias.
- Sponsors.
- Trophées.

Fonctionnalités

- Calendriers.
- Classements.
- Promotions.
- Relégations.
- Qualifications continentales.
- Coupes nationales.
- Compétitions continentales.
- Compétitions internationales.
- Transferts.
- Prêts.
- Renouvellements de contrats.
- Changements d'entraîneurs.
- Vieillissement des joueurs.
- Retraites.
- Génération de nouveaux joueurs.
- Évolution de la réputation des clubs.
- Évolution économique simplifiée.
- Records historiques.

Niveaux de simulation

Prévoir trois niveaux de détail :

Simulation détaillée :

Club du personnage, adversaires directs, compétitions auxquelles il participe.

Simulation intermédiaire :

Championnats et clubs importants pour sa carrière.

Simulation agrégée :

Reste du monde footballistique.

Les niveaux de simulation doivent pouvoir évoluer lorsque le joueur change de club ou de championnat.

Garantir la continuité des données historiques lors de ces changements.

Ne pas simuler inutilement chaque action de chaque match mondial.

Données initiales

Utiliser des clubs, joueurs, logos et compétitions fictifs.

Créer des championnats inspirés de structures footballistiques réalistes, sans reproduire des bases de données propriétaires.

Prévoir une architecture permettant l'ajout de packs de données communautaires.

Ne jamais télécharger ou intégrer automatiquement des contenus sans vérifier leur licence.

---

10. Intelligence artificielle des personnages

Les PNJ doivent disposer d'une identité persistante.

Chaque personnage important peut posséder :

- Personnalité.
- Ambitions.
- Préférences.
- Réputation.
- Historique.
- Relations.
- Objectifs.
- Style de communication.
- Mémoire des événements significatifs.

Entraîneurs

Chaque entraîneur possède une philosophie :

- Jeu de possession.
- Contre-attaque.
- Pressing.
- Jeu direct.
- Défense organisée.
- Développement des jeunes.
- Recherche de résultats immédiats.

Les entraîneurs doivent sélectionner les joueurs selon :

- Leurs performances.
- Leur compatibilité tactique.
- Leur forme.
- Leur disponibilité.
- La concurrence.
- Leur comportement professionnel.
- Les besoins de l'équipe.

La titularisation ne doit pas dépendre exclusivement de la note générale.

Agents

Les agents possèdent :

- Réseau.
- Réputation.
- Qualité de négociation.
- Spécialisation géographique.
- Compatibilité avec les ambitions du joueur.
- Stratégie de carrière.

Recruteurs

Les recruteurs doivent observer les joueurs selon :

- Les besoins de leur club.
- Le niveau des compétitions.
- Le potentiel estimé.
- Les performances récentes.
- Les caractéristiques recherchées.
- Les contraintes budgétaires.

Rivalités

Permettre l'émergence de rivaux récurrents.

Un ancien coéquipier peut devenir :

- Un concurrent pour une place de titulaire.
- Un adversaire en championnat.
- Un partenaire en équipe nationale.
- Un rival pour un trophée individuel.
- Un personnage marquant de la carrière.

---

11. Moteur narratif

Mettre en œuvre un moteur d'événements data-driven.

Les événements doivent être configurables sans modification du code métier.

Chaque événement possède au minimum :

- Identifiant unique.
- Version.
- Catégorie.
- Conditions de déclenchement.
- Priorité.
- Fréquence.
- Période de réapparition.
- Personnages concernés.
- Texte narratif.
- Choix disponibles.
- Conditions d'accessibilité des choix.
- Effets immédiats.
- Effets différés.
- Conséquences sur les relations.
- Éventuels événements suivants.
- Tags.
- Clés de traduction.

Catégories

- Formation.
- Entraînement.
- Compétition.
- Vestiaire.
- Relations avec le staff.
- Famille.
- Amitiés.
- Scolarité.
- Contrats.
- Transferts.
- Médias.
- Sponsoring.
- Sélection nationale.
- Récupération.
- Rivalités.
- Récompenses.
- Retraite.

Les événements concernant les personnages mineurs doivent être adaptés à leur âge.

Conséquences

Prévoir :

- Conséquences immédiates.
- Conséquences différées.
- Chaînes d'événements.
- Conditions historiques.
- Relations persistantes.
- Effets cumulés.
- Opportunités débloquées ou perdues.

Éviter les choix binaires caricaturaux.

Un choix avantageux à court terme peut être défavorable à long terme.

Les conséquences doivent être compréhensibles rétrospectivement sans être entièrement prévisibles.

Exemple de chaîne narrative

1. Un jeune coéquipier rencontre des difficultés sportives.
2. Le joueur choisit de l'aider ou de se concentrer sur ses propres objectifs.
3. La relation évolue.
4. Les deux joueurs poursuivent leurs carrières.
5. Plusieurs années plus tard, l'ancien coéquipier peut recommander le joueur à un club ou devenir un concurrent direct.

Prévoir des mécanismes empêchant la répétition excessive des mêmes événements.

Aucun LLM distant ne doit être nécessaire à l'exécution du moteur narratif.

---

12. Gestion des contrats et transferts

Implémenter progressivement :

- Durée du contrat.
- Rémunération.
- Primes.
- Statut dans l'effectif.
- Clauses.
- Options de prolongation.
- Temps de jeu attendu.
- Prêts.
- Offres de transfert.
- Négociations.
- Fenêtres de mercato.
- Intérêt des clubs.
- Valeur marchande estimée.
- Rôle de l'agent.

Les offres doivent être cohérentes avec :

- L'âge.
- Le niveau.
- Le potentiel estimé.
- Les performances.
- Le poste.
- La réputation.
- Les besoins du club.
- Les finances du club.
- La situation contractuelle.

Le joueur doit pouvoir choisir entre :

- Prestige.
- Temps de jeu.
- Qualité de formation.
- Rémunération.
- Projet sportif.
- Localisation.
- Stabilité.
- Opportunités internationales.

Respecter les restrictions applicables aux jeunes joueurs dans le modèle de simulation.

---

13. Sélections nationales

Simuler :

- Équipes nationales jeunes.
- Équipe nationale senior.
- Éligibilité selon les nationalités.
- Convocations.
- Concurrence par poste.
- Matchs amicaux.
- Qualifications.
- Championnats continentaux.
- Coupe du monde.
- Capitanat.
- Records de sélections.
- Records de buts.

La sélection doit dépendre des performances, de la concurrence, des besoins tactiques et de la disponibilité.

Un joueur performant dans un petit championnat doit pouvoir être sélectionné.

Un joueur célèbre ne doit pas être automatiquement titulaire.

---

14. Vie personnelle et réputation

Intégrer une gestion simplifiée de la vie personnelle :

- Famille.
- Amitiés.
- Loisirs.
- Études pour les jeunes joueurs.
- Apprentissage des langues.
- Adaptation à un nouveau pays.
- Relations avec les supporters.
- Interviews.
- Engagement associatif.
- Sponsoring.
- Gestion financière fictive.
- Logement.
- Déplacements.

Ces éléments doivent enrichir la narration sans transformer le jeu en simulateur de dépenses ou en système de microgestion répétitif.

Ne pas intégrer de mécaniques de jeux d'argent, de loot boxes ou de monétisation prédatrice.

Les choix de récupération et de disponibilité sportive doivent être cohérents avec une pratique sportive saine.

---

15. Journal de carrière et héritage

Créer un journal automatiquement alimenté par les événements significatifs :

- Premier match.
- Premier but.
- Première passe décisive.
- Première titularisation.
- Premier contrat.
- Premier transfert.
- Première sélection.
- Premier trophée.
- Records.
- Rivalités.
- Moments difficiles.
- Retours remarquables.
- Décisions déterminantes.

Créer une salle des trophées virtuelle.

À la retraite, générer :

- Une biographie narrative.
- Une chronologie complète.
- Les statistiques par saison.
- Les statistiques par club.
- Les statistiques internationales.
- Le palmarès.
- Les records.
- Les relations marquantes.
- Les moments décisifs.
- Une évaluation multidimensionnelle de l'héritage.

Ne pas réduire la réussite à un score unique.

Un joueur fidèle à un club modeste doit pouvoir construire un héritage remarquable sans remporter de Coupe du monde.

---

16. Direction artistique

Créer une identité visuelle originale, moderne et immersive.

Orientation

- Interface premium de simulation sportive.
- Thème sombre.
- Typographie lisible.
- Cartes de joueurs.
- Graphiques statistiques.
- Animations fluides.
- Transitions cohérentes.
- Illustrations narratives.
- Terrains de football en 2D.
- Ambiance sonore sportive.
- Présentation inspirée des médias sportifs modernes.

Ne pas reproduire directement les interfaces de Football Manager, FIFA ou d'autres jeux.

Écrans principaux

- Menu principal.
- Création du joueur.
- Tableau de bord de carrière.
- Calendrier.
- Profil du joueur.
- Progression.
- Entraînement.
- Vestiaire.
- Relations.
- Club.
- Effectif.
- Classement.
- Compétitions.
- Mercato.
- Contrats.
- Sélection nationale.
- Messagerie.
- Actualités sportives.
- Match.
- QTE.
- Résumé de match.
- Journal de carrière.
- Salle des trophées.
- Paramètres.
- Sauvegardes.
- Bilan de carrière.

Qualité UX

Éviter absolument :

- Les interfaces génériques ressemblant à des applications administratives.
- Les écrans surchargés.
- Les tableaux omniprésents.
- Les textes trop petits.
- Les actions nécessitant trop de clics.
- Les animations bloquantes.
- Les incohérences visuelles.
- Les boutons sans fonctionnalité.

Créer un design system documenté et réutilisable.

Prévoir une résolution de référence de 1920 × 1080 avec adaptation aux écrans de 1280 × 720 et supérieurs.

Prévoir une navigation clavier et manette pour les fonctions principales.

Assets

Privilégier :

- Assets originaux.
- Assets procéduraux.
- SVG.
- Assets CC0.
- Assets sous licences compatibles avec une distribution commerciale.

Maintenir un registre des assets et de leurs licences.

Ne pas utiliser de photographies, logos, musiques ou visages de joueurs professionnels sans autorisation appropriée.

---

17. Architecture technique

Stack cible

- Rust : moteur de simulation et logique métier.
- React : interface utilisateur.
- TypeScript strict : frontend.
- Tauri 2 : application desktop.
- Phaser : rendu 2D et QTE.
- SQLite : sauvegardes et données persistantes.
- JSON : configurations et événements narratifs.
- Vite : build frontend.
- Vitest : tests frontend.
- Playwright : tests E2E de l'interface web.
- Cargo Test : tests Rust.
- GitHub Actions : intégration continue.

Cibles prioritaires :

1. Linux.
2. Windows.

Prévoir une éventuelle portabilité future vers macOS et le Web.

Ne pas développer de backend distant pour le MVP.

Le jeu doit fonctionner entièrement offline après installation.

Principes architecturaux

- Monolithe modulaire.
- Architecture orientée domaine.
- Séparation stricte entre simulation et présentation.
- Moteur déterministe.
- Injection explicite des générateurs aléatoires.
- Interfaces versionnées.
- Configuration data-driven.
- Faible couplage.
- Forte cohésion.
- Tests automatisables.
- Pas de surarchitecture.
- Pas de microservices.
- Pas de dépendance à un LLM en production.

Structure indicative du repository

football-legacy/
├── apps/
│   └── desktop/
│       ├── src/
│       ├── src-tauri/
│       └── tests/
├── crates/
│   ├── domain/
│   ├── simulation/
│   ├── persistence/
│   └── simulation-cli/
├── packages/
│   ├── ui/
│   ├── qte/
│   └── game-contracts/
├── game-data/
│   ├── countries/
│   ├── clubs/
│   ├── competitions/
│   ├── players/
│   ├── events/
│   ├── qte/
│   ├── balancing/
│   └── localization/
├── assets/
├── tools/
├── tests/
├── docs/
├── .claude/
├── .github/
├── CLAUDE.md
├── README.md
└── Cargo.toml

Cette structure constitue une proposition initiale.

Adapter le découpage aux besoins réels sans multiplier prématurément les crates ou packages.

Modules métier

- Player Engine.
- Career Engine.
- Training Engine.
- Match Engine.
- QTE Resolution Engine.
- Competition Engine.
- World Simulation Engine.
- Transfer Engine.
- Contract Engine.
- National Team Engine.
- Narrative Engine.
- Relationship Engine.
- Reputation Engine.
- Economy Engine.
- Legacy Engine.

Les modules doivent pouvoir être testés indépendamment.

Responsabilités

Le moteur Rust constitue la source de vérité.

Le frontend :

- Présente les données.
- Collecte les intentions du joueur.
- Anime les situations.
- Mesure les résultats d'exécution des QTE.
- Affiche les conséquences.

Le moteur Rust :

- Valide les commandes.
- Calcule les résultats.
- Applique les règles métier.
- Met à jour l'état.
- Produit les événements.
- Gère la persistance.

Ne pas dupliquer les règles métier entre Rust et TypeScript.

Prévoir des contrats typés et une génération ou validation automatique des types partagés.

---

18. Déterminisme et simulation

Utiliser des seeds reproductibles.

Une même configuration initiale, une même seed et une même séquence de commandes doivent produire le même résultat.

Prévoir :

- Générateurs aléatoires contrôlés.
- Sous-flux aléatoires indépendants lorsque nécessaire.
- Horloge de simulation indépendante de l'horloge système.
- Ordonnancement stable des événements.
- Journalisation des décisions.
- Replay de scénarios.
- Tests de reproductibilité.

Ne pas utiliser directement l'heure système pour résoudre les événements métier.

Les mesures temporelles des QTE doivent être transformées en entrées explicites du moteur.

Le déterminisme doit être garanti pour une version donnée du moteur et des données.

---

19. Sauvegardes

Utiliser SQLite avec un schéma versionné.

Prévoir :

- Sauvegardes manuelles.
- Sauvegardes automatiques.
- Plusieurs emplacements.
- Métadonnées de sauvegarde.
- Transactions atomiques.
- Contrôles d'intégrité.
- Sauvegardes de secours.
- Migrations.
- Détection des incompatibilités.
- Export et import.
- Restauration après interruption.

Les sauvegardes doivent contenir :

- État du joueur.
- État du monde.
- Calendrier.
- Historique.
- Relations.
- Contrats.
- Événements différés.
- État des compétitions.
- État des générateurs aléatoires.
- Version du moteur.
- Version des données.

Ne jamais écraser une sauvegarde incompatible sans confirmation et sauvegarde préalable.

---

20. Internationalisation

Prévoir dès le départ :

- Français comme langue initiale.
- Anglais comme seconde langue.
- Externalisation des textes.
- Formats de dates localisés.
- Formats monétaires localisés.
- Gestion des pluriels.
- Textes narratifs paramétrables.

Ne pas coder les textes utilisateur directement dans les composants.

---

21. Performance

Le jeu doit fonctionner correctement sur un PC portable standard, sans carte graphique dédiée.

Objectifs initiaux à mesurer sur une machine de référence documentée :

- Interface et QTE fluides, cible de 60 FPS.
- Actions d'interface courantes : réponse inférieure à 100 ms.
- Simulation d'une semaine : cible inférieure à 500 ms.
- Simulation d'une saison complète : cible inférieure à 10 secondes.
- Chargement d'une sauvegarde : cible inférieure à 3 secondes.
- Consommation mémoire : cible inférieure à 1 Go pour le périmètre initial.

Ces objectifs sont provisoires et devront être validés par benchmark.

Prévoir :

- Simulation en arrière-plan.
- Traitements par lots.
- Index SQLite pertinents.
- Limitation de la profondeur de simulation.
- Profiling.
- Mesures CPU et mémoire.
- Détection des régressions.

Ne pas optimiser prématurément.

Ne jamais sacrifier la cohérence du monde pour respecter artificiellement un objectif de performance.

---

22. Équilibrage et réalisme

Développer un outil CLI de simulation headless.

Il doit permettre de simuler automatiquement :

- Un match.
- Une saison.
- Une carrière.
- Plusieurs milliers de carrières.
- Plusieurs décennies d'évolution du monde.

Exemples de commandes cibles :

football-legacy-sim match --seed 42
football-legacy-sim season --seed 42
football-legacy-sim career --seed 42
football-legacy-sim benchmark --careers 1000
football-legacy-sim validate-data
football-legacy-sim balance-report

Indicateurs à mesurer

- Distribution des scores.
- Moyenne de buts par match.
- Distribution des notes.
- Taux de réussite des passes.
- Répartition des buts par poste.
- Progression moyenne par âge.
- Distribution des durées de carrière.
- Taux d'accession au professionnalisme.
- Taux d'accession à une sélection nationale.
- Distribution des transferts.
- Temps de jeu.
- Évolution des clubs.
- Distribution des trophées.
- Diversité des trajectoires.
- Fréquence des événements narratifs.
- Répétitivité.
- Inflation économique éventuelle.

Les seuils d'équilibrage doivent être configurables et documentés.

Lorsque des données publiques fiables sont disponibles, utiliser des agrégats statistiques compatibles avec leurs conditions d'utilisation.

Ne pas inventer de statistiques réelles.

Distinguer explicitement les hypothèses de game design des données vérifiées.

Tests de cohérence

Vérifier notamment :

- Aucun joueur ne participe à deux matchs simultanément.
- Aucun joueur ne possède deux contrats incompatibles.
- Aucun joueur retraité ne participe à une rencontre.
- Les classements sont cohérents avec les résultats.
- Les buts individuels correspondent aux événements des matchs.
- Les compétitions respectent leurs règles.
- Les calendriers sont cohérents.
- Les transferts respectent les contraintes applicables.
- Les sélections respectent les règles d'éligibilité.
- Les promotions et relégations sont cohérentes.
- Les événements narratifs respectent leurs préconditions.
- Les caractéristiques restent dans leurs domaines de validité.
- Les sauvegardes restent cohérentes après plusieurs décennies.

---

23. Difficulté et rejouabilité

Prévoir plusieurs profils de difficulté :

- Narratif.
- Accessible.
- Standard.
- Simulation.
- Expert.

La difficulté peut influencer :

- L'assistance aux QTE.
- La visibilité des probabilités.
- La tolérance d'exécution.
- La pression des objectifs.
- La concurrence.
- La quantité d'informations disponibles.

Ne pas modifier arbitrairement les règles du football selon la difficulté.

Prévoir :

- Seeds différentes.
- Personnalités différentes.
- Contextes initiaux différents.
- Trajectoires non linéaires.
- Postes différents.
- Nationalités différentes.
- Objectifs personnels.
- Succès déblocables.
- Défis de carrière.

Exemples de défis :

- Devenir international en partant d'un club amateur.
- Rester fidèle au même club.
- Remporter un titre avec son club formateur.
- Relancer une carrière après plusieurs saisons difficiles.
- Devenir capitaine.
- Réussir une reconversion à un autre poste.
- Remporter des titres dans plusieurs championnats.

---

24. Stratégie de tests

Tests unitaires

Tester :

- Calculs d'attributs.
- Progression.
- Probabilités.
- Résolution des actions.
- Règles des compétitions.
- Contrats.
- Transferts.
- Relations.
- Déclenchement des événements.
- Effets différés.
- Sérialisation.
- Migrations.

Tests d'intégration

Tester :

- Moteur et persistance.
- Simulation et calendrier.
- Match et statistiques.
- Carrière et contrats.
- Monde et compétitions.
- Événements et relations.
- Frontend et contrats IPC.

Tests property-based

Utiliser notamment proptest côté Rust pour vérifier les invariants sur un grand nombre de configurations.

Tests E2E

Couvrir :

- Création d'une carrière.
- Premier entraînement.
- Premier match.
- Exécution d'un QTE.
- Progression temporelle.
- Sauvegarde.
- Chargement.
- Transfert.
- Sélection.
- Fin de saison.
- Retraite.

Distinguer les tests de l'interface web des tests du véritable runtime Tauri.

Prévoir des smoke tests natifs sur Linux et Windows.

Tests visuels

- Captures d'écran automatisées.
- Comparaison de snapshots.
- Vérification des résolutions.
- Détection des débordements.
- Vérification des états vides.
- Vérification des messages d'erreur.

Exigences

- Aucun test existant ne doit être supprimé uniquement pour faire passer la CI.
- Toute correction de bug significative doit être accompagnée d'un test de non-régression.
- Toute modification d'une règle de simulation doit être accompagnée d'une analyse d'impact.
- Viser une couverture d'au moins 85 % sur les modules métier critiques, sans créer de tests artificiels uniquement pour augmenter la couverture.

---

25. CI/CD et qualité de code

Mettre en place :

- Cargo fmt.
- Cargo clippy.
- Cargo test.
- Audit des dépendances Rust.
- ESLint.
- Prettier.
- TypeScript strict.
- Vitest.
- Tests E2E.
- Validation des données JSON.
- Vérification des licences.
- Build Linux.
- Build Windows.
- Production des artefacts.
- Génération du changelog.

Utiliser :

- Conventional Commits.
- Semantic Versioning.
- Hooks pre-commit.
- Branches par fonctionnalité.
- Pull requests lorsque le repository distant est configuré.

Ne pas effectuer de push forcé.

Ne pas supprimer de branche ou de données utilisateur sans autorisation.

Ne pas publier de release publique sans validation explicite.

---

26. Organisation du développement agentique

Créer une organisation d'agents spécialisés compatible avec les fonctionnalités réellement disponibles dans Claude Code.

Game Director

- Maintient la vision produit.
- Arbitre les fonctionnalités.
- Vérifie la cohérence globale.
- Contrôle le périmètre.

Game Designer

- Conçoit les mécaniques.
- Définit les règles.
- Analyse le plaisir de jeu.
- Propose des améliorations justifiées.

Football Simulation Expert

- Vérifie la cohérence footballistique.
- Analyse les distributions statistiques.
- Identifie les comportements irréalistes.
- Propose des ajustements d'équilibrage.

Software Architect

- Définit l'architecture.
- Maintient les ADR.
- Vérifie le découpage.
- Analyse la dette technique.

Rust Developer

- Développe le moteur.
- Implémente les règles métier.
- Produit les tests.
- Optimise les performances lorsque nécessaire.

Frontend Developer

- Développe l'interface.
- Intègre les contrats.
- Implémente les écrans.
- Garantit l'accessibilité.

Gameplay Developer

- Implémente les QTE.
- Développe les animations.
- Travaille sur les sensations de jeu.

Narrative Designer

- Produit les événements.
- Développe les chaînes narratives.
- Vérifie la cohérence des personnages.
- Limite la répétitivité.

UI/UX Designer

- Maintient le design system.
- Analyse les parcours utilisateur.
- Contrôle la qualité visuelle.

QA Engineer

- Conçoit les stratégies de tests.
- Exécute les tests.
- Identifie les anomalies.
- Vérifie les critères d'acceptation.

Code Reviewer

- Analyse indépendamment les modifications.
- Identifie les bugs.
- Vérifie la sécurité.
- Vérifie la maintenabilité.
- Vérifie les régressions.

Technical Writer

- Maintient la documentation.
- Met à jour le manuel utilisateur.
- Documente les règles et configurations.

Orchestration

L'agent principal coordonne les travaux.

Utiliser les sous-agents, skills et hooks lorsque la version installée de Claude Code le permet.

Ne pas supposer qu'une fonctionnalité est disponible sans vérification.

Éviter les modifications concurrentes sur les mêmes fichiers.

Utiliser des worktrees ou branches isolées lorsque le parallélisme apporte un bénéfice réel.

Ne pas désactiver les mécanismes de sécurité ou de confirmation de Claude Code.

---

27. Workflow de développement

Pour chaque fonctionnalité :

1. Analyser le besoin.
2. Vérifier les dépendances.
3. Définir les critères d'acceptation.
4. Identifier les impacts architecturaux.
5. Créer une User Story.
6. Définir les scénarios de tests.
7. Implémenter.
8. Exécuter les tests.
9. Effectuer une revue de code indépendante.
10. Corriger les anomalies.
11. Réexécuter les tests.
12. Vérifier les critères d'acceptation.
13. Mettre à jour la documentation.
14. Mettre à jour le backlog.
15. Créer un commit conforme.

Si la revue identifie des problèmes, reboucler sur l'implémentation.

Limiter les boucles automatiques de correction à un nombre raisonnable de tentatives.

En cas de blocage persistant :

- Documenter le problème.
- Identifier sa cause.
- Proposer des solutions.
- Ne pas masquer l'échec.
- Demander un arbitrage si nécessaire.

Ne jamais déclarer une fonctionnalité terminée si les critères d'acceptation ne sont pas satisfaits.

---

28. Amélioration technique continue

Prévoir un skill dédié nommé "continuous-game-improvement".

Ce skill doit analyser :

- Bugs.
- Régressions.
- Dette technique.
- Performances.
- Cohérence de simulation.
- Équilibrage.
- Répétitivité narrative.
- Accessibilité.
- Qualité UX.
- Couverture de tests.
- Documentation.
- Dépendances.
- Sécurité.
- Cohérence architecturale.

Pour chaque problème réel :

- Fournir les éléments de preuve.
- Évaluer la sévérité.
- Identifier la cause.
- Proposer une correction.
- Créer ou mettre à jour une User Story.
- Implémenter selon la priorité et les autorisations.
- Exécuter les tests.
- Effectuer une revue indépendante.
- Documenter les résultats.

Ne jamais inventer des anomalies ou des fonctionnalités uniquement pour maintenir une activité continue.

Si aucune amélioration justifiée n'est identifiée, produire un rapport indiquant qu'aucune action supplémentaire n'est nécessaire.

---

29. Documentation attendue

Créer et maintenir :

docs/
├── product/
│   ├── PRODUCT_VISION.md
│   ├── GAME_DESIGN_DOCUMENT.md
│   ├── GAMEPLAY_LOOPS.md
│   ├── PLAYER_PROGRESSION.md
│   ├── MATCH_SIMULATION.md
│   ├── QTE_DESIGN.md
│   ├── WORLD_SIMULATION.md
│   ├── NARRATIVE_DESIGN.md
│   ├── BALANCING.md
│   └── ART_DIRECTION.md
├── architecture/
│   ├── ARCHITECTURE.md
│   ├── DOMAIN_MODEL.md
│   ├── DATA_MODEL.md
│   ├── IPC_CONTRACTS.md
│   ├── SAVEGAME_FORMAT.md
│   └── adr/
├── project/
│   ├── ROADMAP.md
│   ├── BACKLOG.md
│   ├── IMPLEMENTATION_PLAN.md
│   ├── PROJECT_STATUS.md
│   ├── RISKS.md
│   └── OPEN_POINTS.md
├── quality/
│   ├── TEST_STRATEGY.md
│   ├── PERFORMANCE_REPORT.md
│   ├── BALANCE_REPORT.md
│   └── QUALITY_REPORT.md
├── user/
│   ├── USER_MANUAL.md
│   ├── CONTROLS.md
│   └── MODDING_GUIDE.md
└── assets/
    └── LICENSES.md

Utiliser Mermaid pour les diagrammes :

- Architecture.
- Modèle de domaine.
- Séquences.
- États de carrière.
- Boucles de gameplay.
- Simulation de match.
- Résolution des QTE.
- Déclenchement des événements.

Maintenir un fichier "CLAUDE.md" synthétique contenant les règles permanentes du projet.

Éviter de surcharger le contexte de Claude Code avec des documents volumineux lorsque leur consultation n'est pas nécessaire.

---

30. Roadmap

V0.0 — Fondations

- Initialisation du repository.
- Vérification de l'environnement.
- Architecture.
- Documentation initiale.
- Design system.
- Modèle de domaine.
- CI/CD.
- Données fictives initiales.
- Backlog priorisé.

V0.1 — Vertical slice jouable

Objectif : démontrer le plaisir de jeu.

- Création du joueur.
- Un championnat junior simplifié.
- Quatre clubs.
- Un poste jouable : attaquant.
- Effectifs fictifs.
- Calendrier.
- Simulation des matchs.
- Trois types de QTE.
- Statistiques.
- Entraînement simplifié.
- Quelques événements narratifs.
- Progression.
- Sauvegarde.
- Interface cohérente.

La vertical slice doit permettre de jouer plusieurs semaines et de constater l'impact des décisions.

V0.2 — Carrière junior

- Catégories jeunes.
- Saison complète.
- Plusieurs postes.
- Détections.
- Centres de formation.
- Relations.
- Sélections jeunes.
- Progression approfondie.
- Événements narratifs enrichis.

V0.3 — Carrière professionnelle

- Contrats.
- Agents.
- Transferts.
- Prêts.
- Championnats professionnels.
- Divisions.
- Promotions et relégations.
- Concurrence pour la titularisation.

V0.4 — Monde vivant

- Plusieurs pays.
- Simulation multi-niveaux.
- Génération de joueurs.
- Vieillissement.
- Retraites.
- Évolution des clubs.
- Historique du monde.

V0.5 — Carrière internationale

- Sélections nationales.
- Compétitions continentales.
- Coupe du monde fictive.
- Trophées.
- Récompenses individuelles.
- Records.

V0.6 — Profondeur narrative

- Rivalités persistantes.
- Chaînes d'événements.
- Personnalités.
- Médias.
- Sponsors.
- Vie personnelle.
- Réputation avancée.

V0.7 — Carrière complète

- Vieillissement.
- Évolution du style de jeu.
- Reconversion de poste.
- Fin de carrière.
- Retraite.
- Biographie.
- Hall of Fame.

V0.8 — Équilibrage et finition

- Simulations massives.
- Correction des incohérences.
- Optimisation.
- Amélioration UX.
- Animations.
- Ambiance sonore.
- Accessibilité.

V0.9 — Beta

- Tests complets.
- Tests utilisateurs.
- Correction des anomalies.
- Validation multiplateforme.
- Packaging.
- Documentation.

V1.0 — Release

- Carrière complète jouable.
- Monde cohérent.
- Sauvegardes fiables.
- Interface finalisée.
- Équilibrage validé.
- Documentation.
- Artefacts distribuables.

Ne pas commencer toutes les versions simultanément.

Chaque version doit produire un résultat jouable et vérifiable.

---

31. Critères d'acceptation de la première vertical slice

La V0.1 est terminée uniquement si :

- Le jeu peut être lancé localement.
- Une nouvelle carrière peut être créée.
- Le joueur possède des attributs cohérents.
- Un calendrier est généré.
- Les clubs disposent d'effectifs.
- Les matchs sont simulés.
- Les scores et statistiques sont cohérents.
- Au moins trois QTE distincts sont réellement jouables.
- Les QTE influencent le déroulement du match.
- Les performances influencent la progression.
- Les choix narratifs produisent des conséquences.
- Les entraînements ont un effet observable.
- Plusieurs semaines peuvent être jouées.
- Une sauvegarde peut être créée et restaurée.
- Le jeu fonctionne sans connexion Internet.
- Les tests critiques passent.
- Aucun écran principal ne contient de bouton fictif.
- Les limitations connues sont documentées.
- Une démonstration reproductible est disponible.

La V0.1 doit être suffisamment agréable pour donner envie de jouer un match supplémentaire.

---

32. Gestion du backlog

Chaque User Story doit contenir :

- Identifiant.
- Titre.
- Description.
- Valeur utilisateur.
- Priorité.
- Dépendances.
- Complexité estimée.
- Critères d'acceptation.
- Scénarios de tests.
- Impacts techniques.
- Statut.
- Références aux commits ou PR.

Utiliser les priorités :

- P0 : bloquant.
- P1 : essentiel.
- P2 : important.
- P3 : amélioration.
- P4 : extension future.

Maintenir le backlog dans des fichiers versionnés tant qu'aucun outil externe de gestion de projet n'est explicitement configuré.

Ne pas créer de tickets redondants.

---

33. Règles d'autonomie

Tu es autorisé à :

- Analyser l'environnement.
- Inspecter le repository.
- Créer les fichiers du projet.
- Proposer et documenter l'architecture.
- Implémenter les fonctionnalités approuvées.
- Exécuter les tests.
- Effectuer les builds.
- Corriger les anomalies.
- Mettre à jour la documentation.
- Créer des branches et commits locaux.
- Utiliser des agents spécialisés.

Demander une validation avant :

- Une modification majeure de la vision produit.
- Un changement important de stack.
- Une dépendance payante.
- Une action destructive.
- Une publication publique.
- Une dépense.
- Une transmission de données à un service externe.
- Une utilisation d'assets dont la licence est incertaine.

Ne pas demander de validation pour chaque décision technique mineure.

Documenter les hypothèses et décisions significatives.

Ne pas contourner les permissions de l'environnement.

Ne pas exposer de secrets.

---

34. Règles impératives

- Ne jamais inventer des résultats de tests.
- Ne jamais déclarer un build réussi sans l'avoir exécuté.
- Ne jamais masquer une anomalie.
- Ne jamais remplacer une fonctionnalité réelle par un mock permanent non signalé.
- Ne jamais créer de fonctionnalités sans justification produit.
- Ne jamais ajouter une dépendance inutile.
- Ne jamais modifier arbitrairement les règles métier.
- Ne jamais sacrifier la jouabilité pour la sophistication architecturale.
- Ne jamais introduire de service distant obligatoire.
- Ne jamais utiliser de contenus protégés sans licence appropriée.
- Ne jamais laisser une incohérence critique connue dans la simulation.
- Ne jamais multiplier les abstractions sans besoin démontré.
- Ne jamais confondre quantité de code et avancement produit.
- Ne jamais considérer les tests automatisés comme un substitut aux tests de gameplay humains.

---

35. Première mission à exécuter

Commence maintenant par les actions suivantes.

Étape A — Analyse de l'environnement

Vérifier :

- Système d'exploitation.
- Architecture matérielle.
- Version de Rust.
- Version de Cargo.
- Version de Node.js.
- Gestionnaire de packages.
- Disponibilité de Git.
- Prérequis Tauri.
- Outils de compilation.
- Disponibilité de Claude Code et de ses fonctionnalités agentiques.

Ne pas installer automatiquement des dépendances système nécessitant des privilèges administrateur sans validation.

Étape B — Conception initiale

Produire :

1. Vision produit.
2. Game Design Document.
3. Architecture technique.
4. Modèle de domaine.
5. Modèle de données.
6. Direction artistique.
7. Stratégie de simulation.
8. Stratégie de QTE.
9. Stratégie de tests.
10. Roadmap.
11. Backlog priorisé.
12. Registre des risques.
13. Liste des hypothèses.
14. Liste des décisions nécessitant un arbitrage.

Étape C — Organisation agentique

Créer :

- Le fichier CLAUDE.md.
- Les configurations des agents spécialisés disponibles.
- Les skills nécessaires.
- Les règles de revue.
- Les hooks adaptés.
- Le workflow d'amélioration continue.

Étape D — Initialisation technique

Initialiser le repository et le socle technique.

Mettre en place :

- Workspace Rust.
- Application React.
- Application Tauri.
- Intégration Phaser.
- Contrats de données.
- SQLite.
- Tests.
- CI.
- Design system minimal.
- Données de démonstration.

Étape E — Prototype de gameplay

Développer en priorité une première boucle jouable :

1. Création du joueur.
2. Consultation du tableau de bord.
3. Choix d'un entraînement.
4. Simulation d'un match.
5. Intervention par QTE.
6. Résultat du match.
7. Progression du joueur.
8. Passage à la semaine suivante.
9. Sauvegarde et restauration.

Étape F — Validation

Exécuter :

- Tests unitaires.
- Tests d'intégration.
- Tests frontend.
- Smoke tests.
- Build.
- Simulation headless.
- Revue de code.
- Vérification des critères d'acceptation.

Produire un rapport indiquant :

- Ce qui est terminé.
- Ce qui fonctionne réellement.
- Les tests exécutés et leurs résultats.
- Les limitations.
- Les anomalies restantes.
- Les décisions prises.
- Les risques.
- Les prochaines User Stories.

Présenter ensuite les résultats et attendre une validation humaine avant d'engager les phases de développement suivantes.

Ne cherche pas à implémenter l'intégralité de Football Legacy dès la première session.

Construis d'abord un jeu simple, cohérent, réellement jouable et agréable.

La priorité absolue est de valider la boucle de gameplay avant d'augmenter la profondeur de simulation.