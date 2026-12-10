# Format des sauvegardes

SQLite, schéma versionné par `PRAGMA user_version` (v1), migrations successives dans `crates/persistence/src/lib.rs`.

```sql
saves(slot PK, label, player_name, season, week, age,
      engine_version, data_version, state_format, saved_at, checksum, state BLOB)
save_backups(id PK, slot, …mêmes colonnes…, backed_up_at)
```

- `state` : `GameState` complet en JSON (joueur, monde, calendrier, historique, relations, événements différés, état des compétitions, seed, journal des commandes, versions).
- `checksum` : SHA-256 du blob, vérifié au chargement → `save_corrupted`.
- `state_format` : version du format ; différent de celui du moteur → `save_incompatible`, jamais écrasé en silence.
- Écrire sur un emplacement existant copie d'abord l'ancien dans `save_backups` (3 copies conservées par emplacement). Supprimer conserve aussi une copie.
- Chaque écriture est une transaction ; base en mode WAL.
- Sauvegarde automatique (`autosave`) après chaque semaine, chaque match terminé et chaque nouvelle saison.
- Export/import JSON disponibles dans l'API Rust (`export`, `import`) et sur l'écran « Sauvegardes » (bouton Importer).
- Libellé : 80 caractères au plus (`MAX_LABEL_CHARS`) ; au-delà → `invalid_slot`. L'UI tronque le nom du fichier importé.

## Validation à l'import et au chargement (FOO-16)

Le moteur suppose des invariants (protagoniste présent, clubs référencés existants…) et panique s'ils sont faux. Toute sauvegarde passe donc par `GameState::validate()` (`crates/simulation/src/state.rs`) avant d'atteindre le moteur :

- **Import** (`SaveStore::import`), dans l'ordre : taille ≤ 16 Mio (`MAX_IMPORT_BYTES`, sinon `save_too_large`, avant toute lecture du JSON) → JSON lisible (`save_corrupted`) → `state_format` (`save_incompatible`) → `validate()` (`save_corrupted`). Une sauvegarde refusée n'est jamais écrite en base.
- **Chargement** (`load`, `export`, `latest_backup`) : checksum → `state_format` → JSON → `validate()`. Une sauvegarde incohérente déjà en base (écrite par une version antérieure) renvoie `save_corrupted` ; l'écran propose alors « Restaurer la copie de secours ».
- **UI** : un fichier de plus de 16 Mio est refusé avant `file.text()` (toast `saves.import_too_large`).

`validate()` est linéaire (quelques millisecondes pour ~800 joueurs) et vérifie :

- chaque joueur est rangé sous son propre identifiant, inférieur à `next_player_id` ; le protagoniste existe ;
- les identifiants de clubs sont uniques ; le club courant, le club de chaque joueur, les clubs des compétitions (championnat courant, `leagues`) et de leurs matchs, des offres de contrat et des sélections nationales existent ; chaque joueur d'un effectif existe ;
- le contrat en cours (ou à venir) et, tant que `loan.season` n'est pas passée, le prêt (`club` et `parent`) référencent des clubs existants ;
- le match en cours (`session`) ne référence que des clubs et joueurs existants, et n'a pas d'intervention sans protagoniste ;
- la taille des collections est bornée (`fl_simulation::state::limits`, avec une marge d'au moins ×10 sur une carrière de 25 saisons).

Ne sont pas vérifiés, car des clubs disparaissent légitimement en cours de carrière (élagage des clubs de jeunes et des sélections) : `contract_history`, les prêts passés (`loan.season` antérieure à la saison courante), le palmarès, le journal et les relations vers des joueurs retirés.

Emplacement : dossier de données de l'application (Tauri `app_data_dir`) / `saves.sqlite`.
