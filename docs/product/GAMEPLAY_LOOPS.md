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

## Progression temporelle
V0.1 : semaine par semaine et « simuler la fin du match ». Les autres modes (jour par jour, jusqu'au prochain événement, saison) sont au backlog (US-012).
