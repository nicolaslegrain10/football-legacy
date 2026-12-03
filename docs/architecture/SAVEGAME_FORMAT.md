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
- Export/import JSON disponibles dans l'API Rust (`export`, `import`) ; l'écran correspondant est au backlog.

Emplacement : dossier de données de l'application (Tauri `app_data_dir`) / `saves.sqlite`.
