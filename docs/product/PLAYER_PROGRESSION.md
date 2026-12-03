# Progression du joueur

Gain hebdomadaire d'un attribut :

```
gain = base × âge × focus × intensité × qualité_club × professionnalisme × momentum × bonus × moral × marge(attr, plafond)
```

| Facteur | Valeur | Notes |
|---|---|---|
| base | 0,55 | `training.base_gain` |
| âge | 1,0 (≤17) → 0,8 (18-20) → 0,5 → 0,22 → 0,08 → 0 | décroissant |
| focus | ×2,4 si l'attribut est travaillé, ×0,25 sinon | 6 thèmes |
| intensité | 0,6 / 1,0 / 1,45 | + fatigue 4 / 9 / 17 |
| qualité | 0,6 + installations/250 + coach/250 | ≈ 1,0 pour un club moyen |
| professionnalisme | 0,75 + (pro + détermination)/400 | |
| momentum | 0,35-0,65 (plateau), 0,85-1,15, 1,35-1,7 (poussée) | chaîne de phases de 3-6 semaines |
| marge | ((plafond − v)/(plafond − 15))^1,6 | rendements décroissants |

**Plafond** = potentiel caché × affinité (1,06 pour les attributs du poste et de l'archétype, 0,86 sinon, 0,3 pour les attributs de gardien d'un joueur de champ).

**Potentiel caché dynamique** : dérive chaque semaine selon détermination + professionnalisme, entraînements intenses non épuisants (+), moral très bas (−), et un bruit aléatoire. Les choix narratifs peuvent aussi le modifier. Il n'est jamais montré : l'interface affiche une **estimation floue** en étoiles, qui se resserre avec l'expérience.

**Expérience de match** : gains sur les attributs du poste proportionnels aux minutes et à la note.

**Intersaison** : petite poussée de croissance aléatoire par joueur (attributs du poste, puissance, vitesse).

Conséquences : un joueur moyen et professionnel peut dépasser un « grand espoir » démotivé ; un grand espoir peut plafonner.

Résultats mesurés (200 saisons simulées, pilote automatique) : +1,9 de niveau général par saison en moyenne, sans plafonnement artificiel. Voir [BALANCE_REPORT.md](../quality/BALANCE_REPORT.md).
