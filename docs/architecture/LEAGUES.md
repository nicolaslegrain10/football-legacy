# Championnats seniors : tailles réelles, villes réelles, identités fictives (FOO-10)

Saison de référence : **2026/27**. Les noms de clubs, écussons, maillots, joueurs et entraîneurs sont inventés ; seules la **ville** et la **palette de couleurs** viennent de la réalité (règle de `CLAUDE.md`, décision du 2026-12-10).

## Règles des données

- `game-data/competitions/*.json` : `official_size` (effectif réel), `reference_season`, `source`. `validate-data` exige `clubs.len() == official_size` et une saison de 52 semaines au plus. Les montées et descentes de deux divisions voisines doivent être égales (2 ici).
- `game-data/clubs/{senior,abroad}.json` : `sources` (URL et date de consultation), `excluded_names` (noms officiels qu'aucun club fictif ne peut reprendre, comparés sans accents ni casse) ; chaque club senior porte `source`, une ville réelle, une clé stable en `snake_case`.
- `validate-data` vérifie aussi, par division : couleurs principales/secondaires distinctes et sigles uniques ; globalement : clés et noms uniques (plusieurs clubs par ville sont permis : Paris, Lisbonne, Bruxelles, Bruges, Funchal, Guimarães).
- Les clés et noms des 30 clubs des anciennes données sont **conservés** : une sauvegarde existante les retrouve. Ils sont répartis sur les emplacements de ville ci-dessous.

## Calendrier et rythme

18 clubs, aller-retour : 34 journées, 37 semaines de jeu (première journée en semaine 2, semaine de bilan). Aucun match de club n'est joué la semaine de la fenêtre internationale (`international.window_week`, semaine 7) : `calendar::generate` saute les semaines réservées (`calendar::reserved_weeks`). Elle tombe après la 5e journée de l'aller (journées en semaines 2 à 6, fenêtre en semaine 7, 6e journée en semaine 8) : ce n'est pas la pause entre l'aller et le retour (`rest_weeks_after_round` = 0 dans les divisions seniors, l'aller se termine à la journée 17 sans semaine de repos). Sans cette règle, les 18 clubs jouaient la semaine 7 et aucune sélection senior n'était possible. `validate-data` calcule la durée de saison avec la même règle. Les rythmes hebdomadaires (entraînement, croissance des PNJ, expérience de match, événements narratifs, blessures d'entraînement, mode de vie) sont multipliés par `calendar::season_pace` (13 semaines de référence divisées par la durée de la saison). Ce que rapporte un match (expérience de match, réputation, scouting, comptes de l'héritage) suit `calendar::match_pace` (10 journées de référence), la réputation passant par `reputation_pace` (`match_pace` minoré de 25 %). Le match international annuel garde un rythme de 1. L'héritage pondère chaque saison par son propre `SeasonRecord.match_pace` (1 par défaut dans une ancienne sauvegarde).

## Migration des sauvegardes

`SeasonRecord` gagne `match_pace` (`serde(default)` = 1) : une ancienne sauvegarde se charge telle quelle. À la prochaine saison, `pyramid::top_up_divisions` complète chaque division d'une partie ancienne (6 clubs) jusqu'à l'effectif réel avec les clubs des données absents de toute division, dans l'ordre des données ; les clubs déjà présents gardent leur place. Les clubs existants prennent la ville et les couleurs des nouvelles données. La saison en cours d'une partie ancienne se termine avec ses 6 clubs. Testé dans `crates/simulation/tests/league_sizes.rs`.

## Table de correspondance interne (sourcée)

La source de chaque division donne la liste de ses participants et leur localisation. Seules les villes apparaissent ici : aucune correspondance nominative avec un club réel n'est stockée.

### France, 1er niveau (`ligue_pro_1`)

Source : `src_fra_l1`. 18 clubs.

| Clé | Club fictif | Ville réelle | Couleurs |
|---|---|---|---|
| `etoile_lutece` | Étoile de Lutèce | Paris | #1e3a8a / #dc2626 |
| `stade_calanques` | Stade des Calanques | Marseille | #f8fafc / #0ea5e9 |
| `union_ferrandiere` | Union Ferrandière | Décines-Charpieu | #f1f5f9 / #1d4ed8 |
| `cercle_du_rocher` | Cercle du Rocher | Monaco | #dc2626 / #fafafa |
| `union_des_flandres` | Union des Flandres | Villeneuve-d'Ascq | #b91c1c / #1e3a8a |
| `olympique_port_galet` | Olympique Port-Galet | Nice | #dc2626 / #111827 |
| `sporting_terrils` | Sporting Terrils | Lens | #facc15 / #dc2626 |
| `stade_broceliande` | Stade Brocéliande | Rennes | #ef4444 / #18181b |
| `union_cigognes` | Union des Cigognes | Strasbourg | #2563eb / #ffffff |
| `stade_rivecourt` | Stade de Rivecourt | Toulouse | #6d28d9 / #f5f3ff |
| `etoile_d_iroise` | Étoile d'Iroise | Brest | #e11d48 / #fff1f2 |
| `racing_opale` | Racing Côte-d'Opale | Le Havre | #38bdf8 / #0f172a |
| `as_monts_argent` | AS Monts-d'Argent | Angers | #0f172a / #e2e8f0 |
| `fc_vallee_noire` | FC Vallée-Noire | Auxerre | #e0f2fe / #1e40af |
| `blavet_sporting` | Blavet Sporting | Lorient | #ea580c / #171717 |
| `union_montmartre` | Union Montmartre | Paris | #38bdf8 / #fefefe |
| `cenomans_fc` | Cénomans FC | Le Mans | #eab308 / #b91c1c |
| `union_champenoise` | Union Champenoise | Troyes | #1d4ed8 / #f8fafc |

### France, 2e niveau (`ligue_pro_2`)

Source : `src_fra_l2`. 18 clubs.

| Clé | Club fictif | Ville réelle | Couleurs |
|---|---|---|---|
| `sporting_haut_plateau` | Sporting Haut-Plateau | Saint-Étienne | #16a34a / #f8fafc |
| `fc_lac_vert` | FC Lac-Vert | Annecy | #dc2626 / #f1f5f9 |
| `atlantique_fc` | Atlantique FC | Nantes | #facc15 / #15803d |
| `rc_belleville_mer` | RC Belleville-sur-Mer | Dunkirk | #1d4ed8 / #ef4444 |
| `sc_hautbourg` | SC Hautbourg | Montpellier | #1e3a8a / #fb923c |
| `es_corneilles` | ES des Corneilles | Rodez | #dc2626 / #fde047 |
| `sporting_dauphine` | Sporting Dauphiné | Grenoble | #1d4ed8 / #fafafa |
| `cercle_mosellan` | Cercle Mosellan | Longeville-lès-Metz | #9f1239 / #ffffff |
| `auvergne_volcans` | Auvergne Volcans FC | Clermont-Ferrand | #b91c1c / #1e40af |
| `sporting_des_sacres` | Sporting des Sacres | Reims | #dc2626 / #f8fafc |
| `union_du_lomont` | Union du Lomont | Montbéliard | #facc15 / #1e3a8a |
| `cercle_ducal` | Cercle Ducal | Dijon | #e11d48 / #fefce8 |
| `union_stanislas` | Union Stanislas | Tomblaine | #f1f5f9 / #dc2626 |
| `argoat_sport` | Argoat Sport | Guingamp | #ef4444 / #0a0a0a |
| `mayenne_athletic` | Mayenne Athletic | Laval | #ea580c / #1c1917 |
| `faubourg_athletic` | Faubourg Athletic | Saint-Ouen-sur-Seine | #166534 / #fafafa |
| `cercle_des_falaises` | Cercle des Falaises | Boulogne-sur-Mer | #f43f5e / #f8fafc |
| `beam_pyrenees` | Béarn Pyrénées Athletic | Pau | #15803d / #fde047 |

### France, 3e niveau (`national`)

Source : `src_fra_l3`. 18 clubs.

| Clé | Club fictif | Ville réelle | Couleurs |
|---|---|---|---|
| `rochebrune_olympique` | Rochebrune Olympique | Valenciennes | #b91c1c / #111827 |
| `as_mirabel` | AS Mirabel | Amiens | #a16207 / #fef9c3 |
| `athletic_abbaye` | Athletic Abbaye | Caen | #1d4ed8 / #dc2626 |
| `stade_maquis` | Stade du Maquis | Bastia | #2563eb / #f1f5f9 |
| `saint_clair_etoile` | Étoile Saint-Clair | Cannes | #ef4444 / #f8fafc |
| `val_aure_sports` | Val-d'Aure Sports | Le Puy-en-Velay | #7c3aed / #fde047 |
| `sporting_seine_basse` | Sporting Seine-Basse | Le Petit-Quevilly | #dc2626 / #111827 |
| `athletic_cathedrale` | Athletic Cathédrale | Rouen | #e11d48 / #ffffff |
| `olympique_cailles` | Olympique des Cailles | Paris | #0f172a / #f59e0b |
| `cercle_trianon` | Cercle Trianon | Versailles | #111827 / #fafafa |
| `stade_ligerien` | Stade Ligérien | Orléans | #dc2626 / #fefce8 |
| `stade_bocage` | Stade du Bocage | La Roche-sur-Yon | #f59e0b / #1e293b |
| `entente_trois_rivieres` | Entente des Trois-Rivières | Thionville | #0f766e / #ccfbf1 |
| `ville_close_fc` | Ville-Close FC | Concarneau | #0284c7 / #f8fafc |
| `union_beaujolaise` | Union Beaujolaise | Villefranche-sur-Saône | #dc2626 / #e5e7eb |
| `bresse_athletic` | Bresse Athletic | Bourg-en-Bresse | #15803d / #f0fdf4 |
| `sporting_orge` | Sporting de l'Orge | Fleury-Mérogis | #475569 / #fcd34d |
| `bellerive_athletic` | Bellerive Athletic | Aubagne | #2563eb / #f8fafc |

### Portugal, 1er niveau (`liga_costa_atlantica`)

Source : `src_por_pl`. 18 clubs.

| Clé | Club fictif | Ville réelle | Couleurs |
|---|---|---|---|
| `clube_alfama` | Clube Alfama | Lisbon | #dc2626 / #f8fafc |
| `academica_tejo` | Académica do Tejo | Lisbon | #15803d / #f8fafc |
| `invicta_fc` | Invicta Futebol Clube | Porto | #1d4ed8 / #f8fafc |
| `uniao_minhota` | União Minhota | Braga | #dc2626 / #e5e7eb |
| `atletico_mouraria` | Atlético da Mouraria | Lisbon | #111827 / #f1f5f9 |
| `berco_fc` | Berço Futebol Clube | Guimarães | #fafafa / #111827 |
| `cd_porto_velho` | CD Porto Velho | Funchal | #0f172a / #e2e8f0 |
| `atletico_vale_sado` | Atlético Vale do Sado | Estoril | #facc15 / #1d4ed8 |
| `sc_ribeira_funda` | SC Ribeira Funda | Ponta Delgada | #b91c1c / #f1f5f9 |
| `uniao_serra_alta` | União Serra Alta | Arouca | #fde047 / #1e3a8a |
| `fc_lagoa_azul` | FC Lagoa Azul | Vila Nova de Famalicão | #1e40af / #fafafa |
| `gd_cabo_claro` | GD Cabo Claro | Vila do Conde | #16a34a / #fefefe |
| `madeira_atlantico` | Madeira Atlântico | Funchal | #166534 / #dc2626 |
| `viriato_sport` | Viriato Sport | Viseu | #18181b / #fafafa |
| `vimaranes_atletico` | Vimaranes Atlético | Guimarães | #15803d / #ecfdf5 |
| `tejo_norte_fc` | Tejo Norte FC | Alverca do Ribatejo | #dc2626 / #1e40af |
| `clube_falagueira` | Clube Falagueira | Amadora | #ef4444 / #ffffff |
| `barcelense_sporting` | Barcelense Sporting | Barcelos | #e11d48 / #1d4ed8 |

### Belgique, 1er niveau (`ligue_deux_rives`)

Source : `src_bel_pl`. 18 clubs.

| Clé | Club fictif | Ville réelle | Couleurs |
|---|---|---|---|
| `sporting_marolles` | Sporting des Marolles | Brussels | #6d28d9 / #f8fafc |
| `fc_dunes_noires` | FC Dunes Noires | Bruges | #1d4ed8 / #0a0a0a |
| `kv_scheldeboord` | KV Scheldeboord | Antwerp | #dc2626 / #f8fafc |
| `royal_soignes` | Royal Soignes | Brussels | #facc15 / #1e3a8a |
| `sk_kempenland` | SK Kempenland | Genk | #2563eb / #f0f9ff |
| `ksv_artevelde` | KSV Artevelde | Ghent | #3b82f6 / #ffffff |
| `rfc_hautes_fagnes` | RFC Hautes-Fagnes | Liège | #7f1d1d / #fde68a |
| `royal_entre_sambre` | Royal Entre-Sambre | Charleroi | #171717 / #f5f5f5 |
| `koninklijke_reien` | Koninklijke Reien | Bruges | #16a34a / #111827 |
| `union_ardenne` | Union Ardenne | Lommel | #0e7490 / #ecfeff |
| `vv_haspengouw` | VV Haspengouw | Sint-Truiden | #eab308 / #1d4ed8 |
| `krc_dijlestad` | KRC Dijlestad | Mechelen | #fbbf24 / #dc2626 |
| `alma_mater_fc` | Alma Mater FC | Leuven | #fafafa / #15803d |
| `cercle_du_centre` | Cercle du Centre | La Louvière | #15803d / #dc2626 |
| `sv_gaverbeek` | SV Gaverbeek | Waregem | #22c55e / #b91c1c |
| `sv_leiedal` | SV Leiedal | Kortrijk | #ef4444 / #f8fafc |
| `kfc_poldervogels` | KFC Poldervogels | Beveren | #fde047 / #1e3a8a |
| `cercle_nethe` | Cercle Nethe | Westerlo | #facc15 / #1d4ed8 |

## Limites

- Les sources citées sont des pages de référence consultées le 2026-12-13 ; elles n'ont pas été recoupées avec les sites officiels des ligues. À refaire avant diffusion publique, avec une revue du risque de confusion (noms, couleurs, villes) et des droits.
- Les barrages de promotion/relégation ne sont pas modélisés. Les ligues étrangères n'ont ni montée ni descente (une seule division).
- Les clubs de l'ancien jeu de données sont placés sur un emplacement de ville choisi pour son affinité avec leur nom, sans lien avec le club réel.
- Les équipes de jeunes (U14, U16) prennent la ville de leur club senior.
