# FOO-5 : essai de cadence du 6 décembre 2026

**Trace de la décision** : l’essai de la variante « priorité aux occasions naturelles » (section « Suite ») a été retenu dans la PR #14. Les mesures finales à la tête de la PR sont dans `docs/quality/BALANCE_REPORT.md` et `docs/product/BALANCING.md` ; les chiffres ci-dessous (100 carrières) servent de comparaison entre variantes et ne sont pas comparables à ceux du rapport complet (200 carrières). Le premier essai, décrit ci-dessous, combine `main` à `526666728c1794d9d6f22fae3be0979f9589c6e5`, la tête de la PR #14 à `19f93a9609e623b98794222009f255b7888cb093`, et cet essai.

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


## Suite : priorité aux occasions naturelles

Le test intermédiaire retarde seulement les QTE planifiés dans les fenêtres ordinaires, en gardant une marge dans la dernière. Graine 42 : **1,130 but/saison et 29 % de repérage** ; les buts repassent la cible mais pas le repérage. Les cibles restent inchangées.

La variante suivante garde ce délai et conserve en plus la qualité de l’occasion déjà générée par le moteur quand elle devient un QTE. Le résultat dépend toujours du choix, de l’exécution et de l’opposition. Les tirs du personnage sans QTE restent exclus. Une sauvegarde ancienne qui ne contient pas la qualité de l’occasion pendante reste lisible.

Même commande par graine : `football-legacy-sim balance-report --seed N --matches 2000 --careers 100`.

| Graine | Buts du personnage/saison | Repérage à 3 saisons | Rapport complet |
|---|---:|---:|---|
| 42 | 1,290 | 48 % | Dans les cibles |
| 7 | 1,360 | 48 % | Dans les cibles |
| 99 | 1,340 | 42 % | Dans les cibles |

Vérifications locales sur cette variante :

- 127 tests Rust réussis, y compris les 11 tests d’intégration de cadence, le maintien de la qualité d’un tir naturel et la lecture d’un état ancien ; données valides et rejeu déterministe sur la graine 7.
- 48 tests unitaires desktop et 13 parcours Chromium, dont le premier contrat et un **4–2 réel en mode automatique** (graine 291, match de 70 minutes, **8 QTE sur 8**). Les 10 QTE sur 90 minutes restent vérifiés dans les tests Rust multi-graines.
- Le pilote du premier contrat reprend avec les bonnes commandes lorsque l’avance rapide s’arrête au pré-match, sans changer l’assertion sur l’offre et la signature.
- Ces contrôles locaux ne remplacent pas la CI de la PR #14, qui porte la validation de la tête fusionnée avec `main` (gestes #15 à #17, Android #18).
