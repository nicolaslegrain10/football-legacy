# FOO-5 : essai de cadence du 6 décembre 2026

**Branche d’essai, ne pas fusionner.** La PR #14 et `main` sont inchangés. Le candidat combine `main` à `526666728c1794d9d6f22fae3be0979f9589c6e5`, la tête de la PR #14 à `19f93a9609e623b98794222009f255b7888cb093`, et cet essai.

## Hypothèse testée

Un tir naturel du personnage peut avancer une seule fenêtre de QTE, dans la limite de la cible. Sans crédit, un coéquipier prend le tir. Dans le dernier quart d’un match à un but d’écart, le score change la pondération des situations planifiées, pas le nombre de fenêtres. Les repères du QTE sans couleur et la navigation clavier déjà livrés sont conservés.

## Mesures comparables

Même commande et mêmes paramètres pour les trois colonnes : `football-legacy-sim balance-report --seed 42 --matches 2000 --careers 100`. Aucune cible d’équilibrage n’a été assouplie. Ces chiffres décrivent cet échantillon, pas une validation toutes graines.

| Indicateur | Cible existante | main | #14 intégrée, avant correction | Essai |
|---|---:|---:|---:|---:|
| Buts du personnage par saison | 1 à 6 | 1,260 | 1,260 | 0,830 |
| Carrières repérées par une académie en trois saisons | 30 à 90 % | 36 % | 38 % | 15 % |

Les rapports de `main` et de la #14 avant correction sont dans les cibles sur ce passage. L’essai échoue déjà sur les deux métriques ci-dessus.

## Vérifications et suites

- Le nouveau test multi-graines détecte bien un tir simulé du personnage sans QTE sur la #14 avant correction ; il passe sur l’essai. Les 11 tests d’intégration de cadence passent, dont les matchs NPC inchangés et la cible par poste. Le test unitaire de pondération selon le score passe aussi.
- Chromium : 11 sur 12. Le parcours de carrière avec QTE, sauvegarde et reprise passe. Le test du premier contrat échoue sur `advance_until only from the weekly hub` ; il passe sur la #14 intégrée avant la correction. Ne pas traiter cet échec comme une simple instabilité de CI.
- GitHub Actions n’a pas été relancé sur cet essai. Le scénario précisément à 4–2 n’est pas validé.
- Suite recommandée : préserver la qualité et la fréquence des occasions naturelles dans le quota avant de retoucher les seuils de progression. Rejouer ensuite le comparatif sur plusieurs graines, le scénario du premier contrat, puis la recette intégrée.
