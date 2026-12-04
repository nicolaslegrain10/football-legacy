# Boucles de gameplay

```mermaid
stateDiagram-v2
    [*] --> Title
    Title --> Week: nouvelle carrière / chargement
    Week --> Week: événement narratif (choix obligatoire)
    Week --> PreMatch: lancer la semaine (match cette semaine)
    Week --> Week: lancer la semaine (pas de match)
    PreMatch --> Match: coup d'envoi
    Match --> Match: intervention → choix → QTE → résolution
    Match --> PostMatch: coup de sifflet final
    PostMatch --> Week: retour à la semaine (autres matchs simulés)
    Week --> SeasonEnd: dernière semaine passée
    SeasonEnd --> Week: saison suivante (+1 an)
```

## Boucle hebdomadaire (≈ 1 minute)
1. Lire l'état (fatigue, forme, moral, confiance du coach, école, famille) et les objectifs.
2. Résoudre l'éventuel événement narratif.
3. Choisir **thème** (6), **intensité** (3), **temps libre** (4).
4. Lancer la semaine → rapport d'entraînement chiffré (gains par attribut, fatigue, école, confiance).

## Boucle de match (3 à 8 minutes)
1. Composition et explication du coach (titulaire, banc, blessé, ménagé).
2. Le moteur simule ; il **s'arrête seulement** quand le personnage est au cœur d'une action.
3. Contexte → analyse (tags) → choix → QTE éventuel → résultat nuancé → reprise.
4. « Laisser jouer mon joueur » simule le reste avec ses attributs (sans pénalité punitive).
5. Résumé : note, statistiques issues des événements, actions jouées, temps forts.

## Boucle de saison (≈ 11 semaines)
2 semaines de préparation, matchs aller (3), 2 semaines de repos, matchs retour (3), bilan. Une saison représente une année : l'âge augmente au passage.

## Premier contrat (dès 17 ans)
Vers 16-17 ans, des agents proposent leurs services (prestige, temps de jeu ou salaire). Au bilan de saison, le club formateur et les clubs atteints par le réseau de l'agent font des offres : rôle promis, durée, salaire, clause de prolongation. Le joueur négocie en 2 ou 3 tours ; le club accepte, contre-propose ou se retire. Signer ferme les autres offres ; le transfert a lieu au début de la saison suivante, et le temps de jeu promis est vérifié en fin de saison.

## Football senior (dès 18 ans)
Trois divisions fictives : Ligue Pro 1, Ligue Pro 2 et National amateur, avec une montée et une descente entre chaque. Un joueur sous contrat avec un centre rejoint l'équipe première du club parent ; sans contrat, il joue en National. Au bilan de saison, un jeune pro qui ne joue pas peut partir en prêt, un joueur qui domine reçoit des offres de transfert de clubs plus réputés, et un joueur en fin de contrat négocie son renouvellement ou devient libre.

## Sélection nationale
Chaque saison, la semaine 7 est une fenêtre internationale : si le sélectionneur te retient (U17 de 15 à 17 ans, équipe A ensuite), tu joues un match international comme un match de club. En fin de saison se jouent les tournois de ta catégorie (Coupe des Nations U17 chaque année ; Coupe Continentale et Coupe Mondiale des Nations pour l'équipe A), avec toi si tu es convoqué.

## Vie, rival et médias
Un rival de ta génération te suit de championnat en championnat ; chaque duel s'inscrit au face-à-face. La presse réagit à tes matchs et à ta carrière ; quand l'attention monte, des marques te proposent des partenariats (avec une clause d'image ou de performance). Dès 18 ans, ton salaire et tes sponsors alimentent tes économies, et ton train de vie joue sur le moral, la fatigue et l'attention.

## Fin de carrière
Dès 30 ans, le corps décline (d'abord la vitesse, puis la finesse) ; un changement de poste vers un poste voisin peut prolonger la carrière. À chaque bilan dès 30 ans tu peux prendre ta retraite (obligatoire à 40 ans) : la biographie retrace tes clubs, tes moments marquants et ton palmarès, et ton score d'héritage entre au Hall of Fame commun à toutes tes parties.

## Progression temporelle
V0.1 : semaine par semaine et « simuler la fin du match ». Les autres modes (jour par jour, jusqu'au prochain événement, saison) sont au backlog (US-012).
